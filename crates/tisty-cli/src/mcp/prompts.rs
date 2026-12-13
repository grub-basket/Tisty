use serde_json::{Value, json};
use tisty_core::Paths;

use super::looking::named_task;
use super::recipes;
use super::resuming::{last_task, left_off, own_events_newest_first};
use super::{TOOLS_STAY_FRESH, admitted, doc_named};

const SAID_AT_MOST: usize = 2_000;

struct Prompt {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    takes: &'static str,
    takes_what: &'static str,
    asks: fn(&Paths, Option<&str>) -> String,
}

const PROMPTS: [Prompt; 9] = [
    Prompt {
        name: "pick_up",
        title: "Pick up where I left off",
        description: "What moved since last time, then the open task last worked on and its \
                      latest notes.",
        takes: "task",
        takes_what: "A word from the task to pick up; left out, the one last worked on",
        asks: picking_up,
    },
    Prompt {
        name: "leave_off",
        title: "Leave this where I can pick it up",
        description: "Tick what is finished and leave its state — done, left, decisions in \
                      force — so the next session starts from there.",
        takes: "task",
        takes_what: "A word from the task to leave; left out, the one we are on",
        asks: leaving_off,
    },
    Prompt {
        name: "plan_task",
        title: "Plan this work as a task with steps",
        description: "One task with its steps in its list, once no task already covers it.",
        takes: "work",
        takes_what: "What is to be done; left out, what we have been talking about",
        asks: planning,
    },
    Prompt {
        name: "solved_before",
        title: "How did we solve this before?",
        description: "Search the archive of finished tasks and the documents before trying \
                      anything new.",
        takes: "problem",
        takes_what: "A word for the problem; left out, the one we are on",
        asks: looking_back,
    },
    Prompt {
        name: "keep_decision",
        title: "Keep this decision in its document",
        description: "Write the decision just made into the one document on its subject, in \
                      place.",
        takes: "subject",
        takes_what: "What the decision is about; left out, plain from the conversation",
        asks: keeping,
    },
    Prompt {
        name: "brainstorm",
        title: "Brainstorm ideas with me",
        description: "Think up short ideas on a subject together, and jot the ones I keep on the \
                      Ideas sheet.",
        takes: "subject",
        takes_what: "What the ideas are about; left out, what we have been talking about",
        asks: brainstorming,
    },
    Prompt {
        name: "sort_ideas",
        title: "Sort out my Ideas",
        description: "Group the ideas waiting on the Ideas sheet and propose which become tasks, \
                      which go into documents and which are marked as old.",
        takes: "subject",
        takes_what: "A word for the ideas to sort; left out, all of them",
        asks: sorting_ideas,
    },
    Prompt {
        name: "tidy",
        title: "Go over what Tisty keeps and propose fixes",
        description: "Find stale agent notes, links that lead nowhere and cards out of date, \
                      propose the fixes, and make only those I agree to; nothing is deleted.",
        takes: "subject",
        takes_what: TIDY_TAKES,
        asks: tidying,
    },
    Prompt {
        name: "consolidate",
        title: "Put one document back in order",
        description: "Diagnose one document that grew by sessions, wait for my word, then fold \
                      it into a shape I can read in a minute; nothing is deleted.",
        takes: "document",
        takes_what: "The document to put in order; left out, ask me which",
        asks: consolidating,
    },
];

const TIDY_TAKES: &str =
    "A folder, a list or a subject to go over; left out, all of it, a folder or list at a time";

const ME: &str = "«The person» below is me.";

pub(super) fn listed() -> Value {
    let prompts: Vec<Value> = PROMPTS
        .iter()
        .map(|one| {
            json!({
                "name": one.name,
                "title": one.title,
                "description": one.description,
                "arguments": [{ "name": one.takes, "description": one.takes_what }],
            })
        })
        .collect();
    json!({
        "resultType": "complete",
        "prompts": prompts,
        "ttlMs": TOOLS_STAY_FRESH,
        "cacheScope": "public",
    })
}

