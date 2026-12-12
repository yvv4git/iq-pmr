use std::sync::Arc;

use axum::routing::{get, post};
use axum::Router;

use crate::adaptors::http::handlers;
use crate::application::Application;

pub fn api_router() -> Router<Arc<Application>> {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/api/sessions", post(handlers::create_session))
        .route("/api/sessions/:id", get(handlers::get_session))
        .route("/api/sessions/:id/answers", post(handlers::submit_answer))
        .route("/api/sessions/:id/result", get(handlers::get_result))
}
