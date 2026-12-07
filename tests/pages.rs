use axum::{body::Body, http::Request};
use homelab::contenu::{contenu, suspect, Kind};
use homelab::kuma::parse as kuma;
use homelab::pages::accueil;
use homelab::proxmox::{parse_invites, parse_status};
use homelab::{app, AppState, Etat};
use tower::ServiceExt;

fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn etat(avec_kuma: bool) -> Etat {
    let mut invites = parse_invites(&fx("pve_qemu.json"), Kind::Vm).unwrap();
    invites.extend(parse_invites(&fx("pve_lxc.json"), Kind::Lxc).unwrap());
    Etat {
        disponible: true,
        noeud: Some(parse_status(&fx("pve_status.json")).unwrap()),
        invites,
        kuma: avec_kuma.then(|| kuma(&fx("kuma_page.json"), &fx("kuma_heartbeat.json")).unwrap()),
        mis_a_jour: Some(chrono::Utc::now()),
    }
}

#[test]
fn accueil_en_direct() {
    let c = contenu().unwrap();
    let h = accueil(&c, &etat(false));
    assert!(h.contains("fait tourner 20 services"), "phrase d'accroche calculée");
    assert!(h.contains("10 allumés sur 20"));
    assert!(h.contains("en pause"), "services éteints présentés comme en pause");
    assert!(h.contains("32 Go"), "raison de la pause");
    for s in &c.sites {
        assert!(h.contains(&s.url), "{} manquant", s.url);
    }
    assert!(!h.contains("id=\"surveillance\""), "section Uptime Kuma absente sans Kuma");
    assert!(h.contains("/assets/css/site.css?v="));
    assert!(h.contains("/assets/js/direct.js?v="));
    assert_eq!(suspect(&h), None);
}

#[test]
fn accueil_avec_kuma() {
    let h = accueil(&contenu().unwrap(), &etat(true));
    assert!(h.contains("id=\"surveillance\""));
    assert!(h.contains("99,9"), "disponibilité en pourcentage français");
    assert_eq!(suspect(&h), None);
}

#[test]
fn accueil_sans_direct() {
    let h = accueil(&contenu().unwrap(), &Etat::default());
    assert!(h.contains("état en direct indisponible"));
    assert!(!h.contains("allumés sur"));
    assert!(h.contains("fait tourner 20 services"));
    assert_eq!(suspect(&h), None);
}

#[test]
fn service_pas_encore_installe() {
    let mut e = etat(false);
    e.invites.retain(|i| i.vmid != 308);
    let h = accueil(&contenu().unwrap(), &e);
    assert!(h.contains("pas encore installé"));
}

#[tokio::test]
async fn route_accueil() {
    let r = app(AppState::default()).oneshot(Request::get("/").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["cache-control"], "public, max-age=60");
}

#[test]
fn processeur_presque_au_repos() {
    let h = accueil(&contenu().unwrap(), &etat(false));
    assert!(h.contains("processeur à moins de 1 %"), "la fixture a une charge nulle");
    assert!(!h.contains("0,0 %"));
}
