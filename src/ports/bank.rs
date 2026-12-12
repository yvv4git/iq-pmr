use crate::domain::Item;

pub trait Bank: Send + Sync {
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn get(&self, number: u32) -> Option<&Item>;

    fn items(&self) -> &[Item];
}
