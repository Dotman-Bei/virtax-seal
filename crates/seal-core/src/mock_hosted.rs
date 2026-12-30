use crate::proto::agent::{AgentClient, RefreshRequest, RevokeRequest, StatusRequest};
use crate::proto::hosted::{
    hosted_call_request, Hosted, HostedCallRequest, HostedCallStart, HostedChunk, HostedServer,
    Placed, WhoIsRequest,
};
use crate::uds::connect_unix_channel;
use prost::Message;
use std::collections::HashMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, RwLock};
use tokio::net::UnixListener;
use tokio::task::JoinHandle;
use tokio_stream::wrappers::UnixListenerStream;
use tokio_stream::{Stream, StreamExt};
use tonic::{Request, Response, Status, Streaming};

#[derive(Default)]
struct MockState {
    by_ip: HashMap<String, Placed>,
    guest_sockets: HashMap<String, PathBuf>,
}

#[derive(Clone, Default)]
struct MockHostedService {
    state: Arc<RwLock<MockState>>,
}

type ChunkStream = Pin<Box<dyn Stream<Item = Result<HostedChunk, Status>> + Send>>;

#[tonic::async_trait]
impl Hosted for MockHostedService {
    type CallStream = ChunkStream;

    async fn who_is(&self, request: Request<WhoIsRequest>) -> Result<Response<Placed>, Status> {
        let addr = request.into_inner().address;
        let guard = self
            .state
            .read()
            .map_err(|_| Status::internal("lock poisoned"))?;
        guard
            .by_ip
            .get(&addr)
            .cloned()
            .map(Response::new)
            .ok_or_else(|| Status::not_found(format!("no machine on this worker has {addr}")))
    }

    async fn call(
        &self,
        request: Request<Streaming<HostedCallRequest>>,
    ) -> Result<Response<Self::CallStream>, Status> {
        let mut inbound = request.into_inner();
        let start = match inbound.next().await {
            Some(Ok(HostedCallRequest {
                request: Some(hosted_call_request::Request::Start(s)),
            })) => s,
            _ => {
                return Err(Status::invalid_argument(
                    "Hosted.Call must begin with HostedCallStart",
                ))
            }
        };

        let HostedCallStart {
            machine,
            service: _service,
            method,
        } = start;

        let socket = {
            let guard = self
                .state
                .read()
                .map_err(|_| Status::internal("lock poisoned"))?;
            guard.guest_sockets.get(&machine).cloned()
        }
        .ok_or_else(|| Status::not_found(format!("no local guest socket for machine {machine}")))?;

        let mut payload = Vec::new();
        while let Some(msg) = inbound.next().await {
            let item = msg?;
            if let Some(hosted_call_request::Request::Chunk(chunk)) = item.request {
                payload.extend_from_slice(&chunk.bytes);
            }
        }

        let channel = connect_unix_channel(socket)
            .await
            .map_err(|e| Status::unavailable(format!("cannot connect guest socket: {e}")))?;
        let mut client = AgentClient::new(channel);

        let reply_bytes = match method.as_str() {
            "/seal.guest.v1.Agent/Revoke" => {
                let req = RevokeRequest::decode(payload.as_slice())
                    .map_err(|e| Status::invalid_argument(format!("bad RevokeRequest: {e}")))?;
                client.revoke(req).await?.into_inner().encode_to_vec()
            }
            "/seal.guest.v1.Agent/Status" => {
                let req = StatusRequest::decode(payload.as_slice())
                    .map_err(|e| Status::invalid_argument(format!("bad StatusRequest: {e}")))?;
                client.status(req).await?.into_inner().encode_to_vec()
            }
            "/seal.guest.v1.Agent/Refresh" => {
                let req = RefreshRequest::decode(payload.as_slice())
                    .map_err(|e| Status::invalid_argument(format!("bad RefreshRequest: {e}")))?;
                client.refresh(req).await?.into_inner().encode_to_vec()
            }
            other => {
                return Err(Status::unimplemented(format!(
                    "unsupported guest method {other}"
                )))
            }
        };

        let out = tokio_stream::iter(vec![Ok(HostedChunk { bytes: reply_bytes })]);
        Ok(Response::new(Box::pin(out)))
    }
}

pub struct MockHostedHandle {
    state: Arc<RwLock<MockState>>,
    handle: JoinHandle<()>,
}

impl MockHostedHandle {
    pub async fn spawn(
        socket_path: PathBuf,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        if socket_path.exists() {
            let _ = std::fs::remove_file(&socket_path);
        }
        let listener = UnixListener::bind(&socket_path)?;
        let state = Arc::new(RwLock::new(MockState::default()));
        let svc = MockHostedService {
            state: Arc::clone(&state),
        };
        let handle = tokio::spawn(async move {
            let _ = tonic::transport::Server::builder()
                .add_service(HostedServer::new(svc))
                .serve_with_incoming(UnixListenerStream::new(listener))
                .await;
        });
        Ok(Self { state, handle })
    }

    pub fn register_machine(&self, ip: &str, placed: Placed) {
        self.state
            .write()
            .expect("lock poisoned")
            .by_ip
            .insert(ip.to_owned(), placed);
    }

    pub fn register_guest_socket(&self, machine_id: &str, socket_path: PathBuf) {
        self.state
            .write()
            .expect("lock poisoned")
            .guest_sockets
            .insert(machine_id.to_owned(), socket_path);
    }

    pub fn unregister_guest_socket(&self, machine_id: &str) {
        self.state
            .write()
            .expect("lock poisoned")
            .guest_sockets
            .remove(machine_id);
    }
}

impl Drop for MockHostedHandle {
    fn drop(&mut self) {
        self.handle.abort();
    }
}
