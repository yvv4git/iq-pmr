#[derive(Debug, PartialEq, Eq)]
pub enum SessionError {
    NotFound,
    Finished,
    OutOfOrder,
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            SessionError::NotFound => "session not found",
            SessionError::Finished => "session is already finished",
            SessionError::OutOfOrder => "answer does not match the current item",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for SessionError {}
