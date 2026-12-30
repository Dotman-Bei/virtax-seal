use seal_core::crypto::SealAuthority;
use seal_core::mock_hosted::MockHostedHandle;
use seal_core::proto::agent::{
    Agent, AgentServer, RefreshRequest, RefreshResponse, RevokeRequest, RevokeResponse,
    StatusRequest, StatusResponse,
};
use seal_host::config::HostConfig;
use seal_host::server::start_host_servers;
use seal_host::state::HostAppState;
use seal_host::store::DataStore;
use seal_host::worker_client::WorkerClient;
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use tokio::net::UnixListener;
use tokio_stream::wrappers::UnixListenerStream;
use tonic::{Request, Response, Status};

const SEED: &str = "3333333333333333333333333333333333333333333333333333333333333333";

struct MockGuest;

#[tonic::async_trait]
impl Agent for MockGuest {
    async fn status(&self, _: Request<StatusRequest>) -> Result<Response<StatusResponse>, Status> {
        Ok(Response::new(StatusResponse::default()))
    }
    async fn revoke(&self, req: Request<RevokeRequest>) -> Result<Response<RevokeResponse>, Status> {
        let r = req.into_inner();
        Ok(Response::new(RevokeResponse {
            scrubbed_files: 4,
            zeroized_bytes: 1024,
            re_attested: r.re_attest,
            new_spiffe_id: "spiffe://virtax.local/mch/mch_live".to_owned(),
            new_token_epoch: 1,
            duration_ms: 9,
        }))
    }
    async fn refresh(&self, _: Request<RefreshRequest>) -> Result<Response<RefreshResponse>, Status> {
        Ok(Response::new(RefreshResponse::default()))
    }
}

#[tokio::test]
async fn admin_auth_promote_audit_and_graceful_hosted_call_revoke() {
    let dir = tempfile::tempdir().unwrap();
    let worker_sock = dir.path().join("worker.sock");
    let guest_sock = dir.path().join("guest.sock");

    let g_listener = UnixListener::bind(&guest_sock).unwrap();
    let g_task = tokio::spawn(async move {
        tonic::transport::Server::builder()
            .add_service(AgentServer::new(MockGuest))
            .serve_with_incoming(UnixListenerStream::new(g_listener))
            .await
            .unwrap();
    });

    let hosted = MockHostedHandle::spawn(worker_sock.clone()).await.unwrap();
    hosted.register_guest_socket("mch_live", guest_sock);

    let cfg = HostConfig::default();
    let authority = SealAuthority::from_seed_str(SEED, &cfg.trust_domain).unwrap();
    let store = DataStore::open(dir.path().join("data"), "worker-1".into()).unwrap();
    let worker = WorkerClient::connect(sock_clone(&worker_sock)).await.unwrap();
    let state = Arc::new(HostAppState::new(
        cfg,
        "worker-1".into(),
        authority,
        store,
        worker,
        Some("super-admin-tok".into()),
    ));

    let running = start_host_servers(
        Arc::clone(&state),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        0,
        0,
        Some("127.0.0.1:0".to_owned()),
    )
    .await
    .unwrap();
    let admin = format!("http://{}", running.admin_addr.unwrap());
    let http = reqwest::Client::new();

    // /admin/health is open; /admin/state requires Bearer token
    let h: Value = http.get(format!("{admin}/admin/health")).send().await.unwrap().json().await.unwrap();
    assert_eq!(h["ok"], true);

    let unauth = http.get(format!("{admin}/admin/state")).send().await.unwrap();
    assert_eq!(unauth.status().as_u16(), 401);

    let st: Value = http
        .get(format!("{admin}/admin/state"))
        .header("authorization", "Bearer super-admin-tok")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(st["node"], "worker-1");

    // Empty allowed_routes rejected with 400 BadRequest
    let bad_promo = http
        .post(format!("{admin}/admin/promote"))
        .header("authorization", "Bearer super-admin-tok")
        .json(&json!({"machine_id": "mch_c", "from_point": "pnt_1", "allowed_routes": []}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_promo.status().as_u16(), 400);

    // Valid promotion persists
    let ok_promo = http
        .post(format!("{admin}/admin/promote"))
        .header("authorization", "Bearer super-admin-tok")
        .json(&json!({"machine_id": "mch_c", "from_point": "pnt_1", "allowed_routes": ["prod"], "reason": "verified"}))
        .send()
        .await
        .unwrap();
    assert_eq!(ok_promo.status().as_u16(), 200);

    // Live machine revoke bumps epoch AND pushes Hosted.Call to seal-guest
    let rev_live: Value = http
        .post(format!("{admin}/admin/revoke"))
        .header("authorization", "Bearer super-admin-tok")
        .json(&json!({"machine_id": "mch_live"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rev_live["new_token_epoch"], 1);
    assert_eq!(rev_live["guest_pushed"], true);
    assert_eq!(rev_live["guest_result"]["scrubbed_files"], 4);
    assert_eq!(rev_live["guest_result"]["re_attested"], true);

    // Hibernated/non-local machine STILL persists bumped epoch cleanly with guest_pushed=false
    let rev_hib: Value = http
        .post(format!("{admin}/admin/revoke"))
        .header("authorization", "Bearer super-admin-tok")
        .json(&json!({"machine_id": "mch_hibernated", "reason": "audit"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rev_hib["new_token_epoch"], 1);
    assert_eq!(rev_hib["guest_pushed"], false);
    assert_eq!(rev_hib["reason"], "machine_not_local_or_hibernated");
    assert_eq!(state.store.get_epoch("mch_hibernated"), 1);

    // Audit query returns 1-based cursor
    let audit: Value = http
        .get(format!("{admin}/admin/audit?since_seq=0&limit=10"))
        .header("authorization", "Bearer super-admin-tok")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(audit["events"].as_array().unwrap().len(), 3);
    assert_eq!(audit["next_seq"], 3);

    g_task.abort();
}

fn sock_clone(p: &std::path::Path) -> std::path::PathBuf {
    p.to_path_buf()
}
