use seal_guest::service::{serve_guest_unix, SealGuestService};
use std::path::PathBuf;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "seal_guest=info".into()),
        )
        .init();

    let socket = match std::env::args().skip(1).next_back() {
        Some(arg) if !arg.starts_with('-') => PathBuf::from(arg),
        _ => {
            tracing::error!("virtax-init must pass the guest Unix socket path as the final argument");
            std::process::exit(1);
        }
    };

    let service = SealGuestService::new();
    match serve_guest_unix(socket.clone(), service).await {
        Ok(handle) => {
            tracing::info!(socket = %socket.display(), "seal-guest listening");
            let _ = handle.await;
        }
        Err(err) => {
            tracing::error!("{err}");
            std::process::exit(1);
        }
    }
}
