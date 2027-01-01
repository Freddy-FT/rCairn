// src/users/handlers.rs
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

pub async fn get_user(Path(user_id): Path<Uuid>) -> (StatusCode, Json<User>) {
    // get username in DB

    let user = User {
        id: user_id,
        username: "hello".to_string(),
    };

    (StatusCode::OK, Json(user))
}

pub async fn create_user(Json(payload): Json<CreateUser>) -> (StatusCode, Json<User>) {
    let user_uuid = Uuid::new_v4();
    let user = User {
        id: user_uuid,
        username: payload.username,
    };

    (StatusCode::CREATED, Json(user))
}



#[derive(Deserialize)]
pub struct CreateUser {
    username: String,
}

#[derive(Serialize)]
pub struct User {
    id: Uuid,
    username: String,
}
