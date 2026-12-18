use std::path::Path;

use tisty_core::Paths;
use tisty_core::api::mcp::local_git::{BASES, ran};
use tisty_core::model::{RecordKind, Task, TaskId};

use super::call::{self, Call};

const RESOLVES: &str = "task_resolve";
const MAIN_LINES: [&str; 2] = ["main", "master"];

/// After a done, the branch this session works on with no record of it on the task: said, never held.
pub fn after(paths: &Paths, tool: &str, raw: &[u8]) -> Option<String> {
    if tool != RESOLVES || call::refused(raw) {
        return None;
    }
    let call = Call::read(raw);
    // A done that names its branch or pull request is advised by the server alone.
    if call.outcome() != Some("done") || call.names_where_it_landed() {
        return None;
    }
    let named = call.task()?.trim();
    let cwd = Path::new(call.cwd().trim());
    if !cwd.is_dir() {
        return None;
    }
    let branch = branch_of(cwd).filter(|one| !MAIN_LINES.contains(&one.as_str()))?;
    let off_main = off_main(cwd).filter(|n| *n > 0)?;
    let state = tisty_core::cache::project(&paths.store(), paths.cache()).ok()?;
    // The server takes a task's title as its id when one open task carries it; the hook reads it the same.
    let id: TaskId = named
        .parse()
        .ok()
        .or_else(|| crate::mcp::open_task_titled(&state, named))?;
    let task = state.tasks.get(&id)?;
    let mother = task.part_of.and_then(|whole| state.tasks.get(&whole));
    let recorded = std::iter::once(task)
        .chain(mother)
        .chain(state.parts_of(id))
        .any(has_branch_or_pr);
    (!recorded).then(|| {
        format!(
            "You work on the branch `{branch}`, {off_main} commit(s) not on main as of the last \
             fetch, and {:?} records no branch or pull request. If its work is there, `task_note` \
             with `record` (`kind: \"pr\"`, `stage: \"open\"`, `branch`, `repo`) puts it there.",
            task.title
        )
    })
}

fn branch_of(cwd: &Path) -> Option<String> {
    let said = ran(cwd, &["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    let branch = said.said.trim();
    (said.fine() && !branch.is_empty()).then(|| branch.to_string())
}

fn off_main(cwd: &Path) -> Option<u64> {
    BASES.iter().find_map(|base| {
        let range = format!("{base}..HEAD");
        let said = ran(cwd, &["rev-list", "--count", &range])?;
        said.fine().then(|| said.said.trim().parse().ok()).flatten()
    })
}

fn has_branch_or_pr(task: &Task) -> bool {
    task.records.iter().any(|one| one.kind == RecordKind::Pr)
}

#[cfg(test)]
#[path = "unrecorded_test.rs"]
mod tests;
