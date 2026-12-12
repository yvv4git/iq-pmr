use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::application::AppError;
use crate::domain::Locale;
use crate::ports::Translator;

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    pub fn from_app(error: AppError, locale: Locale, translator: &dyn Translator) -> Self {
        let (status, key, args) = match error {
            AppError::NotFound => (StatusCode::NOT_FOUND, "error.session_not_found", Vec::new()),
            AppError::UnknownItem(number) => (
                StatusCode::BAD_REQUEST,
                "error.unknown_item",
                vec![("number", number.to_string())],
            ),
            AppError::OptionOutOfRange(option) => (
                StatusCode::BAD_REQUEST,
                "error.option_out_of_range",
                vec![("option", option.to_string())],
            ),
            AppError::AlreadyFinished => {
                (StatusCode::CONFLICT, "error.session_finished", Vec::new())
            }
            AppError::OutOfOrder => (
                StatusCode::BAD_REQUEST,
                "error.answer_out_of_order",
                Vec::new(),
            ),
            AppError::NotFinished => (
                StatusCode::CONFLICT,
                "error.session_not_finished",
                Vec::new(),
            ),
        };

        Self {
            status,
            message: translator.translate(locale, key, &args),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adaptors::i18n::Catalog;

    #[test]
    fn localizes_not_found_to_english() {
        let catalog = Catalog::load();
        let error = ApiError::from_app(AppError::NotFound, Locale::En, &catalog);

        assert_eq!(error.status, StatusCode::NOT_FOUND);
        assert_eq!(error.message, "Session not found");
    }

    #[test]
    fn localizes_unknown_item_to_russian() {
        let catalog = Catalog::load();
        let error = ApiError::from_app(AppError::UnknownItem(7), Locale::Ru, &catalog);

        assert_eq!(error.status, StatusCode::BAD_REQUEST);
        assert_eq!(error.message, "Неизвестное задание 7");
    }
}
