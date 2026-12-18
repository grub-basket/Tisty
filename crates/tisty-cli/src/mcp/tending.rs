use serde_json::{Map, Value, json};
use tisty_core::Pen;
use tisty_core::event::{LogAdd, Op, TaskPatch};
use tisty_core::model::{DateSpec, Priority, Tag, Task, TaskId};
use tisty_core::{Paths, State};
use ulid::Ulid;

use super::asked::{strings, text};
use super::chores::reaching;
use super::jsonrpc::told;
use super::{Refused, hitch, opened};

const OURS: [&str; 7] = [
    "priority",
    "add_tags",
    "remove_tags",
    "remove_reminders",
    "lead",
    "for",
    "body",
];

fn owner_alone(args: &Value) -> Result<(), Refused> {
    let alone = args
        .as_object()
        .into_iter()
        .flatten()
        .all(|(key, _)| matches!(key.as_str(), "task" | "for" | "body"));
    match (alone, args.get("for").is_some()) {
        (true, true) => Ok(()),
        (_, false) => Err(Refused::Tool(
            "`body` goes with `for`: the reason a task changes hands.".into(),
        )),
        (false, true) => Err(Refused::Tool(
            "`for` goes in a call of its own, with `task` and `body`: the owner changes apart \
             from the rest. Nothing changed."
                .into(),
        )),
    }
}

/// What `task_update` took before this release goes on as it did; the fields added since are
/// checked first and written after it, so a refusal of theirs writes nothing.
pub(super) fn task_update(
    paths: &Paths,
    args: &Value,
    rest: impl FnOnce(&Value) -> Result<Value, Refused>,
) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return rest(args);
    };
    if args.get("for").is_some() || args.get("body").is_some() {
        return owner_alone(args).and_then(|()| rest(args));
    }
    let asked = Asked::of(args)?;
    let others: Map<String, Value> = args
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, _)| !OURS.contains(&key.as_str()) && *key != "new_list")
        .map(|(key, one)| (key.clone(), one.clone()))
        .collect();
    let more = others.keys().any(|key| key != "task");
    if asked.is_empty() && !more {
        return Err(Refused::Tool(
            "`task_update` needs a field to change: `title`, `description`, `date`, `deadline`, \
             `add_reminders`, `remove_reminders`, `priority`, `add_tags`, `remove_tags`, `list`, \
             `part_of` or `lead`."
                .into(),
        ));
    }
    let mut before = None;
    if !asked.is_empty() {
        let (state, _) = opened(paths)?;
        let (_, task) = reaching(&state, &said)?;
        asked.patched(&state, task)?;
        before = Some(Before::of(task));
    }
    let adds_bells = args.get("add_reminders").is_some();
    if before.is_none() && adds_bells {
        // A task out of reach is refused below, in the usual words.
        before = opened(paths).ok().and_then(|(state, _)| {
            reaching(&state, &said)
                .ok()
                .map(|(_, task)| Before::of(task))
        });
    }
    let named_list = super::new_lists::made_if_asked(paths, args)?;
    let mut answers = Vec::new();
    if more {
        answers.push(rest(&Value::Object(others))?);
    }
    if !asked.is_empty() {
        let (state, _) = opened(paths)?;
        let (id, task) = reaching(&state, &said)?;
        let patch = asked.patched(&state, task)?;
        let was = before.clone().unwrap_or_else(|| Before::of(task));
        answers.push(asked.write(paths, id, &task.title, patch, &was)?);
    }
    if adds_bells
        && asked.remove_reminders.is_empty()
        && let Some(was) = &before
        && let Some(rung) = rung_before(paths, &said, was)
    {
        answers.push(rung);
    }
    let was = joined_was(&answers);
    let mut answer = super::surface::merge_answers(answers);
    if let (Some(was), Some(fields)) = (was, answer["structuredContent"].as_object_mut()) {
        fields.insert("was".into(), was);
    }
    told_of_list(&mut answer, named_list);
    Ok(answer)
}

#[derive(Clone)]
struct Before {
    priority: Priority,
    tags: Vec<String>,
    reminders: Vec<String>,
}

impl Before {
    fn of(task: &Task) -> Self {
        Self {
            priority: task.priority,
            tags: task
                .tags
                .iter()
                .map(|one| one.as_str().to_string())
                .collect(),
            reminders: task
                .reminders
                .iter()
                .map(|one| one.at.to_string())
                .collect(),
        }
    }
}

fn rung_before(paths: &Paths, said: &str, was: &Before) -> Option<Value> {
    let (state, _) = opened(paths).ok()?;
    let (id, task) = reaching(&state, said).ok()?;
    let now: Vec<String> = task
        .reminders
        .iter()
        .map(|one| one.at.to_string())
        .collect();
    if now == was.reminders {
        return None;
    }
    Some(told(
        format!(
            "Its reminders {} \u{2192} {}.",
            listed(was.reminders.iter().cloned()),
            listed(now.iter().cloned())
        ),
        json!({ "id": id.to_string(), "was": { "reminders": was.reminders } }),
    ))
}

