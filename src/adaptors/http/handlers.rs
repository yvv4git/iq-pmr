use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::adaptors::http::dto::{ResultView, SessionView, SubmitAnswerRequest};
use crate::adaptors::http::error::ApiError;
use crate::application::Application;

pub async fn health() -> StatusCode {
    StatusCode::OK
}

pub async fn create_session(State(application): State<Arc<Application>>) -> Json<SessionView> {
    let state = application.create_session();

    Json(SessionView::from_state(&state, &application))
}

pub async fn get_session(
    State(application): State<Arc<Application>>,
    Path(id): Path<Uuid>,
) -> Result<Json<SessionView>, ApiError> {
    let state = application.get_session(id)?;

    Ok(Json(SessionView::from_state(&state, &application)))
}

pub async fn submit_answer(
    State(application): State<Arc<Application>>,
    Path(id): Path<Uuid>,
    Json(request): Json<SubmitAnswerRequest>,
) -> Result<Json<SessionView>, ApiError> {
    let state = application.submit_answer(id, request.number, request.option)?;

    Ok(Json(SessionView::from_state(&state, &application)))
}

pub async fn get_result(
    State(application): State<Arc<Application>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ResultView>, ApiError> {
    let score = application.result(id)?;

    Ok(Json(ResultView::from(score)))
}
