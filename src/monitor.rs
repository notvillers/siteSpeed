use crate::{config::Config, db, metrics::FIRST_BYTE_HISTOGRAM};
use chrono::Utc;
use reqwest::Client;
use sqlx::SqlitePool;
use std::time::Instant;
use tokio::time::{sleep, Duration, timeout};
use tracing::{error, info};

pub fn start_monitor(pool: SqlitePool, config: Config) {
    tokio::spawn(async move {
        let client = Client::new();
        let max_duration = Duration::from_secs(60); // 60s timeout

        loop {
            let total_start = Instant::now();
            let first_byte_start = Instant::now();

            // Wrap the request in a timeout
            let result = timeout(max_duration, client.get(&config.target_url).send()).await;

            match result {
                Ok(Ok(response)) => {
                    // Calculate first byte, capped at 60s
                    let first_byte = first_byte_start.elapsed().as_secs_f64().min(60.0);
                    FIRST_BYTE_HISTOGRAM.observe(first_byte);

                    // Await full response (also capped at 60s)
                    let _ = timeout(max_duration, response.bytes())
                        .await
                        .unwrap_or_else(|_| Ok(bytes::Bytes::new()));

                    let total = total_start.elapsed().as_secs_f64().min(60.0);

                    db::insert_measurement(&pool, Utc::now(), first_byte, total).await;
                    info!("Measurement recorded: first_byte = {:.2}s, total = {:.2}s", first_byte, total);
                }
                Ok(Err(e)) => {
                    error!("Request failed: {}", e);
                    // Store max 60s as failed measurement
                    db::insert_measurement(&pool, Utc::now(), 60.0, 60.0).await;
                }
                Err(_) => {
                    // Timeout reached
                    error!("Request timed out after 60 seconds");
                    db::insert_measurement(&pool, Utc::now(), 60.0, 60.0).await;
                }
            }

            sleep(Duration::from_secs(config.interval)).await;
        }
    });
}