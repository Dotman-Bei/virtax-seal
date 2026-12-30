use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use seal_core::crypto::{spiffe_id, JwtVerifyError, SealAuthority, SvidRequest};

const TEST_SEED_HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn spiffe_uri_formats_fresh_and_forked_identities() {
    assert_eq!(spiffe_id("virtax.local", "mch_parent", None), "spiffe://virtax.local/mch/mch_parent");
    assert_eq!(
        spiffe_id("virtax.local", "mch_clone", Some("pnt_01")),
        "spiffe://virtax.local/mch/mch_clone/from/pnt_01"
    );
}

#[test]
fn ca_derivation_is_deterministic_for_hex_and_base64_seeds() {
    let a = SealAuthority::from_seed_str(TEST_SEED_HEX, "virtax.local").expect("hex seed");
    let raw = hex::decode(TEST_SEED_HEX).unwrap();
    let b64 = STANDARD.encode(&raw);
    let b = SealAuthority::from_seed_str(&b64, "virtax.local").expect("b64 seed");
    assert_eq!(a.ca_kid(), b.ca_kid());
    assert_eq!(a.ca_kid().len(), 16);
    assert_eq!(a.ca_public_key_b64(), b.ca_public_key_b64());
    assert!(a.ca_cert_pem().contains("BEGIN CERTIFICATE"));
}

#[test]
fn svid_and_jwt_verify_caller_binding_expiry_and_monotonic_epoch() {
    let auth = SealAuthority::from_seed_str(TEST_SEED_HEX, "virtax.local").unwrap();
    let minted = auth
        .mint_svid(&SvidRequest {
            machine_id: "mch_parent".to_owned(),
            from_point: None,
            quarantined: false,
            token_epoch: 0,
            caller_ip: "10.64.0.2".to_owned(),
            ttl_seconds: 300,
            now_unix: 1_800_000_000,
        })
        .expect("mint svid");

    assert_eq!(minted.spiffe_id, "spiffe://virtax.local/mch/mch_parent");
    assert!(minted.cert_pem.contains("BEGIN CERTIFICATE"));
    assert!(minted.private_key_pem.contains("BEGIN PRIVATE KEY"));

    // Valid for parent at epoch 0 before expiry
    let claims = auth
        .verify_jwt(&minted.jwt, "mch_parent", 0, 1_800_000_100)
        .expect("valid parent jwt");
    assert_eq!(claims.mch, "mch_parent");
    assert_eq!(claims.ep, 0);

    // Clone replaying parent JWT is rejected with BoundToParent
    let err = auth
        .verify_jwt(&minted.jwt, "mch_clone", 0, 1_800_000_100)
        .expect_err("clone replay must fail");
    assert_eq!(err, JwtVerifyError::TokenBoundToParent { token_machine: "mch_parent".to_owned(), caller_machine: "mch_clone".to_owned() });

    // Same-second revocation via bumped epoch 1 rejects epoch-0 JWT immediately
    let revoked = auth
        .verify_jwt(&minted.jwt, "mch_parent", 1, 1_800_000_000)
        .expect_err("stale epoch must fail even at identical timestamp");
    assert_eq!(revoked, JwtVerifyError::TokenRevoked { token_epoch: 0, current_epoch: 1 });

    // Re-attested JWT at epoch 1 passes at the exact same second
    let reattested = auth
        .mint_svid(&SvidRequest {
            machine_id: "mch_parent".to_owned(),
            from_point: None,
            quarantined: false,
            token_epoch: 1,
            caller_ip: "10.64.0.2".to_owned(),
            ttl_seconds: 300,
            now_unix: 1_800_000_000,
        })
        .unwrap();
    assert_ne!(reattested.jti, minted.jti);
    let ok = auth.verify_jwt(&reattested.jwt, "mch_parent", 1, 1_800_000_000).unwrap();
    assert_eq!(ok.ep, 1);

    // Expired JWT rejected
    let exp = auth
        .verify_jwt(&minted.jwt, "mch_parent", 0, 1_800_000_300)
        .expect_err("expired jwt must fail");
    assert_eq!(exp, JwtVerifyError::TokenExpired);

    // Tampered signature rejected
    let mut parts: Vec<&str> = minted.jwt.split('.').collect();
    parts[2] = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    let tampered = parts.join(".");
    assert_eq!(
        auth.verify_jwt(&tampered, "mch_parent", 0, 1_800_000_100).unwrap_err(),
        JwtVerifyError::InvalidToken
    );
}

#[test]
fn enclave_signing_derives_distinct_keys_per_owner_and_verifies_ed25519() {
    let auth = SealAuthority::from_seed_str(TEST_SEED_HEX, "virtax.local").unwrap();
    let pk_parent = auth.derive_enclave_public_key_b64("mch_parent", "payments-signer").unwrap();
    let pk_clone = auth.derive_enclave_public_key_b64("mch_clone", "payments-signer").unwrap();
    assert_ne!(pk_parent, pk_clone);

    let payload = b"transfer:usd:5000";
    let (pub_b64, sig_b64) = auth.sign_enclave("mch_parent", "payments-signer", payload).unwrap();
    assert_eq!(pub_b64, pk_parent);

    let pk_bytes: [u8; 32] = STANDARD.decode(&pub_b64).unwrap().try_into().unwrap();
    let sig_bytes: [u8; 64] = STANDARD.decode(&sig_b64).unwrap().try_into().unwrap();
    let vk = VerifyingKey::from_bytes(&pk_bytes).unwrap();
    let sig = Signature::from_bytes(&sig_bytes);
    vk.verify(payload, &sig).expect("ed25519 signature must verify");
}
