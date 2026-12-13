use std::collections::HashMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::event::{DeviceId, Event, Op, PageChange};
use crate::model::{
    DateSpec, ListId, Priority, Reading, RecordId, RecordKind, RecordStage, Repeat, StepId,
    StepStage, Tag, TaskId,
};
use crate::paged::WRITING_FOR;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "chapter", rename_all = "lowercase")]
pub enum Chapter {
    Born {
        title: String,
    },
    Retitled {
        from: String,
        to: String,
    },
    Dated {
        from: Option<DateSpec>,
        to: Option<DateSpec>,
    },
    Bounded {
        from: Option<DateSpec>,
        to: Option<DateSpec>,
    },
    Placed {
        from: Priority,
        to: Priority,
    },
    Filed {
        from: Option<ListId>,
        to: Option<ListId>,
    },
    Tagged {
        added: Vec<Tag>,
        gone: Vec<Tag>,
    },
    Cadenced {
        from: Option<Repeat>,
        to: Option<Repeat>,
    },
    Described {
        emptied: bool,
    },
    Wrote {
        body: String,
    },
    Rewrote {
        body: String,
    },
    Planned {
        text: String,
    },
    Ticked {
        text: String,
    },
    Unticked {
        text: String,
    },
    Reworded {
        from: String,
        to: String,
    },
    Unplanned {
        text: String,
    },
    StepDropped {
        text: String,
        why: String,
    },
    StepUndropped {
        text: String,
    },
    Said {
        text: String,
    },
    Unsaid {
        text: String,
    },
    Recorded {
        kind: RecordKind,
        title: String,
        stage: RecordStage,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        branch: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        commit: Option<String>,
    },
    Unrecorded {
        kind: RecordKind,
        title: String,
    },
    Restaged {
        kind: RecordKind,
        title: String,
        stage: RecordStage,
        changes: Vec<RecordChange>,
    },
    Marked {
        text: String,
        on: bool,
    },
    SectionAdded {
        section: String,
    },
    SectionRenamed {
        from: String,
        to: String,
    },
    SectionRemoved {
        section: String,
    },
    SectionWritten {
        section: String,
    },
    StepWritten {
        text: String,
    },
    Joined {
        whole: TaskId,
        title: String,
    },
    Loosened {
        whole: TaskId,
        title: String,
    },
    PartJoined {
        part: TaskId,
        title: String,
    },
    PartLoosened {
        part: TaskId,
        title: String,
    },
    Closed,
    Dropped,
    Reopened,
    /// An agent asked the person to reopen it.
    ReopenAsked,
    /// The person answered an asking to reopen by leaving it closed.
    LeftClosed,
    HandedToPerson,
    HandedToAgent,
    OwnerAsked,
    KeptMine,
    Converted {
        from: Option<Reading>,
        to: Option<Reading>,
    },
    Opened,
    Shut,
    /// Its agent said it done, for the person to confirm.
    SaidDone,
    /// Its agent said it is not to be done, for the person to confirm.
    SaidNotDoing,
    /// The word that it was done, or not to be done, came off before anyone confirmed it.
    Withdrew {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        drop: bool,
    },
}

/// What a record told again changed, with what it was and what it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "field", rename_all = "lowercase")]
pub enum RecordChange {
    Stage {
        from: RecordStage,
        to: RecordStage,
    },
    Title {
        from: String,
        to: String,
    },
    Step {
        from: Option<StepId>,
        to: Option<StepId>,
    },
    Url {
        from: Option<String>,
        to: Option<String>,
    },
    Why {
        from: Option<String>,
        to: Option<String>,
    },
    Repo {
        from: Option<String>,
        to: Option<String>,
    },
    Branch {
        from: Option<String>,
        to: Option<String>,
    },
    Commit {
        from: Option<String>,
        to: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub n: usize,
    pub at: Timestamp,
    pub by: DeviceId,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub undoing: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepId>,
    /// The stage the entry moved its step to, so a first word on a step reads as its start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<StepStage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<RecordId>,
    /// When the last writing folded into this chapter landed, so a chapter that ran on says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<Timestamp>,
    #[serde(flatten)]
    pub chapter: Chapter,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub id: TaskId,
    pub pages: Vec<Page>,
}

impl Story {
    /// One step's own trail, or with `None` what belongs to the whole task.
    pub fn on(&self, step: Option<StepId>) -> impl Iterator<Item = &Page> {
        self.pages.iter().filter(move |page| page.step == step)
    }

