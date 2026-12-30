use crate::state::{seal_error_response, HostAppState};
use axum::body::{to_bytes, Body};
use axum::extract::{ConnectInfo, Path, Request, State};
use axum::http::header::{HeaderName, HeaderValue};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::any;
use axum::Router;
use seal_core::error::SealError;
use seal_core::policy::evaluate_proxy_route;
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;

const MAX_PROXY_BODY_BYTES: usize = 4 * 1024 * 1024;

pub fn proxy_router(state: Arc<HostAppState>) -> Router {
    Router::new()
        .route("/proxy/:route", any(handle_proxy_root))
        .route("/proxy/:route/*rest", any(handle_proxy_rest))
        .with_state(state)
}

async fn handle_proxy_root(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(route_name): Path<String>,
    req: Request,
) -> Response {
    forward(state, addr, route_name, String::new(), req).await
}

async fn handle_proxy_rest(
    State(state): State<Arc<HostAppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path((route_name, rest)): Path<(String, String)>,
    req: Request,
) -> Response {
    forward(state, addr, route_name, rest, req).await
}

async fn forward(
    state: Arc<HostAppState>,
    addr: SocketAddr,
    route_name: String,
    rest_path: String,
    req: Request,
) -> Response {
    let (_ip, placed, ctx) = match state.resolve_caller(addr, None).await {
        Ok(v) => v,
        Err(e) => return seal_error_response(e),
    };
    let promo = state.store.get_promotion(&placed.id);
    let route = match evaluate_proxy_route(
        &ctx,
        &placed,
        promo.as_ref(),
        &state.config.proxy_routes,
        &route_name,
    ) {
        Ok(r) => r,
        Err(e) => {
            let _ = state.store.append_audit(
                "proxy_blocked",
                Some(ctx.machine_id),
                ctx.from_point,
                json!({ "route": route_name, "error": e.code() }),
            );
            return seal_error_response(e);
        }
    };

    let secret_value = match std::env::var(&route.secret_env) {
        Ok(v) if !v.is_empty() => v,
        _ => return seal_error_response(SealError::secret_unavailable(&route.secret_env)),
    };

    let method = req.method().clone();
    let query = req.uri().query().map(ToOwned::to_owned);
    let in_headers = req.headers().clone();
    let body_bytes = match to_bytes(req.into_body(), MAX_PROXY_BODY_BYTES).await {
        Ok(b) => b,
        Err(e) => return seal_error_response(SealError::bad_request(format!("body error: {e}"))),
    };

    let base = route.upstream.trim_end_matches('/');
    let suffix = rest_path.trim_start_matches('/');
    let mut target_url = if suffix.is_empty() {
        base.to_owned()
    } else {
        format!("{base}/{suffix}")
    };
    if let Some(q) = query {
        target_url.push('?');
        target_url.push_str(&q);
    }

    let reqwest_method = match reqwest::Method::from_bytes(method.as_str().as_bytes()) {
        Ok(m) => m,
        Err(_) => return seal_error_response(SealError::bad_request("unsupported HTTP method")),
    };

    let mut out = state.http_client.request(reqwest_method, &target_url);
    let route_hdr_lower = route.header_name.to_ascii_lowercase();
    for (name, value) in &in_headers {
        let lower = name.as_str().to_ascii_lowercase();
        if lower == "host"
            || lower == "connection"
            || lower == "content-length"
            || lower == "authorization"
            || lower == "proxy-authorization"
            || lower == route_hdr_lower
            || lower.starts_with("x-virtax-seal-")
        {
            continue;
        }
        if let Ok(val) = value.to_str() {
            out = out.header(name.as_str(), val);
        }
    }

    let injected = format!("{}{}", route.header_prefix, secret_value);
    out = out
        .header(&route.header_name, injected)
        .header("X-Virtax-Seal-Machine", &ctx.machine_id)
        .header("X-Virtax-Seal-Spiffe", &ctx.spiffe_id)
        .header("X-Virtax-Seal-Forked", ctx.is_forked.to_string())
        .header("X-Virtax-Seal-Promoted", ctx.is_promoted.to_string())
        .body(body_bytes);

    let upstream_resp = match out.send().await {
        Ok(r) => r,
        Err(e) => {
            return seal_error_response(SealError::upstream_error(format!(
                "upstream {route_name} failed: {e}"
            )))
        }
    };

    let status = StatusCode::from_u16(upstream_resp.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let up_headers = upstream_resp.headers().clone();
    let resp_bytes = match upstream_resp.bytes().await {
        Ok(b) => b,
        Err(e) => return seal_error_response(SealError::upstream_error(e.to_string())),
    };

    let _ = state.store.append_audit(
        "proxy_allowed",
        Some(ctx.machine_id),
        ctx.from_point,
        json!({
            "route": route_name,
            "method": method.as_str(),
            "status": status.as_u16(),
        }),
    );

    let mut builder = Response::builder().status(status);
    for (name, value) in &up_headers {
        let lower = name.as_str().to_ascii_lowercase();
        if lower == "authorization"
            || lower == "proxy-authorization"
            || lower == route_hdr_lower
            || lower == "transfer-encoding"
            || lower == "connection"
            || lower == "content-length"
        {
            continue;
        }
        if let Ok(hdr_name) = HeaderName::from_bytes(name.as_str().as_bytes()) {
            let safe_val = match value.to_str() {
                Ok(s) if s.contains(&secret_value) => {
                    HeaderValue::from_str(&s.replace(&secret_value, "[REDACTED]")).ok()
                }
                Ok(s) => HeaderValue::from_str(s).ok(),
                Err(_) => None,
            };
            if let Some(v) = safe_val {
                builder = builder.header(hdr_name, v);
            }
        }
    }

    builder
        .body(Body::from(resp_bytes))
        .unwrap_or_else(|_| seal_error_response(SealError::upstream_error("build response failed")))
}
