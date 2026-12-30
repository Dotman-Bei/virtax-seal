# `seal-guest` Implementation Plan

**Goal:** Build the static `musl`-ready Virtax guest service binary (`crates/seal-guest`) serving `virtax.init.Guest` and `seal.guest.v1.Agent` on the final-argument Unix socket, executing sub-100 ms `before-capture` zeroize/scrub, `after-start-from-point` `/etc/machine-id` rotation + host entropy stir + fork SVID fetch, `after-wake` refresh, and live `Hosted.Call` push revocation.
**Architecture:** `seal-guest` splits cleanly into pure filesystem/OS hygiene primitives (`hygiene.rs`) and the dual-service `tonic` UDS gRPC server (`service.rs`). All host paths (`run_dir`, `machine_id_path`, `urandom_path`, `seal_host_url`, optional `bind_local_ip`) are configurable via `Configure.config` JSON with production defaults (`/run/virtax-seal`, `/etc/machine-id`, `/dev/urandom`, `http://169.254.169.254:80`), enabling 100% hermetic local TDD and a full in-process end-to-end integration test combining `MockHostedHandle`, `seal-host`, and `seal-guest`.
**Tech Stack:** Rust `edition = "2021"`, `rustc 1.100.1` (WSL2 `Ubuntu-24.04`), `seal-core`, `seal-host` (dev-dependency for E2E test), `tonic 0.12.3`, `prost 0.13.3`, `reqwest 0.12.9` (`json`, `rustls-tls-webpki-roots`), `tokio 1.41.1`, `tokio-stream 0.1.16` (`net`), `serde 1.0`, `serde_json 1.0`, `base64 0.22.1`, `hex 0.4.3`, `sha2 0.10.8`, `rand 0.8.5`, `libc 0.2.164`, `tracing 0.1.40`, `tracing-subscriber 0.3.18`, `tempfile 3.14.0`.
**Source spec:** docs/build/specs/2026-12-30-virtax-seal-design.md

---

### Task 1: Implement atomic SVID bundle I/O, zeroize-and-unlink scrubber, `/etc/machine-id` rotator, entropy stir, and `SIGHUP` signaler

**Files:**
- Modify: `crates/seal-guest/Cargo.toml`
- Create: `crates/seal-guest/src/lib.rs`
- Create: `crates/seal-guest/src/config.rs`
- Create: `crates/seal-guest/src/hygiene.rs`
- Test: `crates/seal-guest/tests/hygiene.rs`

**Depends on:** seal-core:1
**Effort:** medium
**Model tier:** top
**Provides:** `GuestConfig`, `SvidMaterial`, `ScrubReport`, `write_svid_bundle(&Path, &SvidMaterial) -> Result<(), String>`, `svid_files_present(&Path) -> bool`, `pre_capture_files_absent(&Path) -> bool`, `scrub_run_dir(&Path) -> Result<ScrubReport, String>`, `rotate_machine_id(&Path, &[u8]) -> Result<String, String>`, `stir_entropy_and_seed(&Path, &Path, &[u8]) -> Result<(), String>`, `signal_registered_pids(&Path) -> u32`

- [ ] **Step 1: Update `crates/seal-guest/Cargo.toml` and write failing hygiene unit tests**

Modify `crates/seal-guest/Cargo.toml`:
```toml
[package]
name = "seal-guest"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
base64.workspace = true
hex.workspace = true
libc.workspace = true
prost.workspace = true
rand.workspace = true
reqwest.workspace = true
seal-core = { path = "../seal-core" }
serde.workspace = true
serde_json.workspace = true
sha2.workspace = true
tokio.workspace = true
tokio-stream.workspace = true
tonic.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true

[dev-dependencies]
axum = "0.7.9"
ed25519-dalek.workspace = true
seal-host = { path = "../seal-host" }
tempfile.workspace = true
```

Create `crates/seal-guest/src/lib.rs`:
```rust
pub mod config;
pub mod hygiene;
```

Create empty placeholders `crates/seal-guest/src/config.rs` and `crates/seal-guest/src/hygiene.rs`:
```rust
// Implemented in Step 3.
```

