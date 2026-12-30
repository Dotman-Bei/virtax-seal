use axum::http::{HeaderMap, HeaderValue};
use axum::routing::any;
use axum::{Json, Router};
use seal_core::crypto::SealAuthority;
use seal_core::mock_hosted::MockHostedHandle;
use seal_core::policy::{PromotionRecord, ProxyRouteConfig};
use seal_core::proto::hosted::Placed;
use seal_host::config::HostConfig;
use seal_host::proxy_api::proxy_router;
use seal_host::state::HostAppState;
use seal_host::store::DataStore;
use seal_host::worker_client::WorkerClient;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use tokio::net::TcpListener;

const SEED: &str = "2222222222222222222222222222222222222222222222222222222222222222";

fn client_from_ip(octet: u8) -> reqwest::Client {
    reqwest::Client::builder()
        .local_address(IpAddr::V4(Ipv4Addr::new(127, 0, 0, octet)))
        .build()
        .unwrap()
}

#[tokio::test]
async fn proxy_injects_host_secret_blocks_quarantined_fork_and_guards_leaks() {
    // Fake upstream verifying Authorization, query string, and intentionally trying to echo secret in response header
    let up_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let up_addr = up_listener.local_addr().unwrap();
    let up_router = Router::new().route(
        "/*path",
        any(|uri: axum::http::Uri, headers: HeaderMap, body: String| async move {
            let auth = headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_owned();
            let machine = headers
                .get("x-virtax-seal-machine")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_owned();
            let mut resp_headers = HeaderMap::new();
            resp_headers.insert("x-debug-leak", HeaderValue::from_str(&auth).unwrap());
            resp_headers.insert("authorization", HeaderValue::from_str(&auth).unwrap());
            (
                resp_headers,
                Json(json!({
                    "path": uri.path(),
                    "query": uri.query(),
                    "auth_ok": auth == "Bearer test-prod-secret-xyz" || auth == "Bearer test-sandbox-secret-abc",
                    "machine": machine,
                    "body": body,
                })),
            )
        }),
    );
    let up_srv = tokio::spawn(async move {
        axum::serve(up_listener, up_router).await.unwrap();
    });

    std::env::set_var("SEAL_TEST_PROD_KEY", "test-prod-secret-xyz");
    std::env::set_var("SEAL_TEST_SANDBOX_KEY", "test-sandbox-secret-abc");

    let dir = tempfile::tempdir().unwrap();
    let sock = dir.path().join("worker.sock");
    let hosted = MockHostedHandle::spawn(sock.clone()).await.unwrap();

    let mut prod_labels = HashMap::new();
    prod_labels.insert("env".to_owned(), "prod".to_owned());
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
    hosted.register_machine(
        "127.0.0.3",
        Placed {
            id: "mch_clone".to_owned(),
            on: Some("worker-1".to_owned()),
            phase: 1,
            name: "clone".to_owned(),
            labels: prod_labels.clone(),
            tags: vec![],
            from: Some("pnt_01".to_owned()),
        },
    );

    let mut cfg = HostConfig::default();
    cfg.proxy_routes = vec![
        ProxyRouteConfig {
            name: "prod".to_owned(),
            upstream: format!("http://{up_addr}/prod/"),
            secret_env: "SEAL_TEST_PROD_KEY".to_owned(),
            header_name: "Authorization".to_owned(),
            header_prefix: "Bearer ".to_owned(),
            required_labels: prod_labels,
            allow_forked: false,
        },
        ProxyRouteConfig {
            name: "sandbox".to_owned(),
            upstream: format!("http://{up_addr}/sandbox"),
            secret_env: "SEAL_TEST_SANDBOX_KEY".to_owned(),
            header_name: "Authorization".to_owned(),
            header_prefix: "Bearer ".to_owned(),
            required_labels: HashMap::new(),
            allow_forked: true,
        },
    ];

    let authority = SealAuthority::from_seed_str(SEED, &cfg.trust_domain).unwrap();
    let store = DataStore::open(dir.path().join("data"), "worker-1".to_owned()).unwrap();
    let worker = WorkerClient::connect(sock).await.unwrap();
    let state = Arc::new(HostAppState::new(cfg, "worker-1".into(), authority, store, worker, None));

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = proxy_router(Arc::clone(&state));
    let srv = tokio::spawn(async move {
        axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
            .await
            .unwrap();
    });

    let parent = client_from_ip(2);
    let clone = client_from_ip(3);

    // Parent reaches prod with spoofed header stripped, real secret injected, query preserved, leak redacted
    let resp = parent
        .post(format!("http://{addr}/proxy/prod/charge?currency=usd"))
        .header("authorization", "Bearer spoofed")
        .header("x-virtax-seal-machine", "mch_fake")
        .body("amount=100")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    assert!(resp.headers().get("authorization").is_none());
    let dbg = resp.headers().get("x-debug-leak").unwrap().to_str().unwrap().to_owned();
    assert!(!dbg.contains("test-prod-secret-xyz"));
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["auth_ok"], true);
    assert_eq!(body["path"], "/prod/charge");
    assert_eq!(body["query"], "currency=usd");
    assert_eq!(body["machine"], "mch_parent");
    assert_eq!(body["body"], "amount=100");

    // Clone blocked on prod (403 ForkQuarantined), allowed on sandbox (200)
    let blocked = clone
        .post(format!("http://{addr}/proxy/prod/charge"))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked.status().as_u16(), 403);
    let bjson: Value = blocked.json().await.unwrap();
    assert_eq!(bjson["error"], "ForkQuarantined");

    let sb = clone
        .get(format!("http://{addr}/proxy/sandbox/echo"))
        .send()
        .await
        .unwrap();
    assert_eq!(sb.status().as_u16(), 200);

    // After promoting clone, prod route succeeds even after Placed.from cleared
    hosted.register_machine(
        "127.0.0.3",
        Placed {
            id: "mch_clone".to_owned(),
            on: Some("worker-1".to_owned()),
            phase: 1,
            name: "clone".to_owned(),
            labels: HashMap::from([("env".to_owned(), "prod".to_owned())]),
            tags: vec![],
            from: None,
        },
    );
    state
        .store
        .upsert_promotion(PromotionRecord {
            machine_id: "mch_clone".to_owned(),
            from_point: "pnt_01".to_owned(),
            allowed_routes: vec!["prod".to_owned()],
            promoted_at_unix: 10,
            reason: "approved".to_owned(),
        })
        .unwrap();
    let promoted = clone
        .post(format!("http://{addr}/proxy/prod/charge"))
        .send()
        .await
        .unwrap();
    assert_eq!(promoted.status().as_u16(), 200);

    srv.abort();
    up_srv.abort();
}
