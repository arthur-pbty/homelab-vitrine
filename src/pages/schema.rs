//! Schéma de l'infrastructure, en SVG généré côté serveur (aucune adresse).

use maud::{html, Markup};

struct Boite {
    x: u32,
    y: u32,
    l: u32,
    titre: &'static str,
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

fn fleche(x1: u32, y1: u32, x2: u32, y2: u32) -> Markup {
    html! { line.lien x1=(x1) y1=(y1) x2=(x2) y2=(y2) marker-end="url(#pointe)" {} }
}

/// `services` : nombre de services installés.
pub fn schema(services: usize) -> Markup {
    let boites = [
        Boite { x: 10, y: 98, l: 120, titre: "Internet", sous: "le monde".into(), accent: false },
        Boite { x: 170, y: 98, l: 120, titre: "La box", sous: "accès Internet".into(), accent: false },
        Boite { x: 330, y: 98, l: 140, titre: "Pare-feu", sous: "OPNsense".into(), accent: true },
        Boite { x: 520, y: 20, l: 170, titre: "Annuaire (DNS)", sous: "Pi-hole + Unbound".into(), accent: false },
        Boite { x: 520, y: 176, l: 170, titre: "Porte d'entrée", sous: "Caddy, HTTPS".into(), accent: false },
        Boite { x: 740, y: 98, l: 150, titre: "Services", sous: format!("{services} sur Proxmox"), accent: true },
        Boite { x: 740, y: 230, l: 150, titre: "NAS", sous: "9 To en RAID 1".into(), accent: false },
    ];
    html! {
        figure.schema {
            svg viewBox="0 0 900 300" role="img" aria-labelledby="schema-titre" {
                title #schema-titre { "Schéma du homelab : Internet, la box, le pare-feu, le DNS, la porte d'entrée, les services et le stockage" }
                defs {
                    marker #pointe viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse" {
                        path d="M0,0 L10,5 L0,10 z" {}
                    }
                }
                (fleche(130, 130, 168, 130))
                (fleche(290, 130, 328, 130))
                (fleche(470, 120, 518, 60))
                (fleche(470, 140, 518, 200))
                (fleche(690, 52, 738, 118))
                (fleche(690, 208, 738, 142))
                (fleche(815, 162, 815, 228))
                @for b in &boites { (boite(b)) }
            }
            figcaption { "Toute connexion passe par le pare-feu ; le DNS donne un nom à chaque service, la porte d'entrée chiffre tout en HTTPS, les fichiers vivent sur le NAS." }
        }
    }
}
