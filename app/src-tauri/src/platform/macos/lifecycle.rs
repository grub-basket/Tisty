use std::sync::Mutex;
use std::sync::atomic::Ordering;

use tauri::menu::{AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, RunEvent, WebviewWindow, Wry};
use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, Lifecycle};
use crate::to_window::ToWindow;
use crate::viewing::{Views, docs_named, show, to_docs, told_of_edits, told_of_tasks, wanted};
use crate::{Session, held, worded};

impl Lifecycle for Current {
    fn started(&self, app: &AppHandle) {
        let locale = held(&app.state::<Mutex<Session>>()).locale.clone();
        match menued(app, &locale) {
            Ok(menu) => {
                let _ = app.set_menu(menu);
                app.on_menu_event(|app, event| menu_heard(app, &event));
            }
            Err(e) => witness::warn(
                channel::WINDOW,
                "the menu would not build",
                &[("why", Fact::Why(e.to_string()))],
            ),
        }
    }

    fn window_made(&self, _window: &WebviewWindow) {}

    fn ran(&self, app: &AppHandle, event: &RunEvent) {
        if matches!(event, RunEvent::Reopen { .. }) {
            crate::tray::surface(app);
        }
        if let RunEvent::Opened { urls } = event {
            heard_links(app, urls);
        }
    }

    fn lowered(&self) {}
}

/// What an item of a Mac's menu bar asks: leaving, or a word the window hears.
fn menu_heard(app: &AppHandle, event: &MenuEvent) {
    if event.id() == "leave" {
        crate::desktop::parting(app);
    }
    if event.id() == "keeping" {
        crate::tray::surface(app);
        let _ = ToWindow::Keeping.to(app, "main");
    }
    if event.id() == "help" {
        let _ = ToWindow::Help.to(app, "main");
    }
    if event.id() == "whole" {
        let _ = ToWindow::Whole.to(app, "main");
    }
    if event.id() == "pastePlain" {
        let _ = ToWindow::PastePlainly.to(app, "main");
    }
    if event.id() == "chooseAll" {
        chosen_all(app);
    }
}

/// Select All acts in the window that has the focus: by the page's own steps where it listens, as the system's elsewhere.
const CHOOSE_ALL: &str = "(() => { const own = window.tistyAllChosen; if (own) return own(); \
const at = document.activeElement; \
if (at && /^(INPUT|TEXTAREA)$/.test(at.tagName)) at.select(); else document.execCommand('selectAll'); })()";

fn chosen_all(app: &AppHandle) {
    let focused = app
        .webview_windows()
        .into_values()
        .find(|one| one.is_focused().unwrap_or(false));
    if let Some(window) = focused {
        let _ = window.eval(CHOOSE_ALL);
    }
}

fn menued(app: &AppHandle, locale: &Option<String>) -> tauri::Result<Menu<Wry>> {
    let locale = crate::native::lang(locale.as_deref());
    let leave = MenuItem::with_id(app, "leave", worded(locale, "quit"), true, Some("Cmd+Q"))?;
    let keeping = MenuItem::with_id(
        app,
        "keeping",
        worded(locale, "settings"),
        true,
        Some("Cmd+,"),
    )?;
    let whole = MenuItem::with_id(
        app,
        "whole",
        worded(locale, "wholeDoc"),
        true,
        Some("Cmd+E"),
    )?;
    let app_menu = Submenu::with_items(
        app,
        "Tisty",
        true,
        &[
            &PredefinedMenuItem::about(app, None, Some(AboutMetadata::default()))?,
            &PredefinedMenuItem::separator(app)?,
            &keeping,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &leave,
        ],
    )?;
    let plain = MenuItem::with_id(
        app,
        "pastePlain",
        worded(locale, "pastePlain"),
        true,
        Some("Cmd+Alt+Shift+V"),
    )?;
    // Select All is the page's own: its line first, then the page, never the whole sheet at once.
    let choose_all = MenuItem::with_id(
        app,
        "chooseAll",
        worded(locale, "selectAll"),
        true,
        Some("Cmd+A"),
    )?;
    let edit = Submenu::with_items(
        app,
        worded(locale, "edit"),
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &plain,
            &choose_all,
            &PredefinedMenuItem::separator(app)?,
            &whole,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        worded(locale, "windowMenu"),
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::fullscreen(app, None)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    let guide = MenuItem::with_id(app, "help", worded(locale, "helpGuide"), true, None::<&str>)?;
    let help = Submenu::with_items(app, worded(locale, "help"), true, &[&guide])?;
    Menu::with_items(app, &[&app_menu, &edit, &window, &help])
}

fn heard_links(app: &AppHandle, links: &[url::Url]) {
    let said: Vec<String> = std::iter::once(String::new())
        .chain(links.iter().map(|one| one.to_string()))
        .collect();
    let edits =
        told_of_edits(app, &said) | told_of_tasks(app, &said) | to_docs(app, docs_named(&said));
    let views = app.state::<Views>();
    let found = wanted(&said, None);
    if let Ok(mut held) = views.early.lock()
        && !views.ready.load(Ordering::SeqCst)
    {
        held.extend(found);
        return;
    }
    let any = !found.is_empty();
    show(app, found);
    if !any && !edits {
        witness::warn(
            channel::WINDOW,
            "a link Tisty was asked to open was not one it opens",
            &[],
        );
    }
}
