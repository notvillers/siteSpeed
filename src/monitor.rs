use crate::{config::Config, db, metrics::FIRST_BYTE_HISTOGRAM};
use chrono::Utc;
use reqwest::Client;
use sqlx::SqlitePool;
use std::time::Instant;
use tokio::time::{sleep, Duration};
use tracing::{error, info};

pub fn start_monitor(pool: SqlitePool, config: Config) {
    tokio::spawn(async move {
        let client = Client::new();

        loop {
            let total_start = Instant::now();
            let first_byte_start = Instant::now();

            match client.get(&config.target_url).send().await {
                Ok(response) => {
                    let first_byte = first_byte_start.elapsed().as_secs_f64();
                    FIRST_BYTE_HISTOGRAM.observe(first_byte);

                    let _ = response.bytes().await;
                    let total = total_start.elapsed().as_secs_f64();

                    db::insert_measurement(
                        &pool,
                        Utc::now(),
                        first_byte,
                        total,
                    )
                    .await;

                    info!("Measurement recorded");
                }
                Err(e) => error!("Request failed: {}", e),
            }

            sleep(Duration::from_secs(config.interval)).await;
        }
    });
}