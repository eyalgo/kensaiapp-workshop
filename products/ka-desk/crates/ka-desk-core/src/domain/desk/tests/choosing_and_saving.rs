//! The tests of choosing an instance and a core, removing one, and saving the setting.

use super::*;

#[test]
fn cancelling_the_instance_chooser_saves_nothing_and_replies_cancelled() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, None);
    mocks.settings.expect_save().never();
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Cancelled);
    assert!(desk.lock().session.instances().is_empty());
    assert!(!desk.lock().session.chooser_open);
}

#[test]
fn the_save_comes_before_every_core_lookup() {
    let mut sequence = mockall::Sequence::new();
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/new"));
    mocks
        .settings
        .expect_save()
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|_| Ok(()));
    mocks
        .cores
        .expect_instance_present()
        .times(1)
        .in_sequence(&mut sequence)
        .return_const(true);
    mocks
        .cores
        .expect_core_line()
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|_| CoreLine::Names(PathBuf::from("/core")));
    mocks
        .cores
        .expect_check_core()
        .times(1)
        .in_sequence(&mut sequence)
        .return_const(CoreCheck::Usable);
    mocks
        .cores
        .expect_canonical_folder()
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|folder| folder.to_path_buf());
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Done);
}

#[test]
fn a_found_core_is_never_in_a_saved_setting() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/new"));
    mocks.saving(vec![entry("/new", None)]);
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Done);
    let state = desk.lock();
    assert_eq!(
        state.session.instances()[0].found_core,
        Some(PathBuf::from("/core"))
    );
    assert_eq!(state.session.setting().instances, vec![entry("/new", None)]);
}

#[test]
fn adding_an_instance_closes_the_notice() {
    let mut mocks = Mocks::new();
    mocks.logs(Failure::SettingUnreadable {
        set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
        why: Unreadable::NotParseable,
    });
    mocks.choosing(INSTANCE_TITLE, Some("/new"));
    mocks.saving(vec![entry("/new", None)]);
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    let read = SettingRead::SetAside {
        set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
        why: Unreadable::NotParseable,
    };
    let desk = settled(mocks, read);
    assert!(desk.wait_for_view(None).notice.is_some());
    desk.add_instance();
    assert!(desk.wait_for_view(None).notice.is_none());
}

#[test]
fn adding_a_folder_already_listed_saves_nothing_and_replies_done() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/a"));
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.add_instance(), Outcome::Done);
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None)]
    );
}

#[test]
fn a_folder_that_is_not_an_instance_is_listed_and_not_refused() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/not-kensaiapp"));
    mocks.saving(vec![entry("/not-kensaiapp", None)]);
    mocks.cores.expect_instance_present().return_const(true);
    mocks
        .cores
        .expect_core_line()
        .return_const(CoreLine::Absent);
    mocks.cores.expect_own_core_folder().return_const(None);
    mocks.logs(Failure::CoreNotFound {
        instance: PathBuf::from("/not-kensaiapp"),
    });
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Done);
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::CoreChoosing { .. }
    ));
}

#[test]
fn a_refused_chosen_core_leaves_the_saved_setting_untouched_and_shows_the_refusal() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("/bad"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::LacksEntries);
    mocks.logs(Failure::ChosenCoreRefused {
        instance: PathBuf::from("/a"),
        check: CoreCheck::LacksEntries,
    });
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Refused);
    let Body::CoreChoosing { refusal, .. } = desk.wait_for_view(None).body else {
        panic!("the choosing screen stays");
    };
    assert_eq!(refusal.as_deref(), Some(words::CHOSEN_FOLDER_REFUSED));
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None)]
    );
}

#[test]
fn a_relative_chosen_core_is_refused() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("relative/core"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Relative);
    mocks.log.expect_failure().return_const(());
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Refused);
}

#[test]
fn a_usable_chosen_core_is_saved_in_place_of_the_kept_one() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("/new-core"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Usable);
    mocks.canonical_is_the_folder_itself();
    mocks.saving(vec![entry("/a", Some("/new-core"))]);
    let read = SettingRead::Loaded(Setting {
        instances: vec![entry("/a", Some("/old-core"))],
        last_open: None,
    });
    let desk = settled(mocks, read);
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Done);
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::ProjectList { .. }
    ));
}

#[test]
fn cancelling_the_core_chooser_changes_nothing() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), None);
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    let before = desk.wait_for_view(None).revision;
    assert_eq!(
        desk.choose_instance_core(Path::new("/a")),
        Outcome::Cancelled
    );
    assert_eq!(desk.wait_for_view(None).revision, before);
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None)]
    );
}

