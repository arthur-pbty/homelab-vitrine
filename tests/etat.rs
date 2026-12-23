use axum::{body::Body, http::Request};
use homelab::collecte::{publiable, Config};
use homelab::contenu::{contenu, suspect, Kind};
use homelab::kuma::parse as kuma;
use homelab::proxmox::{parse_invites, parse_status, Invite};
use homelab::{app, AppState, Etat};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

pub fn etat_fixtures() -> Etat {
    let mut invites = parse_invites(&fx("pve_qemu.json"), Kind::Vm).unwrap();
    invites.extend(parse_invites(&fx("pve_lxc.json"), Kind::Lxc).unwrap());
    Etat {
        disponible: true,
        noeud: Some(parse_status(&fx("pve_status.json")).unwrap()),
        invites,
        kuma: Some(kuma(&fx("kuma_page.json"), &fx("kuma_heartbeat.json")).unwrap()),
        mis_a_jour: Some(chrono::Utc::now()),
    }
}

async fn etat_json(etat: Etat) -> (u16, String, serde_json::Value) {
    let st = AppState::default();
    *st.etat.write().await = etat;
    let r = app(st).oneshot(Request::get("/etat.json").body(Body::empty()).unwrap()).await.unwrap();
    let code = r.status().as_u16();
    let cache = r.headers()["cache-control"].to_str().unwrap().to_string();
    let corps = r.into_body().collect().await.unwrap().to_bytes();
    (code, cache, serde_json::from_slice(&corps).unwrap())
}

#[tokio::test]
async fn indisponible_par_defaut() {
    let (code, cache, v) = etat_json(Etat::default()).await;
    assert_eq!(code, 200);
    assert_eq!(cache, "no-store");
    assert_eq!(v, serde_json::json!({"disponible": false}));
}

#[tokio::test]
async fn etat_depuis_les_fixtures() {
    let (_, _, v) = etat_json(etat_fixtures()).await;
    assert_eq!(v["disponible"], true);
    assert_eq!(v["installes"], 21);
    assert_eq!(v["allumes"], 10);
    assert_eq!(v["services"]["100"]["allume"], true);
    assert_eq!(v["services"]["406"]["allume"], false);
    assert!(v["cpu_pct"].as_f64().is_some() && v["ram_pct"].as_f64().is_some());
}

#[test]
fn invite_inconnu_compte_mais_jamais_nomme() {
    let mut e = etat_fixtures();
    e.invites.push(Invite { vmid: 999, allume: true, depuis_s: 60, kind: Kind::Lxc });
    let v = publiable(&e, &contenu().unwrap());
    assert_eq!(v["installes"], 22);
    assert_eq!(v["allumes"], 11);
    assert!(v["services"].get("999").is_none());
}

#[test]
fn rien_de_sensible() {
    let v = publiable(&etat_fixtures(), &contenu().unwrap());
    assert_eq!(suspect(&v.to_string()), None, "{v}");
}

#[test]
fn configuration() {
    let vide = Config::depuis(|_| None);
    assert!(vide.proxmox.is_none());
    let c = Config::depuis(|k| match k {
        "PVE_URL" => Some("https://proxmox.exemple:9443".into()),
        "PVE_TOKEN" => Some("vitrine@pve!vitrine=secret".into()),
        "PVE_FINGERPRINT" => Some("AB".repeat(32)),
        _ => None,
    });
    let p = c.proxmox.expect("Proxmox configuré");
    assert_eq!(p.url, "https://proxmox.exemple:9443");
    assert_eq!(p.node, "pve0");
    assert_eq!(c.kuma_url, "https://uptimekuma.arthurp.fr");
    assert!(!format!("{p:?}").contains("secret"), "le jeton ne doit pas apparaître dans Debug");
    assert!(Config::depuis(|k| (k == "PVE_TOKEN").then(|| "x".to_string())).proxmox.is_none(), "sans empreinte, pas de Proxmox");
    assert!(Config::depuis(|k| (k != "PVE_URL").then(|| "AB".repeat(32))).proxmox.is_none(), "sans adresse, pas de Proxmox");
}
