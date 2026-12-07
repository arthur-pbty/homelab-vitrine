//! Le dépôt est public : aucune adresse du réseau local ne doit y figurer.
use std::path::Path;

fn fichiers(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let nom = p.file_name().unwrap().to_string_lossy().to_string();
        if nom.starts_with('.') || nom == "target" || nom == "fonts" || nom == "Cargo.lock" {
            continue;
        }
        if p.is_dir() {
            fichiers(&p, out);
        } else {
            out.push(p);
        }
    }
}

#[test]
fn aucune_adresse_locale() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut v = Vec::new();
    fichiers(racine, &mut v);
    let interdits = [["10", ".10."].concat(), ["192", ".168."].concat(), [":", "8006"].concat()];
    for f in v {
        let Ok(t) = std::fs::read_to_string(&f) else { continue };
        for i in &interdits {
            assert!(!t.contains(i.as_str()), "{} contient {i}", f.display());
        }
    }
}
