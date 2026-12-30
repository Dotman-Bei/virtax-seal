use seal_core::error::SealError;
use seal_core::policy::{
    evaluate_caller, evaluate_enclave_create, evaluate_enclave_sign, evaluate_proxy_route,
    EnclaveOwnerRecord, KnownMachineRecord, PromotionRecord, ProxyRouteConfig,
};
use seal_core::proto::hosted::Placed;
use std::collections::HashMap;

fn sample_routes() -> Vec<ProxyRouteConfig> {
    let mut prod_labels = HashMap::new();
    prod_labels.insert("env".to_owned(), "prod".to_owned());
    vec![
        ProxyRouteConfig {
            name: "prod".to_owned(),
            upstream: "http://127.0.0.1:9500/prod".to_owned(),
            secret_env: "UPSTREAM_PROD_API_KEY".to_owned(),
            header_name: "Authorization".to_owned(),
            header_prefix: "Bearer ".to_owned(),
            required_labels: prod_labels,
            allow_forked: false,
        },
        ProxyRouteConfig {
            name: "sandbox".to_owned(),
            upstream: "http://127.0.0.1:9500/sandbox".to_owned(),
            secret_env: "UPSTREAM_SANDBOX_API_KEY".to_owned(),
            header_name: "Authorization".to_owned(),
            header_prefix: "Bearer ".to_owned(),
            required_labels: HashMap::new(),
            allow_forked: true,
        },
    ]
}

fn placed(id: &str, env: Option<&str>, from: Option<&str>) -> Placed {
    let mut labels = HashMap::new();
    if let Some(e) = env {
        labels.insert("env".to_owned(), e.to_owned());
    }
    Placed {
        id: id.to_owned(),
        on: Some("worker-1".to_owned()),
        phase: 1,
        name: id.to_owned(),
        labels,
        tags: vec![],
        from: from.map(ToOwned::to_owned),
    }
}

#[test]
fn waking_original_machine_is_not_falsely_quarantined() {
    // Original machine first booted with from = None; later wakes with temporary hibernation point
    let known = KnownMachineRecord {
        machine_id: "mch_parent".to_owned(),
        first_seen_from: None,
        first_seen_at_unix: 1_800_000_000,
    };
    let waking_parent = placed("mch_parent", Some("prod"), Some("pnt_hibernate_self"));
    let ctx = evaluate_caller(&waking_parent, Some(&known), None, 0, "virtax.local");
    assert!(!ctx.is_forked);
    assert!(!ctx.quarantined);
    assert_eq!(ctx.spiffe_id, "spiffe://virtax.local/mch/mch_parent");
    assert!(evaluate_proxy_route(&ctx, &waking_parent, None, &sample_routes(), "prod").is_ok());
}

#[test]
fn forked_clone_remains_quarantined_even_after_virtax_clears_placed_from() {
    // Clone first observed during after-start-from-point with from = Some("pnt_01")
    let known_clone = KnownMachineRecord {
        machine_id: "mch_clone".to_owned(),
        first_seen_from: Some("pnt_01".to_owned()),
        first_seen_at_unix: 1_800_000_050,
    };
    // Once Running, virtax clears Placed.from = None
    let running_clone = placed("mch_clone", Some("prod"), None);
    let ctx = evaluate_caller(&running_clone, Some(&known_clone), None, 0, "virtax.local");
    assert!(ctx.is_forked);
    assert!(ctx.quarantined);
    assert_eq!(ctx.from_point.as_deref(), Some("pnt_01"));
    assert_eq!(ctx.spiffe_id, "spiffe://virtax.local/mch/mch_clone/from/pnt_01");

    // Prod blocked, sandbox allowed
    let err = evaluate_proxy_route(&ctx, &running_clone, None, &sample_routes(), "prod").unwrap_err();
    assert_eq!(err.code(), "ForkQuarantined");
    assert_eq!(err.status_code(), 403);
    assert!(evaluate_proxy_route(&ctx, &running_clone, None, &sample_routes(), "sandbox").is_ok());

    // Explicit promotion unlocks prod route
    let promo = PromotionRecord {
        machine_id: "mch_clone".to_owned(),
        from_point: "pnt_01".to_owned(),
        allowed_routes: vec!["prod".to_owned()],
        promoted_at_unix: 1_800_000_060,
        reason: "vetted".to_owned(),
    };
    let ctx_promoted = evaluate_caller(&running_clone, Some(&known_clone), Some(&promo), 0, "virtax.local");
    assert!(ctx_promoted.is_promoted);
    assert!(!ctx_promoted.quarantined);
    assert!(evaluate_proxy_route(&ctx_promoted, &running_clone, Some(&promo), &sample_routes(), "prod").is_ok());

    // Live WhoIs label promotion (seal.promote = pnt_01) also unlocks prod
    let mut labeled_clone = running_clone.clone();
    labeled_clone.labels.insert("seal.promote".to_owned(), "pnt_01".to_owned());
    let ctx_label_promoted = evaluate_caller(&labeled_clone, Some(&known_clone), None, 0, "virtax.local");
    assert!(ctx_label_promoted.is_promoted);
    assert!(evaluate_proxy_route(&ctx_label_promoted, &labeled_clone, None, &sample_routes(), "prod").is_ok());
}