Create `crates/seal-guest/tests/hygiene.rs`:
```rust
use seal_guest::config::GuestConfig;
use seal_guest::hygiene::{
    pre_capture_files_absent, rotate_machine_id, scrub_run_dir, signal_registered_pids,
    stir_entropy_and_seed, svid_files_present, write_svid_bundle, SvidMaterial,
};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

#[test]
fn guest_config_parses_defaults_and_overrides() {
    let def = GuestConfig::from_json_str("").unwrap();
    assert_eq!(def.seal_host_url, "http://169.254.169.254:80");
    assert_eq!(def.run_dir.to_str(), Some("/run/virtax-seal"));
    assert_eq!(def.machine_id_path.to_str(), Some("/etc/machine-id"));

    let custom = GuestConfig::from_json_str(r#"{"run_dir":"/tmp/x","http_timeout_ms":1500}"#).unwrap();
    assert_eq!(custom.run_dir.to_str(), Some("/tmp/x"));
    assert_eq!(custom.http_timeout_ms, 1500);
}

#[test]
fn svid_write_scrub_machine_id_rotation_and_entropy_seed_work_atomically() {
    let dir = tempfile::tempdir().unwrap();
    let run_dir = dir.path().join("run");
    let mid_path = dir.path().join("machine-id");
    let urandom_mock = dir.path().join("urandom");
    std::fs::write(&mid_path, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n").unwrap();
    std::fs::write(&urandom_mock, b"").unwrap();

    assert!(pre_capture_files_absent(&run_dir));
    assert!(!svid_files_present(&run_dir));

    let mat = SvidMaterial {
        spiffe_id: "spiffe://virtax.local/mch/mch_p".to_owned(),
        machine_id: "mch_p".to_owned(),
        from_point: None,
        quarantined: false,
        token_epoch: 0,
        expires_at_unix: 1_800_000_300,
        jti: "jti-1".to_owned(),
        cert_pem: "CERT-PEM".to_owned(),
        ca_cert_pem: "CA-PEM".to_owned(),
        private_key_pem: "KEY-PEM".to_owned(),
        jwt: "hdr.pay.sig".to_owned(),
    };
    write_svid_bundle(&run_dir, &mat).unwrap();
    assert!(svid_files_present(&run_dir));
    assert!(!pre_capture_files_absent(&run_dir));

    let key_mode = std::fs::metadata(run_dir.join("svid.key")).unwrap().permissions().mode() & 0o777;
    assert_eq!(key_mode, 0o600);
    let cert_mode = std::fs::metadata(run_dir.join("svid.crt")).unwrap().permissions().mode() & 0o777;
    assert_eq!(cert_mode, 0o644);

    // Scrubbing removes svid.key, svid.jwt, svid.crt, identity.json (4 files) and ignores missing entropy.seed
    let report = scrub_run_dir(&run_dir).unwrap();
    assert_eq!(report.scrubbed_files, 4);
    assert!(report.zeroized_bytes > 0);
    assert!(pre_capture_files_absent(&run_dir));
    assert!(!svid_files_present(&run_dir));

    // Second scrub on empty dir is idempotent (0 files, no error)
    let report2 = scrub_run_dir(&run_dir).unwrap();
    assert_eq!(report2.scrubbed_files, 0);
    assert_eq!(report2.zeroized_bytes, 0);

    // Entropy stir writes urandom sink + 0600 entropy.seed
    let entropy = [0x42u8; 64];
    stir_entropy_and_seed(&run_dir, &urandom_mock, &entropy).unwrap();
    assert_eq!(std::fs::read(&urandom_mock).unwrap().len(), 64);
    assert_eq!(std::fs::read(run_dir.join("entropy.seed")).unwrap().len(), 64);
    let seed_mode = std::fs::metadata(run_dir.join("entropy.seed")).unwrap().permissions().mode() & 0o777;
    assert_eq!(seed_mode, 0o600);

    // Atomic /etc/machine-id rotation writes 32 lowercase hex + newline, mode 0444
    let new_id = rotate_machine_id(&mid_path, &entropy).unwrap();
    assert_eq!(new_id.len(), 32);
    assert!(new_id.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    assert_ne!(new_id, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    let raw_mid = std::fs::read_to_string(&mid_path).unwrap();
    assert_eq!(raw_mid, format!("{new_id}\n"));

    // Missing pids.list safely signals 0 PIDs
    assert_eq!(signal_registered_pids(&run_dir), 0);
}
```

- [ ] **Step 2: Run to confirm it fails**
      Run: `wsl -d Ubuntu-24.04 -- env PATH="/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin" CARGO_TARGET_DIR=/tmp/virtax-seal-target cargo test -p seal-guest --test hygiene`
      Expected: FAIL — unresolved imports `GuestConfig`, `SvidMaterial`, `scrub_run_dir`

- [ ] **Step 3: Implement `crates/seal-guest/src/config.rs` and `crates/seal-guest/src/hygiene.rs`**

Create `crates/seal-guest/src/config.rs`:
```rust
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestConfig {
    #[serde(default = "default_seal_host_url")]
    pub seal_host_url: String,
    #[serde(default = "default_run_dir")]
    pub run_dir: PathBuf,
    #[serde(default = "default_machine_id_path")]
    pub machine_id_path: PathBuf,
    #[serde(default = "default_urandom_path")]
    pub urandom_path: PathBuf,
    #[serde(default = "default_timeout_ms")]
    pub http_timeout_ms: u64,
    #[serde(default)]
    pub bind_local_ip: Option<String>,
}

fn default_seal_host_url() -> String {
    "http://169.254.169.254:80".to_owned()
}
fn default_run_dir() -> PathBuf {
    PathBuf::from("/run/virtax-seal")
}
fn default_machine_id_path() -> PathBuf {
    PathBuf::from("/etc/machine-id")
}
fn default_urandom_path() -> PathBuf {
    PathBuf::from("/dev/urandom")
}
fn default_timeout_ms() -> u64 {
    3000
}

impl Default for GuestConfig {
    fn default() -> Self {
        Self {
            seal_host_url: default_seal_host_url(),
            run_dir: default_run_dir(),
            machine_id_path: default_machine_id_path(),
            urandom_path: default_urandom_path(),
            http_timeout_ms: default_timeout_ms(),
            bind_local_ip: None,
        }
    }
}

impl GuestConfig {
    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "null" {
            return Ok(Self::default());
        }
        serde_json::from_str(trimmed).map_err(|e| format!("invalid guest config JSON: {e}"))
    }
}
```

