use tisty_core::model::{Step, Task};

use super::Refused;

const STEPS_NAMED_AT_MOST: usize = 12;

/// Steps written alike are a repeated line: naming one reaches the next that `fits`.
pub(super) fn steps_named<'a>(
    task: &'a Task,
    wanted: &[String],
    doing: &str,
    fits: impl Fn(&Step) -> bool,
) -> Result<Vec<&'a Step>, Refused> {
    let mut chosen: Vec<&Step> = Vec::new();
    let refs = super::layer_refs::Refs::of(task);
    for one in wanted {
        if let Some(step) = refs.step(task, one) {
            if !chosen.iter().any(|had| had.id == step.id) {
                chosen.push(step);
            }
            continue;
        }
        let sought = tisty_core::text::folded(one.trim());
        let alike: Vec<&Step> = task
            .steps
            .iter()
            .filter(|step| tisty_core::text::folded(step.text.trim()) == sought)
            .collect();
        let Some(step) = alike
            .iter()
            .find(|step| fits(step) && !chosen.iter().any(|had| had.id == step.id))
            .or_else(|| alike.first())
            .copied()
        else {
            return Err(Refused::Tool(format!(
                "no step of {:?} reads {one:?}; nothing was {doing}. {}",
                task.title,
                could_be(task, doing, &fits)
            )));
        };
        if !chosen.iter().any(|had| had.id == step.id) {
            chosen.push(step);
        }
    }
    Ok(chosen)
}

/// A note lands on one step: by its `ref`, or by its words on the open copy of a repeated line.
pub(super) fn step_noted<'a>(task: &'a Task, one: &str) -> Result<&'a Step, Refused> {
    if let Some(step) = super::layer_refs::Refs::of(task).step(task, one) {
        return Ok(step);
    }
    match super::layer_refs::open_alike(task, one) {
        Ok(Some(step)) => Ok(step),
        Ok(None) => steps_named(task, &[one.to_string()], "noted on", |_| true).map(|all| all[0]),
        Err(why) => Err(Refused::Tool(format!("{why} Nothing was noted."))),
    }
}

fn could_be(task: &Task, doing: &str, fits: impl Fn(&Step) -> bool) -> String {
    let all: Vec<String> = task
        .steps
        .iter()
        .filter(|step| fits(step))
        .map(|step| format!("{:?}", step.text))
        .collect();
    match all.len() {
        0 => format!("None of its steps could be {doing}."),
        many if many <= STEPS_NAMED_AT_MOST => {
            format!("These could be {doing}: {}.", all.join(", "))
        }
        many => format!(
            "These could be {doing}: {}, and {} more that `workspace_read` shows.",
            all[..STEPS_NAMED_AT_MOST].join(", "),
            many - STEPS_NAMED_AT_MOST
        ),
    }
}
