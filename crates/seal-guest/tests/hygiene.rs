use seal_guest::config::GuestConfig;
use seal_guest::hygiene::{
    pre_capture_files_absent, rotate_machine_id, scrub_run_dir, signal_registered_pids,
    stir_entropy_and_seed, svid_files_present, write_svid_bundle, SvidMaterial,
};
use std::os::unix::fs::PermissionsExt;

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
