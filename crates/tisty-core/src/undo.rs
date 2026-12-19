use crate::{
    event::{Body, Event, LogEdit, Op, Resolve, StepAdd, StepRef, StepText, TaskMove, TaskPatch},
    model::Status,
    state::State,
};

/// What puts an event back, in the order it has to be applied. Some of them take more than one
/// operation: reopening a task clears more than its status, and one op cannot say all of it.
pub fn inverse(event: &Event, before: &State) -> Option<Vec<Op>> {
    // A page's trail is told, not undone: its words go back with the page, never through the log.
    if matches!(event.op, Op::TaskPaged { .. }) {
        return Some(Vec::new());
    }
    let one = undoing(event, before)?;
    let mut back = vec![one];
    if let Op::TaskUpdate { id, d } = &event.op
        && matches!(d.repeat, Some(Some(_)))
    {
        back.extend(parts_hung_again(before, *id));
    }
    if let Op::TaskReopen { id } = &event.op
        && before.tasks.get(id).is_some_and(|was| was.hidden)
    {
        back.push(Op::TaskHide { id: *id });
    }
    if let Op::TaskOwner { id, .. } | Op::TaskOwnerUnask { id } = &event.op
        && let Some(asked) = before
            .tasks
            .get(id)
            .and_then(|was| was.owner_asked.as_ref())
    {
        back.push(Op::TaskOwnerAsk {
            id: *id,
            d: Resolve::new(asked.entry)
                .said_by(asked.at, asked.by.clone())
                .through(asked.via.clone()),
        });
    }
    if let Op::TaskReopen { id } = &event.op
        && let Some(asked) = before
            .tasks
            .get(id)
            .and_then(|was| was.reopen_asked.as_ref())
    {
        back.push(asked_again(*id, asked));
    }
    // A tick or a reword clears the assistant's word on a step, so taking it back gives the word back.
    let marked = match &event.op {
        Op::StepDone { id, d } | Op::StepRemove { id, d } => Some((*id, d.step)),
        Op::StepText { id, d } => Some((*id, d.step)),
        Op::StepDrop { id, d } => Some((*id, d.step)),
        _ => None,
    };
    if let Some((id, step)) = marked
        && before
            .tasks
            .get(&id)
            .and_then(|task| task.step(step))
            .is_some_and(|one| one.said)
    {
        back.push(Op::StepSaid {
            id,
            d: StepRef { step },
        });
    }
    // A tick or a removal takes a drop with it, so taking it back sets the step aside again.
    let set_aside = match &event.op {
        Op::StepDone { id, d } | Op::StepRemove { id, d } => Some((*id, d.step)),
        _ => None,
    };
    if let Some((id, step)) = set_aside
        && let Some(was) = before
            .tasks
            .get(&id)
            .and_then(|task| task.step(step))
            .and_then(|one| one.dropped.as_ref())
    {
        back.push(layered::dropped_again(id, step, was));
    }
    if let Op::DocArchive { id } = &event.op
        && !before.assistants.contains(&event.device)
        && let Some(said) = before.docs.get(id).and_then(|one| one.flagged.clone())
    {
        back.push(Op::DocFlag {
            id: *id,
            d: crate::event::Flag::new(said.body)
                .said_by(said.at, said.by)
                .through(said.via)
                .because(said.reason, said.instead),
        });
    }
    Some(back)
}

/// A run of operations taken back as one step, the last first; nothing when one cannot be.
pub fn inverse_all(before: &State, ops: &[Op]) -> Option<Vec<Op>> {
    let mut now = before.clone();
    let mut back = Vec::with_capacity(ops.len());
    let at = jiff::Timestamp::now();
    for op in ops {
        let event = Event::new(crate::event::DeviceId("undoing".into()), at, op.clone());
        back.push(inverse(&event, &now)?);
        now.apply(&event);
    }
    Some(back.into_iter().rev().flatten().collect())
}

pub fn unhung(events: &[Event], now: &State, id: crate::model::DocId) -> crate::event::Filed {
    let hung = |op: &Op| {
        matches!(op, Op::DocMove { id: which, d }
            if which == &id && matches!(d.page_of, Some(Some(_))))
    };
    if let Some(at) = events.iter().rposition(|one| hung(&one.op))
        && let Some(Op::DocMove { d, .. }) = undoing(&events[at], &State::replay(&events[..at]))
        && matches!(d.page_of, Some(None))
        && d.folder
            .is_some_and(|home| home.is_none_or(|home| now.folders.contains_key(&home)))
    {
        return d;
    }

    let here = now.docs.get(&id);
    let folder = match here.and_then(|one| one.page_of) {
        Some(up) => now.docs.get(&up).and_then(|one| one.folder),
        None => here.and_then(|one| one.folder),
    };
    crate::event::Filed {
        folder: Some(folder),
        page_of: Some(None),
        order: Some(crate::order::last_of(
            now.docs
                .values()
                .filter(|one| one.id != id && one.page_of.is_none() && one.folder == folder)
                .map(|one| one.order.as_str()),
        )),
    }
}

