use crate::Pen;
use ulid::Ulid;

use crate::model::{DocId, StepId, TaskId};

// Turned by another fixed word, so a step's page never shares an id with its task's words.
const STEP_TURNED: u128 = 0x5354_4550_5f50_4147_455f;

// The step is named by the random part of its id: with the task's it fits the 48 a document's name may hold.
const RANDOM_AT: usize = 10;

/// What the name of a step's page says: whose words it hangs under, which step, and its own id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepPage {
    pub task: TaskId,
    pub under: DocId,
    pub id: DocId,
    step_random: u128,
}

impl StepPage {
    pub fn step_in(&self, task: &crate::model::Task) -> Option<StepId> {
        task.steps
            .iter()
            .find(|one| one.id.random() == self.step_random)
            .map(|one| one.id)
    }

    /// A routine's later turns write under their first turn's words, so the step may be in any turn.
    pub fn step(&self, state: &crate::State) -> Option<StepId> {
        state
            .each_turn(self.task)
            .find_map(|turn| self.step_in(turn))
    }
}

/// Named from the task, its words' turn, the step and the page's own turn, so machines agree.
pub fn step_file_at(task: TaskId, words_turn: u32, step: StepId, turn: u32) -> String {
    let step = step.to_string().to_ascii_lowercase();
    format!(
        "t_{}_{}-{words_turn:06}{turn:06}",
        task.to_string().to_ascii_lowercase(),
        &step[RANDOM_AT..]
    )
}

pub fn step_id_at(under: DocId, step: StepId, turn: u32) -> DocId {
    page_id(under, step.random(), turn)
}

fn page_id(under: DocId, step_random: u128, turn: u32) -> DocId {
    Ulid::from_parts(
        under.timestamp_ms(),
        under.random() ^ step_random ^ STEP_TURNED ^ u128::from(turn),
    )
}

pub fn step_owned(file: &str) -> Option<StepPage> {
    let (head, number) = file.strip_prefix("t_")?.rsplit_once('-')?;
    let (task, step) = head.split_once('_')?;
    let task = Ulid::from_string(&task.to_ascii_uppercase()).ok()?;
    let step_random = Ulid::from_string(&format!(
        "{}{}",
        "0".repeat(RANDOM_AT),
        step.to_ascii_uppercase()
    ))
    .ok()?
    .random();
    if number.len() != 12 {
        return None;
    }
    let words_turn = number[..6].parse::<u32>().ok().filter(|turn| *turn > 0)?;
    let turn = number[6..].parse::<u32>().ok().filter(|turn| *turn > 0)?;
    let under = crate::task_docs::id_at(task, words_turn);
    let named = format!(
        "t_{}_{}-{words_turn:06}{turn:06}",
        task.to_string().to_ascii_lowercase(),
        step.to_ascii_lowercase()
    );
    (named.eq_ignore_ascii_case(file) && step.len() == 26 - RANDOM_AT).then(|| StepPage {
        task,
        under,
        id: page_id(under, step_random, turn),
        step_random,
    })
}

impl crate::State {
    /// The task a document belongs to: its own words, or the page of one of its steps.
    pub fn of_a_task(&self, kept: &crate::model::Kept) -> Option<TaskId> {
        kept.task_of.or_else(|| {
            kept.step_of?;
            kept.page_of
                .and_then(|up| self.docs.get(&up))
                .and_then(|up| up.task_of)
                .or_else(|| step_owned(&kept.file).map(|page| page.task))
        })
    }

    pub fn step_page(&self, task: TaskId, step: StepId) -> Option<&crate::model::Kept> {
        let words = crate::task_docs::of(self, crate::task_docs::owner(self, task))?;
        self.docs
            .values()
            .find(|one| one.step_of == Some(step) && one.page_of == Some(words.id))
    }
}

struct Words {
    id: DocId,
    turn: u32,
    folder: Option<crate::model::FolderId>,
}

impl Words {
    fn of(id: DocId, file: &str, folder: Option<crate::model::FolderId>) -> Self {
        let turn = file
            .rsplit_once('-')
            .and_then(|(_, n)| n.parse().ok())
            .unwrap_or(1);
        Self { id, turn, folder }
    }
}

// A name a deleted page held is swept from disk, and its id stays erased: both are skipped.
fn turn(state: &crate::State, task: TaskId, words: &Words, step: StepId) -> u32 {
    let mut at = 1;
    while state
        .shed
        .contains(&step_file_at(task, words.turn, step, at))
        || state.is_erased(step_id_at(words.id, step, at))
        || state.trash.contains_key(&step_id_at(words.id, step, at))
    {
        at += 1;
    }
    at
}

/// Whoever first writes words of their own on a step makes its page, in one batch with the task's
/// words when those are missing, and every write tells the task's trail which step moved.
pub fn written_on_step(
    paths: &crate::Paths,
    store: &mut crate::Store,
    task: TaskId,
    step: StepId,
    edit: impl FnOnce(&str) -> Option<String>,
) -> crate::Result<bool> {
    Ok(on_step(paths, store, task, step, edit, true)?.is_some())
}

