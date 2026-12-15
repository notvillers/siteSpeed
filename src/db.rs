use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

#[derive(sqlx::FromRow, serde::Serialize)]
pub struct Measurement {
    pub id: i64,
    pub timestamp: DateTime<Utc>,
    pub first_byte: f64,
    pub total: f64,
}

/// Slim row for `/api/data_simple`: only what's needed to plot total time.
#[derive(sqlx::FromRow, serde::Serialize)]
pub struct MeasurementSimple {
    pub timestamp: DateTime<Utc>,
    pub total: f64,
}

pub async fn init_db(pool: &SqlitePool) {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS measurements (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL,
            first_byte REAL NOT NULL,
            total REAL NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await
    .unwrap();
}

pub async fn insert_measurement(
    pool: &SqlitePool,
    timestamp: DateTime<Utc>,
    first_byte: f64,
    total: f64,
) {
    sqlx::query(
        "INSERT INTO measurements (timestamp, first_byte, total) VALUES (?, ?, ?)",
    )
    .bind(timestamp)
    .bind(first_byte)
    .bind(total)
    .execute(pool)
    .await
    .unwrap();
}

pub async fn get_last(pool: &SqlitePool, limit: i64) -> Vec<Measurement> {
    sqlx::query_as::<_, Measurement>(
        "SELECT * FROM measurements ORDER BY id DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Measurements from the last 24 hours (rolling window, UTC), newest first.
/// Compared via julianday() so it doesn't depend on the stored RFC3339 string
/// format (variable fractional digits, `+00:00` suffix).
pub async fn get_last_day_simple(pool: &SqlitePool) -> Vec<MeasurementSimple> {
    sqlx::query_as::<_, MeasurementSimple>(
        "SELECT timestamp, total FROM measurements \
         WHERE julianday(timestamp) >= julianday('now', '-1 day') \
         ORDER BY julianday(timestamp) DESC",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}