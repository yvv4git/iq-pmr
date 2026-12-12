pub mod dto;
pub mod error;
pub mod handlers;
pub mod locale;
pub mod routes;

use std::collections::HashMap;
use std::sync::Arc;

use axum::http::header;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;

use crate::adaptors::http::error::ApiError;
use crate::application::{AppError, Application};
use crate::domain::Locale;
use crate::ports::Translator;

pub struct HttpState {
    pub application: Arc<Application>,
    pub translator: Arc<dyn Translator>,
}

impl HttpState {
    pub fn new(application: Arc<Application>, translator: Arc<dyn Translator>) -> Self {
        Self {
            application,
            translator,
        }
    }

    pub fn error(&self, error: AppError, locale: Locale) -> ApiError {
        ApiError::from_app(error, locale, &*self.translator)
    }

    pub fn dictionary(&self, locale: Locale) -> HashMap<String, String> {
        self.translator.dictionary(locale)
    }
}

pub fn build_router(application: Arc<Application>, translator: Arc<dyn Translator>) -> Router {
    let state = Arc::new(HttpState::new(application, translator));

    Router::new()
        .route("/", get(index))
        .route("/app.js", get(app_js))
        .route("/style.css", get(style_css))
        .merge(routes::api_router())
        .with_state(state)
}

async fn index() -> Html<&'static str> {
    Html(include_str!("assets/index.html"))
}

async fn app_js() -> Response {
    asset(
        "application/javascript; charset=utf-8",
        include_str!("assets/app.js"),
    )
}

async fn style_css() -> Response {
    asset("text/css; charset=utf-8", include_str!("assets/style.css"))
}

fn asset(content_type: &'static str, body: &'static str) -> Response {
    ([(header::CONTENT_TYPE, content_type)], body).into_response()
}
