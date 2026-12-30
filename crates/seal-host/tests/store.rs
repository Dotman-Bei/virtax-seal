use seal_core::policy::{EnclaveOwnerRecord, PromotionRecord};
use seal_host::config::{HostConfig, HostFlags};
use seal_host::store::DataStore;
use serde_json::json;

#[test]
fn host_flags_and_fail_fast_admin_token_validation() {
    let flags = HostFlags::parse_from([
        "seal-host",
        "--listen=169.254.169.254",
        "--config=/etc/seal.json",
        "--worker=/run/virtax/worker.sock",
    ])
    .expect("parse flags");
    assert_eq!(flags.listen.to_string(), "169.254.169.254");
    assert_eq!(flags.config.to_str(), Some("/etc/seal.json"));
    assert_eq!(flags.worker.to_str(), Some("/run/virtax/worker.sock"));

    let mut cfg = HostConfig::default();
    cfg.admin_listen = Some("127.0.0.1:9400".to_owned());
    assert!(cfg.validate_admin_token(None).is_err());
    assert!(cfg.validate_admin_token(Some("   ")).is_err());
    assert_eq!(
        cfg.validate_admin_token(Some("tok-secret")).unwrap(),
        Some("tok-secret".to_owned())
    );

    cfg.admin_listen = None;
    assert_eq!(cfg.validate_admin_token(None).unwrap(), None);
}

#[test]
fn data_store_persists_latching_epochs_promotions_enclaves_and_audit_pagination() {
    let dir = tempfile::tempdir().unwrap();
    let store = DataStore::open(dir.path().to_path_buf(), "node-1".to_owned()).unwrap();

    // Parent boots fresh (from = None)
    let p1 = store.latch_machine("mch_parent", None, None).unwrap();
    assert_eq!(p1.first_seen_from, None);
    // Later wake with temporary hibernation point MUST NOT overwrite None
    let p2 = store
        .latch_machine("mch_parent", Some("pnt_hib".to_owned()), None)
        .unwrap();
    assert_eq!(p2.first_seen_from, None);

    // Clone boots with from = Some("pnt_snap")
    let c1 = store
        .latch_machine("mch_clone", Some("pnt_snap".to_owned()), None)
        .unwrap();
    assert_eq!(c1.first_seen_from.as_deref(), Some("pnt_snap"));
    // Once Running, Placed.from clears to None — latch MUST retain "pnt_snap"
    let c2 = store.latch_machine("mch_clone", None, None).unwrap();
    assert_eq!(c2.first_seen_from.as_deref(), Some("pnt_snap"));

    // Hook hint can tighten unlatched machine if Placed.from cleared early
    let c3 = store
        .latch_machine("mch_slow_clone", None, Some("after-start-from-point"))
        .unwrap();
    assert_eq!(c3.first_seen_from.as_deref(), Some("hook-detected"));

    // Monotonic token epochs
    assert_eq!(store.get_epoch("mch_parent"), 0);
    assert_eq!(store.bump_epoch("mch_parent").unwrap(), 1);
    assert_eq!(store.bump_epoch("mch_parent").unwrap(), 2);

    // Enclave owner & promotion
    store
        .insert_enclave_owner(EnclaveOwnerRecord {
            key_name: "payments".to_owned(),
            owner_machine_id: "mch_parent".to_owned(),
            public_key_b64: "AAAA".to_owned(),
            exclusive: true,
            created_at_unix: 100,
        })
        .unwrap();
    store
        .upsert_promotion(PromotionRecord {
            machine_id: "mch_clone".to_owned(),
            from_point: "pnt_snap".to_owned(),
            allowed_routes: vec!["prod".to_owned()],
            promoted_at_unix: 101,
            reason: "ok".to_owned(),
        })
        .unwrap();

    // 1-based audit pagination (seq > since_seq)
    let e1 = store.append_audit("svid_issued", Some("mch_parent".into()), None, json!({"ep": 0})).unwrap();
    let e2 = store.append_audit("sign_blocked", Some("mch_clone".into()), Some("pnt_snap".into()), json!({})).unwrap();
    let e3 = store.append_audit("revoked", Some("mch_parent".into()), None, json!({"ep": 1})).unwrap();
    assert_eq!((e1.seq, e2.seq, e3.seq), (1, 2, 3));

    let (page1, next1) = store.query_audit(0, 2);
    assert_eq!(page1.len(), 2);
    assert_eq!(next1, 2);
    let (page2, next2) = store.query_audit(next1, 10);
    assert_eq!(page2.len(), 1);
    assert_eq!(page2[0].seq, 3);
    assert_eq!(next2, 3);
    let (empty, next3) = store.query_audit(next2, 10);
    assert!(empty.is_empty());
    assert_eq!(next3, 3);

    // Reload from disk verifies persistence across restarts
    drop(store);
    let reloaded = DataStore::open(dir.path().to_path_buf(), "node-1".to_owned()).unwrap();
    assert_eq!(reloaded.get_epoch("mch_parent"), 2);
    assert_eq!(
        reloaded.get_known_machine("mch_clone").unwrap().first_seen_from.as_deref(),
        Some("pnt_snap")
    );
    assert_eq!(reloaded.get_enclave_owner("payments").unwrap().owner_machine_id, "mch_parent");
    assert_eq!(reloaded.get_promotion("mch_clone").unwrap().allowed_routes, vec!["prod"]);
    let e4 = reloaded.append_audit("promoted", Some("mch_clone".into()), None, json!({})).unwrap();
    assert_eq!(e4.seq, 4);
}