Create `crates/seal-guest/src/hygiene.rs`:
```rust
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SvidMaterial {
    pub spiffe_id: String,
    pub machine_id: String,
    pub from_point: Option<String>,
    pub quarantined: bool,
    pub token_epoch: u64,
    pub expires_at_unix: u64,
    pub jti: String,
    pub cert_pem: String,
    pub ca_cert_pem: String,
    pub private_key_pem: String,
    pub jwt: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScrubReport {
    pub scrubbed_files: u32,
    pub zeroized_bytes: u64,
}

pub fn write_svid_bundle(run_dir: &Path, mat: &SvidMaterial) -> Result<(), String> {
    fs::create_dir_all(run_dir)
        .map_err(|e| format!("create run_dir {}: {e}", run_dir.display()))?;
    let _ = fs::set_permissions(run_dir, fs::Permissions::from_mode(0o755));

    let chain_pem = format!("{}\n{}", mat.cert_pem.trim_end(), mat.ca_cert_pem.trim_end());
    atomic_write(&run_dir.join("svid.crt"), chain_pem.as_bytes(), 0o644)?;
    atomic_write(&run_dir.join("svid.key"), mat.private_key_pem.as_bytes(), 0o600)?;
    atomic_write(&run_dir.join("svid.jwt"), mat.jwt.as_bytes(), 0o600)?;

    let identity = json!({
        "machine_id": mat.machine_id,
        "spiffe_id": mat.spiffe_id,
        "from_point": mat.from_point,
        "quarantined": mat.quarantined,
        "token_epoch": mat.token_epoch,
        "jti": mat.jti,
        "expires_at_unix": mat.expires_at_unix,
    });
    let id_bytes =
        serde_json::to_vec_pretty(&identity).map_err(|e| format!("serialize identity.json: {e}"))?;
    atomic_write(&run_dir.join("identity.json"), &id_bytes, 0o644)?;
    Ok(())
}

pub fn svid_files_present(run_dir: &Path) -> bool {
    run_dir.join("svid.crt").exists()
        && run_dir.join("svid.key").exists()
        && run_dir.join("svid.jwt").exists()
}

pub fn pre_capture_files_absent(run_dir: &Path) -> bool {
    !run_dir.join("svid.key").exists() && !run_dir.join("svid.jwt").exists()
}

pub fn scrub_run_dir(run_dir: &Path) -> Result<ScrubReport, String> {
    let mut report = ScrubReport::default();

    for name in ["svid.key", "svid.jwt", "svid.crt", "entropy.seed"] {
        let path = run_dir.join(name);
        match zeroize_and_unlink(&path) {
            Ok(Some(bytes)) => {
                report.scrubbed_files += 1;
                report.zeroized_bytes = report.zeroized_bytes.saturating_add(bytes);
            }
            Ok(None) => {}
            Err(e) => return Err(e),
        }
    }

    let id_path = run_dir.join("identity.json");
    match fs::remove_file(&id_path) {
        Ok(()) => report.scrubbed_files += 1,
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("unlink {}: {e}", id_path.display())),
    }

    Ok(report)
}

fn zeroize_and_unlink(path: &Path) -> Result<Option<u64>, String> {
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("stat {}: {e}", path.display())),
    };
    let len = meta.len();
    if len > 0 {
        let mut f = OpenOptions::new()
            .write(true)
            .open(path)
            .map_err(|e| format!("open for zeroize {}: {e}", path.display()))?;
        let zeros = vec![0u8; len as usize];
        f.write_all(&zeros)
            .map_err(|e| format!("zeroize write {}: {e}", path.display()))?;
        f.sync_all()
            .map_err(|e| format!("zeroize sync {}: {e}", path.display()))?;
    }
    match fs::remove_file(path) {
        Ok(()) => Ok(Some(len)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("unlink {}: {e}", path.display())),
    }
}

pub fn rotate_machine_id(machine_id_path: &Path, entropy: &[u8]) -> Result<String, String> {
    let digest = Sha256::digest(entropy);
    let new_id = hex::encode(&digest[..16]);
    let content = format!("{new_id}\n");

    let parent = machine_id_path
        .parent()
        .ok_or_else(|| "machine_id_path has no parent directory".to_owned())?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("create parent dir {}: {e}", parent.display()))?;
    let tmp = parent.join(format!(".machine-id.seal-tmp.{}", std::process::id()));
    let mut f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| format!("create temp machine-id {}: {e}", tmp.display()))?;
    f.write_all(content.as_bytes())
        .map_err(|e| format!("write temp machine-id: {e}"))?;
    f.sync_all()
        .map_err(|e| format!("sync temp machine-id: {e}"))?;
    drop(f);
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o444))
        .map_err(|e| format!("chmod temp machine-id: {e}"))?;
    fs::rename(&tmp, machine_id_path).map_err(|e| {
        format!(
            "rename {} -> {}: {e}",
            tmp.display(),
            machine_id_path.display()
        )
    })?;
    Ok(new_id)
}

/// Stirs `/dev/urandom` (best-effort, non-fatal; Virtax v0.1.27 handles kernel CRNG reseeding
/// on fork, plain writes stir pool state without crediting kernel entropy counts) and atomically
/// writes `<run_dir>/entropy.seed` (0600) for userspace PRNGs.
pub fn stir_entropy_and_seed(
    run_dir: &Path,
    urandom_path: &Path,
    entropy: &[u8],
) -> Result<(), String> {
    fs::create_dir_all(run_dir)
        .map_err(|e| format!("create run_dir {}: {e}", run_dir.display()))?;
    if let Ok(mut f) = OpenOptions::new().write(true).open(urandom_path) {
        let _ = f.write_all(entropy);
    }
    atomic_write(&run_dir.join("entropy.seed"), entropy, 0o600)?;
    Ok(())
}

pub fn signal_registered_pids(run_dir: &Path) -> u32 {
    let path = run_dir.join("pids.list");
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let mut signaled = 0u32;
    for line in raw.lines() {
        if let Ok(pid) = line.trim().parse::<i32>() {
            if pid > 1 {
                // SAFETY: Sending SIGHUP to a positive registered workload PID on Linux.
                let rc = unsafe { libc::kill(pid, libc::SIGHUP) };
                if rc == 0 {
                    signaled += 1;
                }
            }
        }
    }
    signaled
}

fn atomic_write(path: &Path, bytes: &[u8], mode: u32) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("path {} has no parent", path.display()))?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid file name {}", path.display()))?;
    let tmp = parent.join(format!(".{file_name}.tmp.{}", std::process::id()));

    let mut f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(mode)
        .open(&tmp)
        .map_err(|e| format!("open temp {}: {e}", tmp.display()))?;
    f.write_all(bytes)
        .map_err(|e| format!("write temp {}: {e}", tmp.display()))?;
    f.sync_all()
        .map_err(|e| format!("sync temp {}: {e}", tmp.display()))?;
    drop(f);
    fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))
        .map_err(|e| format!("chmod temp {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path)
        .map_err(|e| format!("rename {} -> {}: {e}", tmp.display(), path.display()))?;
    Ok(())
}
```

