use serde::{Deserialize, Serialize};
use tisty_core::api::tasks::record_link::record_id;
use tisty_core::model::{Record, RecordKind, RecordStage, Task, TaskId};
use tisty_core::{Paths, State};

use super::layer_refs::Refs;
use tisty_core::api::tasks::mother;
use tisty_core::api::tasks::record_link;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Did {
    Pushed,
    Opened,
    Merged,
    Armed,
}

/// What the hook read of one command; what it could not read stays `None` and is never said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Seen {
    pub(crate) did: Did,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) commit: Option<String>,
    #[serde(default)]
    pub(crate) main_line: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Tail {
    Leave(TaskId, String),
    Unknown,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    pub(crate) did: Did,
    pub(crate) said: String,
    pub(crate) tail: Tail,
    pub(crate) key: Option<String>,
    pub(crate) branch: Option<String>,
    pub(crate) recorded: bool,
    pub(crate) asks: bool,
}

const THEN_LEAVE: &str = concat!(
    " ",
    left_whole!(),
    " If the whole task is done and proven, call `task_resolve` (`outcome: \"done\"`) with the branch, \
     the commit and how you verified it; do not wait for the merge."
);

// After the merge itself, waiting for it is no longer a choice the agent has.
const THEN_LEAVE_MERGED: &str = concat!(
    " ",
    left_whole!(),
    " If the whole task is done and proven, call `task_resolve` (`outcome: \"done\"`) with the branch, \
     the commit and how you verified it."
);

const RECORD_AGAIN: &str = "Record it again as `failed`, with what failed, as soon as a check \
                            or review fails, even one you fix at once; as `fixed` with the new \
                            `commit`; and as `merged` once you see it merged.";

/// `wrote` is the task this session last wrote; `read`, the one it last read, named when it wrote none.
pub(crate) fn noticed(
    paths: &Paths,
    seen: &[Seen],
    wrote: Option<&str>,
    read: Option<&str>,
) -> Vec<Notice> {
    let state = match super::admitted(paths) {
        Ok(Some((state, _))) => state,
        Ok(None) => return Vec::new(),
        Err(_) => {
            super::CAUSE.take();
            return Vec::new();
        }
    };
    let last = chosen(&state, wrote, read);
    seen.iter()
        .filter_map(|one| notice(&state, one, last.as_ref()))
        .collect()
}

/// The task a notice names when no record holds what was published, and the words that name it.
struct Last<'a> {
    task: &'a Task,
    named: String,
    tail: Tail,
}

impl<'a> Last<'a> {
    fn plain(task: &'a Task, written: bool) -> Self {
        let named = format!(
            "the task it belongs to (the last {} from this session is {:?})",
            last_word(written),
            task.title
        );
        // A task only read may be one consulted for something else: the tail names no task then.
        let tail = match written {
            true => tail_of(task, &named),
            false => Tail::Unknown,
        };
        Self { task, named, tail }
    }
}

fn last_word(written: bool) -> &'static str {
    match written {
        true => "written",
        false => "read",
    }
}

// The task written wins; the one only read is named when nothing was written.
fn chosen<'a>(state: &'a State, wrote: Option<&str>, read: Option<&str>) -> Option<Last<'a>> {
    let task = |said: Option<&str>| {
        said.and_then(|said| said.parse::<TaskId>().ok())
            .and_then(|id| state.tasks.get(&id))
            .filter(|task| !task.hidden)
    };
    let read = task(read);
    let (last, written) = match task(wrote) {
        Some(one) => (one, true),
        None => (read?, false),
    };
    let parts = open_parts(state, last);
    Some(match parts.is_empty() {
        true => Last::plain(last, written),
        false => in_part(last, written, read, &parts),
    })
}

// A pull request is recorded on the part where its work was born, never on the mother holding it.
fn open_parts<'a>(state: &'a State, task: &Task) -> Vec<&'a Task> {
    if task.part_of.is_some() || !task.is_open() {
        return Vec::new();
    }
    mother::parts_of(state, task.id)
        .into_iter()
        .filter(|part| part.is_open() && part.resolved.is_none())
        .collect()
}

const PARTS_LISTED: usize = 6;

