mod app;
mod config;
mod state;
mod db;
mod routes;

use app::create_app;
use config::AppConfig;
use state::AppState;
use db::pool::create_pool;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let config = AppConfig::from_env();
    let db_pool = create_pool(&config.database_url).await;

    let state = AppState {
        db: db_pool,
    };

    let app = create_app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    tracing::info!("{} running on :3000", config.app_name);

    axum::serve(listener, app).await.unwrap();
}
