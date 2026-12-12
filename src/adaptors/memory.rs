use std::collections::HashMap;
use std::sync::RwLock;

use uuid::Uuid;

use crate::domain::Session;
use crate::ports::SessionRepository;

#[derive(Debug, Default)]
pub struct MemorySessionStore {
    sessions: RwLock<HashMap<Uuid, Session>>,
}

impl MemorySessionStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SessionRepository for MemorySessionStore {
    fn create(&self, total: usize) -> Session {
        let session = Session {
            id: Uuid::new_v4(),
            answers: vec![None; total],
            current: 0,
            finished: total == 0,
        };

        self.save(&session);
        session
    }

    fn get(&self, id: Uuid) -> Option<Session> {
        self.sessions
            .read()
            .expect("session store lock poisoned")
            .get(&id)
            .cloned()
    }

    fn save(&self, session: &Session) {
        self.sessions
            .write()
            .expect("session store lock poisoned")
            .insert(session.id, session.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_reads_session() {
        let store = MemorySessionStore::new();
        let session = store.create(3);

        assert_eq!(store.get(session.id), Some(session));
        assert!(store.get(Uuid::new_v4()).is_none());
    }

    #[test]
    fn empty_session_is_finished() {
        let store = MemorySessionStore::new();
        let session = store.create(0);

        assert!(session.finished);
    }

    #[test]
    fn saves_updated_session() {
        let store = MemorySessionStore::new();
        let mut session = store.create(1);

        session.answers[0] = Some(2);
        session.current = 1;
        session.finished = true;
        store.save(&session);

        assert_eq!(store.get(session.id), Some(session));
    }
}
