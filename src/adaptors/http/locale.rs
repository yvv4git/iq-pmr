use std::convert::Infallible;

use axum::async_trait;
use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;

use crate::domain::Locale;

#[async_trait]
impl<S> FromRequestParts<S> for Locale
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(resolve(parts))
    }
}

fn resolve(parts: &Parts) -> Locale {
    query_locale(parts.uri.query())
        .or_else(|| cookie_locale(parts))
        .or_else(|| header_locale(parts))
        .unwrap_or_default()
}

fn query_locale(query: Option<&str>) -> Option<Locale> {
    for pair in query?.split('&') {
        let mut parts = pair.splitn(2, '=');
        if parts.next() == Some("lang") {
            return parts.next().and_then(Locale::from_code);
        }
    }

    None
}

fn cookie_locale(parts: &Parts) -> Option<Locale> {
    let header = parts.headers.get(header::COOKIE)?.to_str().ok()?;

    for pair in header.split(';') {
        let mut parts = pair.trim().splitn(2, '=');
        if parts.next() == Some("pmr_lang") {
            return parts.next().and_then(Locale::from_code);
        }
    }

    None
}

fn header_locale(parts: &Parts) -> Option<Locale> {
    let value = parts.headers.get(header::ACCEPT_LANGUAGE)?.to_str().ok()?;

    Locale::from_accept_language(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_language_from_query() {
        assert_eq!(query_locale(Some("a=1&lang=en")), Some(Locale::En));
        assert_eq!(query_locale(Some("lang=ru")), Some(Locale::Ru));
        assert_eq!(query_locale(Some("lang=de")), None);
        assert_eq!(query_locale(Some("lang")), None);
        assert_eq!(query_locale(None), None);
    }
}
