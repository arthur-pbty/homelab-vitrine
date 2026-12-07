use homelab::{app, collecte, AppState};
use std::{env, net::SocketAddr};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let state = AppState::default();
    if env::var("COLLECTE").as_deref() != Ok("0") {
        let config = collecte::Config::depuis_env();
        println!("Proxmox {}", if config.proxmox.is_some() { "configuré" } else { "non configuré (PVE_TOKEN ou PVE_FINGERPRINT absent)" });
        tokio::spawn(collecte::boucle(state.clone(), config));
    }
    let addr: SocketAddr = bind.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("homelab prêt sur http://{addr}");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
