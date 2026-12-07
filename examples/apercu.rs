//! Aperçu local avec l'état des fixtures : `cargo run --example apercu [adresse]`.
use homelab::contenu::Kind;
use homelab::{app, kuma, proxmox, AppState, Etat};

fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[tokio::main]
async fn main() {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:8097".into());
    let mut invites = proxmox::parse_invites(&fx("pve_qemu.json"), Kind::Vm).unwrap();
    invites.extend(proxmox::parse_invites(&fx("pve_lxc.json"), Kind::Lxc).unwrap());
    let st = AppState::default();
    *st.etat.write().await = Etat {
        disponible: std::env::var("SANS_DIRECT").is_err(),
        noeud: Some(proxmox::parse_status(&fx("pve_status.json")).unwrap()),
        invites,
        kuma: std::env::var("AVEC_KUMA").is_ok().then(|| kuma::parse(&fx("kuma_page.json"), &fx("kuma_heartbeat.json")).unwrap()),
        mis_a_jour: Some(chrono::Utc::now()),
    };
    let l = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("aperçu sur http://{addr}");
    axum::serve(l, app(st)).await.unwrap();
}
