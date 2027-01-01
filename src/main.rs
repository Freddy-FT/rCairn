use axum::{
    Json, Router, extract::Path, http::StatusCode, response::IntoResponse, routing::{delete, get, post, trace},
};
use serde::{Deserialize, Serialize};
use sqlx::types::Json as SqlxJson;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;
mod core;
use core::routes as core_routes;
mod projects;
use projects::routes as projects_routes;
mod users;
use users::routes as users_routes;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .merge(core_routes::router())
        .merge(projects_routes::router())
        .merge(users_routes::router());

    let app = app.fallback(handler_404);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    let _ = axum::serve(listener, app).await;
}

pub async fn handler_404() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "nothing to see here\n")
}