#[test]
fn removing_drops_the_entry_with_its_chosen_core_and_saves() {
    let mut mocks = Mocks::new();
    mocks.saving(vec![entry("/b", None)]);
    let read = SettingRead::Loaded(Setting {
        instances: vec![entry("/a", Some("/core")), entry("/b", None)],
        last_open: None,
    });
    let desk = settled(mocks, read);
    assert_eq!(desk.remove_instance(Path::new("/a")), Outcome::Done);
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/b", None)]
    );
}

#[test]
fn removing_an_unlisted_id_replies_refused() {
    let mut mocks = Mocks::new();
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    let before = desk.wait_for_view(None).revision;
    assert_eq!(desk.remove_instance(Path::new("/other")), Outcome::Refused);
    assert_eq!(desk.wait_for_view(None).revision, before);
}

#[test]
fn a_failed_save_shows_the_line_logs_once_and_keeps_the_change_for_the_session() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/b"));
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    mocks
        .settings
        .expect_save()
        .times(1)
        .returning(|_| Err(save_failure()));
    mocks.logs(Failure::SaveFailed {
        path: PathBuf::from("/support/settings.json"),
        failure: std::io::ErrorKind::StorageFull,
    });
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.add_instance(), Outcome::Done);
    let view = desk.wait_for_view(None);
    assert_eq!(view.list_status.as_deref(), Some(words::SAVE_FAILED));
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None), entry("/b", None)]
    );
}

#[test]
fn a_removal_whose_save_fails_still_removes_the_instance_for_the_session() {
    let mut mocks = Mocks::new();
    mocks
        .settings
        .expect_save()
        .times(1)
        .returning(|_| Err(save_failure()));
    mocks.log.expect_failure().times(1).return_const(());
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.remove_instance(Path::new("/a")), Outcome::Done);
    assert!(desk.lock().session.instances().is_empty());
    assert_eq!(
        desk.wait_for_view(None).list_status.as_deref(),
        Some(words::SAVE_FAILED)
    );
}

#[test]
fn in_refusing_mode_no_save_reaches_the_store_and_the_screen_says_changes_will_not_be_kept() {
    let mut mocks = Mocks::new();
    mocks.log.expect_failure().times(1).return_const(());
    mocks.choosing(INSTANCE_TITLE, Some("/a"));
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    mocks.settings.expect_save().never();
    let read = SettingRead::NotSetAside {
        path: PathBuf::from("/support/settings.json"),
        why: Unreadable::NotParseable,
        failure: std::io::ErrorKind::PermissionDenied,
    };
    let desk = settled(mocks, read);
    assert_eq!(desk.add_instance(), Outcome::Done);
    let view = desk.wait_for_view(None);
    assert_eq!(view.list_status.as_deref(), Some(words::SAVES_BLOCKED));
    assert_eq!(desk.lock().session.instances().len(), 1);
}

#[test]
fn every_save_carries_the_last_open_selection_as_read() {
    let last_open = LastOpen {
        instance: PathBuf::from("/gone"),
        project: "tracker".into(),
    };
    let expected = Some(last_open.clone());
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/b"));
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    mocks
        .settings
        .expect_save()
        .withf(move |setting| setting.last_open == expected)
        .times(2)
        .returning(|_| Ok(()));
    let read = SettingRead::Loaded(Setting {
        instances: vec![entry("/a", None)],
        last_open: Some(last_open),
    });
    let desk = settled(mocks, read);
    desk.add_instance();
    desk.remove_instance(Path::new("/a"));
}

#[test]
fn a_second_chooser_request_while_one_is_open_replies_busy() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let mut mocks = Mocks::new();
    mocks
        .chooser
        .expect_choose_folder()
        .times(1)
        .return_once(move |_| {
            entered_tx.send(()).ok();
            release_rx.recv().ok();
            None
        });
    let desk = settled(mocks, loaded(&["/a"]));
    std::thread::scope(|scope| {
        let first = scope.spawn(|| desk.add_instance());
        entered_rx.recv().expect("the chooser opened");
        assert_eq!(desk.add_instance(), Outcome::Busy);
        assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Busy);
        release_tx.send(()).expect("the chooser is waiting");
        assert_eq!(
            first.join().expect("the first request ended"),
            Outcome::Cancelled
        );
    });
}
