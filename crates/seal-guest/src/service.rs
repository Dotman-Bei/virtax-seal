use crate::config::GuestConfig;
use crate::hygiene::{
    pre_capture_files_absent, rotate_machine_id, scrub_run_dir, signal_registered_pids,
    stir_entropy_and_seed, svid_files_present, write_svid_bundle, SvidMaterial,
};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rand::RngCore;
use seal_core::proto::agent::{
    Agent, AgentServer, HookRecord, RefreshRequest, RefreshResponse, RevokeRequest, RevokeResponse,
    StatusRequest, StatusResponse,
};
use seal_core::proto::guest::{
    ConfigureAnswer, ConfigureRequest, Guest, GuestServer, Hook, HookAnswer, HookRequest, Why,
};
use serde::Deserialize;
use serde_json::json;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::net::UnixListener;
use tokio::task::JoinHandle;
use tokio_stream::wrappers::UnixListenerStream;
use tonic::{Request, Response, Status};

#[derive(Debug, Default)]
struct GuestState {
    machine_id: String,
    config: GuestConfig,
    spiffe_id: String,
    svid_expires_unix: u64,
    token_epoch: u64,
    entropy_reseeded_count: u32,
    revoked_count: u32,
    hook_history: Vec<HookRecord>,
}

#[derive(Clone, Default)]
pub struct SealGuestService {
    state: Arc<Mutex<GuestState>>,
}

#[derive(Deserialize)]
struct EntropyReply {
    entropy_b64: String,
}

impl SealGuestService {
    pub fn new() -> Self {
        Self::default()
    }

    fn build_http_client(cfg: &GuestConfig) -> Result<reqwest::Client, String> {
        let mut builder = reqwest::Client::builder()
            .timeout(Duration::from_millis(cfg.http_timeout_ms.max(500)));
        if let Some(ip_str) = cfg.bind_local_ip.as_deref() {
            let ip: IpAddr = ip_str
                .parse()
                .map_err(|e| format!("invalid bind_local_ip '{ip_str}': {e}"))?;
            builder = builder.local_address(ip);
        }
        builder
            .build()
            .map_err(|e| format!("build reqwest client: {e}"))
    }

    async fn fetch_svid(
        cfg: &GuestConfig,
        hook_moment: Option<&str>,
    ) -> Result<SvidMaterial, String> {
        let client = Self::build_http_client(cfg)?;
        let url = format!("{}/v1/svid", cfg.seal_host_url.trim_end_matches('/'));
        let body = match hook_moment {
            Some(m) => json!({ "hook_moment": m }),
            None => json!({}),
        };
        let resp = client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("POST {url} failed: {e}"))?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("POST {url} returned {status}: {text}"));
        }
        resp.json::<SvidMaterial>()
            .await
            .map_err(|e| format!("decode SvidMaterial: {e}"))
    }

    async fn fetch_entropy_or_fallback(cfg: &GuestConfig) -> (Vec<u8>, bool) {
        if let Ok(client) = Self::build_http_client(cfg) {
            let url = format!("{}/v1/entropy", cfg.seal_host_url.trim_end_matches('/'));
            if let Ok(resp) = client.get(&url).send().await {
                if resp.status().is_success() {
                    if let Ok(parsed) = resp.json::<EntropyReply>().await {
                        if let Ok(bytes) = STANDARD.decode(parsed.entropy_b64.trim()) {
                            if bytes.len() >= 32 {
                                return (bytes, true);
                            }
                        }
                    }
                }
            }
        }
        let mut fallback = vec![0u8; 64];
        rand::rngs::OsRng.fill_bytes(&mut fallback);
        (fallback, false)
    }

    fn record_svid(&self, mat: &SvidMaterial) {
        if let Ok(mut g) = self.state.lock() {
            g.spiffe_id = mat.spiffe_id.clone();
            g.svid_expires_unix = mat.expires_at_unix;
            g.token_epoch = mat.token_epoch;
        }
    }
}

