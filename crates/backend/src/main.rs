mod agent;
mod dotenv;
mod models;
mod routers;
mod trace;

use anyhow::Result;
use axum::Router;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;

use crate::dotenv::{host, port};

#[tokio::main]
async fn main() -> Result<()> {
    trace::init_tracing();

    dotenv::load_env()?;
    let app = Router::new()
        .merge(routers::routers())
        .layer(TraceLayer::new_for_http());
    let listener = TcpListener::bind(format!("{}:{}", host(), port())).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
