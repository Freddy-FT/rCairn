// src/core/handlers.rs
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

pub async fn get_root() -> &'static str {
    "Hello World\n"
}

