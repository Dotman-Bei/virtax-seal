use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestConfig {
    #[serde(default = "default_seal_host_url")]
    pub seal_host_url: String,
    #[serde(default = "default_run_dir")]
    pub run_dir: PathBuf,
    #[serde(default = "default_machine_id_path")]
    pub machine_id_path: PathBuf,
    #[serde(default = "default_urandom_path")]
    pub urandom_path: PathBuf,
    #[serde(default = "default_timeout_ms")]
    pub http_timeout_ms: u64,
    #[serde(default)]
    pub bind_local_ip: Option<String>,
}

fn default_seal_host_url() -> String {
    "http://169.254.169.254:80".to_owned()
}
fn default_run_dir() -> PathBuf {
    PathBuf::from("/run/virtax-seal")
}
fn default_machine_id_path() -> PathBuf {
    PathBuf::from("/etc/machine-id")
}
fn default_urandom_path() -> PathBuf {
    PathBuf::from("/dev/urandom")
}
fn default_timeout_ms() -> u64 {
    3000
}

impl Default for GuestConfig {
    fn default() -> Self {
        Self {
            seal_host_url: default_seal_host_url(),
            run_dir: default_run_dir(),
            machine_id_path: default_machine_id_path(),
            urandom_path: default_urandom_path(),
            http_timeout_ms: default_timeout_ms(),
            bind_local_ip: None,
        }
    }
}

impl GuestConfig {
    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "null" {
            return Ok(Self::default());
        }
        serde_json::from_str(trimmed).map_err(|e| format!("invalid guest config JSON: {e}"))
    }
}