// Which part is a guess, so it is said as one, and the tail leaves no part the session never wrote.
fn in_part<'a>(
    mother: &'a Task,
    written: bool,
    read: Option<&'a Task>,
    parts: &[&'a Task],
) -> Last<'a> {
    let last = last_word(written);
    let or_own = match mother.steps.iter().any(|step| step.open()) {
        true => format!(", or on {:?} itself for one of its own steps", mother.title),
        false => format!(", not on {:?} itself", mother.title),
    };
    let tail = match written {
        true => tail_of(mother, &format!("{:?}", mother.title)),
        false => Tail::Unknown,
    };
    let read_part = read.filter(|one| parts.iter().any(|part| part.id == one.id));
    let (part, why) = match (read_part, parts) {
        (Some(part), _) => (part, "the part this session last read"),
        (None, [only]) => (*only, "its only open part"),
        (None, _) => {
            let mut titles: Vec<String> = parts
                .iter()
                .take(PARTS_LISTED)
                .map(|part| format!("{:?}", part.title))
                .collect();
            if parts.len() > PARTS_LISTED {
                titles.push(format!("{} more", parts.len() - PARTS_LISTED));
            }
            let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
            let named = format!(
                "the part of {:?} it belongs to{or_own} (the last {last} from this session; its \
                 open parts are {})",
                mother.title,
                joined(&titles)
            );
            return Last {
                task: mother,
                named,
                tail,
            };
        }
    };
    let named = format!(
        "the part of {:?} it belongs to, likely {:?}, {why}{or_own} (the last {last} from this \
         session is {:?})",
        mother.title, part.title, mother.title
    );
    Last {
        task: part,
        named,
        tail,
    }
}

struct Held<'a> {
    task: &'a Task,
    record: &'a Record,
}

fn held<'a>(state: &'a State, seen: &Seen) -> Option<Held<'a>> {
    let repo = seen
        .url
        .as_deref()
        .and_then(record_link::repo_of)
        .or_else(|| seen.repo.clone());
    let mut found: Vec<Held<'a>> = state
        .tasks
        .values()
        .filter(|task| !task.hidden)
        .flat_map(|task| task.records.iter().map(move |record| Held { task, record }))
        .filter(|one| {
            let record = one.record;
            let by_link = match (&record.url, &seen.url) {
                (Some(had), Some(said)) => {
                    record_id(one.task.id, had) == record_id(one.task.id, said)
                }
                _ => false,
            };
            let by_branch = match (&record.repo, &repo, &record.branch, &seen.branch) {
                (Some(had), Some(said), Some(was), Some(is)) => had == said && was == is,
                _ => false,
            };
            record.kind == RecordKind::Pr && record.stage.open() && (by_link || by_branch)
        })
        .collect();
    found.sort_by_key(|one| (one.task.is_open(), one.record.at));
    found.pop()
}

fn notice(state: &State, seen: &Seen, last: Option<&Last>) -> Option<Notice> {
    match held(state, seen) {
        Some(held) if held.task.is_open() => Some(on_record(seen, &held)),
        Some(held) => on_closed(seen, &held),
        None => {
            let last = last?;
            match last.task.is_open() {
                true => unrecorded(seen, last),
                false => (seen.did == Did::Pushed).then(|| Notice {
                    did: seen.did,
                    said: format!("You pushed{}.", branch_said(seen)),
                    tail: Tail::Unknown,
                    key: None,
                    branch: seen.branch.clone(),
                    recorded: false,
                    asks: false,
                }),
            }
        }
    }
}

fn tail_of(task: &Task, named: &str) -> Tail {
    match task.resolved.is_none() && !task.folded() {
        true => Tail::Leave(task.id, named.to_string()),
        false => Tail::None,
    }
}