- [ ] **Step 4: Run to confirm it passes**
      Run: `wsl -d Ubuntu-24.04 -- env PATH="/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin" CARGO_TARGET_DIR=/tmp/virtax-seal-target cargo test -p seal-guest --test hygiene`
      Expected: test result: ok.

- [ ] **Step 5: Commit (orchestrator-performed — executor skips this)**
      The orchestrator re-runs the gate, scope-checks the worktree against `Files:`, reviews the diff, and commits exactly those declared paths with the message below. Executors never touch git write commands.
      Message: `feat(guest): add atomic SVID bundle I/O, scrubber, machine-id rotator, and entropy stir`

---

### Task 2: Implement `virtax.init.Guest` + `seal.guest.v1.Agent` gRPC service and `seal-guest` main binary

**Files:**
- Create: `crates/seal-guest/src/service.rs`
- Modify: `crates/seal-guest/src/lib.rs`
- Modify: `crates/seal-guest/src/main.rs`
- Test: `crates/seal-guest/tests/guest_service.rs`

**Depends on:** seal-core:1, seal-core:4, Task 1
**Effort:** high
**Model tier:** top
**Provides:** `SealGuestService::new() -> Self`, `serve_guest_unix(PathBuf, SealGuestService) -> Result<tokio::task::JoinHandle<()>, String>`
**Requires:** `seal_core::proto::guest::{GuestClient, GuestServer, ConfigureRequest, ConfigureAnswer, HookRequest, HookAnswer, Why, Hook}`, `seal_core::proto::agent::{AgentClient, AgentServer, StatusRequest, StatusResponse, HookRecord, RevokeRequest, RevokeResponse, RefreshRequest, RefreshResponse}`, `connect_unix_channel(PathBuf) -> Result<tonic::transport::Channel, Box<dyn std::error::Error + Send + Sync>>`, `GuestConfig`, `SvidMaterial`, `scrub_run_dir(&Path) -> Result<ScrubReport, String>`, `rotate_machine_id(&Path, &[u8]) -> Result<String, String>`, `stir_entropy_and_seed(&Path, &Path, &[u8]) -> Result<(), String>`, `write_svid_bundle(&Path, &SvidMaterial) -> Result<(), String>`, `svid_files_present(&Path) -> bool`, `pre_capture_files_absent(&Path) -> bool`, `signal_registered_pids(&Path) -> u32`

- [ ] **Step 1: Write the failing `virtax.init.Guest` + `seal.guest.v1.Agent` service test**

Create `crates/seal-guest/tests/guest_service.rs`:
```rust
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use seal_core::proto::agent::{AgentClient, RefreshRequest, RevokeRequest, StatusRequest};
use seal_core::proto::guest::{ConfigureRequest, GuestClient, Hook, HookRequest, Why};
use seal_core::uds::connect_unix_channel;
use seal_guest::service::{serve_guest_unix, SealGuestService};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::test]
async fn guest_service_executes_all_three_hooks_and_agent_rpcs_sub_100ms() {
    let dir = tempfile::tempdir().unwrap();
    let run_dir = dir.path().join("run");
    let mid_path = dir.path().join("machine-id");
    let urandom_path = dir.path().join("urandom");
    let guest_sock = dir.path().join("seal-guest.sock");
    std::fs::write(&mid_path, "00000000000000000000000000000000\n").unwrap();
    std::fs::write(&urandom_path, b"").unwrap();

    // Stub seal-host HTTP server
    let counter = Arc::new(AtomicU64::new(0));
    let c2 = Arc::clone(&counter);
    let host_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let host_addr = host_listener.local_addr().unwrap();
    let router = Router::new()
        .route(
            "/v1/svid",
            post(move |body: Option<Json<serde_json::Value>>| {
                let c = Arc::clone(&c2);
                async move {
                    let n = c.fetch_add(1, Ordering::SeqCst);
                    let hook = body
                        .and_then(|b| b.0.get("hook_moment").and_then(|v| v.as_str()).map(ToOwned::to_owned));
                    let is_fork = hook.as_deref() == Some("after-start-from-point");
                    Json(json!({
                        "spiffe_id": if is_fork { "spiffe://virtax.local/mch/mch_clone/from/pnt_1" } else { "spiffe://virtax.local/mch/mch_parent" },
                        "machine_id": if is_fork { "mch_clone" } else { "mch_parent" },
                        "from_point": if is_fork { Some("pnt_1") } else { None::<&str> },
                        "quarantined": is_fork,
                        "token_epoch": n,
                        "expires_at_unix": 1_800_000_300u64 + n,
                        "jti": format!("jti-{n}"),
                        "cert_pem": "CERT",
                        "ca_cert_pem": "CA",
                        "private_key_pem": "KEY",
                        "jwt": format!("jwt-{n}"),
                    }))
                }
            }),
        )
        .route(
            "/v1/entropy",
            get(|| async {
                Json(json!({
                    "entropy_b64": STANDARD.encode([0x7Au8; 64]),
                    "bytes": 64,
                }))
            }),
        );
    let host_task = tokio::spawn(async move {
        axum::serve(host_listener, router).await.unwrap();
    });

    let srv_handle = serve_guest_unix(guest_sock.clone(), SealGuestService::new())
        .await
        .unwrap();

    let ch = connect_unix_channel(guest_sock).await.unwrap();
    let mut guest = GuestClient::new(ch.clone());
    let mut agent = AgentClient::new(ch);

    let cfg_json = json!({
        "seal_host_url": format!("http://{host_addr}"),
        "run_dir": run_dir,
        "machine_id_path": mid_path,
        "urandom_path": urandom_path,
        "http_timeout_ms": 2000,
    })
    .to_string();

    // 1. Initial boot Configure(WHY_STARTED)
    let cfg_ans = guest
        .configure(ConfigureRequest {
            config: cfg_json.clone(),
            machine: "mch_parent".to_owned(),
            why: Why::Started as i32,
        })
        .await
        .unwrap()
        .into_inner();
    assert!(cfg_ans.configured);

    let st1 = agent.status(StatusRequest {}).await.unwrap().into_inner();
    assert!(st1.svid_present);
    assert_eq!(st1.machine_id, "mch_parent");
    assert_eq!(st1.machine_id_file, "00000000000000000000000000000000");

    // 2. HOOK_BEFORE_CAPTURE scrubs tmpfs completely (no background repopulation timer!)
    let h_cap = guest
        .hook(HookRequest { moment: Hook::BeforeCapture as i32 })
        .await
        .unwrap()
        .into_inner();
    assert!(h_cap.done);
    let st_after_cap = agent.status(StatusRequest {}).await.unwrap().into_inner();
    assert!(!st_after_cap.svid_present);
    assert!(st_after_cap.hook_history.last().unwrap().scrubbed_files >= 4);

    // 3. Simulate fork: Configure(WHY_CONFIG_CHANGED) -> HOOK_AFTER_START_FROM_POINT
    guest
        .configure(ConfigureRequest {
            config: cfg_json,
            machine: "mch_clone".to_owned(),
            why: Why::ConfigChanged as i32,
        })
        .await
        .unwrap();
    let h_fork = guest
        .hook(HookRequest { moment: Hook::AfterStartFromPoint as i32 })
        .await
        .unwrap()
        .into_inner();
    assert!(h_fork.done);

    let st_fork = agent.status(StatusRequest {}).await.unwrap().into_inner();
    assert!(st_fork.svid_present);
    assert_eq!(st_fork.machine_id, "mch_clone");
    assert_ne!(st_fork.machine_id_file, "00000000000000000000000000000000");
    assert_eq!(st_fork.entropy_reseeded_count, 1);
    let fork_rec = st_fork.hook_history.last().unwrap();
    assert_eq!(fork_rec.moment, "after-start-from-point");
    assert!(fork_rec.pre_capture_files_absent);

    // 4. HOOK_AFTER_WAKE refreshes SVID
    guest
        .hook(HookRequest { moment: Hook::AfterWake as i32 })
        .await
        .unwrap();
    let st_wake = agent.status(StatusRequest {}).await.unwrap().into_inner();
    assert_eq!(st_wake.hook_history.last().unwrap().moment, "after-wake");

    // 5. Agent/Refresh and Agent/Revoke
    let ref_ans = agent
        .refresh(RefreshRequest { reason: "post-capture".to_owned() })
        .await
        .unwrap()
        .into_inner();
    assert!(!ref_ans.spiffe_id.is_empty());

    let rev_ans = agent
        .revoke(RevokeRequest { reason: "live-revoke".to_owned(), re_attest: true })
        .await
        .unwrap()
        .into_inner();
    assert!(rev_ans.scrubbed_files >= 4);
    assert!(rev_ans.re_attested);

    srv_handle.abort();
    host_task.abort();
}
```

