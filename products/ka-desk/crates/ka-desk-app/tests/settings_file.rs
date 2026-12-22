//! Layer 2: the settings file adapter over a real folder, and over a disk that fails one call.

mod common;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ka_desk_app::adapters::settings_file::{Disk, SettingsFile, StdDisk};
use ka_desk_core::{
    InstanceEntry, LastOpen, Setting, SettingRead, SettingsStore, Unreadable, Warning,
};

use common::composed::{compose, healthy_server};
use common::{RecordingLog, TempDir};

/// The real disk, except that the first call of one method fails, or every call of each method in
/// a list.
struct FailingDisk {
    inner: StdDisk,
    methods: Vec<&'static str>,
    every_call: bool,
    failed: AtomicBool,
}

impl FailingDisk {
    fn failing(method: &'static str) -> Box<dyn Disk> {
        Box::new(Self::new(vec![method], false))
    }

    fn failing_every_call(methods: &'static [&'static str]) -> Box<dyn Disk> {
        Box::new(Self::new(methods.to_vec(), true))
    }

    fn new(methods: Vec<&'static str>, every_call: bool) -> Self {
        Self {
            inner: StdDisk,
            methods,
            every_call,
            failed: AtomicBool::new(false),
        }
    }

    fn gate(&self, method: &str) -> io::Result<()> {
        if !self.methods.contains(&method) {
            return Ok(());
        }
        let first_failure = !self.failed.swap(true, Ordering::SeqCst);
        if self.every_call || first_failure {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied));
        }
        Ok(())
    }
}

impl Disk for FailingDisk {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.gate("read")?;
        self.inner.read(path)
    }
    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        self.gate("create_dir_all")?;
        self.inner.create_dir_all(path)
    }
    fn hard_link(&self, original: &Path, link: &Path) -> io::Result<()> {
        self.gate("hard_link")?;
        self.inner.hard_link(original, link)
    }
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.gate("remove_file")?;
        self.inner.remove_file(path)
    }
    fn write_new(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.gate("write_new")?;
        self.inner.write_new(path, bytes)
    }
    fn sync(&self, path: &Path) -> io::Result<()> {
        self.gate("sync")?;
        self.inner.sync(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.gate("rename")?;
        self.inner.rename(from, to)
    }
}

fn store(folder: &TempDir) -> SettingsFile {
    SettingsFile::new(
        folder.path().to_path_buf(),
        Box::new(StdDisk),
        Arc::new(RecordingLog::default()),
    )
}

fn entry(folder: &str, core: Option<&str>) -> InstanceEntry {
    InstanceEntry {
        folder: PathBuf::from(folder),
        chosen_core: core.map(PathBuf::from),
    }
}

fn setting() -> Setting {
    Setting {
        instances: vec![entry("/a", Some("/core")), entry("/b", None)],
        last_open: Some(LastOpen {
            instance: PathBuf::from("/a"),
            project: "tracker".into(),
        }),
    }
}

fn write(folder: &TempDir, name: &str, text: &str) {
    std::fs::write(folder.path().join(name), text).expect("the fixture is written");
}

fn read_text(folder: &TempDir, name: &str) -> String {
    std::fs::read_to_string(folder.path().join(name)).expect("the file is there")
}

fn names(folder: &TempDir) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(folder.path())
        .expect("the folder reads")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    found.sort();
    found
}

fn keys(value: &serde_json::Value) -> Vec<String> {
    let mut found: Vec<String> = value
        .as_object()
        .expect("an object")
        .keys()
        .cloned()
        .collect();
    found.sort();
    found
}

#[test]
fn a_saved_setting_reads_back_with_exactly_the_cp_28_keys() {
    let folder = TempDir::new("saved");
    store(&folder).save(&setting()).expect("the save lands");
    assert_eq!(store(&folder).read(), SettingRead::Loaded(setting()));
    let raw: serde_json::Value =
        serde_json::from_str(&read_text(&folder, "settings.json")).expect("json");
    assert_eq!(keys(&raw), ["instances", "last_open"]);
    assert_eq!(keys(&raw["instances"][0]), ["core", "folder"]);
    assert_eq!(keys(&raw["instances"][1]), ["folder"]);
    assert_eq!(keys(&raw["last_open"]), ["instance", "project"]);
}