pub(super) fn got(paths: &Paths, params: &Value) -> Result<Value, (i32, String)> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let Some(prompt) = PROMPTS.iter().find(|one| one.name == name) else {
        let all: Vec<&str> = PROMPTS.iter().map(|one| one.name).collect();
        return Err((
            -32602,
            format!("unknown prompt: {name:?}. These exist: {}.", all.join(", ")),
        ));
    };
    let said = argument(prompt, params)?;
    Ok(json!({
        "resultType": "complete",
        "description": prompt.description,
        "messages": [{
            "role": "user",
            "content": { "type": "text", "text": (prompt.asks)(paths, said.as_deref()) },
        }],
    }))
}

fn argument(prompt: &Prompt, params: &Value) -> Result<Option<String>, (i32, String)> {
    let given = match params.get("arguments") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(given)) => given,
        Some(_) => {
            return Err((-32602, "`arguments` is an object of texts.".into()));
        }
    };
    if let Some(other) = given.keys().find(|key| *key != prompt.takes) {
        return Err((
            -32602,
            format!(
                "{} takes only `{}`, not `{other}`.",
                prompt.name, prompt.takes
            ),
        ));
    }
    let said = match given.get(prompt.takes) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(said)) => said.trim(),
        Some(_) => return Err((-32602, format!("`{}` is a text.", prompt.takes))),
    };
    if said.chars().count() > SAID_AT_MOST {
        return Err((
            -32602,
            format!(
                "`{}` is longer than {SAID_AT_MOST} characters. Shorten it.",
                prompt.takes
            ),
        ));
    }
    if said
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err((
            -32602,
            format!(
                "`{}` carries control characters. Send plain text.",
                prompt.takes
            ),
        ));
    }
    Ok((!said.is_empty()).then(|| said.to_string()))
}

fn picking_up(paths: &Paths, said: Option<&str>) -> String {
    let which = match said {
        Some(said) => format!(
            "the open task about {} — ask `workspace_search` for it, and ask me if several fit",
            quoted(said)
        ),
        None => match last_worked_on(paths) {
            Some(task) => format!("{task}, the open task last worked on here"),
            None => "the open task we were on — ask `workspace_search` for it, and ask me if you \
                     cannot tell"
                .to_string(),
        },
    };
    format!(
        "Pick up where I left off in Tisty. The task is {which}. Tell me what moved and where it \
         stands, from its steps, its page and its latest notes, and change nothing yet. \
         {ME}\n\n{}",
        recipes::CATCH_UP
    )
}

fn leaving_off(paths: &Paths, said: Option<&str>) -> String {
    let which = match said {
        Some(said) => format!(
            "the open task about {} — ask `workspace_search` for it, and ask me if several fit —",
            quoted(said)
        ),
        None => match last_worked_on(paths) {
            Some(task) => format!("the task we have been on, {task} unless it was another,"),
            None => "the task we have been on".to_string(),
        },
    };
    format!(
        "In Tisty, leave {which} where the next session can pick it up. {ME}\n\n{}",
        recipes::named("handoff").expect("the handoff skill ships with Tisty")
    )
}

fn quoted(said: &str) -> String {
    format!("«{said}» (or all I typed after the command, if a client cut it at a space)")
}

fn last_worked_on(paths: &Paths) -> Option<String> {
    let (state, agent) = admitted(paths).ok()??;
    let left = left_off(paths, &state, own_events_newest_first(paths, &agent), 1);
    last_task(&state, &left).map(|task| named_task(&state, task))
}

fn planning(_: &Paths, said: Option<&str>) -> String {
    let work = match said {
        Some(said) => format!("{}, with what we have said about it,", quoted(said)),
        None => "the work we have been talking about".to_string(),
    };
    format!(
        "Plan {work} as one task in Tisty. {ME}\n\n{}",
        recipes::PLAN
    )
}

fn looking_back(_: &Paths, said: Option<&str>) -> String {
    let problem = match said {
        Some(said) => quoted(said),
        None => "the problem we are on".to_string(),
    };
    format!(
        "How did we solve {problem} before? Search Tisty before trying anything: \
         `workspace_search` reaches the archive, where every finished task is kept whole, and the \
         documents on the subject. Call `workspace_read` on the closest tasks: the index says how \
         each ended, and a step's notes come by its `ref` when that step is the answer. Call \
         `workspace_read` (`view: \"card\"`) for each document that covers it. Tell me what was done, when, and where it is written, by title \
         and list or folder. If nothing turns up, say so plainly rather than guessing."
    )
}

