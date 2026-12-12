use crate::domain::Cell;

pub trait Renderer: Send + Sync {
    fn render_cell(&self, cell: &Cell) -> String;
}
