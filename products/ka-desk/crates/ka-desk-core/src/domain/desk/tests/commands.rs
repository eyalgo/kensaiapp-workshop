//! The tests of the commands the page sends: reading the view, copying, help, and the found core.

use super::*;

#[test]
fn each_command_reaches_its_intent_and_nothing_else() {
    let desk = settled(Mocks::new(), SettingRead::Absent);
    assert!(matches!(desk.handle(read(None, None)), Reply::View(_)));

    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, None);
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(
        desk.handle(Command::AddInstance {}),
        Reply::Outcome(Outcome::Cancelled)
    );

    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), None);
    let desk = settled(mocks, loaded(&["/a"]));
    let choose = Command::ChooseInstanceCore {
        instance: PathBuf::from("/a"),
    };
    assert_eq!(desk.handle(choose), Reply::Outcome(Outcome::Cancelled));

    let mut mocks = Mocks::new();
    mocks.saving(Vec::new());
    let desk = settled(mocks, loaded(&["/a"]));
    let remove = Command::RemoveInstance {
        instance: PathBuf::from("/a"),
    };
    assert_eq!(desk.handle(remove), Reply::Outcome(Outcome::Done));

    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(copying(CopyTarget::KensaiappAddress));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));

    let mut mocks = Mocks::new();
    mocks
        .help
        .expect_hand_address_to_browser()
        .times(1)
        .returning(|| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(Command::OpenKensaiappHelp {});
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn read_view_with_check_tools_again_looks_again() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", 1);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = mocks.open();
    desk.first_look();
    let before = desk.wait_for_view(None);
    assert!(matches!(before.body, Body::MissingTools { .. }));
    let asked = read(Some(before.revision), Some(ViewAsk::CheckToolsAgain));
    let view = view_of(desk.handle(asked));
    assert!(matches!(view.body, Body::FirstUse { .. }));
    assert!(view.revision > before.revision);
}

#[test]
fn read_view_with_close_notice_closes_it_and_returns_with_a_new_revision() {
    let mut mocks = Mocks::new();
    mocks.log.expect_failure().times(1).return_const(());
    let desk = settled(mocks, set_aside());
    let before = desk.wait_for_view(None);
    assert!(before.notice.is_some());
    let closed = view_of(desk.handle(read(Some(before.revision), Some(ViewAsk::CloseNotice))));
    assert!(closed.notice.is_none());
    assert!(closed.revision > before.revision);
    let again = view_of(desk.handle(read(Some(closed.revision), Some(ViewAsk::CloseNotice))));
    assert!(again.revision > closed.revision);
}

#[test]
fn read_view_returns_only_after_the_asked_revision() {
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    let (sender, receiver) = mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| sender.send(view_of(desk.handle(read(Some(1), None))).revision));
        assert!(receiver.recv_timeout(Duration::from_millis(100)).is_err());
        desk.publish();
        assert_eq!(receiver.recv(), Ok(2));
    });
    assert_eq!(view_of(desk.handle(read(Some(0), None))).revision, 2);
}

#[test]
fn copy_path_of_the_notice_copies_its_path() {
    let mut mocks = Mocks::new();
    mocks.log.expect_failure().times(1).return_const(());
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == "/support/settings.unreadable-1.json")
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, set_aside());
    let reply = desk.handle(copying(CopyTarget::NoticePath));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn copy_path_of_the_address_copies_the_fixed_address() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == crate::ports::KENSAIAPP_ADDRESS)
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(copying(CopyTarget::KensaiappAddress));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn copy_path_of_a_listed_instance_copies_its_folder_and_of_an_unlisted_one_nothing() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == "/a")
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, loaded(&["/a"]));
    let listed = desk.handle(copying(CopyTarget::InstancePath(PathBuf::from("/a"))));
    assert_eq!(listed, Reply::Outcome(Outcome::Done));
    let unlisted = desk.handle(copying(CopyTarget::InstancePath(PathBuf::from("/other"))));
    assert_eq!(unlisted, Reply::Outcome(Outcome::Refused));
}

#[test]
fn copy_path_of_an_unlisted_instance_replies_refused_and_copies_nothing() {
    let mut mocks = Mocks::new();
    mocks.clipboard.expect_copy_text().never();
    let desk = settled(mocks, loaded(&["/a"]));
    let reply = desk.handle(copying(CopyTarget::InstancePath(PathBuf::from("/other"))));
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));
    let no_notice = desk.handle(copying(CopyTarget::NoticePath));
    assert_eq!(no_notice, Reply::Outcome(Outcome::Refused));
}

#[test]
fn a_failed_copy_logs_one_line_and_replies_refused() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .times(1)
        .returning(|_| Err(NativeFailure::Unavailable));
    mocks.logs(Failure::CopyFailed {
        failure: NativeFailure::Unavailable,
    });
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(copying(CopyTarget::KensaiappAddress));
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));
}

#[test]
fn open_help_calls_the_help_port_once_with_no_destination() {
    let mut mocks = Mocks::new();
    mocks
        .help
        .expect_hand_address_to_browser()
        .times(1)
        .returning(|| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(Command::OpenKensaiappHelp {});
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn a_failed_help_handoff_logs_one_line() {
    let mut mocks = Mocks::new();
    mocks
        .help
        .expect_hand_address_to_browser()
        .times(1)
        .returning(|| Err(NativeFailure::Refused));
    mocks.logs(Failure::HelpHandoffFailed {
        failure: NativeFailure::Refused,
    });
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(Command::OpenKensaiappHelp {});
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));
}

#[test]
fn found_core_holds_what_canonical_folder_returns_after_the_look() {
    let mut mocks = Mocks::new().reading(loaded(&["/here"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.cores_serving("/core-link");
    mocks.canonical_resolving(&["/core-link"], "/real/core");
    let desk = mocks.open();
    desk.first_look();
    let state = desk.lock();
    assert_eq!(
        state.session.instances()[0].found_core,
        Some(PathBuf::from("/real/core"))
    );
}

#[test]
fn found_core_holds_what_canonical_folder_returns_after_choosing_a_core() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("/new-core"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Usable);
    mocks.canonical_resolving(&["/new-core"], "/real/core");
    mocks.saving(vec![entry("/a", Some("/new-core"))]);
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Done);
    let state = desk.lock();
    assert_eq!(
        state.session.instances()[0].found_core,
        Some(PathBuf::from("/real/core"))
    );
    assert_eq!(
        state.session.setting().instances,
        vec![entry("/a", Some("/new-core"))],
        "the kept core is the folder as chosen"
    );
}

#[test]
fn two_instances_with_cores_that_share_a_canonical_path_hold_the_same_found_core() {
    let mut mocks = Mocks::new().reading(loaded(&["/a", "/b"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.cores.expect_instance_present().return_const(true);
    mocks.cores.expect_core_line().returning(|instance| {
        let core = if instance == Path::new("/a") {
            "/link/core"
        } else {
            "/other/link/core"
        };
        CoreLine::Names(PathBuf::from(core))
    });
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Usable);
    mocks.canonical_resolving(&["/link/core", "/other/link/core"], "/real/core");
    let desk = mocks.open();
    desk.first_look();
    let state = desk.lock();
    let found: Vec<_> = state
        .session
        .instances()
        .iter()
        .map(|listed| listed.found_core.clone())
        .collect();
    assert_eq!(found, vec![Some(PathBuf::from("/real/core")); 2]);
}