// The write that follows tells the trail, so making the page says nothing of its own.
pub fn step_page_made(
    paths: &crate::Paths,
    store: &mut crate::Store,
    task: TaskId,
    step: StepId,
) -> crate::Result<Option<String>> {
    on_step(
        paths,
        store,
        task,
        step,
        |body| Some(body.to_string()),
        false,
    )
}

pub fn step_page_named(state: &crate::State, task: TaskId, step: StepId) -> Option<String> {
    if let Some(kept) = state.step_page(task, step) {
        return Some(kept.file.clone());
    }
    state.tasks.get(&task)?.step(step)?;
    let owner = crate::task_docs::owner(state, task);
    let words = match crate::task_docs::of(state, owner) {
        Some(kept) => Words::of(kept.id, &kept.file, kept.folder),
        None => {
            let (id, file) = crate::task_docs::planned(state, owner);
            Words::of(id, &file, None)
        }
    };
    let at = turn(state, owner, &words, step);
    Some(step_file_at(owner, words.turn, step, at))
}

fn on_step(
    paths: &crate::Paths,
    store: &mut crate::Store,
    task: TaskId,
    step: StepId,
    edit: impl FnOnce(&str) -> Option<String>,
    trail: bool,
) -> crate::Result<Option<String>> {
    let state = crate::State::replay(&store.read_all()?);
    let Some(now) = state.tasks.get(&task) else {
        return Ok(None);
    };
    let Some(text) = now.step(step).map(|one| one.text.clone()) else {
        return Ok(None);
    };
    if !now.is_open() {
        return Ok(None);
    }
    // A later turn names its page by the first, or `step_owned` would lead to words that do not exist.
    let owner = crate::task_docs::owner(&state, task);
    let by = state.signed.alias.clone();
    let writer = crate::history::Writer::now(paths.data(), store.via());
    let root = paths.docs();
    let mut ops = Vec::new();
    let words = match crate::task_docs::of(&state, owner) {
        Some(kept) => Words::of(kept.id, &kept.file, kept.folder),
        None => {
            let config = crate::Config::load_or_init(paths)?;
            let body = crate::task_docs::opened(
                &state,
                task,
                crate::task_docs::template(now, config.locale.as_deref()),
            );
            let (op, _) =
                crate::task_docs::made_with(&root, &writer, &state, owner, &body, by.clone())?;
            let crate::event::Op::DocAdd { id, d } = &op else {
                return Ok(None);
            };
            let words = Words::of(*id, &d.file, None);
            ops.push(op);
            words
        }
    };
    let held = state
        .step_page(task, step)
        .filter(|one| one.page_of == Some(words.id));
    let (file, made) = match held {
        Some(kept) => (kept.file.clone(), None),
        None => {
            let at = turn(&state, owner, &words, step);
            let file = step_file_at(owner, words.turn, step, at);
            (file, Some(step_id_at(words.id, step, at)))
        }
    };
    match made {
        Some(id) => {
            let Some(body) = edit(&format!("# {text}\n")) else {
                return Ok(None);
            };
            // A file left by a batch that never landed is no one's page: this write takes its place.
            if !crate::docs::create_named_by(&root, &writer, &file, &body)? {
                crate::docs::amend(&root, &writer, &file, |_| Some(body.clone()))?;
            }
            let body = crate::docs::read(&root, &file)?;
            ops.push(crate::event::Op::DocAdd {
                id,
                d: crate::event::DocAdd {
                    file: file.clone(),
                    order: crate::order::last_of(
                        state
                            .pages_of(words.id)
                            .iter()
                            .map(|one| one.order.as_str()),
                    ),
                    by: by.clone(),
                    said: Some(crate::event::Said::of(&body)),
                    folder: words.folder,
                    page_of: Some(words.id),
                    step_of: Some(step),
                    ..crate::event::DocAdd::default()
                },
            });
        }
        None => {
            let Some(body) = crate::docs::amend(&root, &writer, &file, edit)? else {
                return Ok(None);
            };
            if let Some(kept) = held {
                let said = crate::event::Said::of(&body).by(by.clone());
                if said.news_for(kept) {
                    ops.push(crate::event::Op::DocSaid {
                        id: kept.id,
                        d: said,
                    });
                }
            }
        }
    }
    if trail {
        ops.push(crate::event::Op::TaskPaged {
            id: task,
            d: crate::event::Paged {
                section: crate::paged::step_section(step),
                change: crate::event::PageChange::Written,
            },
        });
    }
    let fresh = made.is_some();
    let written = store.write_unless(ops, |events| {
        let held = crate::State::replay(events);
        let gone = held
            .tasks
            .get(&task)
            .is_none_or(|one| !one.is_open() || one.step(step).is_none());
        gone || (fresh && held.step_page(task, step).is_some())
    })?;
    Ok(written.map(|_| file))
}

#[cfg(test)]
#[path = "step_pages_test.rs"]
mod tests;
