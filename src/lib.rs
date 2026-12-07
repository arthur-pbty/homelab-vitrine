//! homelab.arthurp.fr : le homelab d'Arthur Puechberty, en direct.

pub mod assets;
pub mod collecte;
pub mod contenu;
pub mod etat;
pub mod kuma;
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

/// Pages construites (remplacé à l'étape des pages).
#[derive(Default)]
pub struct Site;

pub use etat::Etat;

#[derive(Clone)]
pub struct AppState {
    pub site: Arc<RwLock<Option<Site>>>,
    pub etat: Arc<RwLock<Etat>>,
    pub contenu: Arc<contenu::Contenu>,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            site: Default::default(),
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

async fn accueil(State(_s): State<AppState>) -> Response {
    html(StatusCode::OK, "<!DOCTYPE html><title>Homelab</title>".into(), "public, max-age=60")
}

async fn healthz() -> Response {
    ([(header::CACHE_CONTROL, "no-store")], "ok\n").into_response()
}

async fn introuvable() -> Response {
    html(StatusCode::NOT_FOUND, "<!DOCTYPE html><title>Page introuvable</title><p>Page introuvable.</p>".into(), "public, max-age=60")
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(accueil))
        .route("/healthz", get(healthz))
        .route("/etat.json", get(etat_json))
        .route("/assets/{*path}", get(assets::servir))
        .fallback(introuvable)
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
