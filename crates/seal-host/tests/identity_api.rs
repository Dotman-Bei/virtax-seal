use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use seal_core::crypto::SealAuthority;
use seal_core::mock_hosted::MockHostedHandle;
use seal_core::proto::hosted::Placed;
use seal_host::config::HostConfig;
use seal_host::identity_api::identity_router;
use seal_host::state::HostAppState;
use seal_host::store::DataStore;
use seal_host::worker_client::WorkerClient;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use tokio::net::TcpListener;

const SEED: &str = "1111111111111111111111111111111111111111111111111111111111111111";

fn client_from_ip(octet: u8) -> reqwest::Client {
    reqwest::Client::builder()
        .local_address(IpAddr::V4(Ipv4Addr::new(127, 0, 0, octet)))
        .build()
        .unwrap()
}

#[tokio::test]
async fn identity_svid_jwt_replay_and_enclave_clone_blocking_over_real_tcp_peers() {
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
            labels: prod_labels,
            tags: vec![],
            from: Some("pnt_01".to_owned()),
        },
    );

    let cfg = HostConfig::default();
    let authority = SealAuthority::from_seed_str(SEED, &cfg.trust_domain).unwrap();
    let store = DataStore::open(dir.path().join("data"), "worker-1".to_owned()).unwrap();
    let worker = WorkerClient::connect(sock).await.unwrap();
    let state = Arc::new(HostAppState::new(
        cfg,
        "worker-1".to_owned(),
        authority,
        store,
        worker,
        None,
    ));

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = identity_router(Arc::clone(&state));
    let srv = tokio::spawn(async move {
        axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
            .await
            .unwrap();
    });
    let base = format!("http://{addr}");

    let parent = client_from_ip(2);
    let clone = client_from_ip(3);
    let unknown = client_from_ip(4);

    // Health and CA bundle work without WhoIs
    let h: Value = unknown.get(format!("{base}/v1/health")).send().await.unwrap().json().await.unwrap();
    assert_eq!(h["ok"], true);
    let bundle: Value = unknown.get(format!("{base}/v1/ca/bundle")).send().await.unwrap().json().await.unwrap();
    assert!(bundle["ca_cert_pem"].as_str().unwrap().contains("BEGIN CERTIFICATE"));

    // Unknown peer blocked on identity
    let unk_resp = unknown.get(format!("{base}/v1/identity")).send().await.unwrap();
    assert_eq!(unk_resp.status().as_u16(), 403);
    let unk_body: Value = unk_resp.json().await.unwrap();
    assert_eq!(unk_body["error"], "UnknownMachine");

    // Parent mints SVID + JWT and verifies it
    let p_svid: Value = parent.post(format!("{base}/v1/svid")).json(&json!({})).send().await.unwrap().json().await.unwrap();
    assert_eq!(p_svid["spiffe_id"], "spiffe://virtax.local/mch/mch_parent");
    let parent_jwt = p_svid["jwt"].as_str().unwrap().to_owned();

    let ok_v = parent.post(format!("{base}/v1/verify-jwt")).json(&json!({"token": parent_jwt})).send().await.unwrap();
    assert_eq!(ok_v.status().as_u16(), 200);

    // Clone gets fork-attributed SVID & fresh 64-byte entropy
    let ent: Value = clone.get(format!("{base}/v1/entropy")).send().await.unwrap().json().await.unwrap();
    assert_eq!(STANDARD.decode(ent["entropy_b64"].as_str().unwrap()).unwrap().len(), 64);

    let c_svid: Value = clone
        .post(format!("{base}/v1/svid"))
        .json(&json!({"hook_moment": "after-start-from-point"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(c_svid["spiffe_id"], "spiffe://virtax.local/mch/mch_clone/from/pnt_01");
    assert_eq!(c_svid["quarantined"], true);

    // Clone replaying parent JWT -> 403 TokenBoundToParent
    let replay = clone
        .post(format!("{base}/v1/verify-jwt"))
        .json(&json!({"token": parent_jwt}))
        .send()
        .await
        .unwrap();
    assert_eq!(replay.status().as_u16(), 403);
    let replay_body: Value = replay.json().await.unwrap();
    assert_eq!(replay_body["error"], "TokenBoundToParent");

    // Parent creates exclusive enclave key and signs payload
    let k_resp = parent
        .post(format!("{base}/v1/enclave/keys"))
        .json(&json!({"key_name": "payments-signer", "exclusive": true}))
        .send()
        .await
        .unwrap();
    assert_eq!(k_resp.status().as_u16(), 201);

    let payload = b"invoice-42";
    let sign_resp: Value = parent
        .post(format!("{base}/v1/sign"))
        .json(&json!({"key_name": "payments-signer", "payload_b64": STANDARD.encode(payload)}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let pk: [u8; 32] = STANDARD.decode(sign_resp["public_key_b64"].as_str().unwrap()).unwrap().try_into().unwrap();
    let sig: [u8; 64] = STANDARD.decode(sign_resp["signature_b64"].as_str().unwrap()).unwrap().try_into().unwrap();
    VerifyingKey::from_bytes(&pk).unwrap().verify(payload, &Signature::from_bytes(&sig)).unwrap();

    // Clone trying to sign with parent's exclusive key -> 403 CloneSigningBlocked
    let clone_sign = clone
        .post(format!("{base}/v1/sign"))
        .json(&json!({"key_name": "payments-signer", "payload_b64": STANDARD.encode(payload)}))
        .send()
        .await
        .unwrap();
    assert_eq!(clone_sign.status().as_u16(), 403);
    let cs_body: Value = clone_sign.json().await.unwrap();
    assert_eq!(cs_body["error"], "CloneSigningBlocked");
    assert_eq!(cs_body["owner_machine_id"], "mch_parent");
    assert_eq!(cs_body["caller_machine_id"], "mch_clone");

    // Revoking parent's epoch immediately invalidates parent_jwt
    state.store.bump_epoch("mch_parent").unwrap();
    let rev_resp = parent
        .post(format!("{base}/v1/verify-jwt"))
        .json(&json!({"token": parent_jwt}))
        .send()
        .await
        .unwrap();
    assert_eq!(rev_resp.status().as_u16(), 403);
    let rev_body: Value = rev_resp.json().await.unwrap();
    assert_eq!(rev_body["error"], "TokenRevoked");

    srv.abort();
}
