use axum::{extract::State, routing::get, Json, Router};
use sqlx::SqlitePool;
use tower_http::services::ServeDir;

use crate::{db, metrics};
use crate::config::Config;

#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
    config: Config
}

pub fn routes(pool: SqlitePool) -> Router {
    Router::new()
        .route("/api/data", get(get_data))
        .route("/metrics", get(metrics_endpoint))
        .route("/title", get(get_title))
        .nest_service("/", ServeDir::new("static"))
        .with_state(pool)
}


async fn get_data(State(pool): State<SqlitePool>) -> Json<Vec<db::Measurement>> {
    Json(db::get_last(&pool, 200).await)
}


async fn metrics_endpoint() -> String {
    metrics::metrics_handler()
}


async fn get_title() -> String {
    Config::from_env().title
}


async fn test_now() -> String {
    "".to_string()
}
