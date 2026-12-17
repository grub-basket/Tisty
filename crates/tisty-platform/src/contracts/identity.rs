use std::path::Path;

/// Who this machine and this person are. `None` is "the system did not say", and the person sees the default name.
pub trait Identity {
    /// Blocks while a process runs on some systems: never ask from the window's thread.
    fn computer_name(&self) -> Option<String>;

    /// The last folder of the person's home.
    fn user_name(&self) -> Option<String> {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .ok()?;
        Path::new(&home)
            .file_name()
            .and_then(|one| one.to_str())
            .map(str::to_owned)
    }

    /// The same across starts and different on every machine. A computer keeps it across reinstalls;
    /// a phone draws it when Tisty is installed. `None` until a system says how it knows.
    fn machine_id(&self) -> Option<String> {
        None
    }

    fn language(&self) -> Option<String> {
        sys_locale::get_locale()
    }

    fn languages(&self) -> Vec<String> {
        sys_locale::get_locales().collect()
    }

    /// Never empty: at the least, `Facts::NAME`.
    fn os_version(&self) -> String;
}