#[test]
fn an_absent_file_reads_absent() {
    let folder = TempDir::new("absent");
    assert_eq!(store(&folder).read(), SettingRead::Absent);
}

#[test]
fn each_damaged_file_is_set_aside_and_reads_set_aside() {
    let damaged = [
        ("not json", Unreadable::NotParseable),
        ("", Unreadable::NotParseable),
        (r#"{"instances":[],"window":1}"#, Unreadable::UnknownKey),
        (
            r#"{"instances":[{"folder":"/a","found_core":"/c"}]}"#,
            Unreadable::UnknownKey,
        ),
        (
            r#"{"instances":[],"last_open":{"instance":"/a","project":"p","x":1}}"#,
            Unreadable::UnknownKey,
        ),
        (r#"{"instances":[{"core":"/c"}]}"#, Unreadable::MissingValue),
        (r#"{"instances":[{"folder":5}]}"#, Unreadable::WrongKind),
        (
            r#"{"instances":[{"folder":"relative/dir"}]}"#,
            Unreadable::WrongKind,
        ),
        (
            r#"{"instances":[],"last_open":{"instance":"/a","project":""}}"#,
            Unreadable::MissingValue,
        ),
        (
            r#"{"instances":[{"folder":"/a"},{"folder":"/a"}]}"#,
            Unreadable::WrongKind,
        ),
    ];
    for (text, why) in damaged {
        let folder = TempDir::new("damaged");
        write(&folder, "settings.json", text);
        let read = store(&folder).read();
        let SettingRead::SetAside {
            set_aside_to,
            why: found,
        } = read
        else {
            panic!("{text:?} should be set aside, got {read:?}");
        };
        assert_eq!(found, why, "{text:?}");
        assert_eq!(
            set_aside_to,
            folder.path().join("settings.unreadable-1.json")
        );
        assert_eq!(read_text(&folder, "settings.unreadable-1.json"), text);
        assert_eq!(names(&folder), ["settings.unreadable-1.json"]);
    }
}

#[test]
fn a_damaged_file_set_aside_twice_leaves_both_set_aside_files_byte_for_byte() {
    let folder = TempDir::new("twice");
    write(&folder, "settings.json", "first damage");
    assert!(matches!(
        store(&folder).read(),
        SettingRead::SetAside { .. }
    ));
    write(&folder, "settings.json", "second damage");
    assert!(matches!(
        store(&folder).read(),
        SettingRead::SetAside { .. }
    ));
    assert_eq!(
        read_text(&folder, "settings.unreadable-1.json"),
        "first damage"
    );
    assert_eq!(
        read_text(&folder, "settings.unreadable-2.json"),
        "second damage"
    );
}

#[test]
fn a_set_aside_never_overwrites_a_file_set_aside_before() {
    let folder = TempDir::new("never");
    write(&folder, "settings.unreadable-1.json", "kept");
    write(&folder, "settings.json", "damaged");
    let SettingRead::SetAside { set_aside_to, .. } = store(&folder).read() else {
        panic!("the damaged file is set aside");
    };
    assert_eq!(
        set_aside_to,
        folder.path().join("settings.unreadable-2.json")
    );
    assert_eq!(read_text(&folder, "settings.unreadable-1.json"), "kept");
}

#[test]
fn a_failed_set_aside_reads_not_set_aside_and_leaves_the_original_bytes() {
    let folder = TempDir::new("failed-link");
    write(&folder, "settings.json", "damaged");
    let failing = SettingsFile::new(
        folder.path().to_path_buf(),
        FailingDisk::failing("hard_link"),
        Arc::new(RecordingLog::default()),
    );
    let SettingRead::NotSetAside { path, why, failure } = failing.read() else {
        panic!("the set-aside failed");
    };
    assert_eq!(path, folder.path().join("settings.json"));
    assert_eq!(why, Unreadable::NotParseable);
    assert_eq!(failure, io::ErrorKind::PermissionDenied);
    assert_eq!(read_text(&folder, "settings.json"), "damaged");
    assert_eq!(names(&folder), ["settings.json"]);
}

#[test]
fn a_failed_removal_after_the_link_removes_the_link_and_reports_not_set_aside() {
    let folder = TempDir::new("failed-removal");
    write(&folder, "settings.json", "damaged");
    let failing = SettingsFile::new(
        folder.path().to_path_buf(),
        FailingDisk::failing("remove_file"),
        Arc::new(RecordingLog::default()),
    );
    assert!(matches!(failing.read(), SettingRead::NotSetAside { .. }));
    assert_eq!(names(&folder), ["settings.json"]);
    assert_eq!(read_text(&folder, "settings.json"), "damaged");
}

#[test]
fn a_pre_existing_set_aside_file_is_untouched_when_a_set_aside_fails() {
    let folder = TempDir::new("untouched");
    write(&folder, "settings.unreadable-1.json", "kept");
    write(&folder, "settings.json", "damaged");
    let failing = SettingsFile::new(
        folder.path().to_path_buf(),
        FailingDisk::failing("hard_link"),
        Arc::new(RecordingLog::default()),
    );
    assert!(matches!(failing.read(), SettingRead::NotSetAside { .. }));
    assert_eq!(read_text(&folder, "settings.unreadable-1.json"), "kept");
    assert_eq!(read_text(&folder, "settings.json"), "damaged");
}

#[test]
fn a_failed_write_sync_or_rename_leaves_the_original_bytes_and_no_temp_file() {
    for method in ["write_new", "sync", "rename"] {
        let folder = TempDir::new("failed-save");
        store(&folder)
            .save(&setting())
            .expect("the first save lands");
        let before = read_text(&folder, "settings.json");
        let failing = SettingsFile::new(
            folder.path().to_path_buf(),
            FailingDisk::failing(method),
            Arc::new(RecordingLog::default()),
        );
        let failure = failing
            .save(&Setting::default())
            .expect_err("the save fails");
        assert_eq!(
            failure.path,
            folder.path().join("settings.json"),
            "{method}"
        );
        assert_eq!(failure.failure, io::ErrorKind::PermissionDenied, "{method}");
        assert_eq!(read_text(&folder, "settings.json"), before, "{method}");
        assert_eq!(names(&folder), ["settings.json"], "{method}");
    }
}

#[test]
fn the_first_save_creates_the_folder() {
    let root = TempDir::new("first-save");
    let nested = root.path().join("Library").join("support");
    let store = SettingsFile::new(
        nested.clone(),
        Box::new(StdDisk),
        Arc::new(RecordingLog::default()),
    );
    store.save(&setting()).expect("the save lands");
    assert_eq!(store.read(), SettingRead::Loaded(setting()));
    assert!(nested.join("settings.json").is_file());
}

#[test]
fn the_loaded_setting_is_never_partial() {
    let folder = TempDir::new("partial");
    write(
        &folder,
        "settings.json",
        r#"{"instances":[{"folder":"/good"},{"folder":"relative"},{"folder":"/also-good"}]}"#,
    );
    assert!(matches!(
        store(&folder).read(),
        SettingRead::SetAside { .. }
    ));
}

#[test]
fn the_setting_holds_no_window_size_no_mark_and_no_found_core() {
    let folder = TempDir::new("keys");
    let bare = Setting {
        instances: vec![entry("/a", None)],
        last_open: None,
    };
    store(&folder).save(&bare).expect("the save lands");
    let raw: serde_json::Value =
        serde_json::from_str(&read_text(&folder, "settings.json")).expect("json");
    assert_eq!(keys(&raw), ["instances"]);
    assert_eq!(keys(&raw["instances"][0]), ["folder"]);
}

/// The value of one context key of a warning.
fn context_of(warning: &Warning, key: &str) -> Option<String> {
    warning
        .context
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.clone())
}

/// Runs `act` on a store whose disk fails every call of `methods`, over a recording log, and
/// returns the warnings it wrote.
fn warnings_when_failing(
    label: &str,
    methods: &'static [&'static str],
    act: impl FnOnce(&SettingsFile, &TempDir),
) -> Vec<Warning> {
    let folder = TempDir::new(label);
    let log = RecordingLog::default();
    let failing = SettingsFile::new(
        folder.path().to_path_buf(),
        FailingDisk::failing_every_call(methods),
        Arc::new(log.clone()),
    );
    act(&failing, &folder);
    log.warnings()
}

#[test]
fn each_of_the_three_settings_removal_failures_writes_a_warn_line() {
    // The set-aside's second name, then a temporary file after a failed write, and after a failed
    // sync: each cleanup fails because the removal itself fails.
    let set_aside = warnings_when_failing("warn-set-aside", &["remove_file"], |store, folder| {
        write(folder, "settings.json", "damaged");
        assert!(matches!(store.read(), SettingRead::NotSetAside { .. }));
    });
    let after_write =
        warnings_when_failing("warn-write", &["write_new", "remove_file"], |store, _| {
            store.save(&setting()).expect_err("the save fails");
        });
    let after_sync = warnings_when_failing("warn-sync", &["sync", "remove_file"], |store, _| {
        store.save(&setting()).expect_err("the save fails");
    });

    for (site, warnings) in [
        ("set-aside", set_aside),
        ("write", after_write),
        ("sync", after_sync),
    ] {
        assert_eq!(warnings.len(), 1, "{site}: {warnings:?}");
        assert_eq!(warnings[0].adapter, "settings_file", "{site}");
        assert!(!warnings[0].failed.is_empty(), "{site}");
        assert!(!warnings[0].continuing_because.is_empty(), "{site}");
        assert!(
            context_of(&warnings[0], "path").is_some_and(|path| path.contains("settings.")),
            "{site}: {warnings:?}"
        );
        assert_eq!(
            context_of(&warnings[0], "category").as_deref(),
            Some("permission denied"),
            "{site}"
        );
    }
}

#[test]
fn after_a_project_opens_the_settings_file_holds_exactly_instances_and_last_open_with_that_project()
{
    use ka_desk_app::adapters::journey_server::Deadlines;
    use ka_desk_core::Outcome;

    let folder = TempDir::new("opened");
    let store = SettingsFile::new(
        folder.path().to_path_buf(),
        Box::new(StdDisk),
        Arc::new(RecordingLog::default()),
    );
    let listed = InstanceEntry {
        folder: PathBuf::from("/work/kensai"),
        chosen_core: None,
    };
    store
        .save(&Setting {
            instances: vec![listed.clone()],
            last_open: None,
        })
        .expect("the setting is seeded");
    let composed = compose(
        &[("/work/kensai", "/work/core")],
        Box::new(store),
        |_| healthy_server(),
        Deadlines::default(),
    );
    composed.desk.follow_once();
    assert_eq!(
        composed
            .desk
            .open_project(Path::new("/work/kensai"), "tracker18"),
        Outcome::Done
    );

    let text = std::fs::read_to_string(folder.path().join("settings.json")).expect("it is saved");
    let value: serde_json::Value = serde_json::from_str(&text).expect("it is JSON");
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, ["instances", "last_open"]);
    let reread = SettingsFile::new(
        folder.path().to_path_buf(),
        Box::new(StdDisk),
        Arc::new(RecordingLog::default()),
    );
    assert_eq!(
        reread.read(),
        SettingRead::Loaded(Setting {
            instances: vec![listed],
            last_open: Some(LastOpen {
                instance: PathBuf::from("/work/kensai"),
                project: "tracker18".into(),
            }),
        })
    );
}
