use homelab::kuma::parse;

fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn sondes() {
    let k = parse(&fx("kuma_page.json"), &fx("kuma_heartbeat.json")).unwrap();
    assert_eq!(k.sondes.len(), 4);
    let s = |n: &str| k.sondes.iter().find(|s| s.nom == n).unwrap().clone();
    assert!(s("arthurp.fr (hub)").en_ligne, "le dernier battement compte");
    assert_eq!(s("arthurp.fr (hub)").dispo_24h, Some(0.9986));
    assert_eq!(s("regates").dispo_24h, Some(1.0));
    assert!(!s("immich").en_ligne);
    let j = s("jellyfin");
    assert!(!j.en_ligne);
    assert_eq!(j.dispo_24h, None);
    assert!(parse("{", "{}").is_err());
}
