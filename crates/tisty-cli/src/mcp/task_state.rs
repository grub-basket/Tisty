use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::model::{LogEntry, LogId, StepCount, Task, TaskId};
use tisty_core::task_state::{STATE_AT_MOST, Since};
use tisty_core::{Op, Paths, State};

use super::asked::{strings, text};
use super::chores::{already_said_done, reaching};
use super::jsonrpc::told;
use super::task_notes::assistant;
use super::task_reading::{Page, Window, clipped};
use super::{Refused, hitch, opened, when};

const CLOSING_SHOWN_UP_TO: usize = 1_000;
const LEFT_SETTLES_MS: u64 = 150;
// Room for the signature over what `tick` takes, so only a state written by other means is cut.
const STATE_SHOWN_UP_TO: usize = STATE_AT_MOST + 200;

pub(super) fn tick(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(words) = text(args, "state") else {
        return super::chores::tick(paths, args);
    };
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("ticking needs a `task` id.".into()));
    };
    let (held, _) = opened(paths)?;
    let (id, task) = reaching(&held, &said)?;
    let title = task.title.clone();
    let (lang, page) = writable(paths, &held, task, &words)?;
    super::leading::may_state(paths, id, &title)?;
    let named_steps = text(args, "step").is_some() || !strings(args, "steps")?.is_empty();
    let ticked = match named_steps {
        true => Some(super::chores::tick(paths, args)?),
        false => None,
    };
    let named = match written(paths, id, &words, lang, page) {
        Ok(named) => named,
        Err(why) => {
            return Err(Refused::Tool(match ticked {
                Some(_) => format!(
                    "the steps were ticked on {title:?}, but its state could not be written just now \
                 ({why}). Call `task_edit_steps` (`action: \"set_state\"`) with `state`."
                ),
                None => format!(
                    "the state of {title:?} could not be written just now ({why}). Nothing changed."
                ),
            }));
        }
    };
    super::leading::stated(paths, id);
    let said = format!("Left its state on its page, under «{named}».");
    Ok(match ticked {
        Some(answer) => stated_too(answer, &said),
        None => {
            let left: Vec<&str> = task
                .steps
                .iter()
                .filter(|step| step.open())
                .map(|step| step.text.as_str())
                .collect();
            let discarded = match task.step_count().discarded {
                0 => String::new(),
                n => format!(", {n} discarded"),
            };
            told(
                format!(
                    "{said} {} step(s) of {title:?} still unticked{discarded}.",
                    left.len()
                ),
                json!({
                    "id": id.to_string(),
                    "title": title,
                    "stated": true,
                    "left": left.len(),
                    "up_next": super::chores::up_next_named(&held, task),
                }),
            )
        }
    })
}

fn heading(lang: &str) -> &'static str {
    tisty_core::i18n::t(lang, tisty_core::task_state::HEADING)
}

fn stated_too(mut answer: Value, said: &str) -> Value {
    for at in ["/content/0/text", "/structuredContent/said"] {
        if let Some(Value::String(text)) = answer.pointer_mut(at) {
            text.push(' ');
            text.push_str(said);
        }
    }
    answer["structuredContent"]["stated"] = json!(true);
    answer
}

