use seal_core::crypto::SealAuthority;
use seal_host::config::{HostConfig, HostFlags};
use seal_host::server::start_host_servers;
use seal_host::state::HostAppState;
use seal_host::store::DataStore;
use seal_host::worker_client::WorkerClient;
use std::path::PathBuf;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "seal_host=info".into()),
        )
        .init();

    if let Err(err) = run().await {
        tracing::error!("{err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), String> {
    let flags = HostFlags::parse_from(std::env::args())?;
    let config = HostConfig::load_from_path(&flags.config)?;
    let env_admin = std::env::var("SEAL_ADMIN_TOKEN").ok();
    let admin_token = config.validate_admin_token(env_admin.as_deref())?;

    let ca_seed = std::env::var("SEAL_CA_SEED")
        .map_err(|_| "SEAL_CA_SEED env var is required".to_owned())?;
    let authority = SealAuthority::from_seed_str(&ca_seed, &config.trust_domain)
        .map_err(|e| format!("CA init failed: {e}"))?;

    let data_dir = PathBuf::from(
        std::env::var("VIRTAX_DATA")
            .unwrap_or_else(|_| "/var/lib/virtax/services/host/seal-host/data".to_owned()),
    );
    let node = std::env::var("VIRTAX_NODE").unwrap_or_else(|_| "unknown-node".to_owned());
    let store = DataStore::open(data_dir, node.clone())?;
    let worker = WorkerClient::connect(flags.worker).await?;

    let identity_port = config.identity_port;
    let proxy_port = config.proxy_port;
    let admin_listen = config.admin_listen.clone();
    let state = Arc::new(HostAppState::new(
        config,
        node,
        authority,
        store,
        worker,
        admin_token,
    ));

    let running =
        start_host_servers(state, flags.listen, identity_port, proxy_port, admin_listen).await?;
    tracing::info!(
        identity = %running.identity_addr,
        proxy = %running.proxy_addr,
        admin = ?running.admin_addr,
        "seal-host listening"
    );

    tokio::signal::ctrl_c()
        .await
        .map_err(|e| format!("signal handler error: {e}"))?;
    drop(running);
    Ok(())
}
