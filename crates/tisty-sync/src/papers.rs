use std::path::Path;

use tisty_core::witness::{self, Fact, channel};

use crate::awaited::Awaited;
use crate::quiet;
use crate::{
    Holding, Moved, PAPERS, Reached, STORE, Stage, Trouble, Undecided, copy_onto, docs_lock, io,
    joined, plainly, pointed_away, straight, write,
};

pub(crate) fn settled_body(data: &Path, id: &str, mine: &Path, theirs: &Path) {
    let said = std::fs::read_to_string(mine)
        .or_else(|_| std::fs::read_to_string(theirs))
        .ok();
    settled_text(data, id, said.as_deref());
}

// Only a body that prints as the ledger will name it is a base; one written since would be a base nobody shares.
fn settled_as(data: &Path, id: &str, at: &Path, print: &str) {
    let sent = tisty_core::docs::read_as_printed(at, print).ok().flatten();
    settled_text(
        data,
        id,
        sent.as_deref()
            .and_then(|bytes| std::str::from_utf8(bytes).ok()),
    );
}

fn settled_text(data: &Path, id: &str, said: Option<&str>) {
    let Some(said) = said else {
        tisty_core::docs::forget_carried(data, id);
        return;
    };
    if tisty_core::docs::keep_carried(data, id, said).is_err() {
        witness::warn(
            channel::SYNC,
            "the settled body could not be kept, so the next round has no base to lean on",
            &[("at", Fact::Id(id.to_string()))],
        );
        tisty_core::docs::forget_carried(data, id);
    }
}

pub fn carry_papers(data: &Path, dest: &Path, alive: &[String]) -> Result<Moved, Trouble> {
    carry_papers_leaning_on(
        data,
        dest,
        alive,
        &[],
        None,
        None,
        &|_, _| false,
        &|reference| crate::held_in(reference, dest),
        false,
        false,
        true,
        false,
        &mut |_| {},
    )
}