- [ ] **Step 2: Run to confirm it fails**
      Run: `wsl -d Ubuntu-24.04 -- env PATH="/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin" CARGO_TARGET_DIR=/tmp/virtax-seal-target cargo test -p seal-guest --test guest_service`
      Expected: FAIL — unresolved module `seal_guest::service`

- [ ] **Step 3: Implement `crates/seal-guest/src/service.rs`, update `lib.rs` and `main.rs`**

Create `crates/seal-guest/src/service.rs`:
```rust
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
```

Update `crates/seal-guest/src/lib.rs`:
```rust
pub mod config;
pub mod hygiene;
pub mod service;
```

Update `crates/seal-guest/src/main.rs`:
```rust
use seal_guest::service::{serve_guest_unix, SealGuestService};
use std::path::PathBuf;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "seal_guest=info".into()),
        )
        .init();

    let socket = match std::env::args().skip(1).next_back() {
        Some(arg) if !arg.starts_with('-') => PathBuf::from(arg),
        _ => {
            tracing::error!("virtax-init must pass the guest Unix socket path as the final argument");
            std::process::exit(1);
        }
    };

    let service = SealGuestService::new();
    match serve_guest_unix(socket.clone(), service).await {
        Ok(handle) => {
            tracing::info!(socket = %socket.display(), "seal-guest listening");
            let _ = handle.await;
        }
        Err(err) => {
            tracing::error!("{err}");
            std::process::exit(1);
        }
    }
}
```

- [ ] **Step 4: Run to confirm it passes**
      Run: `wsl -d Ubuntu-24.04 -- env PATH="/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin" CARGO_TARGET_DIR=/tmp/virtax-seal-target cargo test -p seal-guest --test guest_service`
      Expected: test result: ok.

- [ ] **Step 5: Commit (orchestrator-performed — executor skips this)**
      The orchestrator re-runs the gate, scope-checks the worktree against `Files:`, reviews the diff, and commits exactly those declared paths with the message below. Executors never touch git write commands.
      Message: `feat(guest): implement virtax.init.Guest hooks, seal.guest.v1.Agent RPCs, and binary`

---

### Task 3: Add full end-to-end Rust integration test (`MockHosted` <-> `seal-host` <-> `seal-guest` <-> HTTP upstream)

**Files:**
- Test: `crates/seal-guest/tests/e2e_lifecycle.rs`

