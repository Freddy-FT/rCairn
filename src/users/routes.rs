// src/users/routes.rs
use axum::{Router, extract::Path, routing::{get, post}};
use super::handlers;
pub fn router() -> Router {
    Router::new()
        .route("/user/{user_id}", get(handlers::get_user))
        .route("/user/create_user", post(handlers::create_user))
        // .route("/user/{user_id}/delete", delete(delete_user))
}
