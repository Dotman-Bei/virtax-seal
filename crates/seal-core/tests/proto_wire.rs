use prost::Message;
use seal_core::proto::agent::{HookRecord, RevokeRequest, StatusResponse};
use seal_core::proto::guest::{ConfigureRequest, Hook, HookRequest, Why};
use seal_core::proto::hosted::{
    hosted_call_request, HostedCallRequest, HostedCallStart, HostedChunk, Placed, WhoIsRequest,
};
use std::collections::HashMap;

#[test]
fn placed_wire_field_numbers_match_virtax_v0_1_27() {
    let mut labels = HashMap::new();
    labels.insert("env".to_owned(), "prod".to_owned());
    let placed = Placed {
        id: "mch_parent01".to_owned(),
        on: Some("worker-1".to_owned()),
        phase: 1,
        name: "payments-api".to_owned(),
        labels,
        tags: vec!["tier1".to_owned()],
        from: Some("pnt_snap01".to_owned()),
    };
    let encoded = placed.encode_to_vec();
    let decoded = Placed::decode(encoded.as_slice()).expect("decode Placed");
    assert_eq!(decoded.id, "mch_parent01");
    assert_eq!(decoded.on.as_deref(), Some("worker-1"));
    assert_eq!(decoded.phase, 1);
    assert_eq!(decoded.name, "payments-api");
    assert_eq!(decoded.labels.get("env").map(String::as_str), Some("prod"));
    assert_eq!(decoded.tags, vec!["tier1".to_owned()]);
    assert_eq!(decoded.from.as_deref(), Some("pnt_snap01"));

    // Verify field tag 14 (from) wire tag = (14 << 3) | 2 = 0x72, length = 10 (0x0a), value = "pnt_snap01" (12 bytes total)
    assert!(encoded.windows(12).any(|w| w[0] == 0x72 && w[1] == 10 && &w[2..] == b"pnt_snap01"));
}

#[test]
fn hosted_guest_and_agent_messages_roundtrip() {
    let who = WhoIsRequest { address: "10.64.0.2".to_owned() };
    assert_eq!(WhoIsRequest::decode(who.encode_to_vec().as_slice()).unwrap().address, "10.64.0.2");

    let call = HostedCallRequest {
        request: Some(hosted_call_request::Request::Start(HostedCallStart {
            machine: "mch_a".to_owned(),
            service: "seal-guest".to_owned(),
            method: "/seal.guest.v1.Agent/Revoke".to_owned(),
        })),
    };
    let round = HostedCallRequest::decode(call.encode_to_vec().as_slice()).unwrap();
    match round.request {
        Some(hosted_call_request::Request::Start(s)) => assert_eq!(s.method, "/seal.guest.v1.Agent/Revoke"),
        other => panic!("unexpected variant: {other:?}"),
    }

    let chunk = HostedChunk { bytes: vec![1, 2, 3] };
    assert_eq!(HostedChunk::decode(chunk.encode_to_vec().as_slice()).unwrap().bytes, vec![1, 2, 3]);

    let cfg = ConfigureRequest {
        config: "{}".to_owned(),
        machine: "mch_b".to_owned(),
        why: Why::ConfigChanged as i32,
    };
    assert_eq!(ConfigureRequest::decode(cfg.encode_to_vec().as_slice()).unwrap().why, 1);

    let hook = HookRequest { moment: Hook::AfterStartFromPoint as i32 };
    assert_eq!(HookRequest::decode(hook.encode_to_vec().as_slice()).unwrap().moment, 1);

    let revoke = RevokeRequest { reason: "compromise".to_owned(), re_attest: true };
    let rev_dec = RevokeRequest::decode(revoke.encode_to_vec().as_slice()).unwrap();
    assert!(rev_dec.re_attest);

    let status = StatusResponse {
        machine_id: "mch_b".to_owned(),
        machine_id_file: "0123456789abcdef0123456789abcdef".to_owned(),
        spiffe_id: "spiffe://virtax.local/mch/mch_b/from/pnt_1".to_owned(),
        svid_present: true,
        svid_expires_unix: 1800000000,
        token_epoch: 2,
        entropy_reseeded_count: 1,
        revoked_count: 1,
        hook_history: vec![HookRecord {
            moment: "after-start-from-point".to_owned(),
            at_unix: 1799999700,
            duration_ms: 14,
            scrubbed_files: 0,
            zeroized_bytes: 0,
            pre_capture_files_absent: true,
            note: "rotated".to_owned(),
        }],
    };
    let st_dec = StatusResponse::decode(status.encode_to_vec().as_slice()).unwrap();
    assert_eq!(st_dec.hook_history.len(), 1);
    assert!(st_dec.hook_history[0].pre_capture_files_absent);
}
