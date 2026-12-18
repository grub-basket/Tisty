use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::Pen;
use tisty_core::State;
use tisty_core::event::{LogAdd, Op};
use tisty_core::model::TaskId;
use ulid::Ulid;

use super::asked::text;
use super::jsonrpc::told;
use super::mistaken::{a_document, named_document, named_task, no_document_called, not_a_task_id};
use super::{Refused, history, hitch, opened};
use tisty_core::api::documents::docs;
use tisty_core::api::mcp::agent;

enum Beside {
    Task(TaskId),
    Doc(String),
}

fn beside(state: &State, args: &Value) -> Result<Beside, Refused> {
    match (text(args, "task"), text(args, "doc")) {
        (Some(_), Some(_)) => Err(Refused::Tool(
            "attaching takes a `task` or a `doc`, not both: a file is kept in one place.".into(),
        )),
        (None, None) => Err(Refused::Tool(
            "attaching needs the `task` it belongs to, or the `doc` it goes in.".into(),
        )),
        (Some(who), None) => {
            let Ok(id) = who.parse::<TaskId>() else {
                return Err(Refused::Tool(match named_document(state, &who) {
                    Some(kept) if state.of_a_task(kept).is_none() => format!(
                        "{who:?} is {}: send it as `doc` to attach the file there.",
                        a_document(kept)
                    ),
                    _ => not_a_task_id(state, &who),
                }));
            };
            match state.tasks.get(&id).filter(|one| !one.folded()) {
                Some(task) if !task.is_open() => Err(history(task)),
                Some(_) => Ok(Beside::Task(id)),
                None => Err(super::dropped::refused(state, id)
                    .unwrap_or_else(|| Refused::Tool(format!("no task here has the id {who}.")))),
            }
        }
        (None, Some(which)) => {
            let Some(kept) = named_document(state, &which) else {
                return Err(match named_task(state, &which) {
                    Some(task) if !task.is_open() => history(task),
                    Some(task) => Refused::Tool(format!(
                        "{which:?} is the task {:?}: send it as `task` to attach the file to it.",
                        task.title
                    )),
                    None => Refused::Tool(no_document_called(state, &which)),
                });
            };
            super::agents_kept::left_out(state, kept)?;
            super::papers::compacting::awaiting(state, kept)?;
            if state.shut(kept.id) {
                return Err(Refused::Tool(format!(
                    "{which:?} is locked. The person shut it so nothing writes in it — not the \
                     window, not you. Ask them to unlock it if the file truly has to go there."
                )));
            }
            match state.held_away(kept) {
                true => Err(Refused::Tool(format!(
                    "{which:?} is put away, so nothing more goes into it. Keep the file with a \
                     task, or in a document that is still open."
                ))),
                false => Ok(Beside::Doc(which)),
            }
        }
    }
}

fn room(paths: &Paths, which: &str, named: &str) -> Result<(), Refused> {
    let full = || {
        Refused::Tool(format!(
            "{which:?} has no room left for the line that names a file. Keep it with a task, or \
             in a new document."
        ))
    };
    let body = match docs::read(&paths.docs(), which) {
        Ok(body) => body,
        Err(tisty_core::Error::DocumentTooBig { .. }) => return Err(full()),
        Err(other) => return Err(hitch(other)),
    };
    match tisty_core::api::documents::attach::fits(&body, named) {
        Ok(()) => Ok(()),
        Err(tisty_core::api::documents::attach::NoRoom::Full) => Err(full()),
        Err(tisty_core::api::documents::attach::NoRoom::Crowded(held)) => {
            Err(Refused::Tool(format!(
                "{which:?} already carries {held} files, which is as many as a document is read with. \
             Keep this one with a task, or in a document of its own."
            )))
        }
    }
}