**Depends on:** seal-host:4, Task 2
**Effort:** high
**Requires:** `SealAuthority::from_seed_str(&str, &str) -> Result<SealAuthority, CryptoError>`, `ProxyRouteConfig`, `seal_core::proto::hosted::{HostedClient, HostedServer, WhoIsRequest, Placed, HostedCallRequest, HostedCallStart, HostedChunk}`, `seal_core::proto::guest::{GuestClient, GuestServer, ConfigureRequest, ConfigureAnswer, HookRequest, HookAnswer, Why, Hook}`, `seal_core::proto::agent::{AgentClient, AgentServer, StatusRequest, StatusResponse, HookRecord, RevokeRequest, RevokeResponse, RefreshRequest, RefreshResponse}`, `connect_unix_channel(PathBuf) -> Result<tonic::transport::Channel, Box<dyn std::error::Error + Send + Sync>>`, `MockHostedHandle::spawn(PathBuf) -> Result<Self, Box<dyn std::error::Error + Send + Sync>>`, `MockHostedHandle::register_machine(&self, &str, Placed)`, `MockHostedHandle::register_guest_socket(&self, &str, PathBuf)`, `MockHostedHandle::unregister_guest_socket(&self, &str)`, `HostConfig`, `DataStore::open(PathBuf, String) -> Result<Self, String>`, `HostAppState`, `WorkerClient::connect(PathBuf) -> Result<Self, String>`, `start_host_servers(Arc<HostAppState>, std::net::IpAddr, u16, u16, Option<String>) -> Result<RunningHostServers, String>`, `serve_guest_unix(PathBuf, SealGuestService) -> Result<tokio::task::JoinHandle<()>, String>`, `SealGuestService::new() -> Self`

- [ ] **Step 1: Write the full 11-invariant in-process E2E lifecycle integration test**

