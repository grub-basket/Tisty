// Rust calls the Kotlin and Swift sides directly; the page only listens, with
// `addPluginListener("tisty-reminders", "opened", ...)`, for a ring tapped while Tisty is open.
const COMMANDS: &[&str] = &["register_listener", "remove_listener"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
