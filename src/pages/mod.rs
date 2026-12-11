//! Page d'accueil du homelab, rendue depuis le contenu et l'état en direct.

mod legal;
mod mes_sites;
mod schema;

use crate::contenu::{Categorie, Contenu, Service};
use crate::Etat;
use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const SITE: &str = "https://homelab.arthurp.fr";

pub use legal::{confidentialite, mentions_legales};

/// « 3 j », « 5 h », « moins d'une heure ».
pub fn duree(s: u64) -> String {
    match s {
        s if s >= 2 * 86400 => format!("{} jours", s / 86400),
        s if s >= 86400 => "1 jour".into(),
        s if s >= 2 * 3600 => format!("{} heures", s / 3600),
        s if s >= 3600 => "1 heure".into(),
        _ => "moins d'une heure".into(),
    }
}

/// Charge : « moins de 1 % » quand elle est presque nulle, sinon « 12,3 % ».
pub fn charge(pct: f64) -> String {
    if pct < 1.0 { "moins de 1 %".into() } else { pourcent(pct) }
}

/// Pourcentage à la française, une décimale : « 99,9 % ».
pub fn pourcent(x: f64) -> String {
    format!("{:.1} %", x).replace('.', ",")
}

enum EtatService {
    Allume(u64),
    Pause,
    Absent,
    Inconnu,
}

fn etat_service(s: &Service, e: &Etat) -> EtatService {
    if !e.disponible {
        return EtatService::Inconnu;
    }
    match e.invites.iter().find(|i| i.vmid == s.vmid) {
        Some(i) if i.allume => EtatService::Allume(i.depuis_s),
        Some(_) => EtatService::Pause,
        None => EtatService::Absent,
    }
}

fn pastille(s: &Service, e: &Etat) -> Markup {
    let (classe, texte) = match etat_service(s, e) {
        EtatService::Allume(d) => ("allume", format!("allumé depuis {}", duree(d))),
        EtatService::Pause => ("pause", "en pause".to_string()),
        EtatService::Absent => ("absent", "pas encore installé".to_string()),
        EtatService::Inconnu => ("inconnu", "état inconnu".to_string()),
    };
    html! { span.pastille.(classe) data-vmid=(s.vmid) { (texte) } }
}

/// Une feuille façon portfolio : marque « A/P — 0N » en haut, ligne de pied en bas.
fn feuille(id: &str, fond: &str, kicker: &str, numero: usize, total: usize, pied: &str, contenu: Markup) -> Markup {
    html! {
        section.sheet.(fond) id=(id) {
            div.section-top { span.kicker { (kicker) } span.index-mark { "A/P — " (format!("{numero:02}")) } }
            (contenu)
            div.page-meta { span { "Homelab / " (pied) } span { (format!("{numero:02} — {total:02}")) } }
        }
    }
}

/// Données structurées schema.org (JSON-LD) de la page.
fn jsonld(titre: &str, description: &str) -> Markup {
    let v = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "url": format!("{SITE}/"),
        "name": titre,
        "description": description,
        "inLanguage": "fr-FR",
        "author": {
            "@type": "Person",
            "name": "Arthur Puechberty",
            "url": "https://portfolio.arthurp.fr",
            "sameAs": ["https://github.com/arthur-pbty", "https://www.instagram.com/arthur.pbty", "https://links.arthurp.fr"]
        }
    });
    let s = serde_json::to_string(&v).expect("json").replace('<', "\\u003c");
    html! { script type="application/ld+json" { (PreEscaped(s)) } }
}

fn gabarit(titre: &str, description: &str, chemin: &str, corps: Markup) -> String {
    html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (titre) }
                meta name="description" content=(description);
                link rel="canonical" href={ (SITE) (chemin) };
                meta property="og:title" content=(titre);
                meta property="og:description" content=(description);
                meta property="og:type" content="website";
                meta property="og:url" content={ (SITE) (chemin) };
                meta property="og:locale" content="fr_FR";
                meta property="og:site_name" content="Le homelab d'Arthur Puechberty";
                meta property="og:image" content={ (SITE) (crate::assets::url("og/card.jpg")) };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content="Le homelab d'Arthur : Proxmox, Docker et Caddy, monté et maintenu seul";
                meta name="twitter:card" content="summary_large_image";
                link rel="icon" href="/favicon.ico" sizes="any";
                @if chemin == "/" { (jsonld(titre, description)) }
                meta name="theme-color" content="#f8f7f2";
                link rel="preload" href=(crate::assets::url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(crate::assets::url("css/site.css"));
            }
            body {
                header.topbar {
                    a.brand href="https://portfolio.arthurp.fr" { "Arthur " b { "Puechberty." } }
                    a.brand-outil href="/" { "/ Homelab" }
                    nav aria-label="Navigation principale" {
                        a href="/#schema" { "Le schéma" }
                        a href="/#materiel" { "Matériel" }
                        a href="/#services" { "Services" }
                        a href="/#coulisses" { "Coulisses" }
                    }
                    (mes_sites::bouton())
                }
                main.page-stack #contenu { (corps) }
                (mes_sites::mes_sites(SITE))
                footer.website-footer {
                    span { "© 2026 Arthur Puechberty" }
                    span { "État en direct lu dans Proxmox (lecture seule), rafraîchi chaque minute · aucune adresse ni version publiée · " a href="https://github.com/arthur-pbty/homelab-vitrine" { "code de ce site" } }
                    span.liens-legaux { a href="/mentions-legales" { "Mentions légales" } " · " a href="/confidentialite" { "Confidentialité" } }
                }
                script src=(crate::assets::url("js/direct.js")) {}
            }
        }
    }
    .into_string()
}

