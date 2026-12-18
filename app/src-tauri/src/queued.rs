use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use tauri::{Wry, ipc::Invoke};

use crate::surviving::caught;

// They ran one after another on the window's thread, so two writes sent unawaited still land in that order.
pub const IN_LINE: &[&str] = &[
    "add_part",
    "agent_asks",
    "agent_hooks",
    "agent_turn",
    "agents_empty",
    "archive_shape",
    "capture",
    "cloud_pause",
    "complete",
    "discard",
    "doc_address",
    "doc_adopt",
    "doc_away",
    "doc_dated",
    "doc_dress",
    "doc_drop",
    "doc_file",
    "doc_keep_compacted",
    "doc_let_go",
    "doc_lock",
    "doc_new",
    "doc_page",
    "doc_tongue",
    "doc_translate",
    "doc_unflag",
    "door_done",
    "door_heard",
    "erase",
    "fold",
    "folder_add",
    "folder_away",
    "folder_drop",
    "folder_file",
    "folder_look",
    "folder_rename",
    "folio_terms_accept",
    "give_to_agent",
    "guide",
    "hang",
    "keep_calendar",
    "keep_closing",
    "keep_history_days",
    "keep_settings",
    "leave_closed",
    "list_add",
    "list_archive",
    "list_drop",
    "list_look",
    "list_rename",
    "list_unarchive",
    "move_dropped",
    "move_pending",
    "news_seen",
    "note_break",
    "note_trouble",
    "owed",
    "owner_seen",
    "patch",
    "place_raised_told",
    "read",
    "read_as",
    "relay_hand_over",
    "relay_kept",
    "relay_leave_out",
    "relay_let_in",
    "relay_send",
    "relay_turn",
    "relay_wipe_all",
    "reopen",
    "repeated_lists",
    "routines",
    "settings",
    "sign",
    "sign_name",
    "sign_the_rest",
    "signed",
    "sow_lists",
    "star_done",
    "star_due",
    "steps_said",
    "still_open",
    "task_refer",
    "tidy_merged",
    "tip_done",
    "tip_shown",
    "tip_used",
    "tips_again",
    "torn_told",
    "undo_close",
    "unmark",
    "update_alone_due",
    "update_automatic",
    "update_candidates",
    "update_look",
    "update_source",
    "view_facts",
    "wake_asked",
    "wsl_distros",
];

pub struct Line<T: Send + 'static>(Sender<T>);

impl<T: Send + 'static> Line<T> {
    pub fn new(work: impl Fn(T) + Send + 'static) -> Self {
        let (hand, taken) = channel::<T>();
        let started = std::thread::Builder::new()
            .name("tisty-in-line".into())
            .spawn(move || {
                for one in taken {
                    work(one);
                }
            });
        if let Err(why) = started {
            tisty_core::witness::error(
                tisty_core::witness::channel::WINDOW,
                "the line for the window's commands could not start",
                &[("why", tisty_core::witness::Fact::Why(why.to_string()))],
            );
        }
        Self(hand)
    }

    pub fn hand(&self, one: T) -> Result<(), T> {
        self.0.send(one).map_err(|lost| lost.0)
    }
}

pub fn in_line<H>(handler: H) -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static
where
    H: Fn(Invoke<Wry>) -> bool + Send + Sync + 'static,
{
    let handler = Arc::new(handler);
    let worker = Arc::clone(&handler);
    let line = Line::new(move |invoke: Invoke<Wry>| {
        let resolver = invoke.resolver.clone();
        let command = invoke.message.command().to_string();
        match caught("in_line", || worker(invoke)) {
            Ok(true) => {}
            Ok(false) => resolver.reject(format!("command {command} not found")),
            Err(refused) => resolver.reject(refused),
        }
    });
    move |invoke: Invoke<Wry>| {
        if !in_line_named(invoke.message.command()) {
            return handler(invoke);
        }
        match line.hand(invoke) {
            Ok(()) => true,
            Err(back) => handler(back),
        }
    }
}

pub fn in_line_named(command: &str) -> bool {
    IN_LINE.contains(&command)
}

#[cfg(test)]
#[path = "queued_test.rs"]
mod tests;
