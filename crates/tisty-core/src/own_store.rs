use std::io::Write;
use std::path::{Path, PathBuf};

pub struct OwnStore {
    folder: PathBuf,
}

impl OwnStore {
    pub fn named(cache: &Path, name: &str) -> Option<Self> {
        let mut parts = Path::new(name).components();
        let plain = matches!(parts.next(), Some(std::path::Component::Normal(_)));
        (plain && parts.next().is_none()).then(|| Self::of(cache, name))
    }

    pub(crate) fn of(cache: &Path, name: &str) -> Self {
        Self::at(cache.join(name))
    }

    pub(crate) fn at(folder: PathBuf) -> Self {
        Self { folder }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    // One write per line, so lines kept at once never mix.
    pub fn appended(&self, file: &str, line: &[u8], on_new_file: impl FnOnce(&Path)) -> bool {
        if std::fs::create_dir_all(&self.folder).is_err() {
            return false;
        }
        let at = self.folder.join(file);
        let made = std::fs::OpenOptions::new()
            .append(true)
            .create_new(true)
            .open(&at);
        let opened = match made {
            Ok(file) => {
                let _ = crate::paths::ours_alone(&self.folder);
                on_new_file(&self.folder);
                Ok(file)
            }
            Err(_) => std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&at),
        };
        opened.is_ok_and(|mut file| file.write_all(line).is_ok())
    }

    pub fn files_from(&self, ext: &str, first: &str) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|one| one.path())
            .filter(|one| one.extension().is_some_and(|its| its == ext))
            .filter(|one| named_from(one, first))
            .collect();
        files.sort();
        files
    }

    pub fn removed_before(&self, oldest: &str, counts: impl Fn(&Path) -> bool) {
        for one in std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = one.path();
            if counts(&path) && !named_from(&path, oldest) {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

pub fn named_from(path: &Path, first: &str) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name >= first)
}

pub fn day_file(at: jiff::Timestamp, ext: &str) -> String {
    format!(
        "{}.{ext}",
        at.to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .strftime("%Y-%m-%d")
    )
}

#[cfg(test)]
#[path = "own_store_test.rs"]
mod tests;