fn joined_was(answers: &[Value]) -> Option<Value> {
    let mut all = Map::new();
    for one in answers {
        if let Some(was) = one["structuredContent"]["was"].as_object() {
            all.extend(was.iter().map(|(key, one)| (key.clone(), one.clone())));
        }
    }
    (!all.is_empty()).then_some(Value::Object(all))
}

fn told_of_list(answer: &mut Value, made: Option<String>) {
    let Some(name) = made else {
        return;
    };
    if let Some(said) = answer["content"][0]["text"].as_str() {
        answer["content"][0]["text"] = json!(format!("Made the list {name:?}. {said}"));
    }
    if let Some(fields) = answer["structuredContent"].as_object_mut() {
        fields.insert("list_made".into(), json!(name));
    }
}

struct Asked {
    priority: Option<Option<Priority>>,
    add_tags: Vec<Tag>,
    remove_tags: Vec<String>,
    remove_reminders: Vec<String>,
    lead: Option<bool>,
}

impl Asked {
    fn of(args: &Value) -> Result<Self, Refused> {
        let priority = match args.get("priority") {
            None => None,
            Some(Value::Null) => Some(None),
            Some(_) => Some(super::asked::ranked(args)?),
        };
        let mut add_tags = Vec::new();
        for said in strings(args, "add_tags")? {
            let Ok(one) = Tag::written(&said) else {
                return Err(Refused::Tool(format!(
                    "{said:?} is not a tag: a tag is a word or two joined by `-`, like \
                     `taxes` or `follow-up`. Nothing changed."
                )));
            };
            if !add_tags.contains(&one) {
                add_tags.push(one);
            }
        }
        let lead = match args.get("lead") {
            None | Some(Value::Null) => None,
            Some(Value::Bool(one)) => Some(*one),
            Some(other) => {
                return Err(Refused::Tool(format!(
                    "`lead` is true or false, not {other}. Nothing changed."
                )));
            }
        };
        Ok(Self {
            priority,
            add_tags,
            remove_tags: strings(args, "remove_tags")?,
            remove_reminders: strings(args, "remove_reminders")?,
            lead,
        })
    }

    fn is_empty(&self) -> bool {
        self.priority.is_none()
            && self.add_tags.is_empty()
            && self.remove_tags.is_empty()
            && self.remove_reminders.is_empty()
            && self.lead.is_none()
    }

    fn patched(&self, state: &State, task: &Task) -> Result<TaskPatch, Refused> {
        if self.lead == Some(true) && !state.agents_own(task) {
            return Err(Refused::Tool(format!(
                "{:?} is the person's, and a task of theirs has no agent lead; nothing changed. \
                 Leave what you did with `task_note`, or ask for it with `for: \"agent\"`.",
                task.title
            )));
        }
        let mut patch = TaskPatch::default();
        let labels =
            self.priority.is_some() || !self.add_tags.is_empty() || !self.remove_tags.is_empty();
        if labels && !super::owning::plans_reach(state, task) {
            let tags = !self.add_tags.is_empty() || !self.remove_tags.is_empty();
            return Err(Refused::Tool(labels_not_yet(
                task,
                self.priority.is_some(),
                tags,
            )));
        }
        if let Some(priority) = self.priority {
            patch.priority = Some(priority.unwrap_or(Priority::Unset));
        }
        if !self.add_tags.is_empty() || !self.remove_tags.is_empty() {
            patch.tags = Some(self.tags(task)?);
        }
        if !self.remove_reminders.is_empty() {
            patch.reminders = Some(self.reminders(task)?);
        }
        Ok(patch)
    }

    fn tags(&self, task: &Task) -> Result<Vec<Tag>, Refused> {
        let gone: Vec<String> = self
            .remove_tags
            .iter()
            .map(|one| tisty_core::text::folded(one.trim().trim_start_matches('#')))
            .collect();
        if let Some(missing) = self
            .remove_tags
            .iter()
            .zip(&gone)
            .find_map(|(said, folded)| {
                (!task
                    .tags
                    .iter()
                    .any(|one| tisty_core::text::folded(one.as_str()) == *folded))
                .then_some(said)
            })
        {
            return Err(Refused::Tool(format!(
                "{:?} has no tag {missing:?}; its tags are {}. Nothing changed.",
                task.title,
                listed(task.tags.iter().map(Tag::as_str))
            )));
        }
        let mut kept: Vec<Tag> = task
            .tags
            .iter()
            .filter(|one| !gone.contains(&tisty_core::text::folded(one.as_str())))
            .cloned()
            .collect();
        for one in &self.add_tags {
            if !kept.contains(one) {
                kept.push(one.clone());
            }
        }
        Ok(kept)
    }

