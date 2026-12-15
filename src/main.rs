mod config;
mod db;
mod monitor;
mod routes;
mod metrics;

use axum::serve;
use config::Config;
use sqlx::SqlitePool;
use std::path::PathBuf;
use tokio::signal;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Load configuration from .env
    let config = Config::from_env();

    // Build path to database file relative to project folder
    let mut db_path = PathBuf::from(&config.database_dir);
    db_path.push("speed.db");

    println!("title: {}", config.title);
    // Ensure parent directory exists
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).expect("Failed to create database directory");
    }

    // Pre-create database file if it doesn't exist
    if !db_path.exists() {
        std::fs::File::create(&db_path).expect("Failed to create database file");
    }

    // SQLite URL: use forward slashes (Windows-safe), no absolute path / file://
    let database_url = format!("sqlite:{}", db_path.to_string_lossy().replace("\\", "/"));

    println!("Current dir: {:?}", std::env::current_dir().unwrap());
    println!("Using database file: {}", database_url);

    // Connect to SQLite
    let pool = SqlitePool::connect(&database_url)
        .await
        .expect("Failed to connect to SQLite database");

    // Initialize database tables
    db::init_db(&pool).await;

    // Register metrics up front so /metrics lists them before the first
    // successful measurement (failed requests never touch the histogram).
    once_cell::sync::Lazy::force(&metrics::FIRST_BYTE_HISTOGRAM);

    // Start background monitor
    monitor::start_monitor(pool.clone(), config.clone());

    // Build and run the web app
    let app = routes::routes(pool);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port))
        .await
        .unwrap();

    println!("Running on http://0.0.0.0:{}", config.port);

    serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    signal::ctrl_c().await.unwrap();
    println!("Shutting down...");
}