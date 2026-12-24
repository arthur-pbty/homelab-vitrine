//! Page d'un service : à quoi il sert, comment il marche, comment il est installé ici, et des images.

use super::{gabarit, pastille};
use crate::contenu::{Capture, Contenu, Etape, Service, Terminal};
use crate::{Etat, Langue};
use maud::{html, Markup};

/// Adresse de la page d'un service dans la langue demandée.
pub fn adresse(s: &Service, l: Langue) -> String {
    format!("{}/services/{}", l.prefixe(), s.slug)
}

/// La liste dans la langue de la page.
fn liste<'a>(l: Langue, fr: &'a [String], en: &'a [String]) -> &'a [String] {
    match l {
        Langue::Fr => fr,
        Langue::En => en,
    }
}

fn trajet(etapes: &[Etape], l: Langue) -> Markup {
    html! {
        ol.trajet {
            @for e in etapes {
                li.ici[e.ici] { b { (l.t(&e.nom, &e.nom_en)) } span { (l.t(&e.detail, &e.detail_en)) } }
            }
        }
    }
}

fn capture(c: &Capture, l: Langue) -> Markup {
    let chemin = format!("captures/{}", c.fichier);
    let url = crate::assets::url(&chemin);
    let (largeur, hauteur) = crate::assets::dimensions_webp(&chemin).unzip();
    html! {
        figure.capture {
            // Sans JavaScript, le lien ouvre simplement l'image.
            a href=(url) data-agrandir title=(l.t("Agrandir l'image", "Enlarge the image")) {
                img src=(url) alt=(l.t(&c.alt, &c.alt_en)) width=[largeur] height=[hauteur] loading="lazy" decoding="async";
            }
            figcaption { (l.t(&c.legende, &c.legende_en)) }
        }
    }
}

fn terminal(t: &Terminal, l: Langue) -> Markup {
    html! {
        figure.capture {
            div.terminal {
                div.points aria-hidden="true" { i {} i {} i {} }
                pre tabindex="0" {
                    @for ligne in t.texte.trim_end().lines() {
                        @if let Some(commande) = ligne.strip_prefix("$ ") { span.invite { "$ " } (commande) } @else { (ligne) }
                        "\n"
                    }
                }
            }
            figcaption { (l.t(&t.legende, &t.legende_en)) }
        }
    }
}

/// « https://www.exemple.org/page » → « exemple.org » : une adresse entière déborderait sur un téléphone.
fn domaine(url: &str) -> &str {
    let sans = url.trim_start_matches("https://").trim_start_matches("www.");
    sans.split('/').next().unwrap_or(sans)
}

fn section(titre: &str, corps: Markup) -> Markup {
    html! { section.partie { h2 { (titre) } div.partie-corps { (corps) } } }
}

/// `None` si aucun service ne porte ce slug.
pub fn page_service(c: &Contenu, e: &Etat, slug: &str, l: Langue) -> Option<String> {
    let ranges = c.services_ranges();
    let i = ranges.iter().position(|s| s.slug == slug)?;
    let s = ranges[i];
    let p = c.pages.get(slug)?;
    let precedent = ranges[(i + ranges.len() - 1) % ranges.len()];
    let suivant = ranges[(i + 1) % ranges.len()];
    let usage = l.champ(&s.usage, &s.usage_en);
    let paragraphes = |fr, en| html! { @for x in liste(l, fr, en) { p { (x) } } };

    let corps = html! {
        article.sheet.fond-papier.fiche {
            div.section-top {
                a.kicker.retour href=(l.t("/#services", "/en/#services")) { (l.t("← Tous les services", "← All services")) }
                span.index-mark { (format!("{:02}", i + 1)) }
            }
            header.fiche-tete {
                p.kicker { (s.categorie.libelle(l)) }
                h1 { (s.nom) span.point { "." } }
                p.fiche-usage { (usage) }
                (pastille(s, e, l))
            }
            (section(l.t("À quoi ça sert", "What it is for"), paragraphes(&p.utilite, &p.utilite_en)))
            (section(l.t("Comment ça marche", "How it works"), html! {
                (trajet(&p.trajet, l))
                (paragraphes(&p.fonctionnement, &p.fonctionnement_en))
            }))
            (section(l.t("Chez moi", "At my place"), html! { ul { @for x in liste(l, &p.chez_moi, &p.chez_moi_en) { li { (x) } } } }))
            (section(l.t("En images", "In pictures"), html! {
                @for x in &p.capture { (capture(x, l)) }
                @for x in &p.terminal { (terminal(x, l)) }
            }))
            (section(l.t("Pour aller plus loin", "Going further"), html! {
                @match &p.projet {
                    Some(url) => p { a href=(url) { (l.t("Le site officiel du projet", "The project's official website")) " (" (domaine(url)) ")" } },
                    None => p { (l.t("C'est un programme que j'ai écrit moi-même, en Rust, pour mon homelab. Son code n'est pas public.", "This is a program I wrote myself, in Rust, for my homelab. Its code is not public.")) },
                }
            }))
            nav.voisins aria-label=(l.t("Autres services", "Other services")) {
                a href=(adresse(precedent, l)) rel="prev" { small { (l.t("← Service précédent", "← Previous service")) } b { (precedent.nom) } }
                a href=(adresse(suivant, l)) rel="next" { small { (l.t("Service suivant →", "Next service →")) } b { (suivant.nom) } }
            }
        }
    };
    let titre = format!("{} — {}", s.nom, l.t("Le homelab d'Arthur Puechberty", "Arthur Puechberty's homelab"));
    Some(gabarit(l, &titre, usage, &adresse(s, l), corps))
}