fn on_record(seen: &Seen, held: &Held) -> Notice {
    let named = format!("{:?}", held.task.title);
    let record = held.record;
    let tail = tail_of(held.task, &named);
    let mut notice = Notice {
        did: seen.did,
        said: String::new(),
        tail,
        key: None,
        branch: seen.branch.clone().or_else(|| record.branch.clone()),
        recorded: true,
        asks: true,
    };
    let by = |stage: &str| match &record.url {
        Some(url) => format!("`url` {url}, `stage: \"{stage}\"`"),
        None => format!(
            "`ref` {}, `stage: \"{stage}\"`",
            Refs::of(held.task).of_id(record.id)
        ),
    };
    match seen.did {
        Did::Pushed => {
            let stage = match record.stage {
                RecordStage::Failed => "fixed",
                other => stage_word(other),
            };
            match (&seen.commit, &seen.branch) {
                (Some(commit), _) if record.commit.as_deref() == Some(commit) => {
                    notice.asks = false;
                    notice.said = format!("You pushed{}.", branch_said(seen));
                }
                (Some(commit), Some(branch)) => {
                    let whose = match &record.url {
                        Some(url) => format!("the branch of the pull request {url} on {named}"),
                        None => format!("the branch recorded on {named}"),
                    };
                    let asked = match (&record.url, &record.repo) {
                        (Some(url), _) => format!("`url` {url}"),
                        (None, Some(repo)) => format!("`repo` {repo}, `branch` {branch}"),
                        (None, None) => format!("`ref` {}", Refs::of(held.task).of_id(record.id)),
                    };
                    let on = record.url.as_deref().unwrap_or(branch);
                    notice.key = Some(keyed("push", &format!("{on} {commit}")));
                    notice.said = format!(
                        "You pushed `{branch}` at `{commit}`, {whose}. Record the new commit with \
                         `task_note` (`record`: {asked}, `stage: \"{stage}\"`, `commit` {commit}), \
                         the body saying what the push changes."
                    );
                }
                _ => {
                    notice.asks = false;
                    notice.said = format!("You pushed{}.", branch_said(seen));
                }
            }
        }
        Did::Opened => {
            let url = seen.url.as_deref().or(record.url.as_deref());
            if record.url.is_some() && record.url.as_deref().map(plain) == url.map(plain) {
                notice.asks = false;
                notice.said = String::new();
                return notice;
            }
            notice.key = url.map(|url| keyed("opened", url));
            notice.said = opened(seen, url, &named);
        }
        Did::Merged => {
            let url = seen.url.as_deref().or(record.url.as_deref());
            notice.key = url.map(|url| keyed("merged", url));
            notice.said = match (url, &record.url) {
                (Some(url), Some(_)) => format!(
                    "You merged the pull request {url}. Record it as merged with `task_note` on \
                     {named}: `record` ({}), the body saying what it brought.",
                    by("merged")
                ),
                (Some(url), None) => format!(
                    "You merged the pull request {url}. Record it as merged with `task_note` on \
                     {named}: `record` ({}, `url` {url}), the body saying what it brought.",
                    by("merged")
                ),
                (None, _) => format!(
                    "If {} was merged, record it as merged with `task_note` on \
                     {named}: `record` ({}, `url`), the body saying what it brought.",
                    pull_of(seen),
                    by("merged")
                ),
            };
        }
        Did::Armed => {
            notice.asks = false;
            notice.said = String::new();
        }
    }
    notice
}

// A closed task takes no step, kind, branch or commit: only its open record moving on.
fn on_closed(seen: &Seen, held: &Held) -> Option<Notice> {
    if seen.did != Did::Merged {
        return None;
    }
    let record = held.record;
    let asked = match &record.url {
        Some(url) => format!("`url` {url}"),
        None => format!("`ref` {}", Refs::of(held.task).of_id(record.id)),
    };
    let url = seen.url.as_deref().or(record.url.as_deref());
    let what = match url {
        Some(url) => format!("You merged the pull request {url}. Record it as merged"),
        None => format!("If {} was merged, record it as merged", pull_of(seen)),
    };
    Some(Notice {
        did: seen.did,
        said: format!(
            "{what} with `task_note` on {:?}: `record` ({asked}, `stage: \"merged\"`), the body \
             saying what it brought.",
            held.task.title
        ),
        tail: Tail::None,
        key: url.map(|url| keyed("merged", url)),
        branch: seen.branch.clone(),
        recorded: true,
        asks: true,
    })
}

fn unrecorded(seen: &Seen, last: &Last) -> Option<Notice> {
    let named = &last.named;
    let tail = last.tail.clone();
    let mut notice = Notice {
        did: seen.did,
        said: String::new(),
        tail,
        key: None,
        branch: seen.branch.clone(),
        recorded: false,
        asks: true,
    };
    match seen.did {
        Did::Pushed => match (&seen.repo, &seen.branch, &seen.commit) {
            (Some(repo), Some(branch), Some(commit)) if !seen.main_line => {
                notice.said = format!(
                    "You pushed `{branch}` at `{commit}`. If it has no pull request yet, record \
                     the branch with `task_note` on {named}, with `step` when it is one step's: \
                     `record` (`kind: \"pr\"`, `stage: \"open\"`, `repo` {repo}, `branch` \
                     {branch}, `commit` {commit}, `title`), the body saying what it carries; it takes its \
                     `url` when the pull request opens."
                );
            }
            _ => {
                notice.asks = false;
                notice.said = format!("You pushed{}.", branch_said(seen));
            }
        },
        Did::Opened => {
            notice.key = seen.url.as_ref().map(|url| keyed("opened", url));
            notice.said = opened(seen, seen.url.as_deref(), named);
        }
        Did::Merged => {
            notice.key = seen.url.as_ref().map(|url| keyed("merged", url));
            notice.said = match &seen.url {
                Some(url) => format!(
                    "You merged the pull request {url}. Record it as merged with `task_note` on \
                     {named}: `record` (`kind: \"pr\"`, `url`, `stage: \"merged\"`, `title`), the body \
                     saying what it brought."
                ),
                None => format!(
                    "If {} was merged, record it as merged with `task_note` on \
                     {named}: `record` (`kind: \"pr\"`, `url`, `stage: \"merged\"`, `title`), the body \
                     saying what it brought.",
                    pull_of(seen)
                ),
            };
        }
        Did::Armed => {
            notice.key = seen.url.as_ref().map(|url| keyed("armed", url));
            let asked = match &seen.url {
                Some(url) => {
                    format!(
                        "You asked to merge {url} once its checks pass; it may not be merged yet."
                    )
                }
                None => format!(
                    "If you asked to merge {} once its checks pass, it may not \
                     be merged yet.",
                    pull_of(seen)
                ),
            };
            notice.said = format!(
                "{asked} Record it with `task_note` on {named}: `record` (`kind: \"pr\"`, `stage: \
                 \"open\"`, `url`, `title`), the body saying what it carries, and again as `merged` once \
                 you see it merged."
            );
        }
    }
    Some(notice)
}

