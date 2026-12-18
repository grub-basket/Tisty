use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU8, Ordering};

use tisty_core::event::Layer;

use crate::to_window::ToWindow;

const LAYERS: [Layer; 2] = [Layer::Tasks, Layer::Docs];

const fn bit(layer: Layer) -> u8 {
    match layer {
        Layer::Tasks => 1,
        Layer::Docs => 2,
    }
}

// Zero until a plugin hears a kind the core writes, so the watch does nothing more for plugins until then.
#[derive(Default)]
pub struct Hearing(AtomicU8);

impl Hearing {
    pub fn set(&self, kinds: &[String]) {
        let wanted = LAYERS
            .iter()
            .filter(|layer| kinds.iter().any(|kind| kind == layer.name()))
            .fold(0, |all, layer| all | bit(*layer));
        self.0.store(wanted, Ordering::Release);
    }

    pub fn any(&self) -> bool {
        self.0.load(Ordering::Acquire) != 0
    }

    pub fn heard(&self, written: &BTreeSet<Layer>) -> Vec<&'static str> {
        let wanted = self.0.load(Ordering::Acquire);
        written
            .iter()
            .filter(|layer| wanted & bit(**layer) != 0)
            .map(|layer| layer.name())
            .collect()
    }
}

pub fn wanted(app: &tauri::AppHandle) -> bool {
    use tauri::Manager;
    app.try_state::<Hearing>()
        .is_some_and(|hearing| hearing.any())
}

pub fn tell(app: &tauri::AppHandle, written: &BTreeSet<Layer>) {
    use tauri::Manager;
    let Some(hearing) = app.try_state::<Hearing>() else {
        return;
    };
    let kinds = hearing.heard(written);
    if !kinds.is_empty() {
        let _ = ToWindow::Saved(kinds).everywhere(app);
    }
}

#[tauri::command]
pub fn plugins_hear(kinds: Vec<String>, hearing: tauri::State<'_, Hearing>) {
    hearing.set(&kinds);
}

#[cfg(test)]
#[path = "plugin_events_test.rs"]
mod tests;
