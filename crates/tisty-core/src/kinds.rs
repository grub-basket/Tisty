use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::policy::{Agents, Indices, Plugins, Policy, Share};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declaration {
    pub kind: String,
    pub marker: Marker,
    pub made_by: Maker,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub write: Write,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entries: Option<Entries>,
    pub place: Place,
    pub policy: Policy,
    #[serde(default)]
    pub texts: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marker {
    pub field: String,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Maker {
    Person,
    Agents,
    Plugin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Name {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reserved: Option<String>,
    pub one: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Free,
    AppendDated,
    AppendEntries,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rewrite {
    Yes,
    No,
    KeepEntries,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Write {
    pub mode: Mode,
    pub signed: bool,
    pub rewrite: Rewrite,
    pub attach: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entries {
    pub callout: String,
    pub head: Vec<String>,
    pub at_most: usize,
    pub per_call: usize,
    pub markable: bool,
    pub marked_frozen: bool,
    pub leave_when_filed: bool,
    pub no_return: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub makes: bool,
    pub takes_pages: bool,
    pub moves: bool,
    pub copies: bool,
    pub goes: bool,
}

impl Declaration {
    /// The refusal's code for a rule of its place, as the window and the assistant's door word it.
    pub fn refused<'a>(&'a self, rule: &'a str) -> &'a str {
        self.texts.get(rule).map_or(rule, String::as_str)
    }
}

fn texts(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(rule, code)| ((*rule).to_owned(), (*code).to_owned()))
        .collect()
}

pub static DIARY: LazyLock<Declaration> = LazyLock::new(|| Declaration {
    kind: crate::policy::DIARY.to_owned(),
    marker: Marker {
        field: "diary".to_owned(),
        value: "on".to_owned(),
    },
    made_by: Maker::Person,
    name: None,
    write: Write {
        mode: Mode::AppendDated,
        signed: true,
        rewrite: Rewrite::No,
        attach: false,
    },
    entries: None,
    place: Place {
        makes: false,
        takes_pages: false,
        moves: false,
        copies: false,
        goes: true,
    },
    policy: Policy {
        agents: Some(Agents::Closed),
        share: Some(Share::Never),
        plugins: Some(Plugins::Own),
        indices: Some(Indices::NONE),
        notes: Some(false),
    },
    texts: texts(&[
        ("makes", "diaryHoldsOnlyDays"),
        ("takes_pages", "diaryHoldsOnlyDays"),
        ("moves", "diaryStaysPut"),
        ("copies", "diaryIsOne"),
    ]),
});

pub static IDEAS: LazyLock<Declaration> = LazyLock::new(|| Declaration {
    kind: crate::policy::IDEAS.to_owned(),
    marker: Marker {
        field: "brainstorm".to_owned(),
        value: "on".to_owned(),
    },
    made_by: Maker::Agents,
    name: Some(Name {
        reserved: Some("Ideas".to_owned()),
        one: true,
    }),
    write: Write {
        mode: Mode::AppendEntries,
        signed: false,
        rewrite: Rewrite::KeepEntries,
        attach: false,
    },
    entries: Some(Entries {
        callout: "IDEA".to_owned(),
        head: vec!["minute".to_owned(), "colour".to_owned()],
        at_most: crate::brainstorm::IDEA_AT_MOST,
        per_call: 50,
        markable: true,
        marked_frozen: true,
        leave_when_filed: true,
        no_return: true,
    }),
    place: Place {
        makes: false,
        takes_pages: false,
        moves: false,
        copies: false,
        goes: false,
    },
    policy: Policy {
        agents: Some(Agents::Open),
        share: Some(Share::Never),
        plugins: Some(Plugins::Visible),
        indices: Some(Indices {
            forgotten: false,
            ..Indices::ALL
        }),
        notes: Some(true),
    },
    texts: texts(&[
        ("makes", "ideasHoldOnlyIdeas"),
        ("takes_pages", "ideasHoldNoPages"),
        ("moves", "ideasStayPut"),
        ("copies", "ideasAreOne"),
        ("goes", "ideasStay"),
    ]),
});

pub fn built_in() -> [&'static Declaration; 2] {
    [&DIARY, &IDEAS]
}

pub fn declared(kind: &str) -> Option<&'static Declaration> {
    built_in().into_iter().find(|one| one.kind == kind)
}

#[cfg(test)]
#[path = "kinds_test.rs"]
mod tests;
