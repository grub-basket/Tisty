//! The window's side of booking: which system it books with. What is booked lives in `tisty-session`.

pub use tisty_session::booking::*;

use crate::platform::{Current, Notices};

pub fn here(app: &tauri::AppHandle) -> Booking {
    let book = match crate::waking::off_the_machine() {
        true => None,
        false => Current.book(),
    };
    if book.is_some() {
        Current.listen(app);
    }
    Booking::new(book, Current::MOST).letting_through(Current.urgent())
}

pub fn settings_page() -> Option<&'static str> {
    Current::PAGE
}

pub fn forget() {
    if crate::waking::off_the_machine() {
        return;
    }
    let Some(book) = Current.book() else {
        return;
    };
    if let Some(keys) = book.pending() {
        book.cancel(&keys);
    }
}
