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

#[test]
fn opening_a_project_sets_the_last_open_selection() {
    let mut session = session_of(vec![entry("/a", None)], Some(last_open("/b", "old")));
    session.set_last_open(Path::new("/a"), "walk");
    assert_eq!(session.setting().last_open, Some(last_open("/a", "walk")));
    assert_eq!(session.last_open(), Some(&last_open("/a", "walk")));
}

#[test]
fn a_refused_opening_leaves_the_last_open_selection_as_it_is() {
    let mut session = session_of(vec![entry("/a", None)], Some(last_open("/b", "old")));
    let token = session.begin_opening(PathBuf::from("/a"), "nope".into());
    assert!(session.refuse_opening(token, "No such project".into()));
    assert_eq!(session.setting().last_open, Some(last_open("/b", "old")));

    let token = session.begin_opening(PathBuf::from("/a"), "odd".into());
    assert!(session.opening_unusable(token));
    assert_eq!(session.setting().last_open, Some(last_open("/b", "old")));
}

#[test]
fn a_second_opening_replaces_the_first_and_the_first_tokens_answer_no_longer_counts() {
    let mut session = session_of(vec![entry("/a", None), entry("/b", None)], None);
    let first = session.begin_opening(PathBuf::from("/a"), "one".into());
    assert!(session.is_reading(Path::new("/a")));
    let second = session.begin_opening(PathBuf::from("/b"), "two".into());

    assert!(!session.opening_is_current(first));
    assert!(session.opening_is_current(second));
    assert!(
        !session.is_reading(Path::new("/a")),
        "the first is replaced"
    );
    assert!(session.is_reading(Path::new("/b")));
    assert!(!session.refuse_opening(first, "late".into()));
    assert_eq!(session.refusal_of(Path::new("/a")), None);
    assert!(!session.end_opening(first));
    assert!(session.end_opening(second));
    assert!(!session.is_reading(Path::new("/b")));
}

#[test]
fn removing_an_instance_drops_its_opening_and_its_pending_reopening() {
    let mut session = session_of(vec![entry("/a", None), entry("/b", None)], None);
    let token = session.begin_opening(PathBuf::from("/a"), "one".into());
    session.start_reopening(PathBuf::from("/a"));
    assert_eq!(session.pending_reopening(), Some(Path::new("/a")));

    session.remove_instance(Path::new("/a"));
    assert!(!session.opening_is_current(token));
    assert!(!session.is_reading(Path::new("/a")));
    assert_eq!(session.pending_reopening(), None);

    let other = session.begin_opening(PathBuf::from("/b"), "two".into());
    session.start_reopening(PathBuf::from("/b"));
    session.remove_instance(Path::new("/a"));
    assert!(
        session.opening_is_current(other),
        "another instance is untouched"
    );
    assert_eq!(session.pending_reopening(), Some(Path::new("/b")));
}

#[test]
fn a_refusal_shows_until_the_next_opening_under_that_instance_or_the_list_closes() {
    let mut session = session_of(vec![entry("/a", None), entry("/b", None)], None);
    let token = session.begin_opening(PathBuf::from("/a"), "nope".into());
    session.refuse_opening(token, "No such project".into());
    assert_eq!(session.refusal_of(Path::new("/a")), Some("No such project"));
    assert!(
        !session.is_reading(Path::new("/a")),
        "a refusal ends the opening"
    );

    let other = session.begin_opening(PathBuf::from("/b"), "x".into());
    session.end_opening(other);
    assert_eq!(
        session.refusal_of(Path::new("/a")),
        Some("No such project"),
        "an opening under another instance leaves it"
    );

    session.begin_opening(PathBuf::from("/a"), "again".into());
    assert_eq!(session.refusal_of(Path::new("/a")), None);
}

#[test]
fn clearing_on_close_clears_every_instances_refusal_and_unusable_line() {
    let mut session = session_of(vec![entry("/a", None), entry("/b", None)], None);
    let first = session.begin_opening(PathBuf::from("/a"), "nope".into());
    session.refuse_opening(first, "No such project".into());
    let second = session.begin_opening(PathBuf::from("/b"), "odd".into());
    session.opening_unusable(second);
    assert!(session.unusable_of(Path::new("/b")));

    session.clear_project_lines();
    assert_eq!(session.refusal_of(Path::new("/a")), None);
    assert!(!session.unusable_of(Path::new("/b")));
}

#[test]
fn an_ended_opening_remembers_the_name_that_was_asked_for() {
    let mut session = session_of(vec![entry("/a", None)], None);
    let token = session.begin_opening(PathBuf::from("/a"), "trakcer18".into());
    session.refuse_opening(token, "No such project".into());
    assert_eq!(session.asked_name_of(Path::new("/a")), Some("trakcer18"));

    let token = session.begin_opening(PathBuf::from("/a"), "odd".into());
    session.opening_unusable(token);
    assert_eq!(session.asked_name_of(Path::new("/a")), Some("odd"));

    session.clear_project_lines();
    assert_eq!(session.asked_name_of(Path::new("/a")), None);
}