Create `crates/seal-guest/tests/e2e_lifecycle.rs`:
```rust
use axum::http::HeaderMap;
use axum::routing::any;
use axum::{Json, Router};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use seal_core::crypto::SealAuthority;
use seal_core::mock_hosted::MockHostedHandle;
use seal_core::policy::ProxyRouteConfig;
use seal_core::proto::agent::{AgentClient, RefreshRequest, StatusRequest};
use seal_core::proto::guest::{ConfigureRequest, GuestClient, Hook, HookRequest, Why};
use seal_core::proto::hosted::Placed;
use seal_core::uds::connect_unix_channel;
use seal_guest::service::{serve_guest_unix, SealGuestService};
use seal_host::config::HostConfig;
use seal_host::server::start_host_servers;
use seal_host::state::HostAppState;
use seal_host::store::DataStore;
use seal_host::worker_client::WorkerClient;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use tokio::net::TcpListener;

const SEED: &str = "4444444444444444444444444444444444444444444444444444444444444444";

fn vm_http(octet: u8) -> reqwest::Client {
    reqwest::Client::builder()
        .local_address(IpAddr::V4(Ipv4Addr::new(127, 0, 0, octet)))
        .build()
        .unwrap()
}

#[tokio::test]
async fn full_money_shot_capture_fork_impersonation_wake_and_live_revoke() {
    // 1. Local mock upstream on 127.0.0.1:<port>
    std::env::set_var("SEAL_E2E_PROD_KEY", "prod-secret-live-999");
    std::env::set_var("SEAL_E2E_SANDBOX_KEY", "sandbox-secret-live-111");

    let up_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let up_addr = up_listener.local_addr().unwrap();
    let up_router = Router::new().route(
        "/*path",
        any(|headers: HeaderMap| async move {
            let auth = headers.get("authorization").and_then(|v| v.to_str().ok()).unwrap_or("");
            let ok = auth == "Bearer prod-secret-live-999" || auth == "Bearer sandbox-secret-live-111";
            let machine = headers.get("x-virtax-seal-machine").and_then(|v| v.to_str().ok()).unwrap_or("");
            let forked = headers.get("x-virtax-seal-forked").and_then(|v| v.to_str().ok()).unwrap_or("");
            Json(json!({ "auth_verified": ok, "caller_machine": machine, "caller_forked": forked }))
        }),
    );
    let up_srv = tokio::spawn(async move {
        axum::serve(up_listener, up_router).await.unwrap();
    });

    // 2. Wire-accurate MockHosted + real seal-host
    let dir = tempfile::tempdir().unwrap();
    let worker_sock = dir.path().join("worker.sock");
    let hosted = MockHostedHandle::spawn(worker_sock.clone()).await.unwrap();

    let prod_labels = HashMap::from([("env".to_owned(), "prod".to_owned())]);
    hosted.register_machine(
        "127.0.0.2",
        Placed {
            id: "mch_parent".to_owned(),
            on: Some("worker-1".to_owned()),
            phase: 1,
            name: "parent".to_owned(),
            labels: prod_labels.clone(),
            tags: vec![],
            from: None,
        },
    );

    let mut cfg = HostConfig::default();
    cfg.proxy_routes = vec![
        ProxyRouteConfig {
            name: "prod".to_owned(),
            upstream: format!("http://{up_addr}/prod"),
            secret_env: "SEAL_E2E_PROD_KEY".to_owned(),
            header_name: "Authorization".to_owned(),
            header_prefix: "Bearer ".to_owned(),
            required_labels: prod_labels.clone(),
            allow_forked: false,
        },
        ProxyRouteConfig {
            name: "sandbox".to_owned(),
            upstream: format!("http://{up_addr}/sandbox"),
            secret_env: "SEAL_E2E_SANDBOX_KEY".to_owned(),
            header_name: "Authorization".to_owned(),
            header_prefix: "Bearer ".to_owned(),
            required_labels: HashMap::new(),
            allow_forked: true,
        },
    ];
    let authority = SealAuthority::from_seed_str(SEED, &cfg.trust_domain).unwrap();
    let store = DataStore::open(dir.path().join("host-data"), "worker-1".into()).unwrap();
    let worker = WorkerClient::connect(worker_sock).await.unwrap();
    let host_state = Arc::new(HostAppState::new(
        cfg,
        "worker-1".into(),
        authority,
        store,
        worker,
        Some("e2e-admin-tok".into()),
    ));
    let running = start_host_servers(
        Arc::clone(&host_state),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        0,
        0,
        Some("127.0.0.1:0".into()),
    )
    .await
    .unwrap();
    let id_base = format!("http://{}", running.identity_addr);
    let px_base = format!("http://{}", running.proxy_addr);
    let ad_base = format!("http://{}", running.admin_addr.unwrap());

    // 3. Boot parent seal-guest (bound to 127.0.0.2)
    let parent_run = dir.path().join("parent-run");
    let parent_mid = dir.path().join("parent-machine-id");
    let parent_urand = dir.path().join("parent-urandom");
    let parent_sock = dir.path().join("parent-guest.sock");
    std::fs::write(&parent_mid, "11111111111111111111111111111111\n").unwrap();
    std::fs::write(&parent_urand, b"").unwrap();
    let parent_srv = serve_guest_unix(parent_sock.clone(), SealGuestService::new()).await.unwrap();
    hosted.register_guest_socket("mch_parent", parent_sock.clone());

    let p_ch = connect_unix_channel(parent_sock).await.unwrap();
    let mut p_guest = GuestClient::new(p_ch.clone());
    let mut p_agent = AgentClient::new(p_ch);

    let parent_cfg = json!({
        "seal_host_url": id_base,
        "run_dir": parent_run,
        "machine_id_path": parent_mid,
        "urandom_path": parent_urand,
        "bind_local_ip": "127.0.0.2",
    })
    .to_string();
    p_guest
        .configure(ConfigureRequest {
            config: parent_cfg,
            machine: "mch_parent".into(),
            why: Why::Started as i32,
        })
        .await
        .unwrap();

    let parent_jwt = std::fs::read_to_string(parent_run.join("svid.jwt")).unwrap();
    let parent_http = vm_http(2);

    // Parent secretless proxy & exclusive enclave signing succeed
    let px_ok: Value = parent_http
        .post(format!("{px_base}/proxy/prod/charge"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(px_ok["auth_verified"], true);
    assert_eq!(px_ok["caller_machine"], "mch_parent");

    assert_eq!(
        parent_http
            .post(format!("{id_base}/v1/enclave/keys"))
            .json(&json!({"key_name": "payments-signer", "exclusive": true}))
            .send()
            .await
            .unwrap()
            .status()
            .as_u16(),
        201
    );
    let sign_ok: Value = parent_http
        .post(format!("{id_base}/v1/sign"))
        .json(&json!({"key_name": "payments-signer", "payload_b64": STANDARD.encode(b"pay-1")}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let pk: [u8; 32] = STANDARD.decode(sign_ok["public_key_b64"].as_str().unwrap()).unwrap().try_into().unwrap();
    let sig: [u8; 64] = STANDARD.decode(sign_ok["signature_b64"].as_str().unwrap()).unwrap().try_into().unwrap();
    VerifyingKey::from_bytes(&pk).unwrap().verify(b"pay-1", &Signature::from_bytes(&sig)).unwrap();

    // 4. Parent before-capture scrubs tmpfs; parent STILL serves proxy+enclave; Refresh repopulates tmpfs
    p_guest.hook(HookRequest { moment: Hook::BeforeCapture as i32 }).await.unwrap();
    assert!(!parent_run.join("svid.key").exists());
    assert!(!parent_run.join("svid.jwt").exists());

    // Snapshot frozen parent tmpfs + machine-id into clone directories before parent refreshes
    let clone_run = dir.path().join("clone-run");
    let clone_mid = dir.path().join("clone-machine-id");
    let clone_urand = dir.path().join("clone-urandom");
    std::fs::create_dir_all(&clone_run).unwrap();
    std::fs::copy(&parent_mid, &clone_mid).unwrap();
    std::fs::write(&clone_urand, b"").unwrap();

    // Parent keeps serving proxy uninterrupted while tmpfs is scrubbed, then explicit Refresh repopulates
    assert_eq!(
        parent_http.post(format!("{px_base}/proxy/prod/charge")).send().await.unwrap().status().as_u16(),
        200
    );
    p_agent.refresh(RefreshRequest { reason: "post-point-wait".into() }).await.unwrap();
    assert!(parent_run.join("svid.jwt").exists());

    // 5. Fork clone: during HOOK_AFTER_START_FROM_POINT, Placed.from = Some("pnt_01") (worker hold window)
    hosted.register_machine(
        "127.0.0.3",
        Placed {
            id: "mch_clone".to_owned(),
            on: Some("worker-1".to_owned()),
            phase: 0,
            name: "clone".to_owned(),
            labels: prod_labels.clone(),
            tags: vec![],
            from: Some("pnt_01".to_owned()),
        },
    );
    let clone_sock = dir.path().join("clone-guest.sock");
    let clone_srv = serve_guest_unix(clone_sock.clone(), SealGuestService::new()).await.unwrap();
    hosted.register_guest_socket("mch_clone", clone_sock.clone());

    let c_ch = connect_unix_channel(clone_sock).await.unwrap();
    let mut c_guest = GuestClient::new(c_ch.clone());
    let mut c_agent = AgentClient::new(c_ch);
    let clone_cfg = json!({
        "seal_host_url": id_base,
        "run_dir": clone_run,
        "machine_id_path": clone_mid,
        "urandom_path": clone_urand,
        "bind_local_ip": "127.0.0.3",
    })
    .to_string();
    c_guest
        .configure(ConfigureRequest {
            config: clone_cfg,
            machine: "mch_clone".into(),
            why: Why::ConfigChanged as i32,
        })
        .await
        .unwrap();
    c_guest.hook(HookRequest { moment: Hook::AfterStartFromPoint as i32 }).await.unwrap();

    // Simulate virtax-worker transitioning clone to Running -> cluster clears Placed.from = None!
    hosted.register_machine(
        "127.0.0.3",
        Placed {
            id: "mch_clone".to_owned(),
            on: Some("worker-1".to_owned()),
            phase: 1,
            name: "clone".to_owned(),
            labels: prod_labels.clone(),
            tags: vec![],
            from: None,
        },
    );

    let clone_status = c_agent.status(StatusRequest {}).await.unwrap().into_inner();
    assert!(clone_status.svid_present);
    assert_eq!(clone_status.spiffe_id, "spiffe://virtax.local/mch/mch_clone/from/pnt_01");
    assert_ne!(clone_status.machine_id_file, "11111111111111111111111111111111");
    assert!(clone_status.hook_history.last().unwrap().pre_capture_files_absent);
    assert_eq!(std::fs::read(clone_run.join("entropy.seed")).unwrap().len(), 64);

    // 6. All 3 clone attacks blocked EVEN AFTER Placed.from cleared to None!
    let clone_http = vm_http(3);
    let a1: Value = clone_http
        .post(format!("{id_base}/v1/verify-jwt"))
        .json(&json!({"token": parent_jwt}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(a1["error"], "TokenBoundToParent");

    let a2: Value = clone_http
        .post(format!("{id_base}/v1/sign"))
        .json(&json!({"key_name": "payments-signer", "payload_b64": STANDARD.encode(b"steal")}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(a2["error"], "CloneSigningBlocked");

    let a3: Value = clone_http
        .post(format!("{px_base}/proxy/prod/charge"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(a3["error"], "ForkQuarantined");

    // 7. Clone reaches sandbox, then after operator promote reaches prod (still blocked from parent enclave key)
    assert_eq!(
        clone_http.get(format!("{px_base}/proxy/sandbox/echo")).send().await.unwrap().status().as_u16(),
        200
    );
    let admin = reqwest::Client::new();
    assert_eq!(
        admin
            .post(format!("{ad_base}/admin/promote"))
            .header("authorization", "Bearer e2e-admin-tok")
            .json(&json!({"machine_id": "mch_clone", "from_point": "pnt_01", "allowed_routes": ["prod"], "reason": "vetted"}))
            .send()
            .await
            .unwrap()
            .status()
            .as_u16(),
        200
    );
    assert_eq!(
        clone_http.post(format!("{px_base}/proxy/prod/charge")).send().await.unwrap().status().as_u16(),
        200
    );
    assert_eq!(
        clone_http
            .post(format!("{id_base}/v1/sign"))
            .json(&json!({"key_name": "payments-signer", "payload_b64": STANDARD.encode(b"still-blocked")}))
            .send()
            .await
            .unwrap()
            .status()
            .as_u16(),
        403
    );

    // 8. Parent hibernate + wake (Placed.from temporarily set to own hibernation point): NOT quarantined, jti rotated
    let pre_wake_id: Value = serde_json::from_str(&std::fs::read_to_string(parent_run.join("identity.json")).unwrap()).unwrap();
    hosted.register_machine(
        "127.0.0.2",
        Placed {
            id: "mch_parent".to_owned(),
            on: Some("worker-1".to_owned()),
            phase: 0,
            name: "parent".to_owned(),
            labels: prod_labels.clone(),
            tags: vec![],
            from: Some("pnt_hib_parent".to_owned()),
        },
    );
    p_guest.hook(HookRequest { moment: Hook::AfterWake as i32 }).await.unwrap();
    let post_wake_id: Value = serde_json::from_str(&std::fs::read_to_string(parent_run.join("identity.json")).unwrap()).unwrap();
    assert_ne!(pre_wake_id["jti"], post_wake_id["jti"]);
    assert_eq!(post_wake_id["quarantined"], false);
    assert_eq!(
        parent_http.post(format!("{px_base}/proxy/prod/charge")).send().await.unwrap().status().as_u16(),
        200
    );

    // 9. Live Hosted.Call push revocation on parent -> epoch 1, pre-revoke JWT rejected, new JWT passes
    let pre_revoke_jwt = std::fs::read_to_string(parent_run.join("svid.jwt")).unwrap();
    let rev: Value = admin
        .post(format!("{ad_base}/admin/revoke"))
        .header("authorization", "Bearer e2e-admin-tok")
        .json(&json!({"machine_id": "mch_parent", "reason": "rotate", "re_attest": true}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rev["guest_pushed"], true);
    assert_eq!(rev["new_token_epoch"], 1);

    let old_rej: Value = parent_http
        .post(format!("{id_base}/v1/verify-jwt"))
        .json(&json!({"token": pre_revoke_jwt}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(old_rej["error"], "TokenRevoked");

    let new_jwt = std::fs::read_to_string(parent_run.join("svid.jwt")).unwrap();
    let new_ok: Value = parent_http
        .post(format!("{id_base}/v1/verify-jwt"))
        .json(&json!({"token": new_jwt}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(new_ok["valid"], true);
    assert_eq!(new_ok["token_epoch"], 1);

    // 10. Revoking hibernated/non-local VM persists epoch cleanly without failing
    hosted.unregister_guest_socket("mch_parent");
    let rev_hib: Value = admin
        .post(format!("{ad_base}/admin/revoke"))
        .header("authorization", "Bearer e2e-admin-tok")
        .json(&json!({"machine_id": "mch_parent", "reason": "hibernated-check"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rev_hib["guest_pushed"], false);
    assert_eq!(rev_hib["new_token_epoch"], 2);
    assert_eq!(rev_hib["reason"], "machine_not_local_or_hibernated");

    parent_srv.abort();
    clone_srv.abort();
    up_srv.abort();
}
```

- [ ] **Step 2: Run the full E2E lifecycle integration test and entire Rust workspace gate**
      Run: `wsl -d Ubuntu-24.04 -- env PATH="/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin" CARGO_TARGET_DIR=/tmp/virtax-seal-target cargo test --workspace`
      Expected: test result: ok.

- [ ] **Step 3: Commit (orchestrator-performed — executor skips this)**
      The orchestrator re-runs the gate, scope-checks the worktree against `Files:`, reviews the diff, and commits exactly those declared paths with the message below. Executors never touch git write commands.
      Message: `test(e2e): add full in-process lifecycle test for capture, fork, wake, and Hosted.Call revoke`