// Judged before any step is ticked, so a state refused leaves the steps as they were.
fn writable(
    paths: &Paths,
    state: &State,
    task: &Task,
    words: &str,
) -> Result<(&'static str, Option<String>), Refused> {
    let title = &task.title;
    if let Some(refusal) = already_said_done(task, "leaving its state") {
        return Err(refusal);
    }
    if task.repeat.is_some() || task.after.is_some() {
        return Err(Refused::Tool(format!(
            "{title:?} comes back as a routine, and every round shares one page, so it keeps no \
             state: tick without `state`, and what was different this round goes in `task_note`."
        )));
    }
    let length = words.chars().count();
    if length > STATE_AT_MOST {
        return Err(Refused::Tool(format!(
            "a state says what stands now — what is done, what is left, the decisions in force, \
             what was ruled out — in at most {STATE_AT_MOST} characters, and this one has \
             {length}. Nothing was ticked or written. Put the long part on the task's page with \
             `doc_edit` (`mode: \"append\"`), or in the document of the task's parent, and say in the state \
             where it is."
        )));
    }
    let owner = tisty_core::task_docs::owner(state, task.id);
    let page = tisty_core::task_docs::of(state, owner);
    if page.is_some_and(|kept| state.shut(kept.id)) {
        return Err(Refused::Tool(format!(
            "{title:?}'s page is locked. The person shut it so nothing writes in it; nothing was \
             ticked. Tick without `state`, and tell the person what stands."
        )));
    }
    let body = page.and_then(|kept| {
        let body = tisty_core::docs::read(&paths.docs(), &kept.file).ok()?;
        Some((kept.file.clone(), body))
    });
    if let Some((file, body)) = &body {
        let theirs = settled_left_out(paths, file, body, words);
        if !theirs.is_empty() {
            let lines = theirs
                .iter()
                .take(5)
                .map(|line| format!("«{}»", line.chars().take(120).collect::<String>()))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(Refused::Tool(format!(
                "the state on {title:?}'s page holds lines the person or another session wrote: \
                 {lines}. A new state would write over them, so nothing was ticked or written. \
                 Read it again with `workspace_read` first, then carry each of those lines into \
                 `state` word for word, or leave it and tell the person."
            )));
        }
    }
    let named = body
        .as_ref()
        .and_then(|(_, body)| tisty_core::task_state::heading_in(body));
    let file = body.map(|(file, _)| file);
    if let Some(lang) =
        named.and_then(|one| tisty_core::i18n::lang_saying(tisty_core::task_state::HEADING, one))
    {
        return Ok((lang, file));
    }
    let config = tisty_core::Config::load_or_init(paths).map_err(hitch)?;
    let lang = tisty_core::i18n::lang_of(&tisty_core::model::spoken(config.locale.as_deref()));
    Ok((lang, file))
}

fn written(
    paths: &Paths,
    id: TaskId,
    words: &str,
    lang: &str,
    page: Option<String>,
) -> Result<&'static str, String> {
    let (_, mut store) = opened(paths).map_err(|_| "the store could not be opened".to_string())?;
    let signed = tisty_core::assistant_notes::signed_by(
        &assistant(),
        &jiff::ZonedDateTime::now(),
        tisty_core::task_state::untitled(words),
    );
    let mut sides = None;
    let mut written_over = false;
    tisty_core::task_docs::noted_beside(paths, &mut store, id, |was, _| {
        // Someone may have written in the state since it was judged, so it is judged again.
        let over = page
            .as_deref()
            .is_some_and(|file| !left_out(paths, file, was, words).is_empty());
        if over {
            written_over = true;
            return None;
        }
        let now = tisty_core::task_state::stated(was, &signed, lang);
        // Kept under the page's lock, so another session never reads this state without it.
        if let Some(file) = &page {
            left_as_assistant(paths, file, was, &now);
        }
        sides = Some((was.to_string(), now.clone()));
        Some(now)
    })
    .map_err(|e| e.to_string())?;
    if written_over {
        return Err(
            "the person or another session wrote in it meanwhile; read it again with \
             `workspace_read` first, then carry their lines"
                .into(),
        );
    }
    let Some((before, after)) = sides else {
        return Err("the task has no page to write on".into());
    };
    let named = tisty_core::task_state::heading_in(&after).unwrap_or(heading(lang));
    let mut ops: Vec<Op> = tisty_core::paged::paged(id, &before, &after)
        .into_iter()
        .filter(
            |op| matches!(op, Op::TaskPaged { d, .. } if tisty_core::task_state::named(&d.section)),
        )
        .collect();
    // The same words again still say the state stands as of now, so the trail hears it every time.
    if ops.is_empty() {
        ops.push(Op::TaskPaged {
            id,
            d: tisty_core::event::Paged {
                section: named.to_string(),
                change: tisty_core::event::PageChange::Written,
            },
        });
    }
    store.write_batch(ops).map_err(|e| e.to_string())?;
    let made = page.is_none().then(|| {
        let (held, _) = opened(paths).ok()?;
        let owner = tisty_core::task_docs::owner(&held, id);
        tisty_core::task_docs::of(&held, owner).map(|kept| kept.file.clone())
    });
    if let Some(file) = made.flatten() {
        left_as_assistant(paths, &file, &before, &after);
    }
    Ok(named)
}

// Another session may have written its page and not yet the record of what it left: read once more.
fn settled_left_out(paths: &Paths, file: &str, body: &str, words: &str) -> Vec<String> {
    if left_out(paths, file, body, words).is_empty() {
        return Vec::new();
    }
    std::thread::sleep(std::time::Duration::from_millis(LEFT_SETTLES_MS));
    let body = tisty_core::docs::read(&paths.docs(), file).unwrap_or_else(|_| body.to_string());
    left_out(paths, file, &body, words)
}

