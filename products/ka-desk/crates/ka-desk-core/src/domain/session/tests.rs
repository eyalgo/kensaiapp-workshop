use std::path::{Path, PathBuf};

use super::{Presence, SaveMode, Session};
use crate::domain::{InstanceEntry, LastOpen, Setting};

fn entry(folder: &str, core: Option<&str>) -> InstanceEntry {
    InstanceEntry {
        folder: PathBuf::from(folder),
        chosen_core: core.map(PathBuf::from),
    }
}

fn session_of(entries: Vec<InstanceEntry>, last_open: Option<LastOpen>) -> Session {
    let setting = Setting {
        instances: entries,
        last_open,
    };
    Session::new(setting, SaveMode::Normal, None)
}

fn last_open(instance: &str, project: &str) -> LastOpen {
    LastOpen {
        instance: PathBuf::from(instance),
        project: project.into(),
    }
}

#[test]
fn adding_a_folder_appends_an_entry_with_no_core() {
    let mut session = session_of(vec![entry("/a", None)], None);
    assert!(session.add_instance(PathBuf::from("/b")));
    assert_eq!(
        session.setting().instances,
        vec![entry("/a", None), entry("/b", None)]
    );
}

#[test]
fn adding_a_folder_already_listed_leaves_the_list_as_it_was() {
    let mut session = session_of(vec![entry("/a", Some("/core"))], None);
    assert!(!session.add_instance(PathBuf::from("/a")));
    assert_eq!(
        session.setting().instances,
        vec![entry("/a", Some("/core"))]
    );
}

#[test]
fn removing_an_instance_drops_its_entry_with_its_kept_core() {
    let mut session = session_of(vec![entry("/a", Some("/core")), entry("/b", None)], None);
    assert!(session.remove_instance(Path::new("/a")));
    assert_eq!(session.setting().instances, vec![entry("/b", None)]);
    assert!(!session.remove_instance(Path::new("/a")));
}

#[test]
fn the_setting_built_holds_only_folders_kept_cores_and_the_last_open_as_read() {
    let read = Some(last_open("/a", "walk"));
    let mut session = session_of(
        vec![entry("/a", Some("/kept")), entry("/b", None)],
        read.clone(),
    );
    session.instances_mut()[0].found_core = Some(PathBuf::from("/found"));
    session.instances_mut()[1].presence = Presence::Missing;
    let expected = Setting {
        instances: vec![entry("/a", Some("/kept")), entry("/b", None)],
        last_open: read,
    };
    assert_eq!(session.setting(), expected);
}

#[test]
fn the_last_open_selection_is_written_back_as_read_even_when_it_names_a_removed_instance() {
    let read = Some(last_open("/a", "walk"));
    let mut session = session_of(vec![entry("/a", None)], read.clone());
    session.remove_instance(Path::new("/a"));
    assert_eq!(session.setting().last_open, read);
}

#[test]
fn the_session_never_sets_the_last_open_selection() {
    let mut session = session_of(vec![], None);
    session.add_instance(PathBuf::from("/a"));
    session.remove_instance(Path::new("/a"));
    assert_eq!(session.setting().last_open, None);
}

#[test]
fn a_session_in_refusing_mode_reports_it() {
    let refusing = Session::new(Setting::default(), SaveMode::Refusing, None);
    assert_eq!(refusing.save_mode(), SaveMode::Refusing);
    assert_eq!(session_of(vec![], None).save_mode(), SaveMode::Normal);
}
