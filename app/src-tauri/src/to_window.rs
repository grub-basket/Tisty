use serde::Serialize;
use tauri::{Emitter, Runtime};

use crate::answers::carrying::Afoot;
use crate::answers::freeing::Freeing;
use crate::answers::relocating::Wiping;
use crate::answers::storing::Bringing;
use crate::answers::updating::Underway;
use crate::moving::Along;
use crate::sealing::Told;
use crate::viewing::Stirred;

// Untagged, so each word carries its payload alone, as `app/src/api/events.ts` reads it.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum ToWindow {
    Bringing(Bringing),
    Brought(Option<tisty_session::round::Stuck>),
    Calendar,
    Carried(&'static str),
    Carrying(Afoot),
    Chime(&'static str),
    Closing,
    DiagramLeaving,
    Door {
        door: String,
        again: bool,
    },
    // Said only on one system or behind the relay flag, so unused on the others.
    #[allow(dead_code)]
    Ending(u64),
    Freeing(Freeing),
    #[allow(dead_code)]
    Help,
    #[allow(dead_code)]
    Keeping,
    #[allow(dead_code)]
    PastePlainly,
    #[allow(dead_code)]
    Whole,
    Jotted,
    LinkQuestion,
    Moving(Along),
    Parting,
    Rung,
    Brain,
    // Said only behind the plugins flag, so unused while it is off.
    #[allow(dead_code)]
    Saved(Vec<&'static str>),
    #[allow(dead_code)]
    Relayed(&'static str),
    Sealing(Option<Told>),
    ShowDoc(String),
    ShowTask,
    Sow(Option<String>),
    Stirred(Option<Stirred>),
    Told,
    Unstuck,
    Updating(Underway),
    ViewEdit,
    Wiping(Wiping),
    Withdrawn,
}

impl ToWindow {
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::Bringing(_) => "bringing",
            Self::Brought(_) => "brought",
            Self::Calendar => "calendar",
            Self::Carried(_) => "carried",
            Self::Carrying(_) => "carrying",
            Self::Chime(_) => "chime",
            Self::Closing => "closing",
            Self::DiagramLeaving => "diagramLeaving",
            Self::Door { .. } => "door",
            Self::Ending(_) => "ending",
            Self::Freeing(_) => "freeing",
            Self::Help => "help",
            Self::Keeping => "keeping",
            Self::PastePlainly => "paste-plainly",
            Self::Whole => "whole",
            Self::Jotted => "jotted",
            Self::LinkQuestion => "linkquestion",
            Self::Moving(_) => "moving",
            Self::Parting => "parting",
            Self::Rung => "rung",
            Self::Brain => "brain",
            Self::Saved(_) => "saved",
            Self::Relayed(_) => "relayed",
            Self::Sealing(_) => "sealing",
            Self::ShowDoc(_) => "showdoc",
            Self::ShowTask => "showtask",
            Self::Sow(_) => "sow",
            Self::Stirred(_) => "stirred",
            Self::Told => "told",
            Self::Unstuck => "unstuck",
            Self::Updating(_) => "updating",
            Self::ViewEdit => "view-edit",
            Self::Wiping(_) => "wiping",
            Self::Withdrawn => "withdrawn",
        }
    }

    pub(crate) fn everywhere<R: Runtime>(&self, by: &impl Emitter<R>) -> tauri::Result<()> {
        by.emit(self.name(), self)
    }

    pub(crate) fn to<R: Runtime>(&self, by: &impl Emitter<R>, label: &str) -> tauri::Result<()> {
        by.emit_to(label, self.name(), self)
    }
}

#[cfg(test)]
#[path = "to_window_test.rs"]
mod tests;