fn left_out(paths: &Paths, file: &str, page: &str, words: &str) -> Vec<String> {
    let Some(was) = tisty_core::task_state::section(page) else {
        return Vec::new();
    };
    let left = tisty_core::docs::read_state_left(paths.data(), file);
    tisty_core::assistant_notes::foreign(was, left.as_deref())
        .into_iter()
        .filter(|line| !words.lines().any(|one| one.trim() == line))
        .collect()
}

pub(super) fn left_as_assistant(paths: &Paths, file: &str, was: &str, now: &str) {
    let Some(words) = tisty_core::task_state::section(now) else {
        return;
    };
    let known = tisty_core::docs::read_state_left(paths.data(), file);
    let left = tisty_core::assistant_notes::kept_by_assistants(
        tisty_core::task_state::section(was),
        words,
        known.as_deref(),
    );
    kept_left(paths, file, &left);
}

fn kept_left(paths: &Paths, file: &str, words: &str) {
    if let Err(e) = tisty_core::docs::keep_state_left(paths.data(), file, words) {
        tisty_core::witness::warn(
            tisty_core::witness::channel::DOOR,
            "the state an assistant left could not be kept aside",
            &[("code", tisty_core::witness::Fact::Code(e.coded()))],
        );
    }
}

pub(super) fn replacing(
    state: &State,
    task: &Task,
    args: &Value,
) -> Result<Option<LogId>, Refused> {
    let Some(said) = text(args, "replaces") else {
        return Ok(None);
    };
    let title = &task.title;
    let old = said
        .parse::<LogId>()
        .ok()
        .and_then(|id| task.entry(id))
        .filter(|one| !one.body.trim().is_empty());
    let Some(old) = old else {
        return Err(Refused::Tool(format!(
            "no note of {title:?} has the id {said}; nothing was noted. `workspace_read` gives \
             each note's id, and `notes` 0 brings them all."
        )));
    };
    let on = when(old.at);
    if task.replaced().contains(&old.id) {
        return Err(Refused::Tool(format!(
            "the note of {on} on {title:?} was replaced already; nothing was noted. Replace the \
             note that took its place."
        )));
    }
    if task
        .resolved
        .as_ref()
        .is_some_and(|said| said.entry == old.id)
    {
        return Err(Refused::Tool(format!(
            "the note of {on} is the one that said {title:?} is settled, and it stays while the \
             person decides; nothing was noted. `task_note` (`action: \"add\"`) what changed \
             without `replaces`."
        )));
    }
    if old
        .by
        .as_ref()
        .is_some_and(|by| !state.assistants.contains(by))
    {
        return Err(Refused::Tool(format!(
            "the note of {on} on {title:?} is the person's, and taking it back is theirs; nothing \
             was noted. `task_note` (`action: \"add\"`) what you found without `replaces`, and \
             tell them."
        )));
    }
    Ok(Some(old.id))
}

struct Written {
    body: Option<(String, bool)>,
    heading: &'static str,
    at: Option<jiff::Timestamp>,
    since: Option<Since>,
    earlier: bool,
}

pub(super) struct Stated<'a> {
    task: &'a Task,
    written: Option<Written>,
    closing: Option<(&'a LogEntry, String, bool)>,
    built: bool,
}

impl<'a> Stated<'a> {
    pub(super) fn of(paths: &Paths, state: &State, task: &'a Task, page: Option<&Page>) -> Self {
        let shown_whole = page.and_then(Page::whole).is_some();
        let read_apart = || {
            let owner = tisty_core::task_docs::owner(state, task.id);
            let kept = tisty_core::task_docs::of(state, owner)?;
            tisty_core::docs::read(&paths.docs(), &kept.file).ok()
        };
        let body = match page {
            Some(page) => Some(std::borrow::Cow::Borrowed(page.body.as_str())),
            None => read_apart().map(std::borrow::Cow::Owned),
        };
        let written = body.as_deref().and_then(|body| {
            let said = tisty_core::task_state::said(body)?;
            Some(Written {
                body: (!shown_whole).then(|| clipped(said, STATE_SHOWN_UP_TO)),
                heading: tisty_core::task_state::heading_in(body)?,
                at: task.stated_at,
                since: tisty_core::task_state::since(state, task),
                earlier: false,
            })
        });
        let closing = task
            .resolved
            .as_ref()
            .and_then(|said| task.entry(said.entry))
            .filter(|one| !one.body.trim().is_empty())
            .map(|one| {
                let (body, cut) = clipped(one.body.trim(), CLOSING_SHOWN_UP_TO);
                (one, body, cut)
            });
        Self {
            task,
            written,
            closing,
            built: true,
        }
    }

