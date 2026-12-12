use crate::domain::{Session, SessionError};

pub fn record_answer(
    session: &mut Session,
    number: u32,
    option: usize,
) -> Result<(), SessionError> {
    if session.finished {
        return Err(SessionError::Finished);
    }

    if number == 0 {
        return Err(SessionError::OutOfOrder);
    }

    let index = (number - 1) as usize;
    if index != session.current || index >= session.answers.len() {
        return Err(SessionError::OutOfOrder);
    }

    session.answers[index] = Some(option);
    session.current += 1;

    if session.current >= session.answers.len() {
        session.finished = true;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn session(total: usize) -> Session {
        Session {
            id: Uuid::new_v4(),
            answers: vec![None; total],
            current: 0,
            finished: total == 0,
        }
    }

    #[test]
    fn answers_in_order_finish_session() {
        let mut session = session(2);

        record_answer(&mut session, 1, 2).unwrap();
        assert!(!session.finished);
        assert_eq!(session.current, 1);

        record_answer(&mut session, 2, 0).unwrap();
        assert!(session.finished);
        assert_eq!(session.answered(), 2);
    }

    #[test]
    fn rejects_out_of_order_answer() {
        let mut session = session(2);
        assert_eq!(
            record_answer(&mut session, 2, 0),
            Err(SessionError::OutOfOrder)
        );
    }

    #[test]
    fn rejects_finished_session() {
        let mut session = session(1);
        record_answer(&mut session, 1, 0).unwrap();

        assert_eq!(
            record_answer(&mut session, 1, 0),
            Err(SessionError::Finished)
        );
    }
}
