pub mod error;

use std::sync::Arc;

use uuid::Uuid;

use crate::core;
use crate::domain::{Cell, Item, Score, Session, SessionError};
use crate::ports::{Bank, Renderer, SessionRepository};

pub use error::AppError;

pub struct SessionState {
    pub session: Session,
    pub item: Option<Item>,
}

pub struct Application {
    bank: Arc<dyn Bank>,
    sessions: Arc<dyn SessionRepository>,
    renderer: Arc<dyn Renderer>,
}

impl Application {
    pub fn new(
        bank: Arc<dyn Bank>,
        sessions: Arc<dyn SessionRepository>,
        renderer: Arc<dyn Renderer>,
    ) -> Self {
        Self {
            bank,
            sessions,
            renderer,
        }
    }

    pub fn total(&self) -> usize {
        self.bank.len()
    }

    pub fn render_cell(&self, cell: &Cell) -> String {
        self.renderer.render_cell(cell)
    }

    pub fn create_session(&self) -> SessionState {
        let session = self.sessions.create(self.bank.len());
        let item = self.current_item(&session);

        SessionState { session, item }
    }

    pub fn get_session(&self, id: Uuid) -> Result<SessionState, AppError> {
        let session = self.sessions.get(id).ok_or_else(AppError::not_found)?;
        let item = self.current_item(&session);

        Ok(SessionState { session, item })
    }

    pub fn submit_answer(
        &self,
        id: Uuid,
        number: u32,
        option: usize,
    ) -> Result<SessionState, AppError> {
        let mut session = self.sessions.get(id).ok_or_else(AppError::not_found)?;

        let item = self
            .bank
            .get(number)
            .ok_or_else(|| AppError::bad_request(format!("unknown item {number}")))?;

        if option >= item.options.len() {
            return Err(AppError::bad_request(format!(
                "option {option} is out of range"
            )));
        }

        core::session::record_answer(&mut session, number, option).map_err(map_session_error)?;
        self.sessions.save(&session);

        let item = self.current_item(&session);

        Ok(SessionState { session, item })
    }

    pub fn result(&self, id: Uuid) -> Result<Score, AppError> {
        let session = self.sessions.get(id).ok_or_else(AppError::not_found)?;

        if !session.finished {
            return Err(AppError::conflict("session is not finished"));
        }

        let correct = session
            .answers
            .iter()
            .enumerate()
            .filter_map(|(index, answer)| {
                let item = self.bank.get(index as u32 + 1)?;
                let choice = (*answer)?;
                Some((choice == item.correct) as u32)
            })
            .sum();

        Ok(core::score(correct, self.bank.len() as u32))
    }

    fn current_item(&self, session: &Session) -> Option<Item> {
        if session.finished {
            return None;
        }

        self.bank.get(session.next_number()).cloned()
    }
}

fn map_session_error(error: SessionError) -> AppError {
    match error {
        SessionError::NotFound => AppError::not_found(),
        SessionError::Finished => AppError::conflict(error.to_string()),
        SessionError::OutOfOrder => AppError::bad_request(error.to_string()),
    }
}