    /// A turn holds its routine's state as its own only once it wrote it; a closed mother says how
    /// it closed in what it finished, so here it tells only a state that was written.
    pub(super) fn in_layers(mut self, of: tisty_core::mother::StateOf) -> Self {
        if let (tisty_core::mother::StateOf::Earlier(at), Some(one)) = (of, &mut self.written) {
            one.at = at;
            one.since = None;
            one.earlier = true;
        }
        if !self.task.is_open() {
            self.closing = None;
            self.built = false;
        }
        self
    }

    pub(super) fn after(&self) -> Option<jiff::Timestamp> {
        self.written.as_ref().and_then(|one| one.at)
    }

    fn old(&self) -> Option<String> {
        let since = self.written.as_ref()?.since?;
        if !since.old() {
            return None;
        }
        let mut moved = Vec::new();
        if since.steps {
            moved.push("the last change to its steps".to_string());
        }
        if since.notes > 0 {
            moved.push(format!("{} later note(s)", since.notes));
        }
        if since.parts > 0 {
            moved.push(format!("{} part(s) that moved since", since.parts));
        }
        let last = moved.pop()?;
        Some(match moved.is_empty() {
            true => format!("older than {last}"),
            false => format!("older than {} and {last}", moved.join(", ")),
        })
    }

    pub(super) fn structured(&self, whole: &mut Value, notes: &Window) {
        let mut kept = serde_json::Map::new();
        match &self.written {
            Some(one) => {
                if let Some(at) = one.at {
                    kept.insert("written".into(), json!(when(at)));
                }
                if one.earlier {
                    kept.insert("earlier_turn".into(), json!(true));
                }
                if let Some((body, cut)) = &one.body {
                    kept.insert("body".into(), json!(body));
                    if *cut {
                        kept.insert("cut".into(), json!(true));
                    }
                }
                if let Some(old) = self.old() {
                    kept.insert("old".into(), json!(old));
                }
            }
            None if !self.built => {}
            None => {
                let count = self.task.step_count();
                if count.all > 0 {
                    kept.insert("built".into(), json!(true));
                    kept.insert("done".into(), json!(count.done));
                    kept.insert("of".into(), json!(count.all));
                }
                if count.said > 0 {
                    kept.insert("said_done".into(), json!(count.said));
                }
                if count.discarded > 0 {
                    kept.insert("discarded".into(), json!(count.discarded));
                }
            }
        }
        if let Some((one, body, cut)) = &self.closing
            && !notes.holds(one.id)
        {
            let mut closing = json!({ "id": one.id.to_string(), "at": when(one.at), "body": body });
            if *cut {
                closing["cut"] = json!(true);
            }
            kept.insert("closing".into(), closing);
            if self.written.is_none() {
                kept.entry("built").or_insert(json!(true));
            }
        }
        if !kept.is_empty() {
            whole["state"] = Value::Object(kept);
        }
    }

    pub(super) fn told(&self, notes: &Window) -> String {
        let mut told = match &self.written {
            Some(one) => {
                let mut at = one
                    .at
                    .map(|at| format!(", written {}", when(at)))
                    .unwrap_or_default();
                if one.earlier {
                    at.insert_str(0, ", from an earlier turn");
                }
                let old = self
                    .old()
                    .map(|old| format!(" It is {old}."))
                    .unwrap_or_default();
                match &one.body {
                    Some((body, cut)) => format!(
                        "\n\nIts state{at}:{old}\n{body}{}",
                        if *cut {
                            "\n(cut; its section on the page brings it whole)"
                        } else {
                            ""
                        }
                    ),
                    None => format!(
                        "\n\nIts state is on its page, under «{}»{at}.{old}",
                        one.heading
                    ),
                }
            }
            None if !self.built => String::new(),
            None => match self.task.step_count() {
                StepCount { all: 0, .. } => String::new(),
                StepCount {
                    done,
                    said,
                    all,
                    discarded,
                } => format!(
                    "\n\nNo state is written yet. Built from it: {done} of {all} steps done{}{}.",
                    super::brain::project::word_waiting(said),
                    super::brain::project::set_aside(discarded)
                ),
            },
        };
        if let Some((one, body, cut)) = &self.closing
            && !notes.holds(one.id)
        {
            told.push_str(&format!(
                "\n\nThe note that said it settled ({}): {body}{}",
                when(one.at),
                if *cut { " (cut)" } else { "" }
            ));
        }
        told
    }
}

#[cfg(test)]
#[path = "task_state_test.rs"]
mod tests;
