//! Tâche de fond : lit Proxmox et Uptime Kuma toutes les 60 s ; vue publiable de l'état.

use crate::contenu::{suspect, Contenu};
use crate::{kuma, proxmox, AppState};
use serde_json::{json, Map, Value};
use std::fmt;
use std::time::Duration;

pub struct ConfigProxmox {
    pub url: String,
    pub node: String,
    pub token: String,
    pub empreinte: String,
}

impl fmt::Debug for ConfigProxmox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigProxmox").field("url", &self.url).field("node", &self.node).field("token", &"***").finish()
    }
}

#[derive(Debug)]
pub struct Config {
    pub proxmox: Option<ConfigProxmox>,
    pub kuma_url: String,
}

impl Config {
    /// Lit la configuration (variables d'environnement en production).
    pub fn depuis(get: impl Fn(&str) -> Option<String>) -> Config {
        let non_vide = |k: &str| get(k).filter(|v| !v.trim().is_empty());
        let proxmox = match (non_vide("PVE_TOKEN"), non_vide("PVE_FINGERPRINT")) {
            (Some(token), Some(empreinte)) => Some(ConfigProxmox {
                url: non_vide("PVE_URL").unwrap_or_else(|| "https://proxmox.exemple:9443".into()),
                node: non_vide("PVE_NODE").unwrap_or_else(|| "pve0".into()),
                token,
                empreinte,
            }),
            _ => None,
        };
        Config { proxmox, kuma_url: non_vide("KUMA_URL").unwrap_or_else(|| "https://uptimekuma.arthurp.fr".into()) }
    }

    pub fn depuis_env() -> Config {
        Config::depuis(|k| std::env::var(k).ok())
    }
}

/// Uniquement des données publiables : agrégats et état des services connus du contenu.
pub fn publiable(etat: &crate::Etat, contenu: &Contenu) -> Value {
    let Some(n) = etat.noeud.as_ref().filter(|_| etat.disponible) else {
        return json!({ "disponible": false });
    };
    let mut services = Map::new();
    for s in &contenu.services {
        if let Some(i) = etat.invites.iter().find(|i| i.vmid == s.vmid) {
            services.insert(s.vmid.to_string(), json!({ "allume": i.allume, "depuis_h": i.depuis_s / 3600 }));
        }
    }
    let go = |o: u64| (o as f64 / 1e9 * 10.0).round() / 10.0;
    let mut v = json!({
        "disponible": true,
        "cpu_pct": (n.cpu * 1000.0).round() / 10.0,
        "ram_pct": if n.ram_totale > 0 { (n.ram_utilisee as f64 / n.ram_totale as f64 * 1000.0).round() / 10.0 } else { 0.0 },
        "ram_go": go(n.ram_utilisee),
        "ram_totale_go": go(n.ram_totale),
        "depuis_jours": n.depuis_s / 86400,
        "allumes": etat.invites.iter().filter(|i| i.allume).count(),
        "installes": etat.invites.len(),
        "services": services,
        "mis_a_jour": etat.mis_a_jour.map(|d| d.to_rfc3339()),
    });
    if let Some(k) = &etat.kuma {
        let sondes: Vec<Value> = k
            .sondes
            .iter()
            .filter(|s| suspect(&s.nom).is_none())
            .map(|s| json!({ "nom": s.nom, "en_ligne": s.en_ligne, "dispo_24h": s.dispo_24h }))
            .collect();
        v["kuma"] = Value::Array(sondes);
    }
    v
}

async fn une_lecture(state: &AppState, config: &Config, pve: Option<&reqwest::Client>, web: &reqwest::Client) {
    let lu = match (config.proxmox.as_ref(), pve) {
        (Some(p), Some(client)) => match proxmox::lire(client, &p.url, &p.node, &p.token).await {
            Ok(x) => Some(x),
            Err(e) => {
                eprintln!("Proxmox : {e:#}");
                None
            }
        },
        _ => None,
    };
    let k = match kuma::lire(web, &config.kuma_url).await {
        Ok(k) => Some(k),
        Err(e) => {
            eprintln!("Uptime Kuma : {e:#}");
            None
        }
    };
    let mut etat = state.etat.write().await;
    match lu {
        Some((noeud, invites)) => {
            etat.disponible = true;
            etat.noeud = Some(noeud);
            etat.invites = invites;
        }
        None => etat.disponible = false,
    }
    etat.kuma = k;
    etat.mis_a_jour = Some(chrono::Utc::now());
}

/// Lit les sources tout de suite, puis toutes les 60 secondes.
pub async fn boucle(state: AppState, config: Config) {
    let pve = config.proxmox.as_ref().and_then(|p| match proxmox::client_epingle(&p.empreinte) {
        Ok(c) => Some(c),
        Err(e) => {
            eprintln!("Proxmox désactivé : {e:#}");
            None
        }
    });
    let web = reqwest::Client::builder().timeout(Duration::from_secs(10)).user_agent("homelab.arthurp.fr").build().expect("client HTTP");
    let mut tic = tokio::time::interval(Duration::from_secs(60));
    loop {
        tic.tick().await;
        une_lecture(&state, &config, pve.as_ref(), &web).await;
    }
}
