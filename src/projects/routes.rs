// src/projects/routes.rs
use axum::{Router, extract::Path, routing::{get, post}};
use super::handlers;
pub fn router() -> Router {
    Router::new()
        .route("/project/{project_id}", get(handlers::get_project))
        //.route("/project/create", post(handlers::create_project))
}
