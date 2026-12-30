use crate::config::HostConfig;
use crate::store::DataStore;
use crate::worker_client::WorkerClient;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use seal_core::crypto::SealAuthority;
use seal_core::error::SealError;
use seal_core::policy::{evaluate_caller, CallerContext};
use seal_core::proto::hosted::Placed;
use std::net::SocketAddr;
use std::time::Duration;

pub struct HostAppState {
    pub config: HostConfig,
    pub node: String,
    pub authority: SealAuthority,
    pub store: DataStore,
    pub worker: WorkerClient,
    pub admin_token: Option<String>,
    pub http_client: reqwest::Client,
}

impl HostAppState {
    pub fn new(
        config: HostConfig,
        node: String,
        authority: SealAuthority,
        store: DataStore,
        worker: WorkerClient,
        admin_token: Option<String>,
    ) -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("build reqwest rustls client");
        Self {
            config,
            node,
            authority,
            store,
            worker,
            admin_token,
            http_client,
        }
    }

    pub async fn resolve_caller(
        &self,
        addr: SocketAddr,
        hook_moment: Option<&str>,
    ) -> Result<(String, Placed, CallerContext), SealError> {
        let ip = addr.ip().to_canonical().to_string();
        let placed = self
            .worker
            .who_is(&ip)
            .await
            .map_err(|e| SealError::upstream_error(format!("worker WhoIs error: {e}")))?
            .ok_or_else(|| SealError::unknown_machine(&ip))?;

        let known = self
            .store
            .latch_machine(&placed.id, placed.from.clone(), hook_moment)
            .map_err(|e| SealError::upstream_error(format!("latch store error: {e}")))?;
        let promo = self.store.get_promotion(&placed.id);
        let epoch = self.store.get_epoch(&placed.id);
        let ctx = evaluate_caller(
            &placed,
            Some(&known),
            promo.as_ref(),
            epoch,
            &self.config.trust_domain,
        );
        Ok((ip, placed, ctx))
    }
}

pub fn seal_error_response(err: SealError) -> Response {
    let status = StatusCode::from_u16(err.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (status, Json(err.to_json())).into_response()
}
