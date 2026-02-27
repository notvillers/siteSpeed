use std::env;

#[derive(Clone)]
pub struct Config {
    pub port: u16,
    pub target_url: String,
    pub title: String,
    pub interval: u64,
    pub database_dir: String
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        Self {
            port: env::var("PORT").unwrap_or("3000".into()).parse().unwrap(),
            target_url: env::var("TARGET_URL").unwrap(),
            title: env::var("TITLE").unwrap_or("siteSpeed".into()).parse().unwrap(),
            interval: env::var("INTERVAL_SECONDS").unwrap_or("60".into()).parse().unwrap(),
            database_dir: env::var("DATABASE_DIR").unwrap_or("data".into()),
        }
    }
}