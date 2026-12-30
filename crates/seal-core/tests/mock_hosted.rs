use prost::Message;
use seal_core::mock_hosted::MockHostedHandle;
use seal_core::proto::agent::{
    Agent, AgentServer, RefreshRequest, RefreshResponse, RevokeRequest, RevokeResponse,
    StatusRequest, StatusResponse,
};
use seal_core::proto::hosted::{
    hosted_call_request, HostedCallRequest, HostedCallStart, HostedChunk, HostedClient, Placed,
    WhoIsRequest,
};
use seal_core::uds::connect_unix_channel;
use std::collections::HashMap;
use tokio::net::UnixListener;
use tokio_stream::wrappers::UnixListenerStream;
use tonic::{Request, Response, Status};

struct FakeAgent;

#[tonic::async_trait]
impl Agent for FakeAgent {
    async fn status(&self, _req: Request<StatusRequest>) -> Result<Response<StatusResponse>, Status> {
        Ok(Response::new(StatusResponse {
            machine_id: "mch_test".to_owned(),
            ..Default::default()
        }))
    }
    async fn revoke(&self, req: Request<RevokeRequest>) -> Result<Response<RevokeResponse>, Status> {
        let r = req.into_inner();
        Ok(Response::new(RevokeResponse {
            scrubbed_files: 4,
            zeroized_bytes: 512,
            re_attested: r.re_attest,
            new_spiffe_id: "spiffe://virtax.local/mch/mch_test".to_owned(),
            new_token_epoch: 1,
            duration_ms: 5,
        }))
    }
    async fn refresh(&self, _req: Request<RefreshRequest>) -> Result<Response<RefreshResponse>, Status> {
        Ok(Response::new(RefreshResponse {
            spiffe_id: "spiffe://virtax.local/mch/mch_test".to_owned(),
            svid_expires_unix: 1_800_000_300,
            token_epoch: 1,
            duration_ms: 3,
        }))
    }
}

#[tokio::test]
async fn mock_hosted_resolves_whois_and_routes_raw_protobuf_call() {
    let dir = tempfile::tempdir().unwrap();
    let worker_sock = dir.path().join("worker.sock");
    let guest_sock = dir.path().join("guest.sock");

    let guest_listener = UnixListener::bind(&guest_sock).unwrap();
    let guest_task = tokio::spawn(async move {
        tonic::transport::Server::builder()
            .add_service(AgentServer::new(FakeAgent))
            .serve_with_incoming(UnixListenerStream::new(guest_listener))
            .await
            .unwrap();
    });

    let hosted = MockHostedHandle::spawn(worker_sock.clone()).await.unwrap();
    hosted.register_machine(
        "127.0.0.2",
        Placed {
            id: "mch_test".to_owned(),
            on: Some("worker-1".to_owned()),
            phase: 1,
            name: "test-vm".to_owned(),
            labels: HashMap::new(),
            tags: vec![],
            from: None,
        },
    );
    hosted.register_guest_socket("mch_test", guest_sock);

    let channel = connect_unix_channel(worker_sock).await.unwrap();
    let mut client = HostedClient::new(channel);

    let found = client
        .who_is(WhoIsRequest { address: "127.0.0.2".to_owned() })
        .await
        .unwrap()
        .into_inner();
    assert_eq!(found.id, "mch_test");

    let missing = client
        .who_is(WhoIsRequest { address: "127.0.0.99".to_owned() })
        .await
        .unwrap_err();
    assert_eq!(missing.code(), tonic::Code::NotFound);

    let start = HostedCallRequest {
        request: Some(hosted_call_request::Request::Start(HostedCallStart {
            machine: "mch_test".to_owned(),
            service: "seal-guest".to_owned(),
            method: "/seal.guest.v1.Agent/Revoke".to_owned(),
        })),
    };
    let chunk = HostedCallRequest {
        request: Some(hosted_call_request::Request::Chunk(HostedChunk {
            bytes: RevokeRequest {
                reason: "unit-test".to_owned(),
                re_attest: true,
            }
            .encode_to_vec(),
        })),
    };
    let mut stream = client
        .call(tokio_stream::iter([start, chunk]))
        .await
        .unwrap()
        .into_inner();
    let mut raw = Vec::new();
    while let Some(c) = stream.message().await.unwrap() {
        raw.extend_from_slice(&c.bytes);
    }
    let decoded = RevokeResponse::decode(raw.as_slice()).unwrap();
    assert_eq!(decoded.scrubbed_files, 4);
    assert!(decoded.re_attested);

    // Unregistering guest socket simulates hibernated/non-local VM -> NotFound
    hosted.unregister_guest_socket("mch_test");
    let gone = client
        .call(tokio_stream::iter([HostedCallRequest {
            request: Some(hosted_call_request::Request::Start(HostedCallStart {
                machine: "mch_test".to_owned(),
                service: "seal-guest".to_owned(),
                method: "/seal.guest.v1.Agent/Revoke".to_owned(),
            })),
        }]))
        .await
        .unwrap_err();
    assert_eq!(gone.code(), tonic::Code::NotFound);

    guest_task.abort();
}