    /// What its trail set right, each entry once: what `only: "corrections"` lists and an index counts.
    pub fn corrections(&self) -> impl Iterator<Item = Correction> + '_ {
        self.pages.iter().filter_map(correction)
    }
}

#[derive(Default)]
struct Standing {
    title: String,
    date: Option<DateSpec>,
    deadline: Option<DateSpec>,
    priority: Priority,
    list: Option<ListId>,
    tags: Vec<Tag>,
    repeat: Option<Repeat>,
    read_as: Option<Reading>,
    open_to_agents: bool,
    filed_by_agent: bool,
    for_person: bool,
    filed_by: Option<DeviceId>,
    /// `true` when the agent's.
    owner: Option<bool>,
    owner_asked: bool,
    kept_mine: bool,
    others_wrote: bool,
    word_by: Option<DeviceId>,
    closed: bool,
    described: bool,
    steps: HashMap<StepId, String>,
    ticked_by_agent: HashMap<StepId, bool>,
}

/// The same door `State::apply` keeps for an assistant's hand; `ends` is the closed task's own word on a restage.
fn lets(event: &Event, standing: &Standing, ends: bool) -> bool {
    let filed = standing.filed_by_agent;
    let owns = standing.owner.unwrap_or(filed && !standing.for_person);
    let settles = owns || standing.open_to_agents;
    let widened = event.timestamp >= crate::door::ANY_TASK_FROM;
    let wider = event.timestamp >= crate::door::AGENTS_WIDER_FROM;
    let reaches = (!standing.closed || settles) && (widened || settles);
    let open = !standing.closed;
    match &event.op {
        Op::TaskAdd { .. } | Op::TaskLog { .. } => true,
        Op::TaskDescribe { .. } | Op::StepAdd { .. } => reaches,
        Op::TaskPaged { d, .. } => reaches && (open || crate::paged::step_in(&d.section).is_none()),
        Op::StepSaid { .. } | Op::StepUnsaid { .. } => true,
        Op::TaskUpdate { d, .. } => {
            (filed && standing.owner != Some(false))
                || crate::door::only_bells(d)
                || (widened && reaches && crate::door::only_title(d))
                || (wider && reaches && crate::door::only_plans(d))
        }
        Op::TaskResolve { d, .. } => d.word || settles,
        Op::TaskReopenAsk { .. } => true,
        Op::TaskUnresolve { .. } => {
            wider && open && standing.word_by.as_ref() == Some(&event.device)
        }
        Op::TaskDrop { .. } => {
            wider
                && open
                && owns
                && !standing.others_wrote
                && standing.filed_by.as_ref() == Some(&event.device)
        }
        Op::TaskOwner { d, .. } => wider && open && owns && d.for_person,
        Op::TaskOwnerAsk { .. } => wider && open && !owns && !standing.kept_mine,
        Op::StepReorder { d, .. } => wider && reaches && mendable(standing, d.step),
        Op::StepDone { .. } => settles,
        Op::StepUndone { d, .. } => standing.ticked_by_agent.get(&d.step) == Some(&true),
        Op::StepText { d, .. } => reaches && mendable(standing, d.step),
        Op::StepRemove { d, .. } => reaches && mendable(standing, d.step),
        Op::StepDrop { d, .. } => open && reaches && mendable(standing, d.step),
        Op::TaskRecord { d, .. } => open && reaches && !d.gone,
        Op::StepUndrop { .. } | Op::TaskMark { .. } => open && reaches,
        Op::RecordStage { .. } => match open {
            true => reaches,
            false => ends,
        },
        Op::TaskLogEdit { d, .. } => reaches && !d.body.trim().is_empty(),
        Op::TaskMove { d, .. } => {
            reaches
                && (d.list.is_some() || d.part_of.is_some())
                && (widened || filed || d.list.is_none())
        }
        _ => false,
    }
}

fn closing(op: &Op) -> Option<bool> {
    match op {
        Op::TaskDone { .. } | Op::TaskDrop { .. } => Some(true),
        Op::TaskReopen { .. } => Some(false),
        _ => None,
    }
}

fn mendable(standing: &Standing, step: StepId) -> bool {
    standing.steps.contains_key(&step) && !standing.ticked_by_agent.contains_key(&step)
}