#[tonic::async_trait]
impl Guest for SealGuestService {
    async fn configure(
        &self,
        request: Request<ConfigureRequest>,
    ) -> Result<Response<ConfigureAnswer>, Status> {
        let req = request.into_inner();
        let why = Why::try_from(req.why).unwrap_or(Why::Started);
        let cfg = GuestConfig::from_json_str(&req.config).map_err(Status::invalid_argument)?;

        {
            let mut g = self
                .state
                .lock()
                .map_err(|_| Status::internal("state lock poisoned"))?;
            g.machine_id = req.machine.clone();
            g.config = cfg.clone();
        }

        // On initial boot (WHY_STARTED), eagerly fetch and materialize initial SVID.
        // On WHY_CONFIG_CHANGED (fork), virtax-init invokes Hook(AfterStartFromPoint) immediately after.
        if why == Why::Started {
            match Self::fetch_svid(&cfg, None).await {
                Ok(mat) => {
                    write_svid_bundle(&cfg.run_dir, &mat).map_err(Status::internal)?;
                    self.record_svid(&mat);
                }
                Err(e) => {
                    tracing::warn!("initial SVID fetch failed on Configure(WHY_STARTED): {e}");
                }
            }
        }

        Ok(Response::new(ConfigureAnswer { configured: true }))
    }

    async fn hook(&self, request: Request<HookRequest>) -> Result<Response<HookAnswer>, Status> {
        let started = Instant::now();
        let moment = Hook::try_from(request.into_inner().moment).unwrap_or(Hook::BeforeCapture);
        let cfg = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?
            .config
            .clone();

        match moment {
            Hook::BeforeCapture => {
                // Scrub & zeroize tmpfs credentials immediately. NEVER spawn a repopulation timer.
                let report = scrub_run_dir(&cfg.run_dir).map_err(Status::internal)?;
                let _ = signal_registered_pids(&cfg.run_dir);
                let duration_ms = started.elapsed().as_millis() as u64;
                if let Ok(mut g) = self.state.lock() {
                    g.hook_history.push(HookRecord {
                        moment: "before-capture".to_owned(),
                        at_unix: now_unix(),
                        duration_ms,
                        scrubbed_files: report.scrubbed_files,
                        zeroized_bytes: report.zeroized_bytes,
                        pre_capture_files_absent: false,
                        note: "scrubbed tmpfs before point freeze".to_owned(),
                    });
                }
            }
            Hook::AfterStartFromPoint => {
                // 1. Live proof: evaluate before writing anything whether frozen Point had zero SVID files
                let files_absent = pre_capture_files_absent(&cfg.run_dir);
                // 2. Fetch fresh host CSPRNG entropy (fallback OsRng), stir urandom & write entropy.seed
                let (entropy, from_host) = Self::fetch_entropy_or_fallback(&cfg).await;
                stir_entropy_and_seed(&cfg.run_dir, &cfg.urandom_path, &entropy)
                    .map_err(Status::internal)?;
                // 3. Atomically rotate /etc/machine-id
                let new_mid =
                    rotate_machine_id(&cfg.machine_id_path, &entropy).map_err(Status::internal)?;
                // 4. Fetch fresh fork-attributed SVID from seal-host (while worker holds Phase::Running)
                let mat = Self::fetch_svid(&cfg, Some("after-start-from-point"))
                    .await
                    .map_err(Status::unavailable)?;
                write_svid_bundle(&cfg.run_dir, &mat).map_err(Status::internal)?;
                self.record_svid(&mat);
                let _ = signal_registered_pids(&cfg.run_dir);

                let duration_ms = started.elapsed().as_millis() as u64;
                if let Ok(mut g) = self.state.lock() {
                    g.entropy_reseeded_count = g.entropy_reseeded_count.saturating_add(1);
                    g.hook_history.push(HookRecord {
                        moment: "after-start-from-point".to_owned(),
                        at_unix: now_unix(),
                        duration_ms,
                        scrubbed_files: 0,
                        zeroized_bytes: 0,
                        pre_capture_files_absent: files_absent,
                        note: format!(
                            "rotated machine-id={new_mid}; host_entropy={from_host}; spiffe={}",
                            mat.spiffe_id
                        ),
                    });
                }
            }
            Hook::AfterWake => {
                let mat = Self::fetch_svid(&cfg, Some("after-wake"))
                    .await
                    .map_err(Status::unavailable)?;
                write_svid_bundle(&cfg.run_dir, &mat).map_err(Status::internal)?;
                self.record_svid(&mat);
                let _ = signal_registered_pids(&cfg.run_dir);

                let duration_ms = started.elapsed().as_millis() as u64;
                if let Ok(mut g) = self.state.lock() {
                    g.hook_history.push(HookRecord {
                        moment: "after-wake".to_owned(),
                        at_unix: now_unix(),
                        duration_ms,
                        scrubbed_files: 0,
                        zeroized_bytes: 0,
                        pre_capture_files_absent: false,
                        note: format!("refreshed jti={}", mat.jti),
                    });
                }
            }
        }

        Ok(Response::new(HookAnswer { done: true }))
    }
}

