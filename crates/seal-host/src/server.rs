use crate::admin_api::admin_router;
use crate::identity_api::identity_router;
use crate::proxy_api::proxy_router;
use crate::state::HostAppState;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub struct RunningHostServers {
    pub identity_addr: SocketAddr,
    pub proxy_addr: SocketAddr,
    pub admin_addr: Option<SocketAddr>,
    handles: Vec<JoinHandle<()>>,
}

impl Drop for RunningHostServers {
    fn drop(&mut self) {
        for h in &self.handles {
            h.abort();
        }
    }
}

pub async fn start_host_servers(
    state: Arc<HostAppState>,
    listen_ip: IpAddr,
    identity_port: u16,
    proxy_port: u16,
    admin_listen: Option<String>,
) -> Result<RunningHostServers, String> {
    let mut handles = Vec::new();

    let id_listener = TcpListener::bind((listen_ip, identity_port))
        .await
        .map_err(|e| format!("bind identity {listen_ip}:{identity_port}: {e}"))?;
    let identity_addr = id_listener.local_addr().map_err(|e| e.to_string())?;
    let id_router = identity_router(Arc::clone(&state));
    handles.push(tokio::spawn(async move {
        let _ = axum::serve(
            id_listener,
            id_router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await;
    }));

    let px_listener = TcpListener::bind((listen_ip, proxy_port))
        .await
        .map_err(|e| format!("bind proxy {listen_ip}:{proxy_port}: {e}"))?;
    let proxy_addr = px_listener.local_addr().map_err(|e| e.to_string())?;
    let px_router = proxy_router(Arc::clone(&state));
    handles.push(tokio::spawn(async move {
        let _ = axum::serve(
            px_listener,
            px_router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await;
    }));

    let admin_addr = match admin_listen.filter(|s| !s.trim().is_empty()) {
        Some(bind_str) => {
            let ad_listener = TcpListener::bind(&bind_str)
                .await
                .map_err(|e| format!("bind admin {bind_str}: {e}"))?;
            let bound = ad_listener.local_addr().map_err(|e| e.to_string())?;
            let ad_router = admin_router(Arc::clone(&state));
            handles.push(tokio::spawn(async move {
                let _ = axum::serve(ad_listener, ad_router).await;
            }));
            Some(bound)
        }
        None => None,
    };

    Ok(RunningHostServers {
        identity_addr,
        proxy_addr,
        admin_addr,
        handles,
    })
}
