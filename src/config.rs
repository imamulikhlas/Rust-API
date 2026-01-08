use std::env;

#[derive(Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub app_name: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        Self {
            database_url: env::var("DATABASE_URL")
                .expect("DATABASE_URL is required"),
            app_name: env::var("APP_NAME")
                .unwrap_or_else(|_| "API Service".into()),
        }
    }
}
