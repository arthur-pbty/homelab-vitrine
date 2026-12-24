//! Page d'accueil du homelab, rendue depuis le contenu et l'état en direct.

mod legal;
mod mes_sites;
mod schema;
mod service;

use crate::contenu::{Categorie, Contenu, Service};
use crate::{Etat, Langue};
use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const SITE: &str = "https://homelab.arthurp.fr";

pub use legal::{confidentialite, mentions_legales, page_confidentialite, page_mentions_legales};
pub use service::page_service;

/// « 3 jours », « 5 heures », « moins d'une heure » (nombre et unité restent sur la même ligne).
pub fn duree(s: u64) -> String {
    duree_l(s, Langue::Fr)
}

pub fn duree_l(s: u64, l: Langue) -> String {
    match (s, l) {
        (s, Langue::Fr) if s >= 2 * 86400 => format!("{}\u{a0}jours", s / 86400),
        (s, Langue::En) if s >= 2 * 86400 => format!("{}\u{a0}days", s / 86400),
        (s, _) if s >= 86400 => l.t("1\u{a0}jour", "1\u{a0}day").into(),
        (s, Langue::Fr) if s >= 2 * 3600 => format!("{}\u{a0}heures", s / 3600),
        (s, Langue::En) if s >= 2 * 3600 => format!("{}\u{a0}hours", s / 3600),
        (s, _) if s >= 3600 => l.t("1\u{a0}heure", "1\u{a0}hour").into(),
        _ => l.t("moins d'une heure", "less than an hour").into(),
    }
}

/// Charge : « moins de 1 % » quand elle est presque nulle, sinon « 12,3 % ».
pub fn charge(pct: f64) -> String {
    charge_l(pct, Langue::Fr)
}

pub fn charge_l(pct: f64, l: Langue) -> String {
    if pct < 1.0 { l.t("moins de 1 %", "less than 1%").into() } else { pourcent_l(pct, l) }
}

/// Pourcentage à la française, une décimale : « 99,9 % » (en anglais : « 99.9% »).
pub fn pourcent(x: f64) -> String {
    pourcent_l(x, Langue::Fr)
}

