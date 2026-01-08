use axum::Router;
use crate::state::AppState;
use crate::routes::create_routes;

pub fn create_app(state: AppState) -> Router {
    Router::new()
        .merge(create_routes())
        .with_state(state)
}