fn updated(
    d: &crate::event::TaskPatch,
    standing: &mut Standing,
    by_assistant: bool,
    write: &mut impl FnMut(Chapter),
) {
    if let Some(title) = &d.title
        && *title != standing.title
    {
        write(Chapter::Retitled {
            from: standing.title.clone(),
            to: title.clone(),
        });
        standing.title = title.clone();
    }
    if let Some(date) = &d.date
        && *date != standing.date
    {
        write(Chapter::Dated {
            from: standing.date.clone(),
            to: date.clone(),
        });
        standing.date = date.clone();
    }
    if let Some(deadline) = &d.deadline
        && *deadline != standing.deadline
    {
        write(Chapter::Bounded {
            from: standing.deadline.clone(),
            to: deadline.clone(),
        });
        standing.deadline = deadline.clone();
    }
    if let Some(priority) = d.priority
        && priority != standing.priority
    {
        write(Chapter::Placed {
            from: standing.priority,
            to: priority,
        });
        standing.priority = priority;
    }
    if let Some(tags) = &d.tags {
        let added: Vec<Tag> = tags
            .iter()
            .filter(|one| !standing.tags.contains(one))
            .cloned()
            .collect();
        let gone: Vec<Tag> = standing
            .tags
            .iter()
            .filter(|one| !tags.contains(one))
            .cloned()
            .collect();
        if !added.is_empty() || !gone.is_empty() {
            write(Chapter::Tagged { added, gone });
            standing.tags = tags.clone();
        }
    }
    if let Some(repeat) = &d.repeat
        && *repeat != standing.repeat
    {
        write(Chapter::Cadenced {
            from: standing.repeat,
            to: *repeat,
        });
        standing.repeat = *repeat;
    }
    if let Some(read_as) = d.read_as
        && read_as != standing.read_as
        && read_as != Some(Reading::Routine)
        && !by_assistant
    {
        write(Chapter::Converted {
            from: standing.read_as,
            to: read_as,
        });
        standing.read_as = read_as;
    }
    if let Some(open) = d.open_to_agents
        && open != standing.open_to_agents
        && !by_assistant
    {
        write(if open { Chapter::Opened } else { Chapter::Shut });
        standing.open_to_agents = open;
    }
}

/// What a trail entry set right: none for one that only moved the work on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Correction {
    /// A step's words changed.
    Reworded,
    /// A ticked step, or one said done, open again.
    Reopened,
    Discarded,
    Undiscarded,
    /// A step taken off the task.
    Removed,
    /// A note's words changed.
    NoteReworded,
    /// A record that failed, was discarded, or came back open after it closed.
    RecordTurned,
    /// A record taken off the task.
    Unrecorded,
    Retitled,
    /// The task itself open again after it closed.
    TaskReopened,
    /// Any entry that undid an earlier one.
    Undone,
    /// The word that it was done, or not to be done, taken back.
    Withdrawn,
}

impl Correction {
    pub fn said(self) -> &'static str {
        match self {
            Correction::Reworded => "step(s) reworded",
            Correction::Reopened => "step(s) reopened",
            Correction::Discarded => "step(s) discarded",
            Correction::Undiscarded => "step(s) brought back",
            Correction::Removed => "step(s) removed",
            Correction::NoteReworded => "note(s) reworded",
            Correction::RecordTurned => "record(s) failed, discarded or reopened",
            Correction::Unrecorded => "record(s) removed",
            Correction::Retitled => "retitled",
            Correction::TaskReopened => "reopened",
            Correction::Undone => "undone",
            Correction::Withdrawn => "word(s) taken back",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Correction::Reworded => "reworded",
            Correction::Reopened => "reopened",
            Correction::Discarded => "discarded",
            Correction::Undiscarded => "undiscarded",
            Correction::Removed => "removed",
            Correction::NoteReworded => "notes_reworded",
            Correction::RecordTurned => "records_turned",
            Correction::Unrecorded => "records_removed",
            Correction::Retitled => "retitled",
            Correction::TaskReopened => "task_reopened",
            Correction::Undone => "undone",
            Correction::Withdrawn => "withdrawn",
        }
    }
}