    fn reminders(&self, task: &Task) -> Result<Vec<DateSpec>, Refused> {
        let mut kept = task.reminders.clone();
        for said in &self.remove_reminders {
            let Some(at) = rung_at(said) else {
                return Err(Refused::Tool(format!(
                    "`remove_reminders` takes the ring times as `workspace_read` lists them, \
                     like 2026-08-31T09:00, not {said:?}. Nothing changed."
                )));
            };
            let before = kept.len();
            kept.retain(|one| one.at != at);
            if kept.len() == before {
                return Err(Refused::Tool(format!(
                    "{:?} does not ring at {said}; it rings at {}. Nothing changed.",
                    task.title,
                    listed(task.reminders.iter().map(|one| one.at.to_string()))
                )));
            }
        }
        Ok(kept)
    }

    fn write(
        &self,
        paths: &Paths,
        id: TaskId,
        title: &str,
        patch: TaskPatch,
        before: &Before,
    ) -> Result<Value, Refused> {
        let mut said = Vec::new();
        let mut kept = json!({ "id": id.to_string(), "title": title });
        let mut was = Map::new();
        if patch != TaskPatch::default() {
            let (_, mut store) = opened(paths)?;
            if let Some(priority) = patch.priority {
                kept["priority"] = json!(spoken(priority));
                was.insert("priority".into(), json!(spoken(before.priority)));
                said.push(format!(
                    "its priority {} \u{2192} {}",
                    spoken(before.priority),
                    spoken(priority)
                ));
            }
            if let Some(tags) = &patch.tags {
                let tags: Vec<&str> = tags.iter().map(Tag::as_str).collect();
                kept["tags"] = json!(tags);
                was.insert("tags".into(), json!(before.tags));
                said.push(format!(
                    "its tags {} \u{2192} {}",
                    listed(before.tags.iter().cloned()),
                    listed(tags.iter().copied())
                ));
            }
            if let Some(bells) = &patch.reminders {
                let bells: Vec<String> = bells.iter().map(|one| one.at.to_string()).collect();
                was.insert("reminders".into(), json!(before.reminders));
                said.push(format!(
                    "its reminders {} \u{2192} {}",
                    listed(before.reminders.iter().cloned()),
                    listed(bells.iter().cloned())
                ));
                kept["reminders"] = json!(bells);
            }
            if !was.is_empty() {
                kept["was"] = Value::Object(was);
            }
            store
                .write_one(Op::TaskUpdate { id, d: patch })
                .map_err(hitch)?;
        }
        if let Some(lead) = self.lead {
            said.push(super::leading::handed(paths, id, lead)?);
            kept["lead"] = json!(lead);
        }
        Ok(told(format!("On {title:?}, {}.", said.join("; ")), kept))
    }
}

fn rung_at(said: &str) -> Option<jiff::civil::DateTime> {
    let said = said.trim();
    if let Ok(at) = said.parse::<jiff::Timestamp>() {
        return Some(jiff::tz::TimeZone::system().to_datetime(at));
    }
    let spelled = said.replacen(' ', "T", 1);
    spelled.parse::<jiff::civil::DateTime>().ok()
}

fn spoken(priority: Priority) -> &'static str {
    match priority {
        Priority::Do => "do",
        Priority::Decide => "decide",
        Priority::Delegate => "delegate",
        Priority::Minor => "minor",
        Priority::Unset => "none",
    }
}

fn listed<'a>(all: impl Iterator<Item = impl Into<String> + 'a>) -> String {
    let all: Vec<String> = all.map(Into::into).collect();
    match all.is_empty() {
        true => "none".to_string(),
        false => all.join(", "),
    }
}

pub(super) fn lead_noted(id: TaskId, lead: bool, from_another: bool) -> Op {
    let zone = jiff::tz::TimeZone::system();
    Op::TaskLog {
        id,
        d: LogAdd::new(
            Ulid::generate(),
            match (lead, from_another) {
                (true, true) => "This session took the lead from another session still open.",
                (true, false) => "This session took the lead.",
                (false, _) => "This session let go of the lead.",
            },
        )
        .in_zone(zone.iana_name().map(str::to_string)),
    }
}

// Before the agents' door day, the priority and tags of a task the person wrote stay theirs.
pub(super) fn labels_not_yet(task: &Task, priority: bool, tags: bool) -> String {
    let asked = match (priority, tags) {
        (true, true) => "priority and tags",
        (true, false) => "priority",
        _ => "tags",
    };
    format!(
        "{:?} was written by the person, and setting its {asked} opens on {}; nothing changed. \
         Tell them what you would set, or leave it in a `task_note`.",
        task.title,
        super::when(tisty_core::AGENTS_WIDER_FROM)
    )
}
