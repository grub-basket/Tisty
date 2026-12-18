use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel as told_by};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, RunEvent, WebviewWindow};
use tisty_core::witness::{self, Fact, channel};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, ENDSESSION_CLOSEAPP, MSG, MsgWaitForMultipleObjectsEx, PM_QS_POSTMESSAGE,
    PM_QS_SENDMESSAGE, PM_REMOVE, PeekMessageW, QS_POSTMESSAGE, QS_SENDMESSAGE, WM_QUERYENDSESSION,
};

use super::sight::Unseen;
use crate::desktop::{Ending, WINDOW_ANSWERS_WITHIN};
use crate::platform::{Current, Lifecycle};
use crate::to_window::ToWindow;

const LOOKS_AGAIN: Duration = Duration::from_millis(20);

impl Lifecycle for Current {
    fn started(&self, app: &AppHandle) {
        app.manage(Unseen::default());
    }

    /// tao ends the process inside `WM_ENDSESSION`, so the question before it is the window's only turn to keep what waits.
    fn window_made(&self, window: &WebviewWindow) {
        let Ok(hwnd) = window.hwnd() else {
            return;
        };
        let app = window.app_handle().clone();
        let answered = app.state::<Ending>().0.clone();
        let tell = Box::new(move |round: u64| {
            let app = app.clone();
            std::thread::spawn(move || {
                let _ = ToWindow::Ending(round).to(&app, "main");
            });
        });
        let give_up = Arc::new(|| {
            witness::error(
                channel::WINDOW,
                "Windows asked to close Tisty, and the window stopped answering, so it was ended",
                &[],
            );
            std::process::exit(0);
        });
        let warning = Warning::new(tell, answered, WINDOW_ANSWERS_WITHIN, give_up);
        if !listens(HWND(hwnd.0 as _), warning) {
            witness::warn(
                channel::WINDOW,
                "the window will not hear when Windows is about to close it",
                &[],
            );
        }
    }

    fn ran(&self, _app: &AppHandle, _event: &RunEvent) {}

    #[allow(unsafe_code)]
    fn lowered(&self) {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST,
        };
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
    }
}

pub(super) struct Warning {
    tell: Box<dyn Fn(u64)>,
    answered: Arc<AtomicU64>,
    patience: Duration,
    give_up: Arc<dyn Fn() + Send + Sync>,
    round: Cell<u64>,
    waiting: Cell<bool>,
}

impl Warning {
    pub(super) fn new(
        tell: Box<dyn Fn(u64)>,
        answered: Arc<AtomicU64>,
        patience: Duration,
        give_up: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        Self {
            tell,
            answered,
            patience,
            give_up,
            round: Cell::new(0),
            waiting: Cell::new(false),
        }
    }

    fn heard(&self, closing: isize) {
        if self.waiting.replace(true) {
            return;
        }
        let _ = catch_unwind(AssertUnwindSafe(|| self.warned(closing)));
        self.waiting.set(false);
    }

    fn warned(&self, closing: isize) {
        let round = self.round.get() + 1;
        self.round.set(round);
        let began = Instant::now();
        // tao ends the process inside the answer that follows, where no exit is ever heard, and
        // the watcher below may end it first.
        crate::runs::ended();
        let _called_off_on_drop = self.watched();
        (self.tell)(round);
        let answered = waited(&self.answered, round, self.patience);

        let because = match closing as u32 & ENDSESSION_CLOSEAPP {
            0 => "the_session_ends",
            _ => "a_file_is_replaced",
        };
        let facts = [
            ("for", Fact::Word(because)),
            (
                "waited_ms",
                Fact::Count(began.elapsed().as_millis() as usize),
            ),
        ];
        if answered {
            witness::note(
                channel::WINDOW,
                "Windows asked to close Tisty, and the window is done writing",
                &facts,
            );
        } else {
            witness::warn(
                channel::WINDOW,
                "Windows asked to close Tisty, and the window did not finish writing in time",
                &facts,
            );
        }
    }

    fn watched(&self) -> Sender<()> {
        let (still_here, gone) = told_by::<()>();
        let give_up = Arc::clone(&self.give_up);
        let limit = self.patience * 2;
        std::thread::spawn(move || {
            if matches!(gone.recv_timeout(limit), Err(RecvTimeoutError::Timeout)) {
                give_up();
            }
        });
        still_here
    }
}

#[allow(unsafe_code)]
fn waited(answered: &AtomicU64, round: u64, patience: Duration) -> bool {
    let deadline = Instant::now() + patience;
    let mut message = MSG::default();
    while answered.load(SeqCst) < round {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        let only_the_answers = PM_REMOVE | PM_QS_POSTMESSAGE | PM_QS_SENDMESSAGE;
        if unsafe { PeekMessageW(&raw mut message, None, 0, 0, only_the_answers) }.as_bool() {
            unsafe { DispatchMessageW(&raw const message) };
            continue;
        }
        let nap = left.min(LOOKS_AGAIN).as_millis() as u32;
        let woken_by = QS_POSTMESSAGE | QS_SENDMESSAGE;
        unsafe { MsgWaitForMultipleObjectsEx(None, nap, woken_by, Default::default()) };
    }
    true
}

#[allow(unsafe_code)]
unsafe extern "system" fn asked(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    warning: usize,
) -> LRESULT {
    if message == WM_QUERYENDSESSION {
        // Windows calls this on the window's thread, with the pointer `listens` let go of for good.
        unsafe { &*(warning as *const Warning) }.heard(lparam.0);
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

#[allow(unsafe_code)]
pub(super) fn listens(hwnd: HWND, warning: Warning) -> bool {
    let warning = Box::into_raw(Box::new(warning)) as usize;
    unsafe { SetWindowSubclass(hwnd, Some(asked), 1, warning) }.as_bool()
}

#[cfg(test)]
#[path = "lifecycle_test.rs"]
mod tests;