#[test]
fn enclave_blocks_clone_signing_even_after_promotion() {
    let owner = EnclaveOwnerRecord {
        key_name: "payments-signer".to_owned(),
        owner_machine_id: "mch_parent".to_owned(),
        public_key_b64: "AAAA".to_owned(),
        exclusive: true,
        created_at_unix: 1_800_000_000,
    };
    let known_clone = KnownMachineRecord {
        machine_id: "mch_clone".to_owned(),
        first_seen_from: Some("pnt_01".to_owned()),
        first_seen_at_unix: 1_800_000_050,
    };
    let promo = PromotionRecord {
        machine_id: "mch_clone".to_owned(),
        from_point: "pnt_01".to_owned(),
        allowed_routes: vec!["prod".to_owned()],
        promoted_at_unix: 1_800_000_060,
        reason: "vetted".to_owned(),
    };
    let clone_placed = placed("mch_clone", Some("prod"), None);
    let ctx_clone = evaluate_caller(&clone_placed, Some(&known_clone), Some(&promo), 0, "virtax.local");

    let sign_err = evaluate_enclave_sign(&ctx_clone, Some(&owner)).unwrap_err();
    assert_eq!(sign_err.code(), "CloneSigningBlocked");
    assert_eq!(sign_err.status_code(), 403);

    // Unpromoted fork cannot create exclusive enclave key
    let ctx_unpromoted = evaluate_caller(&clone_placed, Some(&known_clone), None, 0, "virtax.local");
    let create_err = evaluate_enclave_create(&ctx_unpromoted, None, true).unwrap_err();
    assert_eq!(create_err.code(), "ForkQuarantined");

    // Parent owner succeeds idempotently on create and sign
    let parent_placed = placed("mch_parent", Some("prod"), None);
    let ctx_parent = evaluate_caller(&parent_placed, None, None, 0, "virtax.local");
    assert_eq!(evaluate_enclave_create(&ctx_parent, Some(&owner), true).unwrap(), false);
    assert!(evaluate_enclave_sign(&ctx_parent, Some(&owner)).is_ok());
}

#[test]
fn all_14_canonical_error_codes_map_to_spec_statuses() {
    let cases = vec![
        (SealError::bad_request("bad"), 400, "BadRequest"),
        (SealError::unauthorized("no token"), 401, "Unauthorized"),
        (SealError::invalid_token("bad sig"), 401, "InvalidToken"),
        (SealError::token_expired("exp"), 401, "TokenExpired"),
        (SealError::unknown_machine("10.0.0.9"), 403, "UnknownMachine"),
        (SealError::missing_label("env", "prod"), 403, "MissingLabel"),
        (SealError::fork_quarantined("mch_c", Some("pnt_1".into()), "prod"), 403, "ForkQuarantined"),
        (SealError::clone_signing_blocked("k", "mch_p", "mch_c", Some("pnt_1".into())), 403, "CloneSigningBlocked"),
        (SealError::token_bound_to_parent("mch_p", "mch_c"), 403, "TokenBoundToParent"),
        (SealError::token_revoked(0, 1), 403, "TokenRevoked"),
        (SealError::route_not_found("nope"), 404, "RouteNotFound"),
        (SealError::key_not_found("missing"), 404, "KeyNotFound"),
        (SealError::upstream_error("conn refused"), 502, "UpstreamError"),
        (SealError::secret_unavailable("UPSTREAM_PROD_API_KEY"), 503, "SecretUnavailable"),
    ];
    assert_eq!(cases.len(), 14);
    for (err, status, code) in cases {
        assert_eq!(err.status_code(), status);
        assert_eq!(err.code(), code);
        let body = err.to_json();
        assert_eq!(body["error"].as_str(), Some(code));
        assert!(body["message"].as_str().is_some());
    }
}
