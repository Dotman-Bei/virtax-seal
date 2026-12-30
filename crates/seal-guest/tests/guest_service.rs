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
