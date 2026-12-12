use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: Uuid,
    pub answers: Vec<Option<usize>>,
    pub current: usize,
    pub finished: bool,
}

impl Session {
    pub fn answered(&self) -> usize {
        self.answers
            .iter()
            .filter(|answer| answer.is_some())
            .count()
    }

    pub fn next_number(&self) -> u32 {
        self.current as u32 + 1
    }
}
