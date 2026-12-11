//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté au homelab).

use super::gabarit;
use maud::{html, Markup};

fn page(titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    gabarit(
        titre,
        description,
        chemin,
        html! {
            article.sheet.fond-papier.legal {
                div.section-top { a.kicker href="/" { "← Retour à l'accueil" } span.kicker { "Informations du site" } }
                h1 { (h1) }
                (corps)
            }
        },
    )
}

pub fn mentions_legales() -> String {
    page(
        "Mentions légales — Le homelab d'Arthur Puechberty",
        "Mentions légales de homelab.arthurp.fr : éditeur, hébergement, propriété intellectuelle.",
        "/mentions-legales",
        "Mentions légales",
        html! {
            h2 { "Éditeur du site" }
            p { "Arthur Puechberty" br; "Ce site présente le serveur personnel (homelab) d'Arthur Puechberty et son état en direct." br; "Contact : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
            h2 { "Hébergement et nom de domaine" }
            p { "Ce site est hébergé sur l'infrastructure qu'il décrit : un serveur personnel (auto-hébergement), administré par l'éditeur du site en France." }
            p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
            h2 { "Propriété intellectuelle" }
            p { "Les textes et éléments graphiques propres à ce site sont réservés, sauf mention contraire. Le " a href="https://github.com/arthur-pbty/homelab-vitrine" { "code du site" } " est publié sur GitHub. Les noms de logiciels et de marques cités (Proxmox, Docker, Caddy…) restent la propriété de leurs titulaires." }
            h2 { "Liens externes" }
            p { "Le site propose des liens vers GitHub et les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
        },
    )
}

pub fn confidentialite() -> String {
    page(
        "Confidentialité — Le homelab d'Arthur Puechberty",
        "Confidentialité sur homelab.arthurp.fr : aucun cookie, aucune statistique, aucun service tiers.",
        "/confidentialite",
        "Confidentialité",
        html! {
            h2 { "Aucune collecte" }
            p { "Ce site ne dépose aucun cookie, ne contient aucun outil de statistiques ni de publicité, ne propose aucun formulaire et ne crée aucun compte." }
            h2 { "État en direct" }
            p { "L'état affiché (machines allumées, charge, disponibilité) est lu par le serveur dans Proxmox et Uptime Kuma, en lecture seule. La page le redemande au même site chaque minute ; aucune donnée sur le visiteur n'est transmise à un service extérieur." }
            h2 { "Journaux techniques" }
            p { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour assurer la sécurité et le bon fonctionnement du site. Ils ne sont ni revendus ni exploités à d'autres fins." }
            h2 { "Polices de caractères" }
            p { "Les polices sont servies depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
            h2 { "Liens externes" }
            p { "En suivant un lien vers GitHub ou un site externe, ce sont les règles de confidentialité de ce service qui s'appliquent." }
            h2 { "Contact" }
            p { "Pour toute question : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
        },
    )
}
