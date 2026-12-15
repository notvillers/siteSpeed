use axum::{extract::State, routing::get, Json, Router};
use sqlx::SqlitePool;
use tower_http::services::ServeDir;

use crate::{db, metrics};
use crate::config::Config;

pub fn routes(pool: SqlitePool) -> Router {
    Router::new()
        .route("/api/data", get(get_data))
        .route("/api/data_simple", get(get_data_simple))
        .route("/metrics", get(metrics_endpoint))
        .route("/title", get(get_title))
        .nest_service("/", ServeDir::new("static"))
        .with_state(pool)
}


async fn get_data(State(pool): State<SqlitePool>) -> Json<Vec<db::Measurement>> {
    Json(db::get_last(&pool, 200).await)
}


async fn get_data_simple(State(pool): State<SqlitePool>) -> Json<Vec<db::MeasurementSimple>> {
    Json(db::get_last_day_simple(&pool).await)
}


async fn metrics_endpoint() -> String {
    metrics::metrics_handler()
}


async fn get_title() -> String {
    Config::from_env().title
}
