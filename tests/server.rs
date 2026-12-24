use axum::{body::Body, http::Request};
use homelab::{app, AppState};
use tower::ServiceExt;

async fn get(uri: &str) -> axum::response::Response {
    app(AppState::default()).oneshot(Request::get(uri).body(Body::empty()).unwrap()).await.unwrap()
}

#[tokio::test]
async fn css_servi_et_immuable() {
    let r = get("/assets/css/site.css").await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["content-type"], "text/css; charset=utf-8");
    assert!(r.headers()["cache-control"].to_str().unwrap().contains("immutable"));
}

#[tokio::test]
async fn sante() {
    let r = get("/healthz").await;
    assert_eq!(r.status(), 200);
}

#[tokio::test]
async fn introuvable_et_en_tetes() {
    let r = get("/nexiste-pas").await;
    assert_eq!(r.status(), 404);
    for h in ["content-security-policy", "x-content-type-options", "x-frame-options", "referrer-policy"] {
        assert!(r.headers().contains_key(h), "{h} manquant");
    }
    assert_eq!(r.headers()["x-frame-options"], "DENY");
}

#[tokio::test]
async fn pages_legales() {
    for (chemin, titre) in [("/mentions-legales", "Mentions légales"), ("/confidentialite", "Confidentialité")] {
        let r = get(chemin).await;
        assert_eq!(r.status(), 200, "{chemin}");
        let corps = String::from_utf8(http_body_util::BodyExt::collect(r.into_body()).await.unwrap().to_bytes().to_vec()).unwrap();
        assert!(corps.contains(&format!("<h1>{titre}</h1>")), "{chemin}");
        assert!(corps.contains(&format!(r#"<link rel="canonical" href="https://homelab.arthurp.fr{chemin}">"#)), "canonique de {chemin}");
        assert!(corps.contains(r#"href="/mentions-legales""#) && corps.contains(r#"href="/confidentialite""#), "liens du pied absents sur {chemin}");
    }
}

async fn texte(r: axum::response::Response) -> String {
    String::from_utf8(http_body_util::BodyExt::collect(r.into_body()).await.unwrap().to_bytes().to_vec()).unwrap()
}

#[tokio::test]
async fn pages_anglaises() {
    for (chemin, titre) in [("/en/", ""), ("/en/legal-notice", "<h1>Legal notice</h1>"), ("/en/privacy", "<h1>Privacy</h1>")] {
        let r = get(chemin).await;
        assert_eq!(r.status(), 200, "{chemin}");
        assert_eq!(r.headers()["content-language"], "en", "{chemin}");
        let corps = texte(r).await;
        assert!(corps.contains(r#"<html lang="en">"#) && corps.contains(titre), "{chemin}");
        assert!(corps.contains(r#"href="/en/legal-notice""#) && corps.contains(r#"href="/en/privacy""#), "liens du pied sur {chemin}");
    }
    assert_eq!(get("/").await.headers()["content-language"], "fr");
    let r = get("/en").await;
    assert_eq!(r.status(), 308);
    assert_eq!(r.headers()["location"], "/en/");
    let r = get("/en/nimporte").await;
    assert_eq!(r.status(), 404);
    assert_eq!(r.headers()["content-language"], "en");
    assert!(texte(r).await.contains("Page not found"));
}

#[tokio::test]
async fn sitemap_bilingue() {
    let corps = texte(get("/sitemap.xml").await).await;
    assert_eq!(corps.matches("<loc>").count(), 6 + 2 * 26);
    for c in ["/en/", "/en/legal-notice", "/en/privacy", "/mentions-legales", "/services/immich", "/en/services/pi-hole"] {
        assert!(corps.contains(&format!("<loc>https://homelab.arthurp.fr{c}</loc>")), "{c}");
    }
    assert!(corps.contains(r#"hreflang="x-default""#));
}

#[tokio::test]
async fn page_introuvable_habillee() {
    for (chemin, titre, retour) in [("/nexiste-pas", "<h1>Page introuvable</h1>", r#"href="/""#), ("/en/nope", "<h1>Page not found</h1>", r#"href="/en/""#)] {
        let r = get(chemin).await;
        assert_eq!(r.status(), 404, "{chemin}");
        let corps = texte(r).await;
        assert!(corps.contains(titre) && corps.contains(retour) && corps.contains("css/site.css") && corps.contains("mes-sites"), "{chemin}");
        assert!(corps.contains(r#"<meta name="robots" content="noindex">"#), "{chemin} ne doit pas être indexée");
        assert!(!corps.contains(r#"rel="canonical""#), "{chemin} n'a pas d'adresse officielle");
    }
    assert!(!texte(get("/").await).await.contains("noindex"));
}

#[tokio::test]
async fn lien_evitement() {
    assert!(texte(get("/").await).await.contains(r##"<a class="skip-link" href="#contenu">Aller au contenu principal</a>"##));
    assert!(texte(get("/en/").await).await.contains(r##"<a class="skip-link" href="#contenu">Skip to main content</a>"##));
}

#[tokio::test]
async fn pages_des_services() {
    for (chemin, langue) in [("/services/immich", "lang=\"fr\""), ("/en/services/immich", "lang=\"en\"")] {
        let r = get(chemin).await;
        assert_eq!(r.status(), 200, "{chemin}");
        assert!(texte(r).await.contains(langue), "{chemin}");
    }
    for chemin in ["/services/inconnu", "/en/services/inconnu", "/services/", "/services/..%2Fservices.toml"] {
        assert_eq!(get(chemin).await.status(), 404, "{chemin}");
    }
}
