use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::{Application, SessionState};
use crate::domain::{Item, Score};

#[derive(Debug, Serialize)]
pub struct ItemView {
    pub number: u32,
    pub set: u32,
    pub matrix: Vec<Option<String>>,
    pub missing: usize,
    pub options: Vec<String>,
}

impl ItemView {
    pub fn from_item(item: &Item, application: &Application) -> Self {
        let matrix = item
            .matrix
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                if index == item.missing {
                    None
                } else {
                    Some(application.render_cell(cell))
                }
            })
            .collect();

        let options = item
            .options
            .iter()
            .map(|cell| application.render_cell(cell))
            .collect();

        Self {
            number: item.number,
            set: item.set,
            matrix,
            missing: item.missing,
            options,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SessionView {
    pub session_id: Uuid,
    pub total: usize,
    pub answered: usize,
    pub finished: bool,
    pub item: Option<ItemView>,
}

impl SessionView {
    pub fn from_state(state: &SessionState, application: &Application) -> Self {
        Self {
            session_id: state.session.id,
            total: state.session.answers.len(),
            answered: state.session.answered(),
            finished: state.session.finished,
            item: state
                .item
                .as_ref()
                .map(|item| ItemView::from_item(item, application)),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SubmitAnswerRequest {
    pub number: u32,
    pub option: usize,
}

#[derive(Debug, Serialize)]
pub struct ResultView {
    pub correct: u32,
    pub total: u32,
    pub percentile: u32,
    pub iq: u32,
}

impl From<Score> for ResultView {
    fn from(score: Score) -> Self {
        Self {
            correct: score.correct,
            total: score.total,
            percentile: score.percentile,
            iq: score.iq,
        }
    }
}
