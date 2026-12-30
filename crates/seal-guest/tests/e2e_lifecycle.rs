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