pub(super) fn attach(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "path") else {
        return Err(Refused::Tool(
            "attaching needs a `path` to a file on this machine.".into(),
        ));
    };
    let (state, mut store) = opened(paths)?;
    let with = beside(&state, args)?;
    if let Beside::Doc(which) = &with
        && super::ideas::sheet_named(paths, &state, which).is_some()
    {
        return Err(super::ideas::nothing_but_ideas(&state, which));
    }

    let asked = std::path::Path::new(&said);
    if super::papers::nothing_there(asked) {
        return Err(Refused::Tool(format!(
            "there is no file at {said:?}, so nothing was kept. Check the name and the folder: \
             that folder is one an assistant may take files from."
        )));
    }
    let at = &agent::may_attach(asked, paths).map_err(|why| {
        Refused::Tool(match why {
            tisty_core::Error::NotForAnAgent(_) => format!(
                "{said:?} does not hold what its name says it does — a .png whose bytes are not a \
                 PNG, say — so what came back out of Tisty would not open. Any kind of \
                 file is kept; this one is turned away only because its name lies."
            ),
            _ => format!(
                "{said:?} is not somewhere an assistant may take files from. Those are: {}.",
                agent::reachable()
                    .iter()
                    .map(|one| super::papers::plain_path(one))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        })
    })?;
    let named = tisty_core::api::documents::attach::called(at, text(args, "label"));
    if let Beside::Doc(which) = &with {
        room(paths, which, &named)?;
    }
    let config = tisty_core::Config::load_or_init(paths).map_err(hitch)?;
    let limit = config.copies_up_to();
    let kept = tisty_core::api::documents::attach::keep(at, paths.data(), limit).map_err(|e| match e {
        tisty_core::Error::AttachmentTooBig { bytes, .. } => Refused::Tool(format!(
            "that file is {} MB and this machine copies at most {} MB into a task or a document.",
            bytes / 1_000_000,
            limit / 1_000_000,
        )),
        behind @ tisty_core::Error::BehindAPeer { .. } => hitch(behind),
        _ => Refused::Tool(format!("{said:?} could not be read from this machine.")),
    })?;

    match with {
        Beside::Task(id) => {
            let lang = crate::i18n::Lang::detect(config.locale.as_deref());
            let body = tisty_core::api::documents::attach::journalled(
                &kept,
                &named,
                at,
                lang.get("attached-from"),
            );
            let zone = jiff::tz::TimeZone::system();
            store
                .write_one(kept.told(tisty_core::api::documents::attach::Via::Assistant))
                .map_err(hitch)?;
            let note = Ulid::generate();
            store
                .write_one(Op::TaskLog {
                    id,
                    d: LogAdd::new(note, body).in_zone(zone.iana_name().map(str::to_string)),
                })
                .map_err(hitch)?;
            let title = state.tasks[&id].title.clone();
            let answer = told(
                format!("Kept {named:?} with {title:?}."),
                json!({ "id": id.to_string(), "at": kept.at, "label": named, "note": note.to_string() }),
            );
            Ok(asked_what_it_shows(
                answer,
                &kept.at,
                &named,
                &format!(
                    "write it between the brackets with `task_note` (`action: \"reword\"`) on the \
                     note {note}, and next time say it in `label`"
                ),
            ))
        }
        Beside::Doc(which) => {
            let whole = docs::append(
                &paths.docs(),
                &crate::mcp::writing(paths),
                &which,
                &kept.written(&named),
            )
            .map_err(|e| match e {
                tisty_core::Error::DocumentTooBig { limit, .. } => Refused::Tool(format!(
                    "that would take the document past the {limit} bytes Tisty can open. \
                         Keep the file with a task, or in a new document."
                )),
                other => hitch(other),
            })?;
            if let Err(why) =
                store.write_one(kept.told(tisty_core::api::documents::attach::Via::Assistant))
            {
                tisty_core::witness::warn(
                    tisty_core::witness::channel::ATTACH,
                    "what an attachment holds could not be written down",
                    &[("why", tisty_core::witness::Fact::Why(why.to_string()))],
                );
            }
            if super::retold(&state, &mut store, &which, &whole).is_err() {
                tisty_core::witness::warn(
                    tisty_core::witness::channel::ATTACH,
                    "what the document now holds could not be written down",
                    &[],
                );
            }
            let title = docs::titled(&whole);
            let answer = told(
                format!("Kept {named:?} at the end of {title:?}."),
                json!({ "doc": which, "title": title, "at": kept.at, "label": named }),
            );
            Ok(asked_what_it_shows(
                answer,
                &kept.at,
                &named,
                "write it between the brackets with `doc_edit` (`mode: \"patch\"`), and next time say it in `label`",
            ))
        }
    }
}

fn asked_what_it_shows(mut answer: Value, at: &str, named: &str, fix: &str) -> Value {
    let leaf = tisty_core::api::documents::attach::leaf_of(at).unwrap_or(at);
    if tisty_core::api::documents::attach::pictured(leaf)
        && tisty_core::api::documents::attach::shows(named, leaf).is_none()
    {
        super::jsonrpc::with_ask(
            &mut answer,
            super::referencing::pictures_asked(&[leaf.to_string()], fix),
        );
    }
    answer
}
