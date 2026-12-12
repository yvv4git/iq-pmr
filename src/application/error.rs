#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    NotFound,
    UnknownItem(u32),
    OptionOutOfRange(usize),
    AlreadyFinished,
    OutOfOrder,
    NotFinished,
}
