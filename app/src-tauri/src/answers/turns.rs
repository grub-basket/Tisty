use crate::{Answer, Refusal, Session};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Turn {
    pub hand: String,
    pub n: u64,
}

struct Standing {
    hand: String,
    n: u64,
    landed: Option<u64>,
}

#[derive(Default)]
pub struct Turns(std::collections::HashMap<String, Standing>);

impl Turns {
    fn presented(&mut self, file: &str, turn: &Turn) -> Result<(), Refusal> {
        match self.0.get_mut(file) {
            Some(was) if was.hand != turn.hand || turn.n < was.n => {
                Err(Refusal::about("saveLate", file))
            }
            Some(was) => {
                was.n = turn.n;
                Ok(())
            }
            None => {
                self.0.insert(file.to_string(), Standing::of(turn));
                Ok(())
            }
        }
    }

    pub fn opened(&mut self, file: &str, turn: &Turn) {
        match self.0.get_mut(file) {
            Some(was) if was.hand == turn.hand => was.n = was.n.max(turn.n),
            _ => {
                self.0.insert(file.to_string(), Standing::of(turn));
            }
        }
    }

    fn landed(&mut self, file: &str, turn: &Turn) {
        if let Some(was) = self.0.get_mut(file)
            && was.hand == turn.hand
        {
            // With the session let go while a page is written, an older save can end after a newer one.
            was.landed = Some(was.landed.map_or(turn.n, |landed| landed.max(turn.n)));
        }
    }

    fn last_landed(&self, file: &str, turn: &Turn) -> Option<u64> {
        self.0
            .get(file)
            .filter(|was| was.hand == turn.hand)
            .and_then(|was| was.landed)
    }
}

impl Standing {
    fn of(turn: &Turn) -> Self {
        Self {
            hand: turn.hand.clone(),
            n: turn.n,
            landed: None,
        }
    }
}

pub(crate) fn in_turn<T>(
    session: &mut Session,
    file: &str,
    turn: Option<Turn>,
    write: impl FnOnce(&mut Session) -> Answer<T>,
    wrote: impl FnOnce(&T) -> bool,
) -> Answer<T> {
    begun(session, file, turn.as_ref())?;
    let out = write(session);
    ended(session, file, turn.as_ref(), out, wrote)
}

pub(crate) fn begun(session: &mut Session, file: &str, turn: Option<&Turn>) -> Answer<()> {
    match turn {
        Some(turn) => session.turns.presented(file, turn),
        None => Ok(()),
    }
}

pub(crate) fn ended<T>(
    session: &mut Session,
    file: &str,
    turn: Option<&Turn>,
    out: Answer<T>,
    wrote: impl FnOnce(&T) -> bool,
) -> Answer<T> {
    let Some(turn) = turn else {
        return out;
    };
    match out {
        Ok(done) => {
            if wrote(&done) {
                session.turns.landed(file, turn);
            }
            Ok(done)
        }
        Err(refused) if refused.code == "documentMoved" => {
            Err(refused.with_landed(session.turns.last_landed(file, turn)))
        }
        Err(refused) => Err(refused),
    }
}

#[cfg(test)]
#[path = "turns_test.rs"]
mod tests;
