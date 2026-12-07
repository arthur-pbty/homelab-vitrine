//! Uptime Kuma (bonus) : état des sondes de la page de statut publique.

#[derive(Clone, Debug, PartialEq)]
pub struct Sonde {
    pub nom: String,
    pub en_ligne: bool,
    pub dispo_24h: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kuma {
    pub sondes: Vec<Sonde>,
}

use anyhow::{bail, Context};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Page {
    #[serde(rename = "publicGroupList")]
    groupes: Vec<Groupe>,
}
#[derive(Deserialize)]
struct Groupe {
    #[serde(rename = "monitorList")]
    sondes: Vec<SondeBrute>,
}
#[derive(Deserialize)]
struct SondeBrute {
    id: u64,
    name: String,
}
#[derive(Deserialize)]
struct Battements {
    #[serde(rename = "heartbeatList")]
    battements: HashMap<String, Vec<Battement>>,
    #[serde(rename = "uptimeList", default)]
    dispo: HashMap<String, f64>,
}
#[derive(Deserialize)]
struct Battement {
    status: i64,
}

/// Assemble la page de statut et ses battements (format Uptime Kuma 2).
pub fn parse(page: &str, heartbeat: &str) -> anyhow::Result<Kuma> {
    let p: Page = serde_json::from_str(page).context("page de statut illisible")?;
    let b: Battements = serde_json::from_str(heartbeat).context("battements illisibles")?;
    let sondes = p
        .groupes
        .into_iter()
        .flat_map(|g| g.sondes)
        .map(|s| {
            let id = s.id.to_string();
            let en_ligne = b.battements.get(&id).and_then(|v| v.last()).map(|x| x.status == 1).unwrap_or(false);
            Sonde { nom: s.name, en_ligne, dispo_24h: b.dispo.get(&format!("{id}_24")).copied() }
        })
        .collect();
    Ok(Kuma { sondes })
}

/// Lit la page de statut publique `homelab`.
pub async fn lire(client: &reqwest::Client, base: &str) -> anyhow::Result<Kuma> {
    let b = base.trim_end_matches('/');
    let texte = |url: String| async move {
        let r = client.get(&url).send().await.context("Uptime Kuma injoignable")?;
        if !r.status().is_success() {
            bail!("Uptime Kuma a répondu {}", r.status());
        }
        anyhow::Ok(r.text().await?)
    };
    let page = texte(format!("{b}/api/status-page/homelab")).await?;
    let battements = texte(format!("{b}/api/status-page/heartbeat/homelab")).await?;
    parse(&page, &battements)
}
