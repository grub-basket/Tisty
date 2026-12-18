use tisty_core::witness;

use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::store::Tended;

use super::{CAUSE, Refused};
use tisty_core::api::syncing::moving;

const DAMAGED: &str = "Part of the person's history in Tisty is damaged: a line in the middle \
     of it no longer reads, as a failing disk or a hand outside Tisty leaves it. Nothing was \
     read or written, so nothing could be lost or guessed at, and the damaged file was left \
     exactly as it is. Tisty cannot mend it by itself. Tell the person, and stop.";

const SET_ASIDE: &str = "Before this call, Tisty found the last change written to the \
     person's history cut short, as a power cut or a crash leaves it. That one change never \
     finished, so Tisty set it aside and everything else reads as before. Tell the person in \
     one line, so they can check what they last changed.";

const STUCK: &str = "The last change written to the person's history was cut short, and Tisty \
     could not move it aside, so nothing was read or written. Try the same call once more; if \
     this comes back, tell the person, and stop.";

const EMPTIED: &str = "Part of this computer's history in Tisty is empty, though its settings \
     say an agent was turned on here: what it held was lost. Nothing was read or written. Tell \
     the person, and stop.";

const BUSY: &str = "Tisty is being written to right now. Try the same call again.";

thread_local! {
    static TOLD_ASIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Some tools read the store before they ask who calls, so this runs first, on every call.
pub(super) fn whole_here(paths: &Paths) -> Result<tisty_core::Config, Refused> {
    let config = tisty_core::Config::load_or_init(paths).map_err(hitch)?;
    let refused = |code, why: &str| {
        CAUSE.set(Some(super::witnessed::Ended::Failed(code)));
        Err(Refused::Unable(why.into()))
    };
    match tisty_core::store::tend_own(paths) {
        Tended::Whole => {}
        Tended::SetAside => TOLD_ASIDE.set(true),
        Tended::Busy => return refused("tornTail", BUSY),
        Tended::Stuck => return refused("tornTail", STUCK),
    }
    let mut ours = std::iter::once(&config.device_id).chain(&config.agent_id);
    if config.agent_id.is_some()
        && ours.any(|who| tisty_core::store::emptied(&paths.store().join(&who.0)))
    {
        return refused("emptied", EMPTIED);
    }
    Ok(config)
}

/// Said once, with the first answer after the half line went aside.
pub(super) fn told_aside(mut said: Value) -> Value {
    if TOLD_ASIDE.take()
        && let Some(content) = said.get_mut("content").and_then(Value::as_array_mut)
    {
        content.push(json!({ "type": "text", "text": SET_ASIDE }));
    }
    said
}

pub(super) fn hitch(e: tisty_core::Error) -> Refused {
    use tisty_core::Error as E;
    let said = match e {
        E::AlreadyRunning | E::TornTail { .. } => Some((false, "the door found the store busy")),
        E::Io(_)
        | E::Json(_)
        | E::MalformedEvent { .. }
        | E::TruncatedSegment { .. }
        | E::MissingSegment { .. }
        | E::UnsupportedVersion { .. }
        | E::BehindAPeer { .. }
        | E::NotKeptBefore { .. }
        | E::StoreNotMoved(_)
        | E::ConfigParse(_)
        | E::ConfigWrite(_)
        | E::NoHomeDirectory => Some((true, "the door could not read or write the store")),
        _ => None,
    };
    CAUSE.set(Some(match said {
        Some(_) => super::witnessed::Ended::Failed(e.coded()),
        None => super::witnessed::Ended::Refused(e.coded()),
    }));
    if let Some((broke, said)) = said {
        match broke {
            true => witness::warn(witness::channel::DOOR, said, &e.told()),
            false => witness::note(witness::channel::DOOR, said, &e.told()),
        }
    }
    Refused::Unable(match e {
        tisty_core::Error::AlreadyRunning | tisty_core::Error::TornTail { .. } => BUSY.into(),
        tisty_core::Error::MalformedEvent { .. } => DAMAGED.into(),
        tisty_core::Error::UnsupportedVersion { version, .. }
            if version == moving::FENCE_VERSION =>
        {
            "Tisty moved the person's data to a new place while this server was running, and \
             what is left here is the copy from before. Nothing was read or written: restart \
             this server so it finds the new place, and stop."
                .into()
        }
        tisty_core::Error::UnsupportedVersion { device, .. } => {
            let store = match tisty_core::paths::from_the_store() {
                true => {
                    " This Tisty came from the Microsoft Store: if another Tisty installed some \
                     other way runs on this computer, that one wrote it, and the person can \
                     update this one from the Store or keep using the other."
                }
                false => "",
            };
            format!(
                "a newer Tisty updated the person's data, and this one cannot read it: the \
                 machine {device} wrote it.{store} Nothing was read or written: tell the person \
                 to update Tisty on this machine, and stop."
            )
        }
        tisty_core::Error::BehindAPeer { device, .. } => format!(
            "the machine {device} writes with a newer Tisty, so this one writes nothing until it \
             is updated. Nothing was written: tell the person to update Tisty on this machine, \
             and stop."
        ),
        tisty_core::Error::NotKeptBefore { why } => format!(
            "Tisty keeps a copy of the person's tasks and documents before its first write in \
             the new format, and it could not ({why}), so nothing was written. Tell the person, \
             and stop."
        ),
        other => format!("Tisty could not be read or written: {other}"),
    })
}