/// Whether a trail entry set something right; a tick, a first record or a note is the work going on.
pub fn correction(page: &Page) -> Option<Correction> {
    if page.undoing {
        return Some(Correction::Undone);
    }
    Some(match &page.chapter {
        Chapter::Reworded { .. } => Correction::Reworded,
        Chapter::Unticked { .. } | Chapter::Unsaid { .. } => Correction::Reopened,
        Chapter::StepDropped { .. } => Correction::Discarded,
        Chapter::StepUndropped { .. } => Correction::Undiscarded,
        Chapter::Unplanned { .. } => Correction::Removed,
        Chapter::Rewrote { .. } => Correction::NoteReworded,
        Chapter::Restaged { changes, .. } if changes.iter().any(turned) => Correction::RecordTurned,
        Chapter::Unrecorded { .. } => Correction::Unrecorded,
        Chapter::Retitled { .. } => Correction::Retitled,
        Chapter::Reopened => Correction::TaskReopened,
        Chapter::Withdrew { .. } => Correction::Withdrawn,
        _ => return None,
    })
}

fn turned(change: &RecordChange) -> bool {
    match change {
        RecordChange::Stage { from, to } => {
            matches!(to, RecordStage::Failed | RecordStage::Discarded)
                || (!from.open() && to.open())
        }
        _ => false,
    }
}

/// A word put on or taken off in the same batch that closes or reopens the task rides on that
/// chapter, which already tells it: the reopening of `State::reopening`, and its undoing.
fn settling(mine: &[&Event]) -> std::collections::HashSet<ulid::Ulid> {
    mine.iter()
        .filter(|event| {
            matches!(
                event.op,
                Op::TaskReopen { .. } | Op::TaskDone { .. } | Op::TaskDrop { .. }
            )
        })
        .filter_map(|event| event.batch)
        .collect()
}

/// Writing in a section for a while is one chapter, not one per block left; the chapter keeps
/// when its last block landed.
fn folded_into(pages: &mut [Page], event: &Event, step: Option<StepId>) -> bool {
    let Op::TaskPaged { d, .. } = &event.op else {
        return false;
    };
    let folded = pages
        .iter()
        .enumerate()
        .rev()
        .take_while(|(_, one)| event.timestamp.as_second() - one.at.as_second() < WRITING_FOR)
        .find(|(_, one)| {
            one.by == event.device
                && match &one.chapter {
                    Chapter::SectionWritten { section } => *section == d.section,
                    Chapter::StepWritten { .. } => one.step == step,
                    _ => false,
                }
        })
        .map(|(at, _)| at);
    if let Some(at) = folded
        && matches!(d.change, PageChange::Written)
    {
        pages[at].until = Some(event.timestamp);
    }
    folded.is_some()
}

/// Its word, read on both sides of an event that can change it, so only a word that landed or came
/// off is told; `None` for any other event.
fn word_of(world: &layered::World, op: &Op) -> Option<Option<crate::model::Resolved>> {
    matches!(op, Op::TaskResolve { .. } | Op::TaskUnresolve { .. })
        .then(|| world.task().and_then(|one| one.resolved.clone()))
}

/// The word that it was done, or not to be done, as it landed or came off.
fn word_told(
    was: Option<crate::model::Resolved>,
    now: Option<&crate::model::Resolved>,
) -> Option<Chapter> {
    match (was, now) {
        (was, Some(now)) if was.as_ref() != Some(now) => Some(match now.drop {
            true => Chapter::SaidNotDoing,
            false => Chapter::SaidDone,
        }),
        (Some(was), None) => Some(Chapter::Withdrew { drop: was.drop }),
        _ => None,
    }
}

