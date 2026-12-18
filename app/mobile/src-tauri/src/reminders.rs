use tauri::{AppHandle, Manager, Wry};
use tisty_reminders::{Alarm, Alarms, Standing};
use tisty_session::Desk;
use tisty_session::booking::{self, Book, Booking, Ring};

use crate::holding::Phone;

// iOS holds 64 pending notifications per app, and so do the window's systems; Android holds 500 alarms.
// Both phones book the 64 nearest. The ones after wait for the next booking, which every write, round
// or permission granted makes: on iOS that needs Tisty open again. A month ahead rarely holds more.
const MOST: usize = 64;

/// The phone's own reminders: Android's alarms or iOS's notification center, as the plugin finds them.
struct System(AppHandle);

impl System {
    fn alarms(&self) -> tauri::State<'_, Alarms<Wry>> {
        self.0.state::<Alarms<Wry>>()
    }
}

fn alarm_of(ring: &Ring) -> Alarm {
    Alarm {
        key: ring.key(),
        at: ring.at.as_millisecond(),
        heading: ring.heading.clone(),
        title: ring.title.clone(),
        task: ring.task.clone(),
        heard: ring.heard,
    }
}

impl Book for System {
    fn shows(&self) -> bool {
        self.alarms()
            .standing()
            .is_ok_and(|standing| standing.shows)
    }

    fn pending(&self) -> Option<Vec<String>> {
        self.alarms().pending().ok()
    }

    fn cancel(&self, keys: &[String]) {
        if let Err(e) = self.alarms().cancel(keys) {
            log::warn!("the reminders could not be taken back: {e}");
        }
    }

    fn add(&self, ring: &Ring) -> bool {
        self.alarms().add(&alarm_of(ring)).unwrap_or(false)
    }
}

pub fn managed(app: &AppHandle) {
    app.manage(Booking::new(Some(Box::new(System(app.clone()))), MOST));
}

fn heading(language: &str) -> &'static str {
    match language {
        "es" => "Recordatorio",
        _ => "Reminder",
    }
}

pub fn book(app: &AppHandle, phone: &Phone) -> Result<usize, String> {
    let standing = app.state::<Alarms<Wry>>().standing()?;
    let now = jiff::Timestamp::now();
    let wanted = phone.with(|ledger| {
        Ok(booking::ahead(
            ledger.state(),
            now,
            &jiff::tz::TimeZone::system(),
            MOST,
            heading(&standing.language),
            true,
            false,
        ))
    })?;
    app.state::<Booking>().keep(&wanted, now);
    Ok(wanted.len())
}

pub fn standing(app: &AppHandle) -> Result<Standing, String> {
    app.state::<Alarms<Wry>>().standing()
}

pub fn ask(app: &AppHandle) -> Result<Standing, String> {
    app.state::<Alarms<Wry>>().ask()
}

pub fn ask_exact(app: &AppHandle) -> Result<(), String> {
    app.state::<Alarms<Wry>>().ask_exact()
}

pub fn opened(app: &AppHandle) -> Result<Option<String>, String> {
    app.state::<Alarms<Wry>>().opened()
}

#[cfg(test)]
#[path = "reminders_test.rs"]
mod tests;