fn opened(seen: &Seen, url: Option<&str>, named: &str) -> String {
    let from = match (&seen.branch, &seen.commit) {
        (Some(branch), Some(commit)) => format!(" from `{branch}` at `{commit}`"),
        (Some(branch), None) => format!(" from `{branch}`"),
        _ => String::new(),
    };
    match url {
        Some(url) => format!(
            "You opened the pull request {url}{from}. Record it with `task_note` on {named}, with \
             `step` when it is one step's: `record` (`kind: \"pr\"`, `stage: \"open\"`, `url`, \
             `branch`, `commit`, `title`), the body saying what it carries. {RECORD_AGAIN}"
        ),
        None => format!(
            "If a pull request was opened{from}, record it with `task_note` on {named}, with \
             `step` when it is one step's: `record` (`kind: \"pr\"`, `stage: \"open\"`, `url` as \
             `gh` printed it, `branch`, `commit`, `title`), the body saying what it carries. {RECORD_AGAIN}"
        ),
    }
}

// `gh` prints the owner as it is written, an origin comes lowercased: one pull request meets itself.
fn plain(url: &str) -> String {
    url.trim().trim_end_matches('/').to_ascii_lowercase()
}

fn keyed(what: &str, url: &str) -> String {
    format!("{what} {}", plain(url))
}

fn pull_of(seen: &Seen) -> String {
    match &seen.branch {
        Some(branch) => format!("the pull request of `{branch}`"),
        None => "the pull request".to_string(),
    }
}

fn branch_said(seen: &Seen) -> String {
    seen.branch
        .as_ref()
        .map(|branch| format!(" `{branch}`"))
        .unwrap_or_default()
}

/// One message: each notice in order, then one tail naming every task still to leave whole.
pub(crate) fn told_together(
    notices: &[&Notice],
    tailed: bool,
    handed_back: bool,
) -> Option<String> {
    let notices: Vec<&Notice> = notices
        .iter()
        .copied()
        .filter(|one| !one.said.is_empty())
        .collect();
    if notices.is_empty() {
        return None;
    }
    let said: Vec<&str> = notices.iter().map(|one| one.said.as_str()).collect();
    let mut message = said.join(" ");
    if handed_back {
        message.push(' ');
        message.push_str(super::TURN_LEFT_UNWRITTEN);
        return Some(message);
    }
    let mut leave: Vec<&str> = Vec::new();
    let mut seen_ids: Vec<TaskId> = Vec::new();
    for one in &notices {
        if let Tail::Leave(id, named) = &one.tail
            && !seen_ids.contains(id)
        {
            seen_ids.push(*id);
            leave.push(named);
        }
    }
    let unknown = notices.iter().any(|one| one.tail == Tail::Unknown);
    let then_leave = match notices.iter().all(|one| one.did == Did::Merged) {
        true => THEN_LEAVE_MERGED,
        false => THEN_LEAVE,
    };
    if tailed && !leave.is_empty() {
        message.push_str(&format!(" Then leave {}{then_leave}", joined(&leave)));
    } else if tailed && unknown {
        message.push_str(&format!(
            " If it was a step of a Tisty task, leave it{then_leave}"
        ));
    } else if notices.iter().all(|one| !one.asks) {
        return None;
    }
    Some(message)
}

fn joined(all: &[&str]) -> String {
    match all {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn stage_word(stage: RecordStage) -> &'static str {
    match stage {
        RecordStage::Open => "open",
        RecordStage::Failed => "failed",
        RecordStage::Fixed => "fixed",
        RecordStage::Merged => "merged",
        RecordStage::Solved => "solved",
        RecordStage::Discarded => "discarded",
    }
}

#[cfg(test)]
#[path = "published_test.rs"]
mod tests;
