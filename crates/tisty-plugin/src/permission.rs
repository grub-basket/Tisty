use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Minimal,
    Medium,
    Risky,
    Critical,
}

impl Class {
    pub fn named(said: &str) -> Option<Self> {
        match said {
            "minimal" => Some(Self::Minimal),
            "medium" => Some(Self::Medium),
            "risky" => Some(Self::Risky),
            "critical" => Some(Self::Critical),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Minimal => "minimal",
            Self::Medium => "medium",
            Self::Risky => "risky",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Narrowing {
    Nothing,
    OptionalList,
    OptionalFolder,
    RequiredHosts,
    RequiredEvent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    pub id: &'static str,
    pub class: Class,
    pub changes_tisty: bool,
    pub optional_only: bool,
    pub narrowing: Narrowing,
}

const fn rule(id: &'static str, class: Class, narrowing: Narrowing) -> Rule {
    Rule {
        id,
        class,
        changes_tisty: false,
        optional_only: false,
        narrowing,
    }
}

const fn changes_tisty(id: &'static str) -> Rule {
    Rule {
        id,
        class: Class::Critical,
        changes_tisty: true,
        optional_only: false,
        narrowing: Narrowing::Nothing,
    }
}

// Tisty's table, not the author's: an id missing here is unknown and its plugin does not install.
pub const TABLE: &[Rule] = &[
    rule("tasks.read", Class::Minimal, Narrowing::OptionalList),
    rule("tasks.write", Class::Medium, Narrowing::OptionalList),
    rule("docs.read", Class::Minimal, Narrowing::OptionalFolder),
    rule("docs.write", Class::Medium, Narrowing::OptionalFolder),
    Rule {
        optional_only: true,
        ..rule("docs.locked", Class::Medium, Narrowing::Nothing)
    },
    rule("links.read", Class::Minimal, Narrowing::Nothing),
    rule("events.hear", Class::Minimal, Narrowing::RequiredEvent),
    rule("store.own", Class::Minimal, Narrowing::Nothing),
    rule("settings.own", Class::Minimal, Narrowing::Nothing),
    rule("ui.commands", Class::Minimal, Narrowing::Nothing),
    rule("ui.views", Class::Minimal, Narrowing::Nothing),
    rule("ui.bars", Class::Minimal, Narrowing::Nothing),
    rule("ui.blocks", Class::Minimal, Narrowing::Nothing),
    rule("ui.open", Class::Minimal, Narrowing::Nothing),
    rule("sync.status", Class::Medium, Narrowing::Nothing),
    rule("sync.round", Class::Risky, Narrowing::Nothing),
    rule("sync.linked", Class::Critical, Narrowing::Nothing),
    rule("share.folio", Class::Risky, Narrowing::Nothing),
    rule("share.provider", Class::Risky, Narrowing::Nothing),
    rule("network", Class::Risky, Narrowing::RequiredHosts),
    rule("mcp.guide", Class::Risky, Narrowing::Nothing),
    rule("mcp.tools", Class::Risky, Narrowing::Nothing),
    rule("mcp.guard", Class::Critical, Narrowing::Nothing),
    rule("linked.status", Class::Medium, Narrowing::Nothing),
    rule("linked.read", Class::Critical, Narrowing::Nothing),
    rule("linked.write", Class::Critical, Narrowing::Nothing),
    rule("linked.resolve", Class::Critical, Narrowing::Nothing),
    rule("processes.run", Class::Critical, Narrowing::Nothing),
    rule("platform.wsl", Class::Critical, Narrowing::Nothing),
    rule("editor.inside", Class::Critical, Narrowing::Nothing),
    changes_tisty("settings.tisty"),
    changes_tisty("docs.protect"),
];

pub const EVENTS: &[&str] = &["tasks", "docs", "links", "sync"];

pub fn rule_of(id: &str) -> Option<&'static Rule> {
    TABLE.iter().find(|one| one.id == id)
}

#[cfg(test)]
#[path = "permission_test.rs"]
mod tests;
