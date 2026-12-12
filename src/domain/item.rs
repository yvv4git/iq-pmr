use serde::{Deserialize, Serialize};

use super::Cell;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub number: u32,
    pub set: u32,
    pub matrix: Vec<Cell>,
    pub missing: usize,
    pub options: Vec<Cell>,
    pub correct: usize,
}
