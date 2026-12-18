use std::sync::Mutex;

use tauri::{
    AppHandle, Manager, Runtime,
    menu::{Menu, MenuItem},
    tray::{TrayIcon, TrayIconBuilder, TrayIconEvent},
};
use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, QuickWindow, Sight, Tray};
use crate::to_window::ToWindow;

pub(crate) fn kept<T, E: std::fmt::Display>(what: Result<T, E>, said: &'static str) -> Option<T> {
    match what {
        Ok(one) => Some(one),
        Err(why) => {
            witness::warn(
                channel::WINDOW,
                said,
                &[("why", Fact::Why(why.to_string()))],
            );
            None
        }
    }
}

pub struct Said<R: Runtime>(pub Mutex<Vec<MenuItem<R>>>);

pub struct Words {
    pub show: String,
    pub capture: String,
    pub quit: String,
}

pub fn raise<R: Runtime>(app: &AppHandle<R>, words: &Words) -> Option<TrayIcon<R>> {
    let item = "a tray menu item was refused";
    let show = kept(
        MenuItem::with_id(app, "show", &words.show, true, None::<&str>),
        item,
    )?;
    let capture = kept(
        MenuItem::with_id(app, "capture", &words.capture, true, None::<&str>),
        item,
    )?;
    let quit = kept(
        MenuItem::with_id(app, "quit", &words.quit, true, None::<&str>),
        item,
    )?;
    let menu = kept(
        Menu::with_items(app, &[&capture, &show, &quit]),
        "the tray menu was refused",
    )?;

    let building = TrayIconBuilder::with_id("tisty")
        .icon(Current.art(Current.dark_bar())?)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "capture" => quicken(app, "task"),
            "show" => surface(app),
            "quit" => crate::desktop::parting(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: tauri::tray::MouseButton::Left,
                button_state: tauri::tray::MouseButtonState::Up,
                ..
            } = event
            {
                surface(tray.app_handle());
            }
        });
    let tray = kept(building.build(app), "the tray would not build")?;

    Current.dressed(&tray);

    app.manage(Said(Mutex::new(vec![capture, show, quit])));

    Some(tray)
}

pub fn reword<R: Runtime>(app: &AppHandle<R>, words: &Words) {
    let Some(items) = app.try_state::<Said<R>>() else {
        return;
    };
    let Ok(items) = items.0.lock() else {
        return;
    };
    for (item, text) in items.iter().zip([&words.capture, &words.show, &words.quit]) {
        let _ = item.set_text(text);
    }
}

pub fn repaint<R: Runtime>(app: &AppHandle<R>) {
    if let Some(tray) = app.tray_by_id("tisty")
        && let Some(icon) = Current.art(Current.dark_bar())
    {
        let _ = tray.set_icon(Some(icon));
        Current.dressed(&tray);
    }
}

pub fn quicken<R: Runtime>(app: &AppHandle<R>, door: &str) {
    let Some(window) = app.get_webview_window("quick") else {
        return;
    };
    let again = window.is_visible().unwrap_or(false);
    if !again {
        Current.bring(&window);
    }
    let _ = ToWindow::Door {
        door: door.to_string(),
        again,
    }
    .everywhere(&window);
}

pub fn sow<R: Runtime>(app: &AppHandle<R>, priority: Option<String>) {
    let Some(window) = app.get_webview_window("quick") else {
        return;
    };
    Current.bring(&window);
    let _ = ToWindow::Sow(priority).everywhere(&window);
}

/// Hiding the window alone leaves WebView2 drawing for nobody; the webview itself has to be told.
pub fn tuck<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("quick") {
        Current.tuck(&window);
    }
}

pub fn withdraw<R: Runtime>(window: &tauri::Window<R>) {
    let _ = ToWindow::Withdrawn.everywhere(window);
    let _ = window.hide();
    if window.label() == "main" {
        Current.page_seen(window.app_handle(), false);
    }
    crate::waking::returns(false);
    Current.undock_unless_seen(window.app_handle(), window.label());
}

pub fn surface<R: Runtime>(app: &AppHandle<R>) {
    // While the store is still moving no session stands behind the main window, so the move shows.
    let label = match app.try_state::<crate::Perched>() {
        Some(_) => "main",
        None => "moving",
    };
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    Current.docked(app, true);
    if label == "main" {
        Current.page_seen(app, true);
    }
    let _ = window.show();
    crate::waking::returns(true);
    let _ = window.unminimize();
    let _ = window.set_focus();
}

#[cfg(test)]
mod tests {
    fn body(here: &'static str, way: &str) -> &'static str {
        here.split(way)
            .nth(1)
            .and_then(|rest| {
                rest.split(
                    "
}",
                )
                .next()
            })
            .unwrap_or_default()
    }

    #[test]
    fn both_ways_the_window_goes_keep_windows_told() {
        let here = include_str!("tray.rs");
        for (way, told) in [
            ("pub fn withdraw", "returns(false)"),
            ("pub fn surface", "returns(true)"),
        ] {
            assert!(body(here, way).contains(told), "{way}");
        }
    }

    #[test]
    fn the_page_leaves_after_its_window_and_comes_back_before_it() {
        let here = include_str!("tray.rs");
        let gone = body(here, "pub fn withdraw");
        let (hidden, told) = (
            gone.find("window.hide()"),
            gone.find("Current.page_seen(window.app_handle(), false)"),
        );
        assert!(hidden.is_some() && hidden < told, "withdraw");

        let back = body(here, "pub fn surface");
        let (told, shown) = (
            back.find("Current.page_seen(app, true)"),
            back.find("window.show()"),
        );
        assert!(told.is_some() && told < shown, "surface");
    }

    #[test]
    fn a_window_the_system_resizes_has_its_page_follow() {
        let heard = body(include_str!("lib.rs"), "fn window_event");
        let (sized, followed) = (
            heard.find("WindowEvent::Resized(_)"),
            heard.find("Current.page_follows(window)"),
        );
        assert!(sized.is_some() && sized < followed);
    }

    #[test]
    fn a_window_that_starts_hidden_has_its_page_told_before_any_showing() {
        let started = body(include_str!("lib.rs"), "Current.proofread(&window);");
        let (told, shown) = (
            started.find("Current.page_seen(app, seen)"),
            started.find("window.show()"),
        );
        assert!(told.is_some() && told < shown);
    }
}
