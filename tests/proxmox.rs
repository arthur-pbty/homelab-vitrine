use homelab::contenu::Kind;
use homelab::proxmox::{client_epingle, parse_invites, parse_status};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn statut_du_noeud() {
    let n = parse_status(&fx("pve_status.json")).unwrap();
    assert_eq!(n.coeurs, 16);
    assert!(n.ram_totale > 15_000_000_000);
    assert!(n.ram_utilisee <= n.ram_totale);
    assert!((0.0..=1.0).contains(&n.cpu));
    assert!(n.depuis_s > 0);
}

#[test]
fn invites() {
    let lxc = parse_invites(&fx("pve_lxc.json"), Kind::Lxc).unwrap();
    let vm = parse_invites(&fx("pve_qemu.json"), Kind::Vm).unwrap();
    assert_eq!(lxc.len(), 18);
    assert_eq!(vm.len(), 2);
    let opn = vm.iter().find(|i| i.vmid == 100).unwrap();
    assert!(opn.allume && opn.depuis_s > 0 && opn.kind == Kind::Vm);
    let arrete = lxc.iter().find(|i| !i.allume).expect("au moins un conteneur arrêté");
    assert_eq!(arrete.depuis_s, 0);
    assert!(parse_invites("{pas du json", Kind::Lxc).is_err());
    assert!(parse_status("{}").is_err());
}

/// Petit serveur HTTPS local avec un certificat auto-signé ; renvoie (port, empreinte SHA-256 hex).
async fn serveur() -> (u16, String) {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
    let der = cert.cert.der().clone();
    use sha2::Digest;
    let fp: String = sha2::Sha256::digest(&der).iter().map(|b| format!("{b:02X}:")).collect::<String>().trim_end_matches(':').to_string();
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(cert.signing_key.serialize_der().into());
    let conf = rustls::ServerConfig::builder().with_no_client_auth().with_single_cert(vec![der], key).unwrap();
    let acc = tokio_rustls::TlsAcceptor::from(Arc::new(conf));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (s, _) = l.accept().await.unwrap();
            let acc = acc.clone();
            tokio::spawn(async move {
                if let Ok(mut t) = acc.accept(s).await {
                    let mut buf = [0u8; 1024];
                    let _ = t.read(&mut buf).await;
                    let _ = t.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok").await;
                    let _ = t.shutdown().await;
                }
            });
        }
    });
    (port, fp)
}

#[tokio::test]
async fn certificat_epingle() {
    let (port, fp) = serveur().await;
    let url = format!("https://127.0.0.1:{port}/");
    let bon = client_epingle(&fp).unwrap();
    assert_eq!(bon.get(&url).send().await.unwrap().text().await.unwrap(), "ok");
    let minuscules = client_epingle(&fp.replace(':', "").to_lowercase()).unwrap();
    assert!(minuscules.get(&url).send().await.is_ok());
    let autre = client_epingle(&"AB".repeat(32)).unwrap();
    assert!(autre.get(&url).send().await.is_err(), "un autre certificat doit être refusé");
    assert!(client_epingle("pas-hex").is_err());
    assert!(client_epingle("ABCD").is_err());
}