pub fn story(events: &[Event], id: TaskId) -> Story {
    // The same rule `State::apply` keeps: a device says what kind it is itself, and a
    // conversion an assistant wrote never landed, so it is not a chapter either.
    let assistants: std::collections::BTreeSet<&DeviceId> = events
        .iter()
        .filter_map(|event| match &event.op {
            Op::DeviceJoin {
                d,
                k: Some(crate::event::DeviceKind::Agent),
                ..
            } if d == &event.device => Some(d),
            _ => None,
        })
        .collect();
    let mut mine: Vec<&Event> = events
        .iter()
        .filter(|event| event.entity_id() == Some(id) || matches!(event.op, Op::DeviceJoin { .. }))
        .collect();
    mine.sort_by_key(|event| event.sort_key());
    let settling = settling(&mine);

    let mut standing = Standing::default();
    let mut pages: Vec<Page> = Vec::new();
    let mut wrote_on: HashMap<crate::model::LogId, usize> = HashMap::new();
    let mut keys: Vec<parts::Key> = Vec::new();
    let mut last: Option<parts::Key> = None;
    let mut world = layered::World::new(id);

    for event in mine {
        if event.entity_id() != Some(id) {
            world.apply(event);
            continue;
        }
        if let Some(key) = last.take() {
            keys.resize(pages.len(), key);
        }
        last = Some((event.timestamp, event.device.clone(), event.seq));
        let next = pages.len();
        let mut taken_out = None;
        let before = world.before(&event.op);
        let word_before = word_of(&world, &event.op);
        world.apply(event);
        // The trail tells what landed: what `State::apply` lets go of an assistant's hand is
        // no chapter, or the trail would tell of steps and marks the task never took.
        let by_assistant = assistants.contains(&event.device);
        let ends = match &event.op {
            Op::RecordStage { d, .. } => crate::layered::ends_after_closing(
                world.task().is_some_and(|one| one.hidden),
                before.record(),
                d,
            ),
            _ => false,
        };
        if by_assistant && !lets(event, &standing, ends) {
            continue;
        }
        let again = folded_into(&mut pages, event, before.about.step);
        let rides = event.batch.is_some_and(|batch| settling.contains(&batch));
        let worded = match word_before {
            Some(was) if !rides => {
                word_told(was, world.task().and_then(|one| one.resolved.as_ref()))
            }
            _ => None,
        };
        let mut write = |chapter: Chapter| {
            pages.push(Page {
                n: pages.len(),
                at: event.timestamp,
                by: event.device.clone(),
                undoing: event.undo,
                via: event.via.clone(),
                step: before.about.step,
                stage: None,
                record: before.about.record,
                until: None,
                chapter,
            });
        };

        let told = layered::chapter(&event.op, &before, world.task());
        // The same projection as `State::written_on`.
        if !matches!(event.op, Op::TaskAdd { .. })
            && standing.filed_by.as_ref() != Some(&event.device)
        {
            standing.others_wrote = true;
        }
        let owned = standing
            .owner
            .unwrap_or(standing.filed_by_agent && !standing.for_person);
        standing.closed = closing(&event.op).unwrap_or(standing.closed);
        match &event.op {
            Op::TaskAdd { d, .. } => {
                standing.filed_by_agent = by_assistant;
                standing.filed_by = Some(event.device.clone());
                standing.for_person = d.for_person;
                standing.title = d.title.clone();
                standing.date = d.date.clone();
                standing.deadline = d.deadline.clone();
                standing.priority = d.priority.unwrap_or_default();
                standing.list = d.list;
                standing.tags = d.tags.clone();
                standing.repeat = d.repeat;
                write(Chapter::Born {
                    title: d.title.clone(),
                });
            }

            Op::TaskUpdate { d, .. } => updated(d, &mut standing, by_assistant, &mut write),

            Op::TaskMove { d, .. } => {
                if let Some(list) = d.list
                    && list != standing.list
                {
                    write(Chapter::Filed {
                        from: standing.list,
                        to: list,
                    });
                    standing.list = list;
                }
            }

            Op::TaskDescribe { d, .. } => {
                let empty = d.body.as_ref().is_none_or(|body| body.trim().is_empty());
                if !empty || standing.described {
                    write(Chapter::Described { emptied: empty });
                }
                standing.described = !empty;
            }

            Op::TaskLog { d, .. } => {
                wrote_on.insert(d.entry, next);
                write(Chapter::Wrote {
                    body: d.body.clone(),
                })
            }
            Op::TaskLogEdit { d, .. } => {
                if d.body.trim().is_empty() {
                    taken_out = Some(d.entry);
                }
                write(Chapter::Rewrote {
                    body: d.body.clone(),
                })
            }

            Op::StepAdd { d, .. } => {
                standing.steps.insert(d.step, d.text.clone());
                write(Chapter::Planned {
                    text: d.text.clone(),
                });
            }
            Op::StepDone { d, .. } => {
                let was = standing.ticked_by_agent.get(&d.step).copied();
                standing
                    .ticked_by_agent
                    .insert(d.step, by_assistant && was.is_none_or(|agent| agent));
                write(Chapter::Ticked {
                    text: standing.steps.get(&d.step).cloned().unwrap_or_default(),
                })
            }
            Op::StepUndone { d, .. } => {
                standing.ticked_by_agent.remove(&d.step);
                write(Chapter::Unticked {
                    text: standing.steps.get(&d.step).cloned().unwrap_or_default(),
                })
            }
            Op::StepText { d, .. } => {
                let was = standing.steps.get(&d.step).cloned().unwrap_or_default();
                if was != d.text {
                    write(Chapter::Reworded {
                        from: was,
                        to: d.text.clone(),
                    });
                    standing.steps.insert(d.step, d.text.clone());
                }
            }
            Op::StepRemove { d, .. } => {
                let text = standing.steps.remove(&d.step).unwrap_or_default();
                write(Chapter::Unplanned { text });
            }
            Op::TaskPaged { d, .. } if before.about.step.is_some() => {
                let step = before.about.step.and_then(|one| world.task()?.step(one));
                let written = !again && matches!(d.change, PageChange::Written);
                if let Some(step) = step.filter(|_| written) {
                    write(Chapter::StepWritten {
                        text: step.text.clone(),
                    });
                }
            }
            Op::TaskPaged { d, .. } => {
                let section = d.section.clone();
                match &d.change {
                    PageChange::Written if again => {}
                    PageChange::Written => write(Chapter::SectionWritten { section }),
                    PageChange::Added => write(Chapter::SectionAdded { section }),
                    PageChange::Removed => write(Chapter::SectionRemoved { section }),
                    PageChange::Renamed { from } => write(Chapter::SectionRenamed {
                        from: from.clone(),
                        to: section,
                    }),
                }
            }
            Op::TaskDone { .. } => write(Chapter::Closed),
            Op::TaskDrop { .. } => write(Chapter::Dropped),
            Op::TaskReopen { .. } => write(Chapter::Reopened),
            Op::TaskReopenAsk { .. } => write(Chapter::ReopenAsked),
            // Reopening answers it too, and its own chapter says so.
            Op::TaskReopenUnask { .. } if standing.closed => write(Chapter::LeftClosed),
            Op::TaskReopenUnask { .. } => {}
            Op::TaskResolve { .. } => {
                if !standing.closed && !(by_assistant && standing.word_by.is_some()) {
                    standing.word_by = Some(event.device.clone());
                }
                worded.into_iter().chain(told).for_each(write);
            }
            Op::TaskUnresolve { .. } => {
                standing.word_by = None;
                worded.into_iter().chain(told).for_each(write);
            }
            Op::TaskOwner { d, .. } => {
                standing.owner = Some(!d.for_person);
                standing.owner_asked = false;
                standing.kept_mine = d.kept_mine && d.for_person;
                if owned == d.for_person {
                    write(match d.for_person {
                        true => Chapter::HandedToPerson,
                        false => Chapter::HandedToAgent,
                    });
                }
            }
            Op::TaskOwnerAsk { .. } if !owned && !standing.owner_asked && !standing.kept_mine => {
                standing.owner_asked = true;
                write(Chapter::OwnerAsked);
            }
            Op::TaskOwnerAsk { .. } => {}
            Op::TaskOwnerUnask { .. } if standing.owner_asked => {
                standing.owner_asked = false;
                standing.kept_mine = !owned;
                if !owned {
                    write(Chapter::KeptMine);
                }
            }
            Op::TaskOwnerUnask { .. } => {}

            _ => told.into_iter().for_each(write),
        }
        // What was taken out is not quoted back from the trail either.
        if let Some(entry) = taken_out
            && let Some(at) = wrote_on.get(&entry)
            && let Some(page) = pages.get_mut(*at)
        {
            page.chapter = Chapter::Wrote {
                body: String::new(),
            };
        }
        if let Some(page) = pages.get_mut(next) {
            page.stage = world.moved(&before);
        }
    }

    if let Some(key) = last {
        keys.resize(pages.len(), key);
    }
    let pages = parts::merged(keys, pages, events, id);
    Story { id, pages }
}

#[path = "story_parts.rs"]
mod parts;

#[path = "story_layered.rs"]
mod layered;

#[cfg(test)]
#[path = "story_test.rs"]
mod tests;

#[cfg(test)]
#[path = "story_trail_test.rs"]
mod trail_tests;

#[cfg(test)]
#[path = "story_correction_test.rs"]
mod correction_tests;
