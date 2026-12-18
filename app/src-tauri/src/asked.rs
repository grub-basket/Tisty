use tisty_core::{Tag, Task};

use crate::{Refusal, answers, zone};

pub(crate) use tisty_session::View;

pub(crate) fn ahead(
    spec: &tisty_core::DateSpec,
    now: &jiff::ZonedDateTime,
    code: &'static str,
) -> Result<(), Refusal> {
    if spec.passed(now) {
        return Err(Refusal::of(code));
    }
    Ok(())
}

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Change {
    #[serde(default)]
    pub(crate) title: Option<String>,
    #[serde(default)]
    pub(crate) date: Option<String>,
    #[serde(default)]
    pub(crate) no_date: bool,
    #[serde(default)]
    pub(crate) deadline: Option<String>,
    #[serde(default)]
    pub(crate) no_deadline: bool,
    #[serde(default)]
    pub(crate) priority: Option<String>,
    #[serde(default)]
    pub(crate) add_tag: Option<String>,
    #[serde(default)]
    pub(crate) untag: Option<String>,
    #[serde(default)]
    pub(crate) list: Option<String>,
    #[serde(default)]
    pub(crate) list_named: Option<String>,
    #[serde(default)]
    pub(crate) inbox: bool,
    #[serde(default)]
    pub(crate) description: Option<String>,
    #[serde(default)]
    pub(crate) remind: Option<String>,
    #[serde(default)]
    pub(crate) unremind: Option<String>,
    #[serde(default)]
    pub(crate) repeat: Option<tisty_core::model::Repeat>,
    #[serde(default)]
    pub(crate) no_repeat: bool,
}

pub(crate) fn tagged(task: &Task, change: &Change) -> Result<Option<Vec<Tag>>, Refusal> {
    if change.add_tag.is_none() && change.untag.is_none() {
        return Ok(None);
    }
    let mut tags = task.tags.clone();
    if let Some(name) = &change.untag {
        let gone = Tag::new(name).map_err(|_| Refusal::about("badTag", name))?;
        tags.retain(|kept| *kept != gone);
    }
    if let Some(name) = &change.add_tag {
        let one = Tag::written(name).map_err(|_| Refusal::about("badTag", name))?;
        if !tags.contains(&one) {
            tags.push(one);
        }
    }
    Ok(Some(tags))
}

pub(crate) fn repeated(
    change: &Change,
    now: &jiff::ZonedDateTime,
) -> Result<Option<Option<tisty_core::model::Repeat>>, Refusal> {
    if change.no_repeat {
        return Ok(Some(None));
    }
    let Some(over) = change.repeat else {
        return Ok(None);
    };
    let every = over.cadence().every;
    if every == 0 || every > 999 {
        return Err(Refusal::of("notACadence"));
    }
    if over.ended(now.date()) {
        return Err(Refusal::of("pastEnd"));
    }
    Ok(Some(Some(over)))
}

pub(crate) fn recalled(
    task: &Task,
    change: &Change,
    now: &jiff::ZonedDateTime,
) -> Result<Option<Vec<tisty_core::DateSpec>>, Refusal> {
    if change.remind.is_none() && change.unremind.is_none() {
        return Ok(None);
    }
    let civil = |raw: &String| {
        raw.parse::<jiff::civil::DateTime>()
            .map_err(|_| Refusal::about("notADate", raw))
    };
    let mut at = task.reminders.clone();
    if let Some(raw) = &change.unremind {
        let gone = civil(raw)?;
        at.retain(|kept| kept.at != gone);
    }
    if let Some(raw) = &change.remind {
        let when = civil(raw)?;
        if when < now.datetime() {
            return Err(Refusal::of("pastReminder"));
        }
        if !at.iter().any(|kept| kept.at == when) {
            at.push(tisty_core::DateSpec::floating(when, zone()));
        }
    }
    at.sort_by_key(|one| one.at);
    Ok(Some(at))
}

pub(crate) fn dated_field(
    raw: Option<&str>,
    cleared: bool,
    now: &jiff::ZonedDateTime,
    spoken: &str,
) -> Result<Option<Option<tisty_core::DateSpec>>, Refusal> {
    match (raw, cleared) {
        (Some(raw), _) => Ok(Some(Some(answers::tasks::dated(raw, now, spoken)?))),
        (None, true) => Ok(Some(None)),
        _ => Ok(None),
    }
}

/// The window resolves a view against today; the shared one is handed the day.
#[cfg(test)]
pub(crate) trait Resolving {
    fn resolve(self) -> Result<tisty_core::api::tasks::view::Filter, Refusal>;
}

#[cfg(test)]
impl Resolving for View {
    fn resolve(self) -> Result<tisty_core::api::tasks::view::Filter, Refusal> {
        self.resolve_on(crate::today())
    }
}