#[tonic::async_trait]
impl Agent for SealGuestService {
    async fn status(
        &self,
        _request: Request<StatusRequest>,
    ) -> Result<Response<StatusResponse>, Status> {
        let g = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?;
        let machine_id_file = std::fs::read_to_string(&g.config.machine_id_path)
            .unwrap_or_default()
            .trim()
            .to_owned();
        let present = svid_files_present(&g.config.run_dir);
        Ok(Response::new(StatusResponse {
            machine_id: g.machine_id.clone(),
            machine_id_file,
            spiffe_id: g.spiffe_id.clone(),
            svid_present: present,
            svid_expires_unix: g.svid_expires_unix,
            token_epoch: g.token_epoch,
            entropy_reseeded_count: g.entropy_reseeded_count,
            revoked_count: g.revoked_count,
            hook_history: g.hook_history.clone(),
        }))
    }

    async fn revoke(
        &self,
        request: Request<RevokeRequest>,
    ) -> Result<Response<RevokeResponse>, Status> {
        let started = Instant::now();
        let req = request.into_inner();
        let cfg = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?
            .config
            .clone();

        let report = scrub_run_dir(&cfg.run_dir).map_err(Status::internal)?;
        let _ = signal_registered_pids(&cfg.run_dir);

        let mut re_attested = false;
        let mut new_spiffe_id = String::new();
        let mut new_token_epoch = 0u64;

        if req.re_attest {
            let mat = Self::fetch_svid(&cfg, None)
                .await
                .map_err(Status::unavailable)?;
            write_svid_bundle(&cfg.run_dir, &mat).map_err(Status::internal)?;
            self.record_svid(&mat);
            let _ = signal_registered_pids(&cfg.run_dir);
            re_attested = true;
            new_spiffe_id = mat.spiffe_id;
            new_token_epoch = mat.token_epoch;
        }

        if let Ok(mut g) = self.state.lock() {
            g.revoked_count = g.revoked_count.saturating_add(1);
        }

        Ok(Response::new(RevokeResponse {
            scrubbed_files: report.scrubbed_files,
            zeroized_bytes: report.zeroized_bytes,
            re_attested,
            new_spiffe_id,
            new_token_epoch,
            duration_ms: started.elapsed().as_millis() as u64,
        }))
    }

    async fn refresh(
        &self,
        _request: Request<RefreshRequest>,
    ) -> Result<Response<RefreshResponse>, Status> {
        let started = Instant::now();
        let cfg = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?
            .config
            .clone();

        let mat = Self::fetch_svid(&cfg, None)
            .await
            .map_err(Status::unavailable)?;
        write_svid_bundle(&cfg.run_dir, &mat).map_err(Status::internal)?;
        self.record_svid(&mat);
        let _ = signal_registered_pids(&cfg.run_dir);

        Ok(Response::new(RefreshResponse {
            spiffe_id: mat.spiffe_id,
            svid_expires_unix: mat.expires_at_unix,
            token_epoch: mat.token_epoch,
            duration_ms: started.elapsed().as_millis() as u64,
        }))
    }
}

pub async fn serve_guest_unix(
    socket_path: PathBuf,
    service: SealGuestService,
) -> Result<JoinHandle<()>, String> {
    if let Some(parent) = socket_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("create socket parent {}: {e}", parent.display()))?;
    }
    match std::fs::remove_file(&socket_path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("remove stale socket {}: {e}", socket_path.display())),
    }
    let listener = UnixListener::bind(&socket_path)
        .map_err(|e| format!("bind Unix socket {}: {e}", socket_path.display()))?;
    let handle = tokio::spawn(async move {
        let _ = tonic::transport::Server::builder()
            .add_service(GuestServer::new(service.clone()))
            .add_service(AgentServer::new(service))
            .serve_with_incoming(UnixListenerStream::new(listener))
            .await;
    });
    Ok(handle)
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
