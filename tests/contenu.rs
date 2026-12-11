use homelab::contenu::{contenu, suspect};
use std::collections::HashSet;

#[test]
fn charge_tout() {
    let c = contenu().unwrap();
    assert!(c.services.len() >= 20, "{} services", c.services.len());
    assert_eq!(c.sites.len(), 8);
    assert!(!c.machines.is_empty());
    assert!(!c.coulisses.is_empty());
    let vmids: HashSet<u32> = c.services.iter().map(|s| s.vmid).collect();
    assert_eq!(vmids.len(), c.services.len(), "VMID en double");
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
