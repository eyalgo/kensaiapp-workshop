//! Reads, sets aside or atomically replaces ka-desk's one settings file (CP-28 to CP-33).

mod disk;
mod format;

use std::io;
use std::path::PathBuf;

pub use disk::{Disk, StdDisk};
use ka_desk_core::{SaveFailure, Setting, SettingRead, SettingsStore, Unreadable};

/// The file's name inside the settings folder.
const FILE_NAME: &str = "settings.json";
/// How many names a set-aside or a temporary file tries before giving up.
const NAMES_TRIED: u32 = 1000;

/// The settings file `<folder>/settings.json`, reached through a [`Disk`].
pub struct SettingsFile {
    folder: PathBuf,
    disk: Box<dyn Disk>,
}

impl SettingsFile {
    pub fn new(folder: PathBuf, disk: Box<dyn Disk>) -> Self {
        Self { folder, disk }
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
                self.disk.remove_file(&aside).ok();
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
                    self.disk.remove_file(&temporary).ok();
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
            self.disk.remove_file(&temporary).ok();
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
