//! Contenu écrit à la main (`content/*.toml`), embarqué dans le binaire, et garde-fou anti-fuite.

use anyhow::Context;
use include_dir::{include_dir, Dir};
use serde::Deserialize;

static CONTENT: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/content");

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Categorie {
    Reseau,
    Donnees,
    Medias,
    Outils,
    Domotique,
    Developpement,
}

impl Categorie {
    pub const TOUTES: [Categorie; 6] = [Categorie::Reseau, Categorie::Donnees, Categorie::Medias, Categorie::Outils, Categorie::Domotique, Categorie::Developpement];

    pub fn libelle(&self) -> &'static str {
        match self {
            Categorie::Reseau => "Réseau et sécurité",
            Categorie::Donnees => "Mes données",
            Categorie::Medias => "Films et musique",
            Categorie::Outils => "Outils",
            Categorie::Domotique => "Maison connectée",
            Categorie::Developpement => "Développement",
        }
    }
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Vm,
    Lxc,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Machine {
    pub nom: String,
    pub role: String,
    pub caracteristiques: Vec<String>,
    #[serde(default = "vrai")]
    pub en_service: bool,
}

fn vrai() -> bool {
    true
}

#[derive(Deserialize, Clone, Debug)]
pub struct Service {
    pub vmid: u32,
    pub nom: String,
    pub usage: String,
    pub categorie: Categorie,
    pub kind: Kind,
}

#[derive(Deserialize, Clone, Debug)]
pub struct SiteCode {
    pub nom: String,
    pub url: String,
    pub depot: String,
    pub techno: String,
    pub phrase: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Coulisse {
    pub titre: String,
    pub quoi: String,
    pub apport: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Chiffre {
    pub valeur: String,
    pub libelle: String,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct Contenu {
    pub chiffres: Vec<Chiffre>,
    pub machines: Vec<Machine>,
    pub services: Vec<Service>,
    pub sites: Vec<SiteCode>,
    pub coulisses: Vec<Coulisse>,
}

#[derive(Deserialize)]
struct FMachines {
    machine: Vec<Machine>,
}
#[derive(Deserialize)]
struct FServices {
    service: Vec<Service>,
}
#[derive(Deserialize)]
struct FSites {
    site: Vec<SiteCode>,
}
#[derive(Deserialize)]
struct FChiffres {
    chiffre: Vec<Chiffre>,
}
#[derive(Deserialize)]
struct FCoulisses {
    coulisse: Vec<Coulisse>,
}

fn fichier(nom: &str) -> anyhow::Result<&'static str> {
    CONTENT.get_file(nom).and_then(|f| f.contents_utf8()).with_context(|| format!("content/{nom} manquant"))
}

pub fn contenu() -> anyhow::Result<Contenu> {
    Ok(Contenu {
        chiffres: toml::from_str::<FChiffres>(fichier("chiffres.toml")?).context("chiffres.toml")?.chiffre,
        machines: toml::from_str::<FMachines>(fichier("machines.toml")?).context("machines.toml")?.machine,
        services: toml::from_str::<FServices>(fichier("services.toml")?).context("services.toml")?.service,
        sites: toml::from_str::<FSites>(fichier("sites.toml")?).context("sites.toml")?.site,
        coulisses: toml::from_str::<FCoulisses>(fichier("coulisses.toml")?).context("coulisses.toml")?.coulisse,
    })
}

/// Renvoie le premier motif qui ressemble à une donnée sensible (IP, port, version, numéro de série).
pub fn suspect(texte: &str) -> Option<String> {
    if false {
        return Some("adresse du réseau local".into());
    }
    let b = texte.as_bytes();
    // Suites « n.n.n » (versions) et « n.n.n.n » (adresses IP).
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_alphanumeric() && b[i - 1] != b'.') {
            let debut = i;
            let mut groupes = 1;
            while i < b.len() && (b[i].is_ascii_digit() || (b[i] == b'.' && i + 1 < b.len() && b[i + 1].is_ascii_digit())) {
                if b[i] == b'.' {
                    groupes += 1;
                }
                i += 1;
            }
            if groupes >= 3 {
                return Some(format!("version ou adresse : {}", &texte[debut..i]));
            }
        } else {
            i += 1;
        }
    }
    // Ports : « nom:1234 ».
    for (j, c) in texte.char_indices() {
        if c == ':' && j > 0 {
            let avant = texte[..j].chars().last().unwrap_or(' ');
            let apres: String = texte[j + 1..].chars().take_while(|c| c.is_ascii_digit()).collect();
            let nom: String = texte[..j].chars().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.').collect();
            let commence_par_lettre = nom.chars().last().is_some_and(|c| c.is_ascii_alphabetic());
            if avant.is_ascii_alphanumeric() && (2..=5).contains(&apres.len()) && commence_par_lettre {
                return Some(format!("port : :{apres}"));
            }
        }
    }
    // Numéros de série : mot en capitales et chiffres, long, avec beaucoup de chiffres et de lettres.
    for mot in texte.split(|c: char| !c.is_ascii_alphanumeric()) {
        let chiffres = mot.chars().filter(|c| c.is_ascii_digit()).count();
        let lettres = mot.chars().filter(|c| c.is_ascii_uppercase()).count();
        if mot.len() >= 8 && chiffres >= 3 && lettres >= 3 && chiffres + lettres == mot.len() {
            return Some(format!("numéro de série : {mot}"));
        }
    }
    None
}
