#[derive(Debug)]
pub enum AppError {
    NotFound,
    Conflict(String),
    BadRequest(String),
}

impl AppError {
    pub fn not_found() -> Self {
        Self::NotFound
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::BadRequest(message.into())
    }
}