fn chiffre(valeur: &str, libelle: &str, detail: Option<&str>, direct: Option<&str>) -> Markup {
    html! {
        div.chiffre {
            b data-direct=[direct] { (valeur) }
            span { (libelle) }
            @if let Some(d) = detail { small { (d) } }
        }
    }
}

pub fn accueil(c: &Contenu, e: &Etat) -> String {
    let n_services = c.services.len();
    let phrase = format!("Un serveur chez moi qui fait tourner {n_services} services, du pare-feu à mes propres sites, monté, documenté et maintenu seul.");
    let noeud = e.noeud.as_ref().filter(|_| e.disponible);
    let allumes = e.invites.iter().filter(|i| i.allume).count();
    let installes = e.invites.len();

    let surveillance = e.kuma.as_ref().filter(|k| !k.sondes.is_empty());
    let total = 8 + usize::from(surveillance.is_some());
    let mut n = 1;
    let mut suivant = || { n += 1; n };
    let ligne_direct = html! {
        @if let Some(n) = noeud {
            p.direct data-direct="resume" {
                span.pastille.allume { "en direct" }
                " " b { (allumes) " allumés sur " (installes) } " · serveur allumé depuis " (duree(n.depuis_s))
                " · processeur à " (charge(n.cpu * 100.0)) " · mémoire à " (pourcent(n.ram_utilisee as f64 / n.ram_totale.max(1) as f64 * 100.0))
            }
        } @else {
            p.direct data-direct="resume" { span.pastille.inconnu { "état en direct indisponible" } " Le contenu ci-dessous reste à jour." }
        }
    };

    let corps = html! {
        section.sheet.cover #haut aria-labelledby="titre-couverture" {
            div.cover-left {
                div.cover-issue { span { "Homelab" } span.slash {} span { "Auto-hébergement · Proxmox" } }
                div.cover-title {
                    h1 #titre-couverture { span { "Mon" } span { "homelab." } }
                    span.turn { "un serveur, fait maison." }
                }
                div.cover-desc {
                    span.star aria-hidden="true" { "✳" }
                    div { p { (phrase) } (ligne_direct) }
                }
            }
            div.cover-right {
                div.ecran aria-label="Aperçu des services" {
                    div.points aria-hidden="true" { i {} i {} i {} }
                    pre {
                        span.invite { "$" } " homelab --services\n"
                        @for s in c.services.iter().take(9) {
                            (format!("{:<20}", s.nom))
                            @match etat_service(s, e) {
                                EtatService::Allume(_) => span.ok { "allumé" },
                                EtatService::Pause => span.pause { "en pause" },
                                EtatService::Absent => span.pause { "à installer" },
                                EtatService::Inconnu => span { "…" },
                            }
                            "\n"
                        }
                        span.invite { "$" } " … et " (n_services.saturating_sub(9)) " autres"
                    }
                }
                span.pastille-ronde aria-hidden="true" { b { (n_services) } span { "services" } }
            }
            div.page-meta { span { "Arthur Puechberty / mon homelab" } span { (format!("01 — {total:02}")) } }
        }

        (feuille("chiffres", "fond-menthe", "Le bilan", suivant(), total, "en chiffres", html! {
            div.title-row { h2.heading { "En chiffres" span.point { "." } } p { "Ce qui tourne " span.serif { "chez moi, en ce moment." } } }
            div.chiffres {
                (chiffre(&n_services.to_string(), "services installés", Some("chacun dans sa machine virtuelle ou son conteneur"), None))
                (chiffre(&c.sites.len().to_string(), "sites codés par moi", Some("en Rust, en ligne ici"), None))
                @if noeud.is_some() {
                    (chiffre(&allumes.to_string(), "allumés en ce moment", Some("lu dans Proxmox à l'instant"), Some("allumes")))
                }
                @for x in &c.chiffres { (chiffre(&x.valeur, &x.libelle, Some(&x.detail), None)) }
            }
        }))

        (feuille("quoi", "fond-papier", "Pour tout le monde", suivant(), total, "c'est quoi", html! {
            div.title-row { h2.heading { "C'est quoi ?" } p { "Un homelab, " span.serif { "en trois phrases." } } }
            div.lire {
                p { "C'est un « laboratoire à la maison » : au lieu de confier mes photos, mes mots de passe, mes films ou mes sites à Google, Netflix ou un hébergeur, je les fais tourner sur mon propre serveur." }
                p { "Je l'ai monté de A à Z : le matériel, le réseau, le pare-feu, la sécurité, chaque service, et les sites que j'ai codés. Tout est documenté pour pouvoir être réinstallé depuis zéro." }
                p { "Pour comparer : c'est la même chose, en petit, que ce que font les équipes qui gèrent les serveurs d'une entreprise." }
            }
        }))

        (feuille("schema", "fond-brume", "Le réseau", suivant(), total, "le schéma", html! {
            div.title-row { h2.heading { "Le schéma" span.point { "." } } p { "Le chemin d'une connexion, " span.serif { "d'Internet jusqu'au service." } } }
            (schema::schema(n_services))
        }))

        (feuille("materiel", "fond-papier", "Les machines", suivant(), total, "le matériel", html! {
            div.title-row { h2.heading { "Le matériel" span.point { "." } } p { "Ce qu'il y a " span.serif { "dans le placard." } } }
            div.machines {
                @for m in &c.machines {
                    article.machine {
                        h3 { (m.nom) }
                        p { (m.role) }
                        ul { @for x in &m.caracteristiques { li { (x) } } }
                    }
                }
            }
        }))

        (feuille("services", "fond-papier", "Ce qui tourne", suivant(), total, "les services", html! {
            div.title-row { h2.heading { "Les services" span.point { "." } } p { "Chacun isolé des autres, " span.serif { "avec son état en direct." } } }
            p.discret { "Les services « en pause » attendent la seconde barrette de mémoire (16 → 32 Go) : en attendant, le serveur n'en fait tourner qu'une partie." }
            @for cat in Categorie::TOUTES {
                @let liste: Vec<&Service> = c.services.iter().filter(|s| s.categorie == cat).collect();
                @if !liste.is_empty() {
                    h3.categorie { (cat.libelle()) }
                    div.services {
                        @for s in liste {
                            article.service {
                                div.service-tete { h4 { (s.nom) } (pastille(s, e)) }
                                p { (s.usage) }
                            }
                        }
                    }
                }
            }
        }))

        @if let Some(k) = surveillance {
            (feuille("surveillance", "fond-menthe", "Toutes les minutes", suivant(), total, "surveillance", html! {
                div.title-row { h2.heading { "Surveillance" span.point { "." } } p { "Uptime Kuma vérifie chaque service, " span.serif { "disponibilité sur 24 heures." } } }
                ul.sondes {
                    @for s in k.sondes.iter().filter(|s| crate::contenu::suspect(&s.nom).is_none()) {
                        li {
                            span.pastille.allume[s.en_ligne].pause[!s.en_ligne] { @if s.en_ligne { "en ligne" } @else { "hors ligne" } }
                            " " b { (s.nom) }
                            @if let Some(d) = s.dispo_24h { " · " (pourcent(d * 100.0)) }
                        }
                    }
                }
            }))
        }

        (feuille("sites", "fond-jaune", "Codés par moi", suivant(), total, "mes sites", html! {
            div.title-row { h2.heading { "Mes sites" span.point { "." } } p { "Hébergés ici, " span.serif { "écrits en Rust." } } }
            div.sites {
                @for s in &c.sites {
                    article.site {
                        h3 { a href=(s.url) { (s.nom) } }
                        p { (s.phrase) }
                        small { (s.techno) " · " a href=(s.depot) { "code source" } }
                    }
                }
            }
        }))

        (feuille("coulisses", "fond-brume", "Les choix techniques", suivant(), total, "les coulisses", html! {
            div.title-row { h2.heading { "Les coulisses" span.point { "." } } p { "Ce qui est en place, " span.serif { "et ce que ça apporte." } } }
            div.coulisses {
                @for x in &c.coulisses {
                    article.coulisse {
                        h3 { (x.titre) }
                        p { (x.quoi) }
                        p.apport { b { "Ce que ça apporte : " } (x.apport) }
                    }
                }
            }
        }))
    };
    gabarit("Le homelab d'Arthur Puechberty", &phrase, "/", corps)
}
