//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté au homelab).

use super::gabarit;
use crate::Langue;
use maud::{html, Markup};

fn page(l: Langue, titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    gabarit(
        l,
        titre,
        description,
        chemin,
        html! {
            article.sheet.fond-papier.legal {
                div.section-top { a.kicker href=(l.t("/", "/en/")) { (l.t("← Retour à l'accueil", "← Back to home")) } span.kicker { (l.t("Informations du site", "About this site")) } }
                h1 { (h1) }
                (corps)
            }
        },
    )
}

fn contact(l: Langue) -> Markup {
    html! { a href=(l.site("https://contact.arthurp.fr")) { "contact.arthurp.fr" } (l.t(" ou ", " or ")) a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
}

pub fn mentions_legales() -> String {
    page_mentions_legales(Langue::Fr)
}

pub fn page_mentions_legales(l: Langue) -> String {
    match l {
        Langue::Fr => page(
            l,
            "Mentions légales — Le homelab d'Arthur Puechberty",
            "Mentions légales de homelab.arthurp.fr : éditeur, hébergement, propriété intellectuelle.",
            "/mentions-legales",
            "Mentions légales",
            html! {
                h2 { "Éditeur du site" }
                p { "Arthur Puechberty" br; "Ce site présente le serveur personnel (homelab) d'Arthur Puechberty et son état en direct." br; "Contact : " (contact(l)) }
                h2 { "Hébergement et nom de domaine" }
                p { "Ce site est hébergé sur l'infrastructure qu'il décrit : un serveur personnel (auto-hébergement), administré par l'éditeur du site en France." }
                p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
                h2 { "Propriété intellectuelle" }
                p { "Les textes et éléments graphiques propres à ce site sont réservés, sauf mention contraire. Le " a href="https://github.com/arthur-pbty/homelab-vitrine" { "code du site" } " est publié sur GitHub. Les noms de logiciels et de marques cités (Proxmox, Docker, Caddy…) restent la propriété de leurs titulaires." }
                h2 { "Liens externes" }
                p { "Le site propose des liens vers GitHub et les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
            },
        ),
        Langue::En => page(
            l,
            "Legal notice — Arthur Puechberty's homelab",
            "Legal notice for homelab.arthurp.fr: publisher, hosting, intellectual property.",
            "/en/legal-notice",
            "Legal notice",
            html! {
                h2 { "Publisher" }
                p { "Arthur Puechberty" br; "This site presents Arthur Puechberty's personal server (homelab) and its live status." br; "Contact: " (contact(l)) }
                h2 { "Hosting and domain name" }
                p { "This site is hosted on the infrastructure it describes: a personal server (self-hosted), run by the publisher in France." }
                p { "The domain name " strong { "arthurp.fr" } " is registered with " strong { "OVHcloud" } " as registrar. OVHcloud does not host the pages of this site." }
                h2 { "Intellectual property" }
                p { "The text and graphics specific to this site are reserved unless stated otherwise. The " a href="https://github.com/arthur-pbty/homelab-vitrine" { "site's code" } " is published on GitHub. The software and brand names mentioned (Proxmox, Docker, Caddy…) remain the property of their owners." }
                h2 { "External links" }
                p { "The site links to GitHub and to the other arthurp.fr sites. Their content and privacy practices are the responsibility of their respective publishers." }
            },
        ),
    }
}

pub fn confidentialite() -> String {
    page_confidentialite(Langue::Fr)
}

pub fn page_confidentialite(l: Langue) -> String {
    match l {
        Langue::Fr => page(
            l,
            "Confidentialité — Le homelab d'Arthur Puechberty",
            "Confidentialité sur homelab.arthurp.fr : aucun cookie, mesure d'audience anonyme, aucun service tiers.",
            "/confidentialite",
            "Confidentialité",
            html! {
                h2 { "Cookies et publicité" }
                p { "Ce site ne dépose aucun cookie, ne contient aucune publicité, ne propose aucun formulaire et ne crée aucun compte." }
                h2 { "Mesure d'audience" }
                p { "Les visites sont comptées avec Audience, un outil maison hébergé sur mon propre serveur : sans cookie, sans publicité ni revente, et sans enregistrer votre adresse IP. Elle sert seulement, en mémoire, à déduire le pays, à écarter les robots et les abus, et à reconnaître un même visiteur au cours de la journée ; le lendemain, plus rien ne permet de faire le lien. Les statistiques sont anonymes : page vue, date et heure, pays, langue, navigateur, système, type d'appareil, taille d'écran et site ou campagne d'origine, ainsi que les clics sur les liens (seulement le domaine visé), les téléchargements (seulement le nom du fichier) et les envois de formulaire (sans leur contenu). Elles sont effacées après 25 mois. Si votre navigateur demande à ne pas être suivi, rien n'est compté." }
                h2 { "État en direct" }
                p { "L'état affiché (machines allumées, charge, disponibilité) est lu par le serveur dans Proxmox et Uptime Kuma, en lecture seule. La page le redemande au même site chaque minute ; aucune donnée sur le visiteur n'est transmise à un service extérieur." }
                h2 { "Choix de langue" }
                p { "Si vous fermez le bandeau qui propose la version anglaise, ce choix est enregistré dans votre navigateur (stockage local) pour ne plus l'afficher. Il n'est jamais envoyé au serveur." }
                h2 { "Journaux techniques" }
                p { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour assurer la sécurité et le bon fonctionnement du site. Ils ne sont ni revendus ni exploités à d'autres fins." }
                h2 { "Polices de caractères" }
                p { "Les polices sont servies depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
                h2 { "Liens externes" }
                p { "En suivant un lien vers GitHub ou un site externe, ce sont les règles de confidentialité de ce service qui s'appliquent." }
                h2 { "Contact" }
                p { "Pour toute question : " (contact(l)) "." }
            },
        ),
        Langue::En => page(
            l,
            "Privacy — Arthur Puechberty's homelab",
            "Privacy on homelab.arthurp.fr: no cookies, anonymous audience measurement, no third-party services.",
            "/en/privacy",
            "Privacy",
            html! {
                h2 { "Cookies and advertising" }
                p { "This site sets no cookies, has no advertising, offers no forms and creates no accounts." }
                h2 { "Audience measurement" }
                p { "Visits are counted with Audience, a home-made tool hosted on my own server: no cookies, no advertising or resale, and your IP address is not stored. It is only used, in memory, to work out the country, to filter out bots and abuse, and to recognise the same visitor within a day; the next day, nothing can link their visits any more. Statistics are anonymous: page viewed, date and time, country, language, browser, operating system, device type, screen size and referring site or campaign, plus clicks on links (only the destination domain), downloads (only the file name) and form submissions (without their content). They are deleted after 25 months. If your browser asks not to be tracked, nothing is counted." }
                h2 { "Live status" }
                p { "The status shown (machines running, load, uptime) is read by the server from Proxmox and Uptime Kuma, read-only. The page asks the same site for it again every minute; no data about visitors is sent to any outside service." }
                h2 { "Language choice" }
                p { "If you close the banner that suggests the French version, this choice is saved in your browser (local storage) so that it is not shown again. It is never sent to the server." }
                h2 { "Technical logs" }
                p { "Like any web server, the reverse proxy may briefly keep technical logs (IP address, date, page requested) to keep the site secure and working. They are never sold or used for any other purpose." }
                h2 { "Fonts" }
                p { "Fonts are served from this site: no request is made to Google Fonts or any other third-party service." }
                h2 { "External links" }
                p { "When you follow a link to GitHub or another external site, that service's privacy rules apply." }
                h2 { "Contact" }
                p { "Any questions: " (contact(l)) "." }
            },
        ),
    }
}
