use crate::state::{seal_error_response, HostAppState};
use crate::store::now_unix;
use crate::worker_client::WorkerCallError;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use seal_core::error::SealError;
use seal_core::policy::PromotionRecord;
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use subtle::ConstantTimeEq;

#[derive(Debug, Deserialize)]
struct AuditQuery {
    #[serde(default)]
    since_seq: u64,
    #[serde(default = "default_limit")]
    limit: usize,
}

fn default_limit() -> usize {
    100
}

#[derive(Debug, Deserialize)]
struct PromoteBody {
    machine_id: String,
    from_point: String,
    allowed_routes: Vec<String>,
    #[serde(default = "default_promote_reason")]
    reason: String,
}

fn default_promote_reason() -> String {
    "operator_promote".to_owned()
}

#[derive(Debug, Deserialize)]
struct RevokeBody {
    machine_id: String,
    #[serde(default = "default_revoke_reason")]
    reason: String,
    #[serde(default = "default_true")]
    re_attest: bool,
}

fn default_revoke_reason() -> String {
    "operator_revoke".to_owned()
}

fn default_true() -> bool {
    true
}

pub fn admin_router(state: Arc<HostAppState>) -> Router {
    Router::new()
        .route("/admin/health", get(admin_health))
        .route("/admin/state", get(admin_state))
        .route("/admin/audit", get(admin_audit))
        .route("/admin/promote", post(admin_promote))
        .route("/admin/revoke", post(admin_revoke))
        .with_state(state)
}

fn require_admin_auth(state: &HostAppState, headers: &HeaderMap) -> Result<(), SealError> {
    let expected = state
        .admin_token
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| SealError::unauthorized("admin token not configured"))?;
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .ok_or_else(|| SealError::unauthorized("missing Bearer admin token"))?;
    if auth.as_bytes().len() != expected.as_bytes().len()
        || !bool::from(auth.as_bytes().ct_eq(expected.as_bytes()))
    {
        return Err(SealError::unauthorized("invalid admin token"));
    }
    Ok(())
}

async fn admin_health(State(state): State<Arc<HostAppState>>) -> impl IntoResponse {
    let snap = state.store.snapshot();
    Json(json!({
        "ok": true,
        "trust_domain": state.authority.trust_domain(),
        "ca_kid": state.authority.ca_kid(),
        "node": state.node,
        "enclave_key_count": snap.enclave_keys.len(),
        "promotion_count": snap.promotions.len(),
        "revocation_count": snap.revocations.len(),
        "audit_count": snap.audit_count,
    }))
}

async fn admin_state(State(state): State<Arc<HostAppState>>, headers: HeaderMap) -> Response {
    if let Err(e) = require_admin_auth(&state, &headers) {
        return seal_error_response(e);
    }
    let snap = state.store.snapshot();
    let routes: Vec<_> = state
        .config
        .proxy_routes
        .iter()
        .map(|r| {
            json!({
                "name": r.name,
                "upstream": r.upstream,
                "secret_env": r.secret_env,
                "header_name": r.header_name,
                "required_labels": r.required_labels,
                "allow_forked": r.allow_forked,
            })
        })
        .collect();
    Json(json!({
        "node": state.node,
        "trust_domain": state.authority.trust_domain(),
        "ca_kid": state.authority.ca_kid(),
        "known_machines": snap.known_machines,
        "enclave_keys": snap.enclave_keys,
        "promotions": snap.promotions,
        "revocations": snap.revocations,
        "routes": routes,
    }))
    .into_response()
}

async fn admin_audit(
    State(state): State<Arc<HostAppState>>,
    headers: HeaderMap,
    Query(q): Query<AuditQuery>,
) -> Response {
    if let Err(e) = require_admin_auth(&state, &headers) {
        return seal_error_response(e);
    }
    let (events, next_seq) = state.store.query_audit(q.since_seq, q.limit);
    Json(json!({
        "events": events,
        "next_seq": next_seq,
    }))
    .into_response()
}