/// A repeat lets a whole and its parts go apart in replay, and taking it back hangs them again.
fn parts_hung_again(before: &State, id: crate::model::TaskId) -> Vec<Op> {
    let hung = |part: crate::model::TaskId, whole: crate::model::TaskId| Op::TaskMove {
        id: part,
        d: TaskMove {
            part_of: Some(Some(whole)),
            ..Default::default()
        },
    };
    let mut ops: Vec<Op> = before.parts_of(id).map(|part| hung(part.id, id)).collect();
    if let Some(whole) = before.tasks.get(&id).and_then(|task| task.part_of) {
        ops.push(hung(id, whole));
    }
    ops
}

// Back among the languages it was in before, or on its own again.
fn untongued(id: crate::model::DocId, before: &State) -> Option<Op> {
    Some(Op::DocTongue {
        id,
        d: crate::event::Tongue {
            of: before.docs.get(&id)?.translation_of,
        },
    })
}

fn resolved_again(id: crate::TaskId, was: &crate::model::Resolved) -> Op {
    Op::TaskResolve {
        id,
        d: Resolve::new(was.entry)
            .said_by(was.at, was.by.clone())
            .through(was.via.clone())
            .dropping(was.drop)
            .landing(was.branch.clone(), was.pr.clone()),
    }
}

fn asked_again(id: crate::TaskId, was: &crate::model::Resolved) -> Op {
    Op::TaskReopenAsk {
        id,
        d: Resolve::new(was.entry)
            .said_by(was.at, was.by.clone())
            .through(was.via.clone()),
    }
}

fn asking_undone(op: &Op, id: crate::TaskId, before: &State) -> Option<Op> {
    let was = before.tasks.get(&id)?.reopen_asked.as_ref();
    match (op, was) {
        (Op::TaskReopenAsk { .. }, None) => Some(Op::TaskReopenUnask { id }),
        (Op::TaskReopenUnask { .. }, Some(was)) => Some(asked_again(id, was)),
        _ => None,
    }
}

fn owner_again(id: crate::TaskId, before: &State) -> Option<Op> {
    let was = before.tasks.get(&id)?;
    let for_person = !before.agents_own(was);
    let mut d = crate::event::Handing::to(for_person);
    d.kept_mine = was.kept_mine;
    if let Some(handed) = &was.handed {
        d.entry = handed.entry;
        d.at = Some(handed.at);
        d.by = Some(handed.by.clone());
        d.via = handed.via.clone();
    }
    Some(Op::TaskOwner { id, d })
}

fn patch_undone(id: crate::TaskId, d: &TaskPatch, before: &State) -> Option<Op> {
    let task = before.tasks.get(&id)?;
    Some(Op::TaskUpdate {
        id,
        d: TaskPatch {
            title: d.title.as_ref().map(|_| task.title.clone()),
            read_as: d.read_as.as_ref().map(|_| task.read_as),
            open_to_agents: d.open_to_agents.map(|_| task.open_to_agents),
            date: d.date.as_ref().map(|_| task.date.clone()),
            deadline: d.deadline.as_ref().map(|_| task.deadline.clone()),
            priority: d.priority.map(|_| task.priority),
            tags: d.tags.as_ref().map(|_| task.tags.clone()),
            reminders: d.reminders.as_ref().map(|_| task.reminders.clone()),
            repeat: d.repeat.as_ref().map(|_| task.repeat),
        },
    })
}

fn owner_undone(op: &Op, before: &State) -> Option<Op> {
    match op {
        Op::TaskOwner { id, .. } | Op::TaskOwnerUnask { id } => owner_again(*id, before),
        Op::TaskOwnerAsk { id, .. } => match before.tasks.get(id)?.owner_asked {
            Some(_) => None,
            None => owner_again(*id, before),
        },
        _ => None,
    }
}

