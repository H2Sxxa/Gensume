use axum::{Router, routing::get};

async fn healthz() -> &'static str {
    "OK"
}

pub fn routers() -> Router {
    Router::new().route("/healthz", get(healthz))
}