pub fn pourcent_l(x: f64, l: Langue) -> String {
    match l {
        Langue::Fr => format!("{:.1} %", x).replace('.', ","),
        Langue::En => format!("{:.1}%", x),
    }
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

fn pastille(s: &Service, e: &Etat, l: Langue) -> Markup {
    let (classe, texte) = match etat_service(s, e) {
        EtatService::Allume(d) => ("allume", format!("{} {}", l.t("allumé depuis", "up for"), duree_l(d, l))),
        EtatService::Pause => ("pause", l.t("en pause", "paused").to_string()),
        EtatService::Absent => ("absent", l.t("pas encore installé", "not installed yet").to_string()),
        EtatService::Inconnu => ("inconnu", l.t("état inconnu", "status unknown").to_string()),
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
fn jsonld(titre: &str, description: &str, l: Langue) -> Markup {
    let v = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "url": format!("{SITE}{}/", l.prefixe()),
        "name": titre,
        "description": description,
        "inLanguage": l.t("fr-FR", "en-GB"),
        "author": {
            "@type": "Person",
            "name": "Arthur Puechberty",
            "url": l.site("https://portfolio.arthurp.fr"),
            "sameAs": ["https://github.com/arthur-pbty", "https://www.instagram.com/arthur.pbty", "https://links.arthurp.fr"]
        }
    });
    let s = serde_json::to_string(&v).expect("json").replace('<', "\\u003c");
    html! { script type="application/ld+json" { (PreEscaped(s)) } }
}

/// Chemin convenu de la page 404 : pas d'adresse officielle, pas d'indexation.
const INTROUVABLE: &str = "";

/// Les adresses d'une page dans les deux langues : (français, anglais).
pub fn alternes(chemin: &str) -> (String, String) {
    if let Some(slug) = chemin.strip_prefix("/en/services/").or_else(|| chemin.strip_prefix("/services/")) {
        return (format!("/services/{slug}"), format!("/en/services/{slug}"));
    }
    let (fr, en) = match chemin {
        "/" | "/en/" | INTROUVABLE => ("/", "/en/"),
        "/mentions-legales" | "/en/legal-notice" => ("/mentions-legales", "/en/legal-notice"),
        _ => ("/confidentialite", "/en/privacy"),
    };
    (fr.into(), en.into())
}

fn gabarit(l: Langue, titre: &str, description: &str, chemin: &str, corps: Markup) -> String {
    let (fr, en) = alternes(chemin);
    let accueil = l.t("/", "/en/");
    let doc = html! {
        (DOCTYPE)
        html lang=(l.code()) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                script async src="/_a/v.js" {}
                title { (titre) }
                meta name="description" content=(description);
                @if chemin == INTROUVABLE {
                    meta name="robots" content="noindex";
                } @else {
                    link rel="canonical" href={ (SITE) (chemin) };
                    link rel="alternate" hreflang="fr" href={ (SITE) (&fr) };
                    link rel="alternate" hreflang="en" href={ (SITE) (&en) };
                    link rel="alternate" hreflang="x-default" href={ (SITE) (&fr) };
                }
                meta property="og:title" content=(titre);
                meta property="og:description" content=(description);
                meta property="og:type" content="website";
                meta property="og:url" content={ (SITE) (chemin) };
                meta property="og:locale" content=(l.t("fr_FR", "en_GB"));
                meta property="og:locale:alternate" content=(l.t("en_GB", "fr_FR"));
                meta property="og:site_name" content=(l.t("Le homelab d'Arthur Puechberty", "Arthur Puechberty's homelab"));
                meta property="og:image" content={ (SITE) (crate::assets::url(l.t("og/card.jpg", "og/card-en.jpg"))) };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content=(l.t("Le homelab d'Arthur : Proxmox, Docker et Caddy, monté et maintenu seul", "Arthur's homelab: Proxmox, Docker and Caddy, built and run single-handedly"));
                meta name="twitter:card" content="summary_large_image";
                link rel="icon" href="/favicon.ico" sizes="any";
                @if chemin == accueil { (jsonld(titre, description, l)) }
                meta name="theme-color" content="#f8f7f2";
                link rel="preload" href=(crate::assets::url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(crate::assets::url("css/site.css"));
            }
            body {
                a.skip-link href="#contenu" { (l.t("Aller au contenu principal", "Skip to main content")) }
                header.topbar {
                    a.brand href=(l.site("https://portfolio.arthurp.fr")) { "Arthur " b { "Puechberty." } }
                    a.brand-outil href=(accueil) { "/ Homelab" }
                    nav aria-label=(l.t("Navigation principale", "Main navigation")) {
                        a href={ (accueil) "#schema" } { (l.t("Le schéma", "The diagram")) }
                        a href={ (accueil) "#materiel" } { (l.t("Matériel", "Hardware")) }
                        a href={ (accueil) "#services" } { "Services" }
                        a href={ (accueil) "#coulisses" } { (l.t("Coulisses", "Behind the scenes")) }
                    }
                    div.topbar-actions {
                        @match l {
                            Langue::Fr => a.lang-switch href=(&en) hreflang="en" lang="en" title="Read this page in English" { "EN" },
                            Langue::En => a.lang-switch href=(&fr) hreflang="fr" lang="fr" title="Lire cette page en français" { "FR" },
                        }
                        (mes_sites::bouton(l))
                    }
                }
                main.page-stack #contenu { (corps) }
                (mes_sites::mes_sites(SITE, l))
                footer.website-footer {
                    span { "© 2026 Arthur Puechberty" }
                    span { (l.t("État en direct lu dans Proxmox (lecture seule), rafraîchi chaque minute · aucune adresse ni version publiée · ", "Live status read from Proxmox (read-only), refreshed every minute · no address or version published · ")) a href="https://github.com/arthur-pbty/homelab-vitrine" { (l.t("code de ce site", "source code")) } }
                    span.liens-legaux { a href=(l.t("/mentions-legales", "/en/legal-notice")) { (l.t("Mentions légales", "Legal notice")) } " · " a href=(l.t("/confidentialite", "/en/privacy")) { (l.t("Confidentialité", "Privacy")) } }
                }
                @match l {
                    Langue::Fr => aside.lang-hint data-lang-hint="en" hidden lang="en" { p { "This page is also available in English." } a href=(&en) hreflang="en" { "Read in English" } button type="button" aria-label="Close" { "×" } },
                    Langue::En => aside.lang-hint data-lang-hint="fr" hidden lang="fr" { p { "Cette page existe aussi en français." } a href=(&fr) hreflang="fr" { "Lire en français" } button type="button" aria-label="Fermer" { "×" } },
                }
                script src=(crate::assets::url("js/direct.js")) {}
            }
        }
    };
    crate::langue::insecables(&doc.into_string())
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
    page_accueil(c, e, Langue::Fr)
}

