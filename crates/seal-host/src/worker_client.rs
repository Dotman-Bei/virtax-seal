use prost::Message;
use seal_core::proto::agent::{RevokeRequest, RevokeResponse};
use seal_core::proto::hosted::{
    hosted_call_request, HostedCallRequest, HostedCallStart, HostedChunk, HostedClient, Placed,
    WhoIsRequest,
};
use seal_core::uds::connect_unix_channel;
use std::path::PathBuf;
use std::time::Duration;
use tonic::transport::Channel;

#[derive(Debug, Clone)]
pub enum WorkerCallError {
    NotLocalOrHibernated(String),
    Protocol(String),
}

#[derive(Clone)]
pub struct WorkerClient {
    channel: Channel,
}

impl WorkerClient {
    pub async fn connect(socket_path: PathBuf) -> Result<Self, String> {
        let channel = connect_unix_channel(socket_path)
            .await
            .map_err(|e| format!("failed to connect to worker socket: {e}"))?;
        Ok(Self { channel })
    }

    pub async fn who_is(&self, address: &str) -> Result<Option<Placed>, String> {
        let mut client = HostedClient::new(self.channel.clone());
        match client
            .who_is(WhoIsRequest {
                address: address.to_owned(),
            })
            .await
        {
            Ok(resp) => Ok(Some(resp.into_inner())),
            Err(status) if status.code() == tonic::Code::NotFound => Ok(None),
            Err(status) => Err(format!("Hosted.WhoIs failed: {status}")),
        }
    }

    pub async fn call_guest_revoke(
        &self,
        machine_id: &str,
        guest_service_name: &str,
        reason: &str,
        re_attest: bool,
    ) -> Result<RevokeResponse, WorkerCallError> {
        let mut client = HostedClient::new(self.channel.clone());
        let start = HostedCallRequest {
            request: Some(hosted_call_request::Request::Start(HostedCallStart {
                machine: machine_id.to_owned(),
                service: guest_service_name.to_owned(),
                method: "/seal.guest.v1.Agent/Revoke".to_owned(),
            })),
        };
        let chunk = HostedCallRequest {
            request: Some(hosted_call_request::Request::Chunk(HostedChunk {
                bytes: RevokeRequest {
                    reason: reason.to_owned(),
                    re_attest,
                }
                .encode_to_vec(),
            })),
        };

        let call_fut = async {
            let mut stream = client
                .call(tokio_stream::iter([start, chunk]))
                .await?
                .into_inner();
            let mut raw = Vec::new();
            while let Some(part) = stream.message().await? {
                raw.extend_from_slice(&part.bytes);
            }
            Ok::<Vec<u8>, tonic::Status>(raw)
        };

        let raw = match tokio::time::timeout(Duration::from_secs(4), call_fut).await {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(status)) => {
                return Err(WorkerCallError::NotLocalOrHibernated(format!(
                    "{}: {}",
                    status.code(),
                    status.message()
                )))
            }
            Err(_) => {
                return Err(WorkerCallError::NotLocalOrHibernated(
                    "Hosted.Call timed out after 4s".to_owned(),
                ))
            }
        };

        RevokeResponse::decode(raw.as_slice())
            .map_err(|e| WorkerCallError::Protocol(format!("decode RevokeResponse: {e}")))
    }
}
