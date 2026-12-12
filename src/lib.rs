//! homelab.arthurp.fr : le homelab d'Arthur Puechberty, en direct.

pub mod assets;
pub mod collecte;
pub mod contenu;
pub mod etat;
pub mod kuma;
pub mod langue;
pub mod pages;
pub mod proxmox;

use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use std::sync::Arc;
use tokio::sync::RwLock;

pub const CSP: &str = "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'";

pub use etat::Etat;
pub use langue::Langue;

#[derive(Clone)]
pub struct AppState {
    pub etat: Arc<RwLock<Etat>>,
    pub contenu: Arc<contenu::Contenu>,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            etat: Default::default(),
            contenu: Arc::new(contenu::contenu().expect("contenu embarqué valide (vérifié par les tests)")),
        }
    }
}

async fn etat_json(State(s): State<AppState>) -> Response {
    let v = collecte::publiable(&*s.etat.read().await, &s.contenu);
    ([(header::CACHE_CONTROL, "no-store")], axum::Json(v)).into_response()
}

async fn securite(req: Request, next: Next) -> Response {
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    h.insert("content-security-policy", HeaderValue::from_static(CSP));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert("referrer-policy", HeaderValue::from_static("strict-origin-when-cross-origin"));
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    r
}

pub(crate) fn html(code: StatusCode, corps: String, cache: &'static str) -> Response {
    let mut r = (code, Html(corps)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    r
}

/// Page HTML avec l'en-tête Content-Language.
fn page_html(l: Langue, corps: String, cache: &'static str) -> Response {
    let mut r = html(StatusCode::OK, corps, cache);
    r.headers_mut().insert(header::CONTENT_LANGUAGE, HeaderValue::from_static(l.code()));
    r
}

async fn accueil(State(s): State<AppState>) -> Response {
    page_html(Langue::Fr, pages::page_accueil(&s.contenu, &*s.etat.read().await, Langue::Fr), "public, max-age=60")
}

async fn accueil_en(State(s): State<AppState>) -> Response {
    page_html(Langue::En, pages::page_accueil(&s.contenu, &*s.etat.read().await, Langue::En), "public, max-age=60")
}

async fn mentions_legales() -> Response {
    page_html(Langue::Fr, pages::mentions_legales(), "public, max-age=600")
}

async fn legal_notice() -> Response {
    page_html(Langue::En, pages::page_mentions_legales(Langue::En), "public, max-age=600")
}

async fn confidentialite() -> Response {
    page_html(Langue::Fr, pages::confidentialite(), "public, max-age=600")
}

async fn privacy() -> Response {
    page_html(Langue::En, pages::page_confidentialite(Langue::En), "public, max-age=600")
}

/// /en sans barre finale : redirection permanente vers /en/.
async fn vers_en() -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, "/en/")]).into_response()
}

async fn healthz() -> Response {
    ([(header::CACHE_CONTROL, "no-store")], "ok\n").into_response()
}

async fn favicon() -> Response {
    assets::servir(axum::extract::Path("favicon.ico".to_string())).await
}

async fn robots() -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], format!("User-agent: *\nAllow: /\nDisallow: /healthz\nSitemap: {}/sitemap.xml\n", pages::SITE)).into_response()
}

/// Date de démarrage du conteneur, c'est-à-dire du dernier déploiement : le contenu (machines,
/// services, textes) est embarqué dans le binaire et ne change qu'à une mise à jour.
static DEMARRAGE: std::sync::LazyLock<chrono::NaiveDate> = std::sync::LazyLock::new(|| chrono::Utc::now().date_naive());

async fn sitemap() -> Response {
    let mut corps = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">");
    for (fr, en) in [("/", "/en/"), ("/mentions-legales", "/en/legal-notice"), ("/confidentialite", "/en/privacy")] {
        let site = pages::SITE;
        let alternes = format!("<xhtml:link rel=\"alternate\" hreflang=\"fr\" href=\"{site}{fr}\"/><xhtml:link rel=\"alternate\" hreflang=\"en\" href=\"{site}{en}\"/><xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{site}{fr}\"/>");
        for chemin in [fr, en] {
            corps.push_str(&format!("<url><loc>{site}{chemin}</loc><lastmod>{}</lastmod>{alternes}</url>", *DEMARRAGE));
        }
    }
    corps.push_str("</urlset>");
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], corps).into_response()
}

async fn introuvable(uri: axum::http::Uri) -> Response {
    let (l, corps) = if uri.path().starts_with("/en/") {
        (Langue::En, "<!DOCTYPE html><html lang=\"en\"><title>Page not found</title><p>Page not found. <a href=\"/en/\">Back to home</a></p></html>")
    } else {
        (Langue::Fr, "<!DOCTYPE html><html lang=\"fr\"><title>Page introuvable</title><p>Page introuvable. <a href=\"/\">Retour à l'accueil</a></p></html>")
    };
    let mut r = html(StatusCode::NOT_FOUND, corps.into(), "public, max-age=60");
    r.headers_mut().insert(header::CONTENT_LANGUAGE, HeaderValue::from_static(l.code()));
    r
}

pub fn app(state: AppState) -> Router {
    std::sync::LazyLock::force(&DEMARRAGE);
    Router::new()
        .route("/", get(accueil))
        .route("/mentions-legales", get(mentions_legales))
        .route("/confidentialite", get(confidentialite))
        .route("/en", get(vers_en))
        .route("/en/", get(accueil_en))
        .route("/en/legal-notice", get(legal_notice))
        .route("/en/privacy", get(privacy))
        .route("/healthz", get(healthz))
        .route("/etat.json", get(etat_json))
        .route("/assets/{*path}", get(assets::servir))
        .route("/favicon.ico", get(favicon))
        .route("/robots.txt", get(robots))
        .route("/sitemap.xml", get(sitemap))
        .fallback(introuvable)
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
