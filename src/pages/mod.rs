//! Page d'accueil du homelab, rendue depuis le contenu et l'état en direct.

mod schema;

use crate::contenu::{Categorie, Contenu, Service};
use crate::Etat;
use maud::{html, Markup, DOCTYPE};

const SITE: &str = "https://homelab.arthurp.fr";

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

fn gabarit(titre: &str, description: &str, corps: Markup) -> String {
    html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (titre) }
                meta name="description" content=(description);
                link rel="canonical" href={ (SITE) "/" };
                meta property="og:title" content=(titre);
                meta property="og:description" content=(description);
                meta property="og:type" content="website";
                meta name="theme-color" content="#f9f6ee" media="(prefers-color-scheme: light)";
                meta name="theme-color" content="#151a1f" media="(prefers-color-scheme: dark)";
                link rel="preload" href=(crate::assets::url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(crate::assets::url("css/site.css"));
            }
            body {
                header.entete {
                    a.marque href="/" { "Arthur Puechberty" span { " / Homelab" } }
                    nav aria-label="Navigation" {
                        a href="#schema" { "Le schéma" }
                        a href="#materiel" { "Matériel" }
                        a href="#services" { "Services" }
                        a href="#sites" { "Mes sites" }
                        a href="#coulisses" { "Coulisses" }
                    }
                }
                main { (corps) }
                footer.pied {
                    div {
                        b { "Arthur Puechberty" }
                        span { "État en direct lu dans Proxmox (accès en lecture seule), rafraîchi chaque minute. Aucune adresse ni version n'est publiée." }
                    }
                    nav aria-label="Mes autres sites" {
                        a href="https://arthurp.fr" { "arthurp.fr" }
                        a href="https://portfolio.arthurp.fr" { "Portfolio" }
                        a href="https://regates.arthurp.fr" { "Régates" }
                        a href="https://contact.arthurp.fr" { "Contact" }
                        a href="https://github.com/arthur-pbty/homelab-vitrine" { "Code de ce site" }
                    }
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

    let corps = html! {
        section #haut .bloc.qui-homelab {
            p.surtitre { "Homelab · auto-hébergement · Proxmox" }
            h1 { "Mon homelab" span.point { "." } }
            p.phrase { (phrase) }
            @if let Some(n) = noeud {
                p.direct data-direct="resume" {
                    span.pastille.allume { "en direct" }
                    " " b { (allumes) " allumés sur " (installes) } " · serveur allumé depuis " (duree(n.depuis_s))
                    " · processeur à " (charge(n.cpu * 100.0)) " · mémoire à " (pourcent(n.ram_utilisee as f64 / n.ram_totale.max(1) as f64 * 100.0))
                }
            } @else {
                p.direct data-direct="resume" { span.pastille.inconnu { "état en direct indisponible" } " Le contenu ci-dessous reste à jour." }
            }
        }
        section #chiffres .bloc {
            h2 { "En chiffres" }
            div.chiffres {
                (chiffre(&n_services.to_string(), "services installés", Some("chacun dans sa machine virtuelle ou son conteneur"), None))
                (chiffre(&c.sites.len().to_string(), "sites codés par moi", Some("en Rust, en ligne ici"), None))
                @if noeud.is_some() {
                    (chiffre(&allumes.to_string(), "allumés en ce moment", Some("lu dans Proxmox à l'instant"), Some("allumes")))
                }
                @for x in &c.chiffres { (chiffre(&x.valeur, &x.libelle, Some(&x.detail), None)) }
            }
        }
        section #quoi .bloc {
            h2 { "C'est quoi, un homelab ?" }
            div.lire {
                p { "C'est un « laboratoire à la maison » : au lieu de confier mes photos, mes mots de passe, mes films ou mes sites à Google, Netflix ou un hébergeur, je les fais tourner sur mon propre serveur." }
                p { "Je l'ai monté de A à Z : le matériel, le réseau, le pare-feu, la sécurité, chaque service, et les sites que j'ai codés. Tout est documenté pour pouvoir être réinstallé depuis zéro." }
                p { "Pour comparer : c'est la même chose, en petit, que ce que font les équipes qui gèrent les serveurs d'une entreprise." }
            }
        }
        section #schema .bloc {
            h2 { "Le schéma" }
            (schema::schema(n_services))
        }
        section #materiel .bloc {
            h2 { "Le matériel" }
            div.machines {
                @for m in &c.machines {
                    article.machine {
                        h3 { (m.nom) }
                        p { (m.role) }
                        ul { @for x in &m.caracteristiques { li { (x) } } }
                    }
                }
            }
        }
        section #services .bloc {
            h2 { "Les services" }
            p.discret { "Chaque service tourne isolé des autres. Les services « en pause » attendent la seconde barrette de mémoire (16 → 32 Go) : en attendant, le serveur n'en fait tourner qu'une partie." }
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
        }
        @if let Some(k) = e.kuma.as_ref().filter(|k| !k.sondes.is_empty()) {
            section #surveillance .bloc {
                h2 { "Surveillance" }
                p.discret { "Uptime Kuma vérifie chaque service toutes les minutes. Disponibilité sur les dernières 24 heures :" }
                ul.sondes {
                    @for s in k.sondes.iter().filter(|s| crate::contenu::suspect(&s.nom).is_none()) {
                        li {
                            span.pastille.allume[s.en_ligne].pause[!s.en_ligne] { @if s.en_ligne { "en ligne" } @else { "hors ligne" } }
                            " " b { (s.nom) }
                            @if let Some(d) = s.dispo_24h { " · " (pourcent(d * 100.0)) }
                        }
                    }
                }
            }
        }
        section #sites .bloc {
            h2 { "Mes sites, hébergés ici" }
            div.sites {
                @for s in &c.sites {
                    article.site {
                        h3 { a href=(s.url) { (s.nom) } }
                        p { (s.phrase) }
                        small { (s.techno) " · " a href=(s.depot) { "code source" } }
                    }
                }
            }
        }
        section #coulisses .bloc {
            h2 { "Les coulisses" }
            div.coulisses {
                @for x in &c.coulisses {
                    article.coulisse {
                        h3 { (x.titre) }
                        p { (x.quoi) }
                        p.apport { b { "Ce que ça apporte : " } (x.apport) }
                    }
                }
            }
        }
    };
    gabarit("Le homelab d'Arthur Puechberty", &phrase, corps)
}