async fn admin_promote(
    State(state): State<Arc<HostAppState>>,
    headers: HeaderMap,
    body: Result<Json<PromoteBody>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if let Err(e) = require_admin_auth(&state, &headers) {
        return seal_error_response(e);
    }
    let Json(req) = match body {
        Ok(b) => b,
        Err(e) => return seal_error_response(SealError::bad_request(e.body_text())),
    };
    if req.machine_id.trim().is_empty() || req.from_point.trim().is_empty() {
        return seal_error_response(SealError::bad_request(
            "machine_id and from_point must not be empty",
        ));
    }
    if req.allowed_routes.is_empty() {
        return seal_error_response(SealError::bad_request(
            "allowed_routes must be non-empty; pass [\"*\"] for all routes",
        ));
    }
    let record = PromotionRecord {
        machine_id: req.machine_id,
        from_point: req.from_point,
        allowed_routes: req.allowed_routes,
        promoted_at_unix: now_unix(),
        reason: req.reason,
    };
    let saved = match state.store.upsert_promotion(record) {
        Ok(s) => s,
        Err(e) => return seal_error_response(SealError::upstream_error(e)),
    };
    let _ = state.store.append_audit(
        "promoted",
        Some(saved.machine_id.clone()),
        Some(saved.from_point.clone()),
        json!({ "allowed_routes": saved.allowed_routes, "reason": saved.reason }),
    );
    Json(saved).into_response()
}

async fn admin_revoke(
    State(state): State<Arc<HostAppState>>,
    headers: HeaderMap,
    body: Result<Json<RevokeBody>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if let Err(e) = require_admin_auth(&state, &headers) {
        return seal_error_response(e);
    }
    let Json(req) = match body {
        Ok(b) => b,
        Err(e) => return seal_error_response(SealError::bad_request(e.body_text())),
    };
    if req.machine_id.trim().is_empty() {
        return seal_error_response(SealError::bad_request("machine_id must not be empty"));
    }

    // ALWAYS persist incremented token_epoch FIRST before attempting Hosted.Call
    let new_token_epoch = match state.store.bump_epoch(&req.machine_id) {
        Ok(ep) => ep,
        Err(e) => return seal_error_response(SealError::upstream_error(e)),
    };

    match state
        .worker
        .call_guest_revoke(
            &req.machine_id,
            &state.config.guest_service_name,
            &req.reason,
            req.re_attest,
        )
        .await
    {
        Ok(reply) => {
            let _ = state.store.append_audit(
                "revoked",
                Some(req.machine_id.clone()),
                None,
                json!({
                    "new_token_epoch": new_token_epoch,
                    "guest_pushed": true,
                    "scrubbed_files": reply.scrubbed_files,
                    "zeroized_bytes": reply.zeroized_bytes,
                    "re_attested": reply.re_attested,
                    "reason": req.reason,
                }),
            );
            Json(json!({
                "machine_id": req.machine_id,
                "new_token_epoch": new_token_epoch,
                "guest_pushed": true,
                "guest_result": {
                    "scrubbed_files": reply.scrubbed_files,
                    "zeroized_bytes": reply.zeroized_bytes,
                    "re_attested": reply.re_attested,
                    "new_spiffe_id": reply.new_spiffe_id,
                    "new_token_epoch": reply.new_token_epoch,
                    "duration_ms": reply.duration_ms,
                },
                "reason": null,
                "detail": null,
            }))
            .into_response()
        }
        Err(WorkerCallError::NotLocalOrHibernated(detail))
        | Err(WorkerCallError::Protocol(detail)) => {
            let _ = state.store.append_audit(
                "revoked",
                Some(req.machine_id.clone()),
                None,
                json!({
                    "new_token_epoch": new_token_epoch,
                    "guest_pushed": false,
                    "reason": "machine_not_local_or_hibernated",
                    "detail": detail,
                }),
            );
            Json(json!({
                "machine_id": req.machine_id,
                "new_token_epoch": new_token_epoch,
                "guest_pushed": false,
                "guest_result": null,
                "reason": "machine_not_local_or_hibernated",
                "detail": detail,
            }))
            .into_response()
        }
    }
}