fn keeping(_: &Paths, said: Option<&str>) -> String {
    let about = match said {
        Some(said) => format!("the one document about {}", quoted(said)),
        None => "the one document on its subject".to_string(),
    };
    format!(
        "Keep the decision we just made in Tisty, in {about}. Call `workspace_help` \
         (`kind: \"rules\"`, `topic: \"documents/living\"`) first. Ask `workspace_search` for that \
         document and `workspace_read` (`view: \"card\"`) for its card, then write the decision \
         with `doc_edit` (`mode: \"patch\"`) in the passage it belongs to, dated and with its \
         reason; a decision it replaces is struck through with the day it fell, never erased nor \
         left unstruck, and the new one says which it replaces. If no document covers the subject, \
         ask me which folder it belongs in before `doc_create`. Tell me the document's title and \
         folder."
    )
}

fn sheet_named(paths: &Paths) -> String {
    admitted(paths)
        .ok()
        .flatten()
        .and_then(|(state, _)| {
            super::ideas::sheet(paths, &state).map(|(kept, _)| doc_named(&state, &kept.file))
        })
        .map_or_else(
            || "the Ideas sheet (`workspace_resume` names it)".to_string(),
            |named| format!("the Ideas sheet, {named}"),
        )
}

fn brainstorming(paths: &Paths, said: Option<&str>) -> String {
    let about = match said {
        Some(said) => format!("about {}", quoted(said)),
        None => "about what we have been talking about".to_string(),
    };
    format!(
        "Brainstorm with me in Tisty {about}. Call `workspace_help` (`kind: \"rules\"`, \
         `topic: \"ideas\"`) first. Offer ideas a few words long, 140 characters at most, \
         numbered so I can pick, and say which ones are already on {} or already a task or a \
         document (`workspace_search`). Jot nothing until I say which to keep; then call \
         `doc_edit` (`mode: \"append\"`) on the Ideas sheet, one per item of a list, and tell me \
         how many went on.",
        sheet_named(paths)
    )
}

fn sorting_ideas(paths: &Paths, said: Option<&str>) -> String {
    let which = match said {
        Some(said) => format!("the ideas about {}", quoted(said)),
        None => "every idea".to_string(),
    };
    format!(
        "Help me sort out my ideas in Tisty. Call `workspace_help` (`kind: \"rules\"`, \
         `topic: \"ideas\"`) first, then call `workspace_read` on {}, and look at {which} on it. \
         Tell me in a few lines, by their words and never by id, which belong together and why, \
         which would become a task and in which list, which belong in a document and which one \
         (`workspace_search` finds it), and which are done, old or repeated. Change nothing until \
         I say which. Then do only what I agreed to, as the ideas rules say: `task_create` with \
         the idea as `source`, the idea itself with `doc_edit` (`mode: \"append\"`), or a mark \
         with `doc_annotate` (`action: \"flag\"`). Tell me at the end what went where and what \
         waits for me.",
        sheet_named(paths)
    )
}

fn consolidating(_: &Paths, said: Option<&str>) -> String {
    let which = match said {
        Some(said) => format!("on the document {}", quoted(said)),
        None => "on one document; ask me which first, by its title".to_string(),
    };
    format!(
        "Run the `tisty-consolidate` skill {which}. Read it first with `workspace_help` \
         (`kind: \"rules\"`, `topic: \"tisty-consolidate\"`); «the person» in it is me. Follow \
         it: the diagnosis, then my word, then one write."
    )
}

fn tidying(_: &Paths, said: Option<&str>) -> String {
    let what = match said {
        Some(said) => format!("what Tisty keeps on {}", quoted(said)),
        None => "what Tisty keeps: I named nothing, so all of it".to_string(),
    };
    format!("Tidy {what}. {ME}\n\n{}", recipes::TIDY)
}
