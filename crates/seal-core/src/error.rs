use serde_json::{json, Value};
use thiserror::Error;

#[derive(Debug, Clone, Error)]
pub enum SealError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    InvalidToken(String),
    #[error("{0}")]
    TokenExpired(String),
    #[error("no machine on this worker owns IP {caller_ip}")]
    UnknownMachine { caller_ip: String },
    #[error("machine lacks required label {key}={expected}")]
    MissingLabel { key: String, expected: String },
    #[error("forked machine {machine_id} is quarantined for {target}")]
    ForkQuarantined {
        machine_id: String,
        from_point: Option<String>,
        target: String,
    },
    #[error("enclave key {key_name} is exclusively owned by {owner_machine_id}, not {caller_machine_id}")]
    CloneSigningBlocked {
        key_name: String,
        owner_machine_id: String,
        caller_machine_id: String,
        from_point: Option<String>,
    },
    #[error("JWT is bound to {token_machine}, cannot be replayed by {caller_machine}")]
    TokenBoundToParent {
        token_machine: String,
        caller_machine: String,
    },
    #[error("JWT epoch {token_epoch} is below active machine epoch {current_epoch}")]
    TokenRevoked { token_epoch: u64, current_epoch: u64 },
    #[error("proxy route not found: {route}")]
    RouteNotFound { route: String },
    #[error("enclave key not found: {key_name}")]
    KeyNotFound { key_name: String },
    #[error("upstream request failed: {0}")]
    UpstreamError(String),
    #[error("required host secret env var not configured: {secret_env}")]
    SecretUnavailable { secret_env: String },
}

impl SealError {
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into())
    }
    pub fn invalid_token(msg: impl Into<String>) -> Self {
        Self::InvalidToken(msg.into())
    }
    pub fn token_expired(msg: impl Into<String>) -> Self {
        Self::TokenExpired(msg.into())
    }
    pub fn unknown_machine(caller_ip: impl Into<String>) -> Self {
        Self::UnknownMachine {
            caller_ip: caller_ip.into(),
        }
    }
    pub fn missing_label(key: impl Into<String>, expected: impl Into<String>) -> Self {
        Self::MissingLabel {
            key: key.into(),
            expected: expected.into(),
        }
    }
    pub fn fork_quarantined(
        machine_id: impl Into<String>,
        from_point: Option<String>,
        target: impl Into<String>,
    ) -> Self {
        Self::ForkQuarantined {
            machine_id: machine_id.into(),
            from_point,
            target: target.into(),
        }
    }
    pub fn clone_signing_blocked(
        key_name: impl Into<String>,
        owner_machine_id: impl Into<String>,
        caller_machine_id: impl Into<String>,
        from_point: Option<String>,
    ) -> Self {
        Self::CloneSigningBlocked {
            key_name: key_name.into(),
            owner_machine_id: owner_machine_id.into(),
            caller_machine_id: caller_machine_id.into(),
            from_point,
        }
    }
    pub fn token_bound_to_parent(
        token_machine: impl Into<String>,
        caller_machine: impl Into<String>,
    ) -> Self {
        Self::TokenBoundToParent {
            token_machine: token_machine.into(),
            caller_machine: caller_machine.into(),
        }
    }
    pub fn token_revoked(token_epoch: u64, current_epoch: u64) -> Self {
        Self::TokenRevoked {
            token_epoch,
            current_epoch,
        }
    }
    pub fn route_not_found(route: impl Into<String>) -> Self {
        Self::RouteNotFound {
            route: route.into(),
        }
    }
    pub fn key_not_found(key_name: impl Into<String>) -> Self {
        Self::KeyNotFound {
            key_name: key_name.into(),
        }
    }
    pub fn upstream_error(msg: impl Into<String>) -> Self {
        Self::UpstreamError(msg.into())
    }
    pub fn secret_unavailable(secret_env: impl Into<String>) -> Self {
        Self::SecretUnavailable {
            secret_env: secret_env.into(),
        }
    }

    pub fn status_code(&self) -> u16 {
        match self {
            Self::BadRequest(_) => 400,
            Self::Unauthorized(_) | Self::InvalidToken(_) | Self::TokenExpired(_) => 401,
            Self::UnknownMachine { .. }
            | Self::MissingLabel { .. }
            | Self::ForkQuarantined { .. }
            | Self::CloneSigningBlocked { .. }
            | Self::TokenBoundToParent { .. }
            | Self::TokenRevoked { .. } => 403,
            Self::RouteNotFound { .. } | Self::KeyNotFound { .. } => 404,
            Self::UpstreamError(_) => 502,
            Self::SecretUnavailable { .. } => 503,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "BadRequest",
            Self::Unauthorized(_) => "Unauthorized",
            Self::InvalidToken(_) => "InvalidToken",
            Self::TokenExpired(_) => "TokenExpired",
            Self::UnknownMachine { .. } => "UnknownMachine",
            Self::MissingLabel { .. } => "MissingLabel",
            Self::ForkQuarantined { .. } => "ForkQuarantined",
            Self::CloneSigningBlocked { .. } => "CloneSigningBlocked",
            Self::TokenBoundToParent { .. } => "TokenBoundToParent",
            Self::TokenRevoked { .. } => "TokenRevoked",
            Self::RouteNotFound { .. } => "RouteNotFound",
            Self::KeyNotFound { .. } => "KeyNotFound",
            Self::UpstreamError(_) => "UpstreamError",
            Self::SecretUnavailable { .. } => "SecretUnavailable",
        }
    }

    pub fn to_json(&self) -> Value {
        match self {
            Self::CloneSigningBlocked {
                key_name,
                owner_machine_id,
                caller_machine_id,
                from_point,
            } => json!({
                "error": self.code(),
                "message": self.to_string(),
                "key_name": key_name,
                "owner_machine_id": owner_machine_id,
                "caller_machine_id": caller_machine_id,
                "from_point": from_point,
            }),
            Self::ForkQuarantined {
                machine_id,
                from_point,
                target,
            } => json!({
                "error": self.code(),
                "message": self.to_string(),
                "machine_id": machine_id,
                "from_point": from_point,
                "target": target,
            }),
            Self::TokenBoundToParent {
                token_machine,
                caller_machine,
            } => json!({
                "error": self.code(),
                "message": self.to_string(),
                "token_machine": token_machine,
                "caller_machine": caller_machine,
            }),
            Self::TokenRevoked {
                token_epoch,
                current_epoch,
            } => json!({
                "error": self.code(),
                "message": self.to_string(),
                "token_epoch": token_epoch,
                "current_epoch": current_epoch,
            }),
            _ => json!({
                "error": self.code(),
                "message": self.to_string(),
            }),
        }
    }
}
