use crate::platform::{Current, Pasting};
use crate::to_window::ToWindow;

/// The window answers in milliseconds; this is only for the window that never does.
pub(crate) const WINDOW_ANSWERS_WITHIN: std::time::Duration =
    std::time::Duration::from_millis(1500);

pub(crate) fn fitted(window: &tauri::WebviewWindow, seen: bool) {
    let (Ok(Some(screen)), Ok(asked), Ok(at)) = (
        window.current_monitor(),
        window.outer_size(),
        window.outer_position(),
    ) else {
        return;
    };
    let room = screen.work_area();
    if seen && (asked.width > room.size.width || asked.height > room.size.height) {
        let _ = window.maximize();
        return;
    }
    let mut width = asked.width.min(room.size.width);
    let mut height = asked.height.min(room.size.height);
    if (width, height) != (asked.width, asked.height) {
        let _ = window.set_size(tauri::PhysicalSize::new(width, height));
        if let Ok(left) = window.outer_size() {
            (width, height) = (left.width, left.height);
        }
    }
    let x = within(at.x, width, room.position.x, room.size.width);
    let y = within(at.y, height, room.position.y, room.size.height);
    if (x, y) != (at.x, at.y) {
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

pub(crate) fn within(at: i32, length: u32, start: i32, room: u32) -> i32 {
    let last = i64::from(start) + i64::from(room) - i64::from(length);
    let placed = i64::from(at).min(last).max(i64::from(start));
    i32::try_from(placed).unwrap_or(start)
}

pub(crate) fn parting<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::Manager;

    if crate::diagramming::holds_back(app) {
        return;
    }
    if app
        .state::<Leaving>()
        .0
        .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        return;
    }
    let round = app.state::<Parting>().asked_again();
    let _ = ToWindow::Parting.everywhere(app);

    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(WINDOW_ANSWERS_WITHIN);
        if handle.state::<Parting>().leaves_alone(round) {
            leave(&handle);
        }
    });
}

#[derive(Default)]
pub(crate) struct Parting {
    asked: std::sync::atomic::AtomicU64,
    held: std::sync::atomic::AtomicU64,
}

impl Parting {
    fn asked_again(&self) -> u64 {
        self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
    }

    fn hold(&self) {
        let round = self.asked.load(std::sync::atomic::Ordering::SeqCst);
        self.held.store(round, std::sync::atomic::Ordering::SeqCst);
    }

    fn leaves_alone(&self, round: u64) -> bool {
        self.held.load(std::sync::atomic::Ordering::SeqCst) != round
    }
}

#[tauri::command]
pub fn parting_waits(app: tauri::AppHandle, shown: Option<bool>) {
    use tauri::Manager;

    app.state::<Parting>().hold();
    if shown.unwrap_or(false) {
        crate::tray::surface(&app);
    }
}

#[tauri::command]
pub fn parting_stays(app: tauri::AppHandle) {
    use tauri::Manager;

    app.state::<Leaving>()
        .0
        .store(false, std::sync::atomic::Ordering::SeqCst);
}

/// The window answers in milliseconds and the timer above is only there for the window that
/// never answers, so the second of the two reaches an event loop that is already gone — and
/// tao panics rather than ignore it.
pub(crate) fn leave<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::Manager;

    if app
        .state::<Departed>()
        .0
        .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        return;
    }
    crate::herald::book_before_leaving(app);
    crate::awaiting::on_leaving(app);
    app.exit(0);
}

#[derive(Default)]
pub(crate) struct Leaving(pub(crate) std::sync::atomic::AtomicBool);

#[derive(Default)]
pub(crate) struct Departed(std::sync::atomic::AtomicBool);

#[tauri::command]
pub fn parted(app: tauri::AppHandle) {
    leave(&app);
}

/// The menu's paste without formatting: the page asked first, and the window pastes for it as its own Edit menu would.
#[tauri::command]
pub fn pasted_plainly(app: tauri::AppHandle) {
    Current.pasted_plainly(&app);
}

/// The page's own menu pastes as the keys would, so the clipboard lands by the page's paste with every type it holds.
#[tauri::command]
pub fn menu_pasted(app: tauri::AppHandle, plainly: bool) -> bool {
    Current.menu_pasted(&app, plainly)
}

#[derive(Default)]
pub(crate) struct Ending(pub(crate) std::sync::Arc<std::sync::atomic::AtomicU64>);

#[tauri::command]
pub fn kept_for_the_end(app: tauri::AppHandle, round: u64) {
    use tauri::Manager;

    app.state::<Ending>()
        .0
        .fetch_max(round, std::sync::atomic::Ordering::SeqCst);
}

#[cfg(test)]
#[path = "desktop_test.rs"]
mod tests;
