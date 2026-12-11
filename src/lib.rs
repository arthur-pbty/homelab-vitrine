//! homelab.arthurp.fr : le homelab d'Arthur Puechberty, en direct.

pub mod assets;
pub mod collecte;
pub mod contenu;
pub mod etat;
pub mod kuma;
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

async fn accueil(State(s): State<AppState>) -> Response {
    let page = pages::accueil(&s.contenu, &*s.etat.read().await);
    html(StatusCode::OK, page, "public, max-age=60")
}

async fn mentions_legales() -> Response {
    html(StatusCode::OK, pages::mentions_legales(), "public, max-age=600")
}

async fn confidentialite() -> Response {
    html(StatusCode::OK, pages::confidentialite(), "public, max-age=600")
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
    let corps = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>{}/</loc><lastmod>{}</lastmod></url></urlset>",
        pages::SITE,
        *DEMARRAGE
    );
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], corps).into_response()
}

async fn introuvable() -> Response {
    html(StatusCode::NOT_FOUND, "<!DOCTYPE html><title>Page introuvable</title><p>Page introuvable.</p>".into(), "public, max-age=60")
}

pub fn app(state: AppState) -> Router {
    std::sync::LazyLock::force(&DEMARRAGE);
    Router::new()
        .route("/", get(accueil))
        .route("/mentions-legales", get(mentions_legales))
        .route("/confidentialite", get(confidentialite))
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
