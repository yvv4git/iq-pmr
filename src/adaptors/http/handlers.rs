use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::adaptors::http::dto::{ResultView, SessionView, SubmitAnswerRequest};
use crate::adaptors::http::error::ApiError;
use crate::adaptors::http::HttpState;
use crate::domain::Locale;

pub async fn health() -> StatusCode {
    StatusCode::OK
}

pub async fn dictionary(
    State(state): State<Arc<HttpState>>,
    Path(lang): Path<String>,
) -> Json<HashMap<String, String>> {
    let locale = Locale::from_code(&lang).unwrap_or_default();

    Json(state.dictionary(locale))
}

pub async fn create_session(State(state): State<Arc<HttpState>>) -> Json<SessionView> {
    let session = state.application.create_session();

    Json(SessionView::from_state(&session, &state.application))
}

pub async fn get_session(
    State(state): State<Arc<HttpState>>,
    locale: Locale,
    Path(id): Path<Uuid>,
) -> Result<Json<SessionView>, ApiError> {
    let session = state
        .application
        .get_session(id)
        .map_err(|error| state.error(error, locale))?;

    Ok(Json(SessionView::from_state(&session, &state.application)))
}

pub async fn submit_answer(
    State(state): State<Arc<HttpState>>,
    locale: Locale,
    Path(id): Path<Uuid>,
    Json(request): Json<SubmitAnswerRequest>,
) -> Result<Json<SessionView>, ApiError> {
    let session = state
        .application
        .submit_answer(id, request.number, request.option)
        .map_err(|error| state.error(error, locale))?;

    Ok(Json(SessionView::from_state(&session, &state.application)))
}

pub async fn get_result(
    State(state): State<Arc<HttpState>>,
    locale: Locale,
    Path(id): Path<Uuid>,
) -> Result<Json<ResultView>, ApiError> {
    let score = state
        .application
        .result(id)
        .map_err(|error| state.error(error, locale))?;

    Ok(Json(ResultView::from(score)))
}
