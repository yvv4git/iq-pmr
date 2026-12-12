use uuid::Uuid;

use crate::domain::Session;

pub trait SessionRepository: Send + Sync {
    fn create(&self, total: usize) -> Session;

    fn get(&self, id: Uuid) -> Option<Session>;

    fn save(&self, session: &Session);
}
