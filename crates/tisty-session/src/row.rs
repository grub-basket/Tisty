use std::hash::Hasher;

use tisty_core::Task;
use tisty_core::model::RecordStage::{Discarded, Merged, Solved};

/// A task as a list shows it: only the notes it quotes and the records still open, and a print that moves with the rest.
#[derive(serde::Serialize, Debug, Clone, PartialEq)]
pub struct Row {
    #[serde(flatten)]
    task: Task,
    pub print: String,
}

impl std::ops::Deref for Row {
    type Target = Task;

    fn deref(&self) -> &Task {
        &self.task
    }
}

impl Row {
    pub fn of(task: &Task) -> Self {
        Self {
            task: light(task),
            print: print_of(task),
        }
    }

    pub fn into_task(self) -> Task {
        self.task
    }
}

pub fn print_of(task: &Task) -> String {
    let mut fed = Fed(std::collections::hash_map::DefaultHasher::new());
    let _ = serde_json::to_writer(&mut fed, task);
    format!("{:016x}", fed.0.finish())
}

struct Fed(std::collections::hash_map::DefaultHasher);

impl std::io::Write for Fed {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// Every field named, so one added to the task cannot reach the list without a choice made here.
fn light(task: &Task) -> Task {
    let Task {
        id,
        title,
        status,
        priority,
        order,
        description: _,
        log,
        steps,
        date,
        deadline,
        list,
        tags,
        reminders,
        repeat,
        after,
        part_of,
        hidden,
        created_by,
        resolved,
        reopen_asked,
        left_closed,
        dropped_by,
        source,
        closed_in,
        filled,
        grown_at,
        completed_at,
        read_as,
        open_to_agents,
        for_person,
        owner,
        handed,
        owner_asked,
        kept_mine,
        others_wrote,
        created_via,
        stated_at,
        stated_by,
        steps_moved_at,
        records,
        marks: _,
        layered,
        volume,
    } = task;
    let quoted = [
        resolved.as_ref().map(|one| one.entry),
        reopen_asked.as_ref().map(|one| one.entry),
        owner_asked.as_ref().map(|one| one.entry),
        handed.as_ref().and_then(|one| one.entry),
    ];
    Task {
        id: *id,
        title: title.clone(),
        status: *status,
        priority: *priority,
        order: order.clone(),
        description: None,
        log: log
            .iter()
            .filter(|entry| quoted.contains(&Some(entry.id)))
            .cloned()
            .collect(),
        steps: steps.clone(),
        date: date.clone(),
        deadline: deadline.clone(),
        list: *list,
        tags: tags.clone(),
        reminders: reminders.clone(),
        repeat: *repeat,
        after: *after,
        part_of: *part_of,
        hidden: *hidden,
        created_by: created_by.clone(),
        resolved: resolved.clone(),
        reopen_asked: reopen_asked.clone(),
        left_closed: *left_closed,
        dropped_by: *dropped_by,
        source: source.clone(),
        closed_in: closed_in.clone(),
        filled: *filled,
        grown_at: *grown_at,
        completed_at: *completed_at,
        read_as: *read_as,
        open_to_agents: *open_to_agents,
        for_person: *for_person,
        owner: *owner,
        handed: handed.clone(),
        owner_asked: owner_asked.clone(),
        kept_mine: *kept_mine,
        others_wrote: *others_wrote,
        created_via: created_via.clone(),
        stated_at: *stated_at,
        stated_by: stated_by.clone(),
        steps_moved_at: *steps_moved_at,
        records: records
            .iter()
            .filter(|one| !matches!(one.stage, Merged | Solved | Discarded))
            .cloned()
            .collect(),
        marks: Default::default(),
        layered: *layered,
        volume: *volume,
    }
}

#[cfg(test)]
#[path = "row_test.rs"]
mod tests;
