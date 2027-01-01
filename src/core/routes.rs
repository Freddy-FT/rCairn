// src/core/routes.rs
use axum::{Router, extract::Path, routing::{get, post}};
use super::handlers;
pub fn router() -> Router {
    Router::new()
        .route("/", get(handlers::get_root))
}
