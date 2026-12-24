use axum::{body::Body, http::Request};
use homelab::contenu::{contenu, suspect, Kind};
use homelab::kuma::parse as kuma;
use homelab::pages::{accueil, page_accueil};
use homelab::proxmox::{parse_invites, parse_status};
use homelab::{app, AppState, Etat, Langue};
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
    assert!(h.contains("fait tourner 26 services"), "phrase d'accroche calculée");
    assert!(h.contains("10 allumés sur 21"));
    assert!(h.contains("en pause"), "services éteints présentés comme en pause");
    assert!(h.contains("24 Go"), "mémoire du serveur");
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
    assert!(h.contains("fait tourner 26 services"));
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
    assert!(h.contains("processeur à moins de 1\u{a0}%"), "la fixture a une charge nulle");
    assert!(!h.contains("0,0\u{a0}%"));
}

/// URL du bloc « Mes sites » dans l'ordre, le site courant remplacé par « COURANT ».
fn mes_sites(html: &str) -> Vec<String> {
    let debut = html.find(r#"id="mes-sites""#).expect("bloc « Mes sites » absent");
    let fin = debut + html[debut..].find("</section>").unwrap();
    let bloc = &html[debut..fin];
    let mut vus = Vec::new();
    for (i, _) in bloc.char_indices() {
        let r = &bloc[i..];
        if let Some(u) = r.strip_prefix(r#"href=""#) {
            vus.push(u[..u.find('"').unwrap()].trim_end_matches('/').to_string());
        } else if r.starts_with(r#"aria-current="page""#) {
            vus.push("COURANT".into());
        }
    }
    vus
}

#[test]
fn mes_sites_complet() {
    let page = accueil(&contenu().unwrap(), &etat(false));
    assert_eq!(
        mes_sites(&page),
        ["https://arthurp.fr", "https://portfolio.arthurp.fr", "https://regates.arthurp.fr", "https://sailstats.arthurp.fr", "https://devstats.arthurp.fr", "COURANT", "https://links.arthurp.fr", "https://contact.arthurp.fr", "https://clock.arthurp.fr", "https://gant.arthurp.fr", "https://plugins.arthurp.fr"]
    );
    assert!(page.contains(r##"href="#mes-sites""##), "bouton « Tous mes sites » absent");
    assert!(page.contains(r#"class="brand""#) && page.contains("Puechberty."), "logo du portfolio absent");
    let css = std::fs::read_to_string(format!("{}/assets/css/site.css", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(!css.contains("prefers-color-scheme"), "thème sombre encore présent");
}

#[test]
fn accueil_en_anglais() {
    let page = page_accueil(&contenu().unwrap(), &etat(true), Langue::En);
    assert!(page.contains(r#"<html lang="en">"#));
    assert!(page.contains(r#"<link rel="canonical" href="https://homelab.arthurp.fr/en/">"#));
    assert!(page.contains(r#"hreflang="fr" href="https://homelab.arthurp.fr/""#), "alternative française absente");
    assert!(page.contains(r#"href="/" hreflang="fr""#), "bouton FR absent");
    assert!(page.contains("og/card-en.jpg"), "image anglaise absente");
    assert_eq!(
        mes_sites(&page),
        ["https://arthurp.fr/en", "https://portfolio.arthurp.fr/en", "https://regates.arthurp.fr/en", "https://sailstats.arthurp.fr/en", "https://devstats.arthurp.fr/en", "COURANT", "https://links.arthurp.fr/en", "https://contact.arthurp.fr/en", "https://clock.arthurp.fr/en", "https://gant.arthurp.fr/en", "https://plugins.arthurp.fr/en"]
    );
    for mot in ["allumé", "en pause", "Les services", "Mentions légales", "Ce que ça apporte", "Le matériel", "processeur à"] {
        assert!(!page.contains(mot), "« {mot} » encore en français dans la page anglaise");
    }
    assert!(page.contains("Behind the scenes") && page.contains("Network and security"));
}

#[test]
fn accueil_francais_propose_l_anglais() {
    let page = accueil(&contenu().unwrap(), &etat(false));
    assert!(page.contains(r#"href="/en/" hreflang="en""#), "bouton EN absent");
    assert!(page.contains(r#"hreflang="en" href="https://homelab.arthurp.fr/en/""#));
    assert!(page.contains(r#"data-lang-hint="en""#), "bandeau absent");
}

/// Le schéma existe en deux versions (dessin sur grand écran, de haut en bas sur téléphone) qui disent la même chose.
#[test]
fn schema_dans_les_deux_sens() {
    for (langue, noms) in [
        (Langue::Fr, ["Internet", "La box", "Pare-feu", "Annuaire (DNS)", "Porte d'entrée", "Services", "NAS"]),
        (Langue::En, ["Internet", "The ISP router", "Firewall", "Directory (DNS)", "Front door", "Services", "NAS"]),
    ] {
        let html = page_accueil(&contenu().unwrap(), &etat(false), langue);
        let figure = html.split_once("<figure class=\"schema\">").unwrap().1.split_once("</figure>").unwrap().0;
        let (dessin, haut) = figure.split_once("<div class=\"schema-haut\">").unwrap();
        for nom in noms {
            assert!(dessin.contains(&format!(">{nom}</text>")), "{nom} manque dans le dessin");
            assert!(haut.contains(&format!("<b>{nom}</b>")), "{nom} manque dans la version de haut en bas");
        }
    }
}

#[test]
fn chaque_service_a_sa_page_dans_les_deux_langues() {
    let c = homelab::contenu::contenu().unwrap();
    let e = Etat::default();
    let (accueil_fr, accueil_en) = (homelab::pages::accueil(&c, &e), homelab::pages::page_accueil(&c, &e, Langue::En));
    assert_eq!(c.services.len(), 26);
    for s in &c.services {
        let fr = homelab::pages::page_service(&c, &e, &s.slug, Langue::Fr).unwrap();
        let en = homelab::pages::page_service(&c, &e, &s.slug, Langue::En).unwrap();
        for titre in ["À quoi ça sert", "Comment ça marche", "Chez moi", "En images", "Pour aller plus loin"] {
            assert!(fr.contains(&format!("<h2>{titre}</h2>")), "{} : {titre}", s.nom);
        }
        for titre in ["What it is for", "How it works", "At my place", "In pictures", "Going further"] {
            assert!(en.contains(&format!("<h2>{titre}</h2>")), "{} : {titre}", s.nom);
        }
        let (lien_fr, lien_en) = (format!("/services/{}", s.slug), format!("/en/services/{}", s.slug));
        assert!(accueil_fr.contains(&format!("href=\"{lien_fr}\"")), "carte de {}", s.nom);
        assert!(accueil_en.contains(&format!("href=\"{lien_en}\"")), "carte anglaise de {}", s.nom);
        // Chaque version renvoie à l'autre.
        assert!(fr.contains(&lien_en) && en.contains(&format!("\"{lien_fr}\"")), "changement de langue de {}", s.nom);
        assert!(fr.contains(&format!("https://homelab.arthurp.fr{lien_fr}")), "adresse canonique de {}", s.nom);
        assert!(!fr.contains("style=") && !en.contains("style="), "la CSP refuse le style en ligne");
    }
    assert!(homelab::pages::page_service(&c, &e, "inconnu", Langue::Fr).is_none());
}
