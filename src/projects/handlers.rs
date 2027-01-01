// src/projects/handlers.rs
use axum::{
    Json, Router,
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, trace},
};
use serde::{Deserialize, Serialize};
use sqlx::types::Json as SqlxJson;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

pub async fn get_project(Path(project_id): Path<Uuid>) -> (StatusCode, Json<Project>) {
    let project = Project { id: project_id };
    (StatusCode::FOUND, Json(project))
}

#[derive(Serialize)]
pub struct Project {
    id: Uuid,
}
