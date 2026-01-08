use axum::{
    Router,
    routing::get,
    extract::State,
};
use crate::state::AppState;

pub fn create_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/db-check", get(db_check))
}

async fn db_check(
    State(state): State<AppState>,
) -> &'static str {
    state.db.acquire().await.unwrap();
    "DB OK"
}
