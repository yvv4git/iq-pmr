use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use iq_pmr::adaptors::bank::JsonBank;
use iq_pmr::adaptors::http::build_router;
use iq_pmr::adaptors::i18n::Catalog;
use iq_pmr::adaptors::memory::MemorySessionStore;
use iq_pmr::adaptors::svg::SvgRenderer;
use iq_pmr::application::Application;
use iq_pmr::ports::Bank;
use serde_json::Value;
use tower::ServiceExt;

fn app() -> Router {
    let bank = Arc::new(JsonBank::load());
    let sessions = Arc::new(MemorySessionStore::new());
    let renderer = Arc::new(SvgRenderer);
    let application = Arc::new(Application::new(bank, sessions, renderer));
    let translator = Arc::new(Catalog::load());

    build_router(application, translator)
}

async fn json(response: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&bytes).expect("json")
}

#[tokio::test]
async fn health_is_ok() {
    let response = app()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn full_session_flow() {
    let app = app();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let view = json(response).await;
    let session_id = view["session_id"].as_str().unwrap().to_string();
    let total = view["total"].as_u64().unwrap() as u32;
    let mut number = view["item"]["number"].as_u64().unwrap() as u32;
    assert!(total > 0);

    let bank = JsonBank::load();

    loop {
        let item = bank.get(number).expect("item exists");
        let payload = serde_json::json!({ "number": number, "option": item.correct });

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/sessions/{session_id}/answers"))
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let view = json(response).await;
        if view["finished"].as_bool().unwrap() {
            break;
        }

        number = view["item"]["number"].as_u64().unwrap() as u32;
    }

    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{session_id}/result"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let result = json(response).await;
    assert_eq!(result["correct"].as_u64().unwrap(), total as u64);
    assert_eq!(result["iq"].as_u64().unwrap(), 150);
}

#[tokio::test]
async fn result_requires_finished_session() {
    let app = app();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let view = json(response).await;
    let session_id = view["session_id"].as_str().unwrap().to_string();

    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{session_id}/result"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn unknown_session_is_not_found() {
    let response = app()
        .oneshot(
            Request::builder()
                .uri("/api/sessions/00000000-0000-0000-0000-000000000000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn dictionary_returns_english_messages() {
    let response = app()
        .oneshot(
            Request::builder()
                .uri("/api/i18n/en")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let dictionary = json(response).await;
    assert_eq!(dictionary["intro.start"], "Start test");
    assert_eq!(dictionary["game.progress"], "Item {answered} of {total}");
}

#[tokio::test]
async fn error_is_localized_by_query_parameter() {
    let response = app()
        .oneshot(
            Request::builder()
                .uri("/api/sessions/00000000-0000-0000-0000-000000000000?lang=en")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body = json(response).await;
    assert_eq!(body["error"], "Session not found");
}

#[tokio::test]
async fn error_is_localized_by_accept_language() {
    let response = app()
        .oneshot(
            Request::builder()
                .uri("/api/sessions/00000000-0000-0000-0000-000000000000")
                .header("accept-language", "en-US,en;q=0.9")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body = json(response).await;
    assert_eq!(body["error"], "Session not found");
}
