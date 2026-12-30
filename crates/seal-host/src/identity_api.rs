use crate::state::{seal_error_response, HostAppState};
use crate::store::now_unix;
use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rand::RngCore;
use seal_core::crypto::{JwtVerifyError, SvidRequest};
use seal_core::error::SealError;
use seal_core::policy::{
    evaluate_enclave_create, evaluate_enclave_sign, evaluate_proxy_route, EnclaveOwnerRecord,
};
use serde::Deserialize;
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;

#[derive(Debug, Default, Deserialize)]
struct SvidPostBody {
    hook_moment: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VerifyJwtBody {
    token: String,
}

#[derive(Debug, Deserialize)]
struct CreateKeyBody {
    key_name: String,
    #[serde(default = "default_true")]
    exclusive: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
struct SignBody {
    key_name: String,
    payload_b64: String,
}

pub fn identity_router(state: Arc<HostAppState>) -> Router {
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/ca/bundle", get(ca_bundle))
        .route("/v1/identity", get(identity))
        .route("/v1/svid", post(mint_svid))
        .route("/v1/verify-jwt", post(verify_jwt))
        .route("/v1/entropy", get(entropy))
        .route("/v1/enclave/keys", post(create_enclave_key))
        .route("/v1/sign", post(sign_payload))
        .with_state(state)
}

async fn health(State(state): State<Arc<HostAppState>>) -> impl IntoResponse {
    Json(json!({
        "ok": true,
        "trust_domain": state.authority.trust_domain(),
        "ca_kid": state.authority.ca_kid(),
        "node": state.node,
    }))
}

async fn ca_bundle(State(state): State<Arc<HostAppState>>) -> impl IntoResponse {
    Json(json!({
        "trust_domain": state.authority.trust_domain(),
        "ca_kid": state.authority.ca_kid(),
        "ca_cert_pem": state.authority.ca_cert_pem(),
        "ca_public_key_b64": state.authority.ca_public_key_b64(),
    }))
}

async fn identity(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Response {
    let (_ip, placed, ctx) = match state.resolve_caller(addr, None).await {
        Ok(v) => v,
        Err(e) => return seal_error_response(e),
    };
    let promo = state.store.get_promotion(&placed.id);
    let allowed_routes: Vec<String> = state
        .config
        .proxy_routes
        .iter()
        .filter(|r| {
            evaluate_proxy_route(&ctx, &placed, promo.as_ref(), &state.config.proxy_routes, &r.name)
                .is_ok()
        })
        .map(|r| r.name.clone())
        .collect();

    Json(json!({
        "machine_id": ctx.machine_id,
        "name": placed.name,
        "node": state.node,
        "labels": placed.labels,
        "tags": placed.tags,
        "from_point": ctx.from_point,
        "spiffe_id": ctx.spiffe_id,
        "is_forked": ctx.is_forked,
        "is_promoted": ctx.is_promoted,
        "quarantined": ctx.quarantined,
        "token_epoch": ctx.token_epoch,
        "allowed_routes": allowed_routes,
    }))
    .into_response()
}

async fn mint_svid(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    body: axum::body::Bytes,
) -> Response {
    let hook_moment = if body.iter().all(|b| b.is_ascii_whitespace()) {
        None
    } else {
        match serde_json::from_slice::<SvidPostBody>(&body) {
            Ok(parsed) => parsed.hook_moment,
            Err(e) => {
                return seal_error_response(SealError::bad_request(format!(
                    "invalid JSON body: {e}"
                )))
            }
        }
    };
    let (ip, _placed, ctx) = match state.resolve_caller(addr, hook_moment.as_deref()).await {
        Ok(v) => v,
        Err(e) => return seal_error_response(e),
    };
    let minted = match state.authority.mint_svid(&SvidRequest {
        machine_id: ctx.machine_id.clone(),
        from_point: ctx.from_point.clone(),
        quarantined: ctx.quarantined,
        token_epoch: ctx.token_epoch,
        caller_ip: ip,
        ttl_seconds: state.config.svid_ttl_seconds,
        now_unix: now_unix(),
    }) {
        Ok(m) => m,
        Err(e) => return seal_error_response(SealError::upstream_error(e.to_string())),
    };
    let _ = state.store.append_audit(
        "svid_issued",
        Some(ctx.machine_id),
        ctx.from_point,
        json!({
            "spiffe_id": minted.spiffe_id,
            "token_epoch": minted.token_epoch,
            "quarantined": minted.quarantined,
            "jti": minted.jti,
        }),
    );
    Json(minted).into_response()
}

async fn verify_jwt(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    body: Result<Json<VerifyJwtBody>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let (_ip, _placed, ctx) = match state.resolve_caller(addr, None).await {
        Ok(v) => v,
        Err(e) => return seal_error_response(e),
    };
    let Json(req) = match body {
        Ok(b) => b,
        Err(e) => return seal_error_response(SealError::bad_request(e.body_text())),
    };
    if req.token.trim().is_empty() {
        return seal_error_response(SealError::bad_request("token must not be empty"));
    }
    match state
        .authority
        .verify_jwt(&req.token, &ctx.machine_id, ctx.token_epoch, now_unix())
    {
        Ok(claims) => Json(json!({
            "valid": true,
            "machine_id": claims.mch,
            "spiffe_id": claims.sub,
            "from_point": claims.from,
            "quarantined": claims.quarantined,
            "token_epoch": claims.ep,
            "jti": claims.jti,
            "expires_at_unix": claims.exp,
        }))
        .into_response(),
        Err(err) => {
            let seal_err = match err {
                JwtVerifyError::InvalidToken => {
                    SealError::invalid_token("invalid JWT signature or structure")
                }
                JwtVerifyError::TokenExpired => SealError::token_expired("JWT expired"),
                JwtVerifyError::TokenBoundToParent {
                    token_machine,
                    caller_machine,
                } => SealError::token_bound_to_parent(token_machine, caller_machine),
                JwtVerifyError::TokenRevoked {
                    token_epoch,
                    current_epoch,
                } => SealError::token_revoked(token_epoch, current_epoch),
            };
            let _ = state.store.append_audit(
                "jwt_verify_blocked",
                Some(ctx.machine_id),
                ctx.from_point,
                json!({ "error": seal_err.code() }),
            );
            seal_error_response(seal_err)
        }
    }
}

async fn entropy(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Response {
    if let Err(e) = state.resolve_caller(addr, None).await {
        return seal_error_response(e);
    }
    let mut buf = [0u8; 64];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    Json(json!({
        "entropy_b64": STANDARD.encode(buf),
        "bytes": 64,
    }))
    .into_response()
}

async fn create_enclave_key(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    body: Result<Json<CreateKeyBody>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let (_ip, _placed, ctx) = match state.resolve_caller(addr, None).await {
        Ok(v) => v,
        Err(e) => return seal_error_response(e),
    };
    let Json(req) = match body {
        Ok(b) => b,
        Err(e) => return seal_error_response(SealError::bad_request(e.body_text())),
    };
    let key_name = req.key_name.trim().to_owned();
    if key_name.is_empty() {
        return seal_error_response(SealError::bad_request("key_name must not be empty"));
    }

    let existing = state.store.get_enclave_owner(&key_name);
    let should_create = match evaluate_enclave_create(&ctx, existing.as_ref(), req.exclusive) {
        Ok(c) => c,
        Err(e) => {
            let _ = state.store.append_audit(
                "sign_blocked",
                Some(ctx.machine_id),
                ctx.from_point,
                json!({ "action": "create_key", "key_name": key_name, "error": e.code() }),
            );
            return seal_error_response(e);
        }
    };

    if !should_create {
        return match existing {
            Some(record) => (StatusCode::OK, Json(record)).into_response(),
            None => seal_error_response(SealError::upstream_error("missing existing enclave owner")),
        };
    }

    let public_key_b64 = match state
        .authority
        .derive_enclave_public_key_b64(&ctx.machine_id, &key_name)
    {
        Ok(pk) => pk,
        Err(e) => return seal_error_response(SealError::upstream_error(e.to_string())),
    };
    let record = EnclaveOwnerRecord {
        key_name,
        owner_machine_id: ctx.machine_id,
        public_key_b64,
        exclusive: req.exclusive,
        created_at_unix: now_unix(),
    };
    if let Err(e) = state.store.insert_enclave_owner(record.clone()) {
        return seal_error_response(SealError::upstream_error(e));
    }
    (StatusCode::CREATED, Json(record)).into_response()
}

async fn sign_payload(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    body: Result<Json<SignBody>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let (_ip, _placed, ctx) = match state.resolve_caller(addr, None).await {
        Ok(v) => v,
        Err(e) => return seal_error_response(e),
    };
    let Json(req) = match body {
        Ok(b) => b,
        Err(e) => return seal_error_response(SealError::bad_request(e.body_text())),
    };
    let payload = match STANDARD.decode(req.payload_b64.trim()) {
        Ok(bytes) => bytes,
        Err(_) => return seal_error_response(SealError::bad_request("invalid payload_b64")),
    };

    let owner = match state.store.get_enclave_owner(&req.key_name) {
        Some(o) => o,
        None => return seal_error_response(SealError::key_not_found(&req.key_name)),
    };
    if let Err(e) = evaluate_enclave_sign(&ctx, Some(&owner)) {
        let _ = state.store.append_audit(
            "sign_blocked",
            Some(ctx.machine_id),
            ctx.from_point,
            json!({
                "key_name": req.key_name,
                "owner_machine_id": owner.owner_machine_id,
                "error": e.code(),
            }),
        );
        return seal_error_response(e);
    }

    let (public_key_b64, signature_b64) = match state
        .authority
        .sign_enclave(&owner.owner_machine_id, &owner.key_name, &payload)
    {
        Ok(pair) => pair,
        Err(e) => return seal_error_response(SealError::upstream_error(e.to_string())),
    };
    let _ = state.store.append_audit(
        "sign_allowed",
        Some(ctx.machine_id.clone()),
        ctx.from_point,
        json!({ "key_name": owner.key_name }),
    );
    Json(json!({
        "key_name": owner.key_name,
        "public_key_b64": public_key_b64,
        "signature_b64": signature_b64,
        "signed_by_machine_id": ctx.machine_id,
        "spiffe_id": ctx.spiffe_id,
    }))
    .into_response()
}
