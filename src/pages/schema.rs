//! Schéma de l'infrastructure, généré côté serveur (aucune adresse) : un dessin SVG sur grand écran, les mêmes boîtes de haut en bas sur téléphone.

use crate::Langue;
use maud::{html, Markup};

struct Boite {
    x: u32,
    y: u32,
    l: u32,
    titre: String,
    sous: String,
    accent: bool,
}

fn boite(b: &Boite) -> Markup {
    html! {
        g.noeud.accent[b.accent] {
            rect x=(b.x) y=(b.y) width=(b.l) height="64" {}
            text.titre x=(b.x + b.l / 2) y=(b.y + 28) { (b.titre) }
            text.sous x=(b.x + b.l / 2) y=(b.y + 48) { (b.sous) }
        }
    }
}

/// La même boîte dans la version de haut en bas ; `classe` : sa place et ses flèches (voir `.schema-haut`).
fn boite_haute(b: &Boite, classe: &str) -> Markup {
    html! { div class=(classe) { b { (b.titre) } span { (b.sous) } } }
}

fn fleche(x1: u32, y1: u32, x2: u32, y2: u32) -> Markup {
    html! { line.lien x1=(x1) y1=(y1) x2=(x2) y2=(y2) marker-end="url(#pointe)" {} }
}

/// `services` : nombre de services installés.
pub fn schema(services: usize, l: Langue) -> Markup {
    let t = |fr: &str, en: &str| l.t(fr, en).to_string();
    let boites = [
        Boite { x: 10, y: 98, l: 100, titre: "Internet".into(), sous: t("le monde", "the world"), accent: false },
        Boite { x: 146, y: 98, l: 150, titre: t("La box", "The ISP router"), sous: t("accès Internet", "Internet access"), accent: false },
        Boite { x: 330, y: 98, l: 140, titre: t("Pare-feu", "Firewall"), sous: "OPNsense".into(), accent: true },
        Boite { x: 512, y: 20, l: 188, titre: t("Annuaire (DNS)", "Directory (DNS)"), sous: "Pi-hole + Unbound".into(), accent: false },
        Boite { x: 512, y: 176, l: 188, titre: t("Porte d'entrée", "Front door"), sous: "Caddy, HTTPS".into(), accent: false },
        Boite { x: 740, y: 98, l: 150, titre: "Services".into(), sous: format!("{services} {}", l.t("sur Proxmox", "on Proxmox")), accent: true },
        Boite { x: 740, y: 230, l: 150, titre: "NAS".into(), sous: t("9 To en RAID 1", "9 TB in RAID 1"), accent: false },
    ];
    html! {
        figure.schema {
            svg viewBox="0 0 900 300" role="img" aria-labelledby="schema-titre" {
                title #schema-titre { (l.t("Schéma du homelab : Internet, la box, le pare-feu, le DNS, la porte d'entrée, les services et le stockage", "Homelab diagram: the Internet, the ISP router, the firewall, DNS, the front door, the services and storage")) }
                defs {
                    marker #pointe viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse" {
                        path d="M0,0 L10,5 L0,10 z" {}
                    }
                }
                (fleche(110, 130, 144, 130))
                (fleche(296, 130, 328, 130))
                (fleche(470, 120, 510, 60))
                (fleche(470, 140, 510, 200))
                (fleche(700, 52, 738, 118))
                (fleche(700, 208, 738, 142))
                (fleche(815, 162, 815, 228))
                @for b in &boites { (boite(b)) }
            }
            div.schema-haut {
                @for (b, classe) in boites.iter().zip(["", "arrive", "arrive accent", "arrive part moitie", "arrive part moitie", "accent", "arrive"]) { (boite_haute(b, classe)) }
            }
            figcaption { (l.t("Toute connexion passe par le pare-feu ; le DNS donne un nom à chaque service, la porte d'entrée chiffre tout en HTTPS, les fichiers vivent sur le NAS.", "Every connection goes through the firewall; DNS gives each service a name, the front door encrypts everything over HTTPS, and files live on the NAS.")) }
        }
    }
}
