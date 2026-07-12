use axum::{Router, routing::any};

pub mod healthz;
pub mod notfound;

pub fn routers() -> axum::Router {
    Router::new()
        .merge(healthz::routers())
        .fallback(any(notfound::notfound))
}
