use tisty_core::api::tasks::standing::Standing;
use tisty_core::api::tasks::view::{Filter, Scope, Window};
use tisty_core::{Reading, Tag};

use crate::Refusal;

#[derive(serde::Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct View {
    #[serde(default)]
    pub archive: bool,
    #[serde(default)]
    pub everything: bool,
    #[serde(default)]
    pub inbox: bool,
    #[serde(default)]
    pub list: Option<String>,
    #[serde(default)]
    pub lists: Vec<String>,
    #[serde(default)]
    pub wholes: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub tagged: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub window: Option<String>,
    #[serde(default)]
    pub repeating: bool,
    #[serde(default)]
    pub most: Option<usize>,
    #[serde(default)]
    pub board: bool,
    #[serde(default)]
    pub spread: bool,
    #[serde(default)]
    pub soonest: bool,
    #[serde(default)]
    pub reading: Option<String>,
    #[serde(default)]
    pub said: bool,
}

impl View {
    pub fn resolve_on(self, today: jiff::civil::Date) -> Result<Filter, Refusal> {
        Ok(Filter {
            scope: match (self.everything, self.archive) {
                (true, _) => Scope::Either,
                (_, true) => Scope::Archived,
                _ => Scope::Open,
            },
            inbox: self.inbox,
            lists: self
                .list
                .into_iter()
                .chain(self.lists)
                .map(|id| id.parse().map_err(|_| Refusal::of("notAListId")))
                .collect::<Result<_, _>>()?,
            wholes: self
                .wholes
                .iter()
                .map(|id| crate::tasks::task_id(id))
                .collect::<Result<_, _>>()?,
            tags: self
                .tags
                .iter()
                .map(|t| Tag::new(t).map_err(|_| Refusal::about("badTag", t)))
                .collect::<Result<_, _>>()?,
            tagged: self.tagged,
            hidden: self.hidden,
            priority: None,
            repeating: self.repeating,
            said: self.said,
            reading: match self.reading.as_deref() {
                Some("story") => Some(Reading::Story),
                Some("routine") => Some(Reading::Routine),
                Some("trace") => Some(Reading::Trace),
                _ => None,
            },
            window: match self.window.as_deref() {
                Some("today") => Some(Window::Today),
                Some("upcoming") => Some(Window::After(today)),
                Some("overdue") => Some(Window::Stands(Standing::Overdue)),
                Some("late") => Some(Window::Stands(Standing::Late)),
                Some("undated") => Some(Window::Undated),
                _ => None,
            },
        })
    }
}
