//! Reads, sets aside or atomically replaces ka-desk's one settings file (CP-28 to CP-33).

mod disk;
mod format;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use disk::{Disk, StdDisk};
use ka_desk_core::{Log, SaveFailure, Setting, SettingRead, SettingsStore, Unreadable, Warning};

/// The file's name inside the settings folder.
const FILE_NAME: &str = "settings.json";
/// How many names a set-aside or a temporary file tries before giving up.
const NAMES_TRIED: u32 = 1000;

/// The name this adapter gives its warnings.
const ADAPTER: &str = "settings_file";

/// A file a failed step leaves behind when removing it fails too: what failed, and why the step
/// goes on to report its own failure.
struct Leftover {
    failed: &'static str,
    continuing_because: &'static str,
}

/// The set-aside's second name, after the original could not be removed.
const SECOND_NAME: Leftover = Leftover {
    failed: "remove_second_name",
    continuing_because: "the original stays where it was and the read reports the set-aside as failed",
};
/// A new temporary file whose write failed.
const TEMPORARY_AFTER_WRITE: Leftover = Leftover {
    failed: "remove_temporary_after_write",
    continuing_because: "the setting is untouched and the save reports its own failure",
};
/// A written temporary file whose sync or rename failed.
const TEMPORARY_AFTER_REPLACE: Leftover = Leftover {
    failed: "remove_temporary_after_replace",
    continuing_because: "the setting is untouched and the save reports its own failure",
};

/// The settings file `<folder>/settings.json`, reached through a [`Disk`].
pub struct SettingsFile {
    folder: PathBuf,
    disk: Box<dyn Disk>,
    log: Arc<dyn Log>,
}

impl SettingsFile {
    pub fn new(folder: PathBuf, disk: Box<dyn Disk>, log: Arc<dyn Log>) -> Self {
        Self { folder, disk, log }
    }

    /// Removes a file a failed step left behind. When that fails the step's own failure is still
    /// the one reported, so this one is logged and the step goes on (CP-94).
    fn discard(&self, path: &Path, leftover: &Leftover) {
        if let Err(error) = self.disk.remove_file(path) {
            self.log.warning(&Warning {
                adapter: ADAPTER,
                failed: leftover.failed,
                continuing_because: leftover.continuing_because,
                context: vec![
                    ("path", path.display().to_string()),
                    ("category", error.kind().to_string()),
                ],
            });
        }
    }

    fn path(&self) -> PathBuf {
        self.folder.join(FILE_NAME)
    }

    /// Moves the unreadable file, unchanged, to the first free `settings.unreadable-<n>.json`
    /// beside it: a hard link, which fails rather than overwrite, then the original's removal.
    fn set_aside(&self, why: Unreadable) -> SettingRead {
        let path = self.path();
        let not_set_aside = |failure: io::ErrorKind| SettingRead::NotSetAside {
            path: path.clone(),
            why,
            failure,
        };
        for number in 1..=NAMES_TRIED {
            let aside = self
                .folder
                .join(format!("settings.unreadable-{number}.json"));
            match self.disk.hard_link(&path, &aside) {
                Ok(()) => return self.finish_set_aside(aside, why),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return not_set_aside(error.kind()),
            }
        }
        not_set_aside(io::ErrorKind::AlreadyExists)
    }

    /// Removes the original once its second name exists; when that fails, takes the second name
    /// away again so the file is exactly where it was.
    fn finish_set_aside(&self, aside: PathBuf, why: Unreadable) -> SettingRead {
        match self.disk.remove_file(&self.path()) {
            Ok(()) => SettingRead::SetAside {
                set_aside_to: aside,
                why,
            },
            Err(error) => {
                self.discard(&aside, &SECOND_NAME);
                SettingRead::NotSetAside {
                    path: self.path(),
                    why,
                    failure: error.kind(),
                }
            }
        }
    }

    /// Writes the bytes to a new temporary file beside the setting, which is never an existing
    /// file, and returns its path.
    fn write_temporary(&self, bytes: &[u8]) -> io::Result<PathBuf> {
        for number in 1..=NAMES_TRIED {
            let temporary = self.folder.join(format!("{FILE_NAME}.tmp-{number}"));
            match self.disk.write_new(&temporary, bytes) {
                Ok(()) => return Ok(temporary),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => {
                    self.discard(&temporary, &TEMPORARY_AFTER_WRITE);
                    return Err(error);
                }
            }
        }
        Err(io::Error::from(io::ErrorKind::AlreadyExists))
    }

    fn replace(&self, bytes: &[u8]) -> io::Result<()> {
        self.disk.create_dir_all(&self.folder)?;
        let temporary = self.write_temporary(bytes)?;
        let renamed = self
            .disk
            .sync(&temporary)
            .and_then(|()| self.disk.rename(&temporary, &self.path()));
        if renamed.is_err() {
            self.discard(&temporary, &TEMPORARY_AFTER_REPLACE);
        }
        renamed
    }
}

impl SettingsStore for SettingsFile {
    fn read(&self) -> SettingRead {
        let bytes = match self.disk.read(&self.path()) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return SettingRead::Absent,
            Err(_) => return self.set_aside(Unreadable::NotReadable),
        };
        match format::parse(&bytes) {
            Ok(setting) => SettingRead::Loaded(setting),
            Err(why) => self.set_aside(why),
        }
    }

    fn save(&self, setting: &Setting) -> Result<(), SaveFailure> {
        let failed = |error: io::Error| SaveFailure {
            path: self.path(),
            failure: error.kind(),
        };
        let bytes = format::render(setting).map_err(failed)?;
        self.replace(&bytes).map_err(failed)
    }
}