pub fn carry_papers_holding(
    data: &Path,
    dest: &Path,
    alive: &[String],
    shut: &[String],
) -> Result<Moved, Trouble> {
    carry_papers_leaning_on(
        data,
        dest,
        alive,
        shut,
        None,
        None,
        &|_, _| false,
        &|reference| crate::held_in(reference, dest),
        false,
        false,
        true,
        false,
        &mut |_| {},
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn carry_papers_leaning_on(
    data: &Path,
    dest: &Path,
    alive: &[String],
    shut: &[String],
    empty: Option<&[String]>,
    printed: Option<&std::collections::BTreeMap<String, Answers>>,
    held: &dyn Fn(&str, &str) -> bool,
    reaches: &dyn Fn(&str) -> bool,
    again: bool,
    been_here: bool,
    taking: bool,
    flowing: bool,
    saying: &mut dyn FnMut(Reached),
) -> Result<Moved, Trouble> {
    use tisty_core::docs::{Carried, Move, Prints, moved};

    let here = data.join(PAPERS);
    let there = dest.join(PAPERS);
    straight(&there, dest)?;
    let was = Carried::read(data);
    let mut said = was.clone();
    said.facing(
        data,
        dest,
        been_here,
        crate::holds_our_store(&data.join(STORE), dest),
    );
    let mut prints = Prints::read(data);
    let asked = prints.clone();
    let mut done = Moved::default();
    let mut asked_for = Vec::new();
    let mut awaited = Awaited::read(data);
    let now = tisty_core::lately::now();
    let mut quiet = quiet::looked(data, dest, alive, &said, printed.filter(|_| !again));

    let whole = alive.len();
    let outcome = (|| -> Result<(), Trouble> {
        for (done_so_far, id) in alive.iter().enumerate() {
            saying(Reached::Along {
                stage: Stage::Papers,
                done: done_so_far,
                whole,
            });
            if quiet.still(id) {
                continue;
            }
            let (Ok(mine), Ok(theirs)) = (
                tisty_core::docs::resolve(&here, id),
                tisty_core::docs::resolve(&there, id),
            ) else {
                witness::warn(
                    channel::SYNC,
                    "a document was named in a way no document can be named",
                    &[("at", Fact::Id(id.clone()))],
                );
                continue;
            };
            if tisty_core::holes::a_hole(&theirs) {
                asked_for.push(theirs);
                done.coming.push(id.clone());
                continue;
            }
            let told_empty = empty.is_none_or(|told| told.contains(id));
            let Some((ours, yours, mine_holds, theirs_holds)) =
                both_seen(&mut prints, &mine, &theirs, id)
            else {
                done.astray.push(id.clone());
                continue;
            };

            let yours = a_body(yours, told_empty || !mine_holds, theirs_holds, id);

            let how = moved(said.of(id), ours.as_deref(), yours.as_deref());
            let answer = match how {
                Move::Bring | Move::TheyDecide if taking => match printed {
                    Some(told) => {
                        answered_for(yours.as_ref(), told.get(id), &|print| held(id, print))
                    }
                    None => Answer::Yes,
                },
                _ => Answer::Yes,
            };
            let locked = shut.contains(id);
            let landing = landing(&mut awaited, id, how, answer, locked, now, flowing);
            let how = match how {
                Move::Bring | Move::TheyDecide if !taking => continue,
                // Only a body nobody here touched waits: one edited on both sides is put to the person as ever.
                Move::Bring if answer == Answer::Waits && !shut.contains(id) => {
                    witness::standing(
                        channel::SYNC,
                        "a body a machine still waiting to be confirmed answers for waits with it",
                        &[("at", Fact::Id(id.clone()))],
                    );
                    done.waiting.push(id.clone());
                    continue;
                }
                Move::Bring if landing.is_some() => {
                    if landing == Some(true) {
                        witness::standing(
                            channel::SYNC,
                            "a body landed ahead of the history that answers for it, so it waits for that history",
                            &[("at", Fact::Id(id.clone()))],
                        );
                    }
                    done.coming.push(id.clone());
                    continue;
                }
                Move::Bring | Move::TheyDecide if matches!(answer, Answer::No | Answer::Waits) => {
                    let why = match answer {
                        Answer::No => {
                            "the folder holds a body the log does not answer for, so the person decides it"
                        }
                        _ => {
                            "a body a waiting machine answers for meets a change here or a lock, so the person decides it"
                        }
                    };
                    witness::warn(channel::SYNC, why, &[("at", Fact::Id(id.clone()))]);
                    done.undecided.push(Undecided {
                        id: id.clone(),
                        theirs: yours.unwrap_or_default(),
                        mine: ours.clone(),
                    });
                    continue;
                }
                one => one,
            };

            match how {
                Move::Nothing => {
                    if again && mine.is_file() {
                        std::fs::create_dir_all(&there).map_err(io)?;
                        copy_onto(&mine, &theirs)?;
                    }
                    let steady = ours.or(yours).is_none_or(|print| {
                        let steady = stood(data, id, &mine, &theirs, &print, &said, &mut prints);
                        said.keep(id, &print);
                        steady
                    });
                    if steady {
                        quiet.stood(id);
                    }
                }
                Move::Send
                    if printed.is_some_and(|told| {
                        told.get(id)
                            .is_some_and(|says| says.behind && ours == says.newest)
                    }) =>
                {
                    witness::warn(
                        channel::SYNC,
                        "a body waits here until the history that answers for it reaches the folder",
                        &[("at", Fact::Id(id.clone()))],
                    );
                    done.coming.push(id.clone());
                }
                Move::Send
                    if printed.is_some_and(|told| {
                        told.get(id)
                            .is_some_and(|says| !says.answers_ours(ours.as_deref()))
                    }) =>
                {
                    done.unanswered.push(id.clone());
                }
                Move::Send => {
                    std::fs::create_dir_all(&there).map_err(io)?;
                    copy_onto(&mine, &theirs)?;
                    done.sent += 1;
                    if let Some(print) = ours {
                        settled_as(data, id, &theirs, &print);
                        said.keep(id, &print);
                    }
                }
                Move::Bring if shut.contains(id) => {
                    witness::warn(
                        channel::SYNC,
                        "a locked document arrived changed, so it waits for the person",
                        &[("at", Fact::Id(id.clone()))],
                    );
                    done.undecided.push(Undecided {
                        id: id.clone(),
                        theirs: yours.unwrap_or_default(),
                        mine: ours,
                    });
                }
                Move::TheyDecide if shut.contains(id) => {
                    witness::warn(
                        channel::SYNC,
                        "a locked document was written on both sides, and no join writes over it",
                        &[("at", Fact::Id(id.clone()))],
                    );
                    done.undecided.push(Undecided {
                        id: id.clone(),
                        theirs: yours.unwrap_or_default(),
                        mine: ours,
                    });
                }
                Move::Bring => {
                    std::fs::create_dir_all(&here).map_err(io)?;
                    let held = docs_lock(&here, id);
                    if held.is_none() || !untouched(&mine, ours.as_deref(), id) {
                        done.coming.push(id.clone());
                        continue;
                    }
                    let checked = yours.as_deref().unwrap_or_default();
                    let Some(bytes) = taken(&mut prints, &theirs, checked, id, &mut done) else {
                        continue;
                    };
                    let text = std::str::from_utf8(&bytes).ok();
                    let by = arriving(data, printed.and_then(|told| told.get(id)), checked);
                    set_aside(&by, id, &mine, &bytes, answer);
                    write(&mine, &bytes)?;
                    done.brought += 1;
                    done.arrived.push(id.clone());
                    settled_text(data, id, text);
                    said.keep(id, checked);
                }
                Move::TheyDecide => {
                    let _held = docs_lock(&here, id);
                    let checked = yours.as_deref().unwrap_or_default();
                    let Some(bytes) = taken(&mut prints, &theirs, checked, id, &mut done) else {
                        continue;
                    };
                    let text = String::from_utf8(bytes).ok();
                    let whole = joined(data, id, &mine, text.as_deref(), said.of(id), reaches);
                    match whole {
                        Some(whole) => {
                            // Nobody wrote the joined body and no line of the log answers for it yet.
                            let by = tisty_core::history::Writer::unanswered(data);
                            set_aside(&by, id, &mine, whole.as_bytes(), answer);
                            write(&mine, whole.as_bytes())?;
                            done.brought += 1;
                            done.joined.push(id.clone());
                            done.arrived.push(id.clone());
                            settled_text(data, id, text.as_deref());
                            said.keep(id, checked);
                        }
                        // This side never went up and the log cannot say the other saw it: no side writes over the other.
                        None => done.undecided.push(Undecided {
                            id: id.clone(),
                            theirs: yours.unwrap_or_default(),
                            mine: ours,
                        }),
                    }
                }
            }
        }
        saying(Reached::Along {
            stage: Stage::Papers,
            done: whole,
            whole,
        });
        Ok(())
    })();
    quiet.keep(data);
    tisty_core::holes::ask_for(asked_for);
    awaited.arrived(&done.arrived);
    if taking && outcome.is_ok() {
        awaited.forget_settled(alive, now);
    }
    awaited.save(data);

    if said != was {
        said.save(data)
            .map_err(|e| Trouble::Unreadable(e.to_string()))?;
    }
    if prints != asked {
        prints.save(data);
    }
    outcome?;
    Ok(done)
}

// A body both sides hold alike, kept as the base the next join leans on, leaves nothing to write.
fn stood(
    data: &Path,
    id: &str,
    mine: &Path,
    theirs: &Path,
    print: &str,
    said: &tisty_core::docs::Carried,
    prints: &mut tisty_core::docs::Prints,
) -> bool {
    let kept = tisty_core::docs::carried_at(data, id).and_then(|at| prints.of(&at).ok().flatten());
    let steady = said.of(id) == Some(print) && kept.as_deref() == Some(print);
    if !steady {
        settled_body(data, id, mine, theirs);
    }
    steady
}

pub fn unclaimed(dest: &Path) -> Holding {
    match tisty_core::store::read_all(dest.join(STORE)) {
        Ok(events) => unclaimed_leaning_on(dest, &tisty_core::State::replay(&events)),
        Err(_) => Holding::Unreadable,
    }
}

pub(crate) fn unclaimed_leaning_on(dest: &Path, told: &tisty_core::State) -> Holding {
    let here = tisty_core::docs::names(&dest.join(PAPERS));
    let named: std::collections::BTreeSet<String> = told
        .docs
        .values()
        .map(|one| one.file.clone())
        .chain(told.shed.iter().cloned())
        .chain(tisty_core::trash::files(told).map(str::to_owned))
        .collect();
    match here.difference(&named).count() {
        0 => Holding::Whole,
        adrift => Holding::Strays(adrift),
    }
}

fn taken(
    prints: &mut tisty_core::docs::Prints,
    theirs: &Path,
    checked: &str,
    id: &str,
    done: &mut Moved,
) -> Option<Vec<u8>> {
    if plainly(theirs).is_err() {
        done.astray.push(id.to_string());
        return None;
    }
    let (why, vanished) = match tisty_core::docs::read_as_printed(theirs, checked) {
        Ok(Some(bytes)) => return Some(bytes),
        Ok(None) => ("it changed or went away".to_string(), true),
        Err(e) => (e.to_string(), false),
    };
    prints.forget(theirs);
    witness::warn(
        channel::SYNC,
        "a body could not be taken as it was checked, so this turn leaves it alone",
        &[("at", Fact::Id(id.to_string())), ("why", Fact::Why(why))],
    );
    match vanished {
        true => done.coming.push(id.to_string()),
        false => done.astray.push(id.to_string()),
    }
    None
}

// What was written here after both sides were read is somebody's writing, and only the next round can weigh it.
fn untouched(mine: &Path, ours: Option<&str>, id: &str) -> bool {
    let now = tisty_core::docs::print_of(mine);
    if now.as_ref().is_ok_and(|now| now.as_deref() == ours) {
        return true;
    }
    witness::warn(
        channel::SYNC,
        "a document changed here while the round was reading it, so it waits for the next round",
        &[("at", Fact::Id(id.to_string()))],
    );
    false
}

fn a_body(print: Option<String>, allowed: bool, holds: bool, id: &str) -> Option<String> {
    let print = print?;
    if allowed || holds {
        return Some(print);
    }
    witness::warn(
        channel::SYNC,
        "the folder holds nothing where this machine holds a body, so this turn leaves it there",
        &[("at", Fact::Id(id.to_string()))],
    );
    None
}

type Both = (Option<String>, Option<String>, bool, bool);

// Either side unreadable or pointing away leaves the document astray for this turn.
fn both_seen(
    prints: &mut tisty_core::docs::Prints,
    mine: &Path,
    theirs: &Path,
    id: &str,
) -> Option<Both> {
    use tisty_core::docs::Seen;
    match (prints.seen(mine), prints.seen(theirs)) {
        (_, Ok(Seen::Linked)) => {
            pointed_away(theirs);
            None
        }
        (Ok(Seen::Linked), _) => {
            pointed_away(mine);
            None
        }
        (
            Ok(Seen::Held {
                print: ours,
                weighs: mine_weighs,
            }),
            Ok(Seen::Held {
                print: yours,
                weighs: theirs_weighs,
            }),
        ) => Some((ours, yours, mine_weighs > 0, theirs_weighs > 0)),
        (here, there) => {
            let why = here.err().or(there.err());
            witness::warn(
                channel::SYNC,
                "a document could not be read, so this turn leaves it alone",
                &[
                    ("at", Fact::Id(id.to_string())),
                    (
                        "why",
                        Fact::Why(why.map(|e| e.to_string()).unwrap_or_else(|| "?".into())),
                    ),
                ],
            );
            None
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Answers {
    pub newest: Option<String>,
    pub own: Option<String>,
    pub others: std::collections::BTreeSet<String>,
    /// Its newest print was written only by a history this round could not hand on.
    pub behind: bool,
    /// When the newest print was written, and through which client if an assistant wrote it.
    pub wrote: Option<tisty_core::history::Hand>,
}

impl Answers {
    fn answers_ours(&self, ours: Option<&str>) -> bool {
        let silent = self.newest.is_none() && self.own.is_none() && self.others.is_empty();
        silent || ours.is_none() || ours == self.own.as_deref() || ours == self.newest.as_deref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Yes,
    Doubtful,
    Waits,
    No,
}

// A body the log answers for is written by whoever the log says, at the hour it says.
fn arriving<'a>(
    data: &'a Path,
    says: Option<&Answers>,
    checked: &str,
) -> tisty_core::history::Writer<'a> {
    use tisty_core::history::Writer;
    match says
        .filter(|one| one.newest.as_deref() == Some(checked))
        .and_then(|one| one.wrote.clone())
    {
        Some((at, via)) => Writer::at(data, via, at),
        None => Writer::unanswered(data),
    }
}

fn set_aside(by: &tisty_core::history::Writer, id: &str, mine: &Path, left: &[u8], answer: Answer) {
    use tisty_core::history::Step;
    let was = match tisty_core::docs::whole_of(mine) {
        Ok(Some(was)) => was,
        // A body landing where none stood replaces nothing, and the next arrival is weighed against its writer.
        Ok(None) => return by.begins(id, left),
        Err(_) => return,
    };
    let step = match answer {
        Answer::Doubtful => Step::Back,
        _ => Step::Stays,
    };
    by.passes(id, &was, left, step);
}

// Locked or held bodies are timed too, so unlocking or removing the machine asks at once.
fn landing(
    awaited: &mut Awaited,
    id: &str,
    how: tisty_core::docs::Move,
    answer: Answer,
    shut: bool,
    now: u64,
    flowing: bool,
) -> Option<bool> {
    if how != tisty_core::docs::Move::Bring || !matches!(answer, Answer::No | Answer::Waits) {
        return None;
    }
    let first_sight = !awaited.knows(id);
    if flowing && !first_sight {
        awaited.rearm(id, now);
    }
    let waits = awaited.still_landing(id, now);
    (waits && answer == Answer::No && !shut).then_some(first_sight)
}

fn answered_for(
    print: Option<&String>,
    says: Option<&Answers>,
    held: &dyn Fn(&str) -> bool,
) -> Answer {
    let Some(print) = print else {
        return Answer::Yes;
    };
    // A log with no print for it cannot answer either way: it comes in, and what was here is set aside.
    let Some(says) = says.filter(|says| says.newest.is_some() || !says.others.is_empty()) else {
        return Answer::Doubtful;
    };
    if says.newest.as_ref() == Some(print) {
        return Answer::Yes;
    }
    if says.others.contains(print) {
        return Answer::Doubtful;
    }
    if held(print) {
        return Answer::Waits;
    }
    Answer::No
}

pub(crate) fn held_back_prints(
    store: &Path,
    dest: &Path,
    waiting: &[String],
    told: &tisty_core::State,
) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut held: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        Default::default();
    if waiting.is_empty() {
        return held;
    }
    let Ok(ledger) = crate::ledgered::ledger(store) else {
        return held;
    };
    for named in waiting {
        let who = tisty_core::DeviceId(named.clone());
        let at = dest.join(crate::STORE).join(named);
        let known = ledger.keys.get(&who).map(String::as_str);
        for (id, print) in
            tisty_core::store::introduced::prints_in(&at, &who, known).unwrap_or_default()
        {
            if let Some(paper) = told.docs.get(&id) {
                held.entry(paper.file.clone()).or_default().insert(print);
            }
        }
    }
    held
}

#[cfg(test)]
#[path = "papers_test.rs"]
mod tests;
