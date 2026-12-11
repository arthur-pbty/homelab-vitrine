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