pub fn page_accueil(c: &Contenu, e: &Etat, l: Langue) -> String {
    let n_services = c.services.len();
    let phrase = match l {
        Langue::Fr => format!("Un serveur chez moi qui fait tourner {n_services} services, du pare-feu à mes propres sites, monté, documenté et maintenu seul."),
        Langue::En => format!("A server at home running {n_services} services, from the firewall to my own sites, built, documented and maintained single-handedly."),
    };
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
                span.pastille.allume { (l.t("en direct", "live")) }
                " " b { (allumes) (l.t(" allumés sur ", " running out of ")) (installes) } (l.t(" · serveur allumé depuis ", " · server up for ")) (duree_l(n.depuis_s, l))
                (l.t(" · processeur à ", " · processor at ")) (charge_l(n.cpu * 100.0, l)) (l.t(" · mémoire à ", " · memory at ")) (pourcent_l(n.ram_utilisee as f64 / n.ram_totale.max(1) as f64 * 100.0, l))
            }
        } @else {
            p.direct data-direct="resume" { span.pastille.inconnu { (l.t("état en direct indisponible", "live status unavailable")) } (l.t(" Le contenu ci-dessous reste à jour.", " The content below is still up to date.")) }
        }
    };

    let corps = html! {
        section.sheet.cover #haut aria-labelledby="titre-couverture" {
            div.cover-left {
                div.cover-issue { span { "Homelab" } span.slash {} span { (l.t("Auto-hébergement · Proxmox", "Self-hosting · Proxmox")) } }
                div.cover-title {
                    h1 #titre-couverture { span { (l.t("Mon", "My")) } span { "homelab." } }
                    span.turn { (l.t("un serveur, fait maison.", "a home-made server.")) }
                }
                div.cover-desc {
                    span.star aria-hidden="true" { "✳" }
                    div { p { (phrase) } (ligne_direct) }
                }
            }
            div.cover-right {
                div.ecran aria-label=(l.t("Aperçu des services", "Services overview")) {
                    div.points aria-hidden="true" { i {} i {} i {} }
                    pre {
                        span.invite { "$" } " homelab --services\n"
                        @for s in c.services.iter().take(9) {
                            (format!("{:<20}", s.nom))
                            @match etat_service(s, e) {
                                EtatService::Allume(_) => span.ok { (l.t("allumé", "running")) },
                                EtatService::Pause => span.pause { (l.t("en pause", "paused")) },
                                EtatService::Absent => span.pause { (l.t("à installer", "to install")) },
                                EtatService::Inconnu => span { "…" },
                            }
                            "\n"
                        }
                        span.invite { "$" } (l.t(" … et ", " … and ")) (n_services.saturating_sub(9)) (l.t(" autres", " more"))
                    }
                }
                span.pastille-ronde aria-hidden="true" { b { (n_services) } span { "services" } }
            }
            div.page-meta { span { (l.t("Arthur Puechberty / mon homelab", "Arthur Puechberty / my homelab")) } span { (format!("01 — {total:02}")) } }
        }

        (feuille("chiffres", "fond-menthe", l.t("Le bilan", "The summary"), suivant(), total, l.t("en chiffres", "in numbers"), html! {
            div.title-row { h2.heading { (l.t("En chiffres", "In numbers")) span.point { "." } } p { (l.t("Ce qui tourne ", "What runs ")) span.serif { (l.t("chez moi, en ce moment.", "at my place, right now.")) } } }
            div.chiffres {
                (chiffre(&n_services.to_string(), l.t("services installés", "services installed"), Some(l.t("chacun dans sa machine virtuelle ou son conteneur", "each in its own virtual machine or container")), None))
                (chiffre(&c.sites.len().to_string(), l.t("sites codés par moi", "sites I wrote"), Some(l.t("en Rust, en ligne ici", "in Rust, online here")), None))
                @if noeud.is_some() {
                    (chiffre(&allumes.to_string(), l.t("allumés en ce moment", "running right now"), Some(l.t("lu dans Proxmox à l'instant", "just read from Proxmox")), Some("allumes")))
                }
                @for x in &c.chiffres { (chiffre(l.champ(&x.valeur, &x.valeur_en), l.champ(&x.libelle, &x.libelle_en), Some(l.champ(&x.detail, &x.detail_en)), None)) }
            }
        }))

        (feuille("quoi", "fond-papier", l.t("Pour tout le monde", "For everyone"), suivant(), total, l.t("c'est quoi", "what is it"), html! {
            div.title-row { h2.heading { (l.t("C'est quoi ?", "What is it?")) } p { (l.t("Un homelab, ", "A homelab, ")) span.serif { (l.t("en trois phrases.", "in three sentences.")) } } }
            div.lire {
                @match l {
                    Langue::Fr => {
                        p { "C'est un « laboratoire à la maison » : au lieu de confier mes photos, mes mots de passe, mes films ou mes sites à Google, Netflix ou un hébergeur, je les fais tourner sur mon propre serveur." }
                        p { "Je l'ai monté de A à Z : le matériel, le réseau, le pare-feu, la sécurité, chaque service, et les sites que j'ai codés. Tout est documenté pour pouvoir être réinstallé depuis zéro." }
                        p { "Pour comparer : c'est la même chose, en petit, que ce que font les équipes qui gèrent les serveurs d'une entreprise." }
                    }
                    Langue::En => {
                        p { "It is a “lab at home”: instead of handing my photos, passwords, films or websites to Google, Netflix or a hosting company, I run them on my own server." }
                        p { "I built it from A to Z: the hardware, the network, the firewall, the security, every service, and the sites I wrote. Everything is documented so it can be reinstalled from scratch." }
                        p { "For comparison: it is the same thing, on a small scale, as what the teams running a company's servers do." }
                    }
                }
            }
        }))

        (feuille("schema", "fond-brume", l.t("Le réseau", "The network"), suivant(), total, l.t("le schéma", "the diagram"), html! {
            div.title-row { h2.heading { (l.t("Le schéma", "The diagram")) span.point { "." } } p { (l.t("Le chemin d'une connexion, ", "The path of a connection, ")) span.serif { (l.t("d'Internet jusqu'au service.", "from the Internet to the service.")) } } }
            (schema::schema(n_services, l))
        }))

        (feuille("materiel", "fond-papier", l.t("Les machines", "The machines"), suivant(), total, l.t("le matériel", "the hardware"), html! {
            div.title-row { h2.heading { (l.t("Le matériel", "The hardware")) span.point { "." } } p { (l.t("Ce qu'il y a ", "What sits ")) span.serif { (l.t("dans le placard.", "in the cupboard.")) } } }
            div.machines {
                @for m in &c.machines {
                    article.machine {
                        h3 { (l.champ(&m.nom, &m.nom_en)) }
                        p { (l.champ(&m.role, &m.role_en)) }
                        ul { @for x in m.caracteristiques_en.as_ref().filter(|_| l == Langue::En).unwrap_or(&m.caracteristiques) { li { (x) } } }
                    }
                }
            }
        }))

        (feuille("services", "fond-papier", l.t("Ce qui tourne", "What runs"), suivant(), total, l.t("les services", "the services"), html! {
            div.title-row { h2.heading { (l.t("Les services", "The services")) span.point { "." } } p { (l.t("Chacun isolé des autres, ", "Each isolated from the others, ")) span.serif { (l.t("avec son état en direct.", "with its live status.")) } } }
            @for cat in Categorie::TOUTES {
                @let liste: Vec<&Service> = c.services.iter().filter(|s| s.categorie == cat).collect();
                @if !liste.is_empty() {
                    h3.categorie { (cat.libelle(l)) }
                    div.services {
                        @for s in liste {
                            article.service {
                                div.service-tete { h4 { a href=(service::adresse(s, l)) { (s.nom) } } (pastille(s, e, l)) }
                                p { (l.champ(&s.usage, &s.usage_en)) }
                                span.voir aria-hidden="true" { (l.t("Voir la page →", "See the page →")) }
                            }
                        }
                    }
                }
            }
        }))

        @if let Some(k) = surveillance {
            (feuille("surveillance", "fond-menthe", l.t("Toutes les minutes", "Every minute"), suivant(), total, l.t("surveillance", "monitoring"), html! {
                div.title-row { h2.heading { (l.t("Surveillance", "Monitoring")) span.point { "." } } p { (l.t("Vigie vérifie chaque service, ", "Vigie checks every service, ")) span.serif { (l.t("disponibilité sur 24 heures.", "uptime over 24 hours.")) } } }
                ul.sondes {
                    @for s in k.sondes.iter().filter(|s| crate::contenu::suspect(&s.nom).is_none()) {
                        li {
                            span.pastille.allume[s.en_ligne].pause[!s.en_ligne] { @if s.en_ligne { (l.t("en ligne", "online")) } @else { (l.t("hors ligne", "offline")) } }
                            " " b { (s.nom) }
                            @if let Some(d) = s.dispo_24h { " · " (pourcent_l(d * 100.0, l)) }
                        }
                    }
                }
            }))
        }

        (feuille("sites", "fond-jaune", l.t("Codés par moi", "Written by me"), suivant(), total, l.t("mes sites", "my sites"), html! {
            div.title-row { h2.heading { (l.t("Mes sites", "My sites")) span.point { "." } } p { (l.t("Hébergés ici, ", "Hosted here, ")) span.serif { (l.t("écrits en Rust.", "written in Rust.")) } } }
            div.sites {
                @for s in &c.sites {
                    article.site {
                        h3 { a href=(l.site(&s.url)) { (l.champ(&s.nom, &s.nom_en)) } }
                        p { (l.champ(&s.phrase, &s.phrase_en)) }
                        small { (s.techno) " · " a href=(s.depot) { (l.t("code source", "source code")) } }
                    }
                }
            }
        }))

        (feuille("coulisses", "fond-brume", l.t("Les choix techniques", "The technical choices"), suivant(), total, l.t("les coulisses", "behind the scenes"), html! {
            div.title-row { h2.heading { (l.t("Les coulisses", "Behind the scenes")) span.point { "." } } p { (l.t("Ce qui est en place, ", "What is in place, ")) span.serif { (l.t("et ce que ça apporte.", "and what it brings.")) } } }
            div.coulisses {
                @for x in &c.coulisses {
                    article.coulisse {
                        h3 { (l.champ(&x.titre, &x.titre_en)) }
                        p { (l.champ(&x.quoi, &x.quoi_en)) }
                        p.apport { b { (l.t("Ce que ça apporte : ", "What it brings: ")) } (l.champ(&x.apport, &x.apport_en)) }
                    }
                }
            }
        }))
    };
    gabarit(l, l.t("Le homelab d'Arthur Puechberty", "Arthur Puechberty's homelab"), &phrase, l.t("/", "/en/"), corps)
}

/// Page 404, habillée comme le reste du site.
pub fn introuvable(l: Langue) -> String {
    gabarit(
        l,
        l.t("Page introuvable — Le homelab d'Arthur Puechberty", "Page not found — Arthur Puechberty's homelab"),
        l.t("Cette page n'existe pas, ou son adresse a changé.", "This page does not exist, or its address has changed."),
        INTROUVABLE,
        html! {
            section.sheet.fond-papier.message {
                h1 { (l.t("Page introuvable", "Page not found")) }
                p { (l.t("Cette page n'existe pas, ou son adresse a changé.", "This page does not exist, or its address has changed.")) }
                p { a href=(l.t("/", "/en/")) { (l.t("Retour à l'accueil", "Back to home")) } }
            }
        },
    )
}
