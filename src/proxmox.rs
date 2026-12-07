//! Lecture de Proxmox VE (jeton en lecture seule) avec un certificat épinglé par son empreinte SHA-256.

use crate::contenu::Kind;
use anyhow::{bail, Context};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Noeud {
    /// Charge CPU, de 0 à 1.
    pub cpu: f64,
    pub ram_utilisee: u64,
    pub ram_totale: u64,
    pub coeurs: u32,
    pub depuis_s: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Invite {
    pub vmid: u32,
    pub allume: bool,
    pub depuis_s: u64,
    pub kind: Kind,
}

#[derive(Deserialize)]
struct Env<T> {
    data: T,
}

#[derive(Deserialize)]
struct Status {
    cpu: f64,
    uptime: u64,
    memory: Mem,
    cpuinfo: CpuInfo,
}
#[derive(Deserialize)]
struct Mem {
    total: u64,
    used: u64,
}
#[derive(Deserialize)]
struct CpuInfo {
    cpus: u32,
}
#[derive(Deserialize)]
struct Brut {
    vmid: u32,
    status: String,
    #[serde(default)]
    uptime: u64,
}

pub fn parse_status(json: &str) -> anyhow::Result<Noeud> {
    let s = serde_json::from_str::<Env<Status>>(json).context("statut du nœud illisible")?.data;
    Ok(Noeud { cpu: s.cpu.clamp(0.0, 1.0), ram_utilisee: s.memory.used, ram_totale: s.memory.total, coeurs: s.cpuinfo.cpus, depuis_s: s.uptime })
}

pub fn parse_invites(json: &str, kind: Kind) -> anyhow::Result<Vec<Invite>> {
    let v = serde_json::from_str::<Env<Vec<Brut>>>(json).context("liste des invités illisible")?.data;
    Ok(v.into_iter()
        .map(|b| {
            let allume = b.status == "running";
            Invite { vmid: b.vmid, allume, depuis_s: if allume { b.uptime } else { 0 }, kind }
        })
        .collect())
}

/// Empreinte attendue : 64 chiffres hexadécimaux, avec ou sans « : », casse indifférente.
fn empreinte(hex: &str) -> anyhow::Result<[u8; 32]> {
    let propre: String = hex.chars().filter(|c| *c != ':').collect();
    if propre.len() != 64 || !propre.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("empreinte SHA-256 invalide (64 caractères hexadécimaux attendus)");
    }
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&propre[2 * i..2 * i + 2], 16)?;
    }
    Ok(out)
}

#[derive(Debug)]
struct Epingle {
    attendu: [u8; 32],
    fournisseur: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Epingle {
    fn verify_server_cert(&self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        if Sha256::digest(cert.as_ref()).as_slice() == self.attendu {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("certificat différent de l'empreinte attendue".into()))
        }
    }

    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(m, c, d, &self.fournisseur.signature_verification_algorithms)
    }

    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(m, c, d, &self.fournisseur.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.fournisseur.signature_verification_algorithms.supported_schemes()
    }
}

/// Client HTTPS qui n'accepte que le certificat dont l'empreinte SHA-256 est donnée.
pub fn client_epingle(fingerprint_hex: &str) -> anyhow::Result<reqwest::Client> {
    // ring (déjà utilisé par reqwest) n'a pas d'échange de clés post-quantique : sans enjeu pour
    // une connexion sur le réseau local vers Proxmox, et évite de compiler aws-lc.
    #[allow(deprecated)]
    let fournisseur = Arc::new(rustls::crypto::ring::default_provider());
    let conf = rustls::ClientConfig::builder_with_provider(fournisseur.clone())
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Epingle { attendu: empreinte(fingerprint_hex)?, fournisseur }))
        .with_no_client_auth();
    Ok(reqwest::Client::builder().use_preconfigured_tls(conf).timeout(Duration::from_secs(10)).user_agent("homelab.arthurp.fr").build()?)
}

async fn get(client: &reqwest::Client, url: &str, token: &str) -> anyhow::Result<String> {
    let r = client.get(url).header("Authorization", format!("PVEAPIToken={token}")).send().await.context("Proxmox injoignable")?;
    let code = r.status();
    if !code.is_success() {
        bail!("Proxmox a répondu {code}");
    }
    Ok(r.text().await?)
}

/// Lit l'état du nœud et de tous ses invités.
pub async fn lire(client: &reqwest::Client, base: &str, node: &str, token: &str) -> anyhow::Result<(Noeud, Vec<Invite>)> {
    let b = format!("{}/api2/json/nodes/{node}", base.trim_end_matches('/'));
    let noeud = parse_status(&get(client, &format!("{b}/status"), token).await?)?;
    let mut invites = parse_invites(&get(client, &format!("{b}/qemu"), token).await?, Kind::Vm)?;
    invites.extend(parse_invites(&get(client, &format!("{b}/lxc"), token).await?, Kind::Lxc)?);
    Ok((noeud, invites))
}
