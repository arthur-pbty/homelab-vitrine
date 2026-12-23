use homelab::contenu::{contenu, suspect};
use std::collections::HashSet;

#[test]
fn charge_tout() {
    let c = contenu().unwrap();
    assert!(c.services.len() >= 20, "{} services", c.services.len());
    assert_eq!(c.sites.len(), 11);
    assert!(!c.machines.is_empty());
    assert!(!c.coulisses.is_empty());
    let noms: HashSet<&str> = c.services.iter().map(|s| s.nom.as_str()).collect();
    assert_eq!(noms.len(), c.services.len(), "nom en double");
    // Seul le LXC Docker (200) fait tourner plusieurs services.
    let vmids: Vec<u32> = c.services.iter().map(|s| s.vmid).filter(|v| *v != 200).collect();
    assert_eq!(vmids.iter().collect::<HashSet<_>>().len(), vmids.len(), "VMID en double");
}

#[test]
fn motifs_interdits() {
    for s in ["172.16.4.2", "203.0.113.7", "hote:9443", "10.0.3", "CZC1509L9P", "S4GLNX1RB50594", "VE 9.3.1", "noyau 7.0.14-32-pve"] {
        assert!(suspect(s).is_some(), "{s} devrait être refusé");
    }
    for s in ["2026-12-07T00:15:58+00:00", "Open 5.70", "i7-10700", "RTX A2000", "16 Go", "UGREEN DXP2800", "HP Z2 Tower G5", "Wi-Fi 6", "DDR4"] {
        assert!(suspect(s).is_none(), "{s} devrait passer : {:?}", suspect(s));
    }
}

#[test]
fn contenu_sans_fuite() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("content");
    for f in std::fs::read_dir(dir).unwrap() {
        let p = f.unwrap().path();
        let t = std::fs::read_to_string(&p).unwrap_or_default();
        assert_eq!(suspect(&t), None, "{}", p.display());
    }
}

#[test]
fn tout_est_traduit_en_anglais() {
    let c = contenu().unwrap();
    for s in &c.services {
        assert!(s.usage_en.is_some(), "service {} sans usage_en", s.nom);
    }
    for s in &c.sites {
        assert!(s.phrase_en.is_some(), "site {} sans phrase_en", s.nom);
    }
    for m in &c.machines {
        assert!(m.nom_en.is_some() && m.role_en.is_some(), "machine {} sans traduction", m.nom);
        assert_eq!(m.caracteristiques_en.as_ref().map(Vec::len), Some(m.caracteristiques.len()), "caractéristiques de {}", m.nom);
    }
    for x in &c.coulisses {
        assert!(x.titre_en.is_some() && x.quoi_en.is_some() && x.apport_en.is_some(), "coulisse {} sans traduction", x.titre);
    }
    for x in &c.chiffres {
        assert!(x.libelle_en.is_some() && x.detail_en.is_some(), "chiffre {} sans traduction", x.libelle);
    }
}
