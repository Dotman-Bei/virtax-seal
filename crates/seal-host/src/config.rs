use seal_core::policy::ProxyRouteConfig;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct HostFlags {
    pub listen: IpAddr,
    pub config: PathBuf,
    pub worker: PathBuf,
}

impl HostFlags {
    pub fn parse_from<I, S>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut listen: Option<IpAddr> = None;
        let mut config: Option<PathBuf> = None;
        let mut worker: Option<PathBuf> = None;

        for arg in args.into_iter().skip(1) {
            let s = arg.as_ref();
            if let Some(v) = s.strip_prefix("--listen=") {
                listen = Some(v.parse::<IpAddr>().map_err(|e| format!("bad --listen: {e}"))?);
            } else if let Some(v) = s.strip_prefix("--config=") {
                config = Some(PathBuf::from(v));
            } else if let Some(v) = s.strip_prefix("--worker=") {
                worker = Some(PathBuf::from(v));
            }
        }

        Ok(Self {
            listen: listen.ok_or_else(|| "missing required --listen=<ip>".to_owned())?,
            config: config.ok_or_else(|| "missing required --config=<path>".to_owned())?,
            worker: worker.ok_or_else(|| "missing required --worker=<socket>".to_owned())?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostConfig {
    #[serde(default = "default_trust_domain")]
    pub trust_domain: String,
    #[serde(default = "default_svid_ttl")]
    pub svid_ttl_seconds: u64,
    #[serde(default = "default_identity_port")]
    pub identity_port: u16,
    #[serde(default = "default_proxy_port")]
    pub proxy_port: u16,
    #[serde(default = "default_admin_listen")]
    pub admin_listen: Option<String>,
    #[serde(default = "default_guest_service_name")]
    pub guest_service_name: String,
    #[serde(default)]
    pub proxy_routes: Vec<ProxyRouteConfig>,
}

fn default_trust_domain() -> String {
    "virtax.local".to_owned()
}
fn default_svid_ttl() -> u64 {
    300
}
fn default_identity_port() -> u16 {
    80
}
fn default_proxy_port() -> u16 {
    8080
}
fn default_admin_listen() -> Option<String> {
    Some("127.0.0.1:9400".to_owned())
}
fn default_guest_service_name() -> String {
    "seal-guest".to_owned()
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            trust_domain: default_trust_domain(),
            svid_ttl_seconds: default_svid_ttl(),
            identity_port: default_identity_port(),
            proxy_port: default_proxy_port(),
            admin_listen: default_admin_listen(),
            guest_service_name: default_guest_service_name(),
            proxy_routes: Vec::new(),
        }
    }
}

impl HostConfig {
    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read config {}: {e}", path.display()))?;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "null" {
            return Ok(Self::default());
        }
        serde_json::from_str(trimmed)
            .map_err(|e| format!("invalid config JSON at {}: {e}", path.display()))
    }

    pub fn validate_admin_token(&self, env_token: Option<&str>) -> Result<Option<String>, String> {
        let admin_enabled = self
            .admin_listen
            .as_deref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        if !admin_enabled {
            return Ok(None);
        }
        match env_token.map(str::trim).filter(|s| !s.is_empty()) {
            Some(tok) => Ok(Some(tok.to_owned())),
            None => Err(
                "admin_listen is configured but SEAL_ADMIN_TOKEN is missing or empty; refusing to start unauthenticated admin API"
                    .to_owned(),
            ),
        }
    }
}