fn undoing(event: &Event, before: &State) -> Option<Op> {
    match &event.op {
        Op::TaskAdd { id, .. } => Some(Op::TaskDelete { id: *id }),

        Op::TaskDone { id, .. } | Op::TaskDrop { id } => {
            let was = before.tasks.get(id)?;
            match was.status {
                Status::Open => Some(Op::TaskReopen { id: *id }),
                Status::Done => Some(Op::TaskDone {
                    id: *id,
                    filled: was.filled,
                }),
                Status::Dropped => Some(Op::TaskDrop { id: *id }),
            }
        }
        Op::TaskHide { id } => (!before.tasks.get(id)?.hidden).then_some(Op::TaskShow { id: *id }),
        Op::TaskShow { id } => before
            .tasks
            .get(id)?
            .hidden
            .then_some(Op::TaskHide { id: *id }),
        Op::TaskReopen { id } => {
            let was = before.tasks.get(id)?;
            match was.status {
                Status::Done => Some(Op::TaskDone {
                    id: *id,
                    filled: was.filled,
                }),
                Status::Dropped => Some(Op::TaskDrop { id: *id }),
                Status::Open => None,
            }
        }

        Op::TaskUpdate { id, d } => patch_undone(*id, d, before),

        Op::TaskMove { id, d } => {
            let task = before.tasks.get(id)?;
            Some(Op::TaskMove {
                id: *id,
                d: TaskMove {
                    list: d.list.as_ref().map(|_| task.list),
                    order: d.order.as_ref().map(|_| task.order.clone()),
                    part_of: d.part_of.as_ref().map(|_| task.part_of),
                },
            })
        }

        Op::TaskDescribe { id, .. } => Some(Op::TaskDescribe {
            id: *id,
            d: Body {
                body: before.tasks.get(id)?.description.clone(),
            },
        }),

        Op::TaskLog { id, d } => Some(Op::TaskLogEdit {
            id: *id,
            d: LogEdit {
                entry: d.entry,
                body: String::new(),
            },
        }),
        Op::TaskResolve { id, .. } => match &before.tasks.get(id)?.resolved {
            Some(was) => Some(resolved_again(*id, was)),
            None => Some(Op::TaskUnresolve { id: *id }),
        },
        Op::TaskUnresolve { id } => Some(resolved_again(
            *id,
            before.tasks.get(id)?.resolved.as_ref()?,
        )),
        Op::TaskReopenAsk { id, .. } | Op::TaskReopenUnask { id } => {
            asking_undone(&event.op, *id, before)
        }
        Op::TaskOwner { .. } | Op::TaskOwnerAsk { .. } | Op::TaskOwnerUnask { .. } => {
            owner_undone(&event.op, before)
        }
        Op::TaskLogEdit { id, d } => Some(Op::TaskLogEdit {
            id: *id,
            d: LogEdit {
                entry: d.entry,
                body: before.tasks.get(id)?.entry(d.entry)?.body.clone(),
            },
        }),

        Op::StepAdd { id, d } => Some(Op::StepRemove {
            id: *id,
            d: StepRef { step: d.step },
        }),
        Op::StepDone { id, d } => Some(Op::StepUndone {
            id: *id,
            d: StepRef { step: d.step },
        }),
        Op::StepUndone { id, d } => {
            let was = before.tasks.get(id).and_then(|task| task.step(d.step));
            let step = StepRef { step: d.step };
            Some(match was.map(|one| (one.done, one.said)) {
                Some((false, true)) => Op::StepSaid { id: *id, d: step },
                Some((false, false)) => Op::StepUndone { id: *id, d: step },
                _ => Op::StepDone { id: *id, d: step },
            })
        }
        Op::StepSaid { id, d } | Op::StepUnsaid { id, d } => {
            let step = StepRef { step: d.step };
            Some(match before.tasks.get(id)?.step(d.step)?.said {
                true => Op::StepSaid { id: *id, d: step },
                false => Op::StepUnsaid { id: *id, d: step },
            })
        }
        Op::StepText { id, d } => Some(Op::StepText {
            id: *id,
            d: StepText {
                step: d.step,
                text: before.tasks.get(id)?.step(d.step)?.text.clone(),
            },
        }),
        Op::StepRemove { id, d } => {
            let step = before.tasks.get(id)?.step(d.step)?;
            Some(Op::StepAdd {
                id: *id,
                d: StepAdd {
                    step: step.id,
                    text: step.text.clone(),
                    order: step.order.clone(),
                },
            })
        }
        Op::StepDrop { .. }
        | Op::StepUndrop { .. }
        | Op::TaskRecord { .. }
        | Op::RecordStage { .. }
        | Op::TaskMark { .. } => layered::undoing(event, before),
        Op::StepReorder { id, d } => Some(Op::StepReorder {
            id: *id,
            d: crate::event::StepReorder {
                step: d.step,
                order: before.tasks.get(id)?.step(d.step)?.order.clone(),
            },
        }),

        Op::ListArchive { id } => {
            (!before.lists.get(id)?.archived).then_some(Op::ListUnarchive { id: *id })
        }
        Op::ListUnarchive { id } => before
            .lists
            .get(id)?
            .archived
            .then_some(Op::ListArchive { id: *id }),
        Op::ListRename { id, .. } => Some(Op::ListRename {
            id: *id,
            d: crate::event::Name {
                name: before.lists.get(id)?.name.clone(),
            },
        }),

        Op::ListLook { id, d } => {
            let was = before.lists.get(id)?;
            Some(Op::ListLook {
                id: *id,
                d: crate::event::Look {
                    icon: d.icon.as_ref().map(|_| was.icon.clone()),
                    color: d.color.as_ref().map(|_| was.color.clone()),
                },
            })
        }

        Op::ListAdd { id, .. } => Some(Op::ListDelete { id: *id }),

        Op::FolderAdd { id, .. } => Some(Op::FolderDelete { id: *id }),
        Op::FolderRename { id, .. } => Some(Op::FolderRename {
            id: *id,
            d: crate::event::Name {
                name: before.folders.get(id)?.name.clone(),
            },
        }),
        Op::FolderLook { id, d } => {
            let was = before.folders.get(id)?;
            Some(Op::FolderLook {
                id: *id,
                d: crate::event::Look {
                    icon: d.icon.as_ref().map(|_| was.icon.clone()),
                    color: None,
                },
            })
        }
        Op::FolderMove { id, .. } => {
            let was = before.folders.get(id)?;
            Some(Op::FolderMove {
                id: *id,
                d: crate::event::Filed {
                    folder: Some(was.parent),
                    page_of: None,
                    order: Some(was.order.clone()),
                },
            })
        }
        Op::DocAdd { id, .. } => Some(Op::DocDelete { id: *id }),
        Op::DocMove { id, d } => {
            let was = before.docs.get(id)?;
            Some(Op::DocMove {
                id: *id,
                d: crate::event::Filed {
                    // Hanging it took the folder of what it hangs from, so unhanging hands it back.
                    folder: (d.folder.is_some() || d.page_of.is_some()).then_some(was.folder),
                    page_of: d.page_of.map(|_| was.page_of),
                    order: Some(was.order.clone()),
                },
            })
        }

        Op::DocTongue { id, .. } => untongued(*id, before),
        Op::DocSigned { .. }
        | Op::DiaryAgents { .. }
        | Op::DocPolicy { .. }
        | Op::DocAsk { .. }
        | Op::RelayPass { .. }
        | Op::RelayShow { .. }
        | Op::AgentDraft { .. }
        | Op::DocGist { .. } => None,
        Op::DocArchive { id } => Some(Op::DocUnarchive { id: *id }),
        Op::DocUnarchive { id } => Some(Op::DocArchive { id: *id }),
        Op::DocTrash { id, .. } => Some(Op::DocRestore { id: *id }),
        Op::DocRestore { id } => Some(Op::DocTrash {
            id: *id,
            with: before.trash.get(id).and_then(|one| one.with),
        }),
        Op::FolderArchive { id } => Some(Op::FolderUnarchive { id: *id }),
        Op::FolderUnarchive { id } => Some(Op::FolderArchive { id: *id }),
        Op::FolderDelete { .. }
        | Op::DocDelete { .. }
        | Op::DocPurge { .. }
        | Op::FolderGuard { .. }
        | Op::DocProposal { .. } => None,

        Op::DocLock { .. }
        | Op::DocUnlock { .. }
        | Op::DocSaid { .. }
        | Op::DocFlag { .. }
        | Op::DocUnflag { .. }
        | Op::IdeaFlag { .. }
        | Op::IdeaUnflag { .. }
        | Op::DocCompacted { .. }
        | Op::DocUncompacted { .. } => None,

        Op::TaskDelete { .. } | Op::ListDelete { .. } => None,

        Op::DeviceJoin { .. }
        | Op::DeviceHost { .. }
        | Op::DeviceKey { .. }
        | Op::DeviceRotate { .. }
        | Op::DeviceNamed { .. }
        | Op::DeviceRelease { .. }
        | Op::CloudSealed { .. }
        | Op::DeviceRemove { .. }
        | Op::Signed { .. }
        | Op::SharingKept { .. }
        | Op::SharingForgotten { .. }
        | Op::AttachKept { .. }
        | Op::AttachLetGo { .. }
        | Op::AttachRetire { .. }
        | Op::StoresJoined { .. }
        | Op::ShareKey { .. }
        | Op::ShareRoot { .. }
        | Op::ShareCertified { .. }
        | Op::ShareRevoked { .. }
        | Op::TaskPaged { .. } => None,
    }
}

#[path = "undo_layered.rs"]
mod layered;

#[cfg(test)]
#[path = "undo_test.rs"]
mod tests;

#[cfg(test)]
#[path = "undo_dropping.rs"]
mod dropping;

#[cfg(test)]
#[path = "undo_hanging.rs"]
mod hanging;

#[cfg(test)]
#[path = "undo_closing.rs"]
mod closing;
