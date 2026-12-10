//! The tests of the first look: the login shell, the tools, Check again and coming to the front.

use super::*;

#[test]
fn a_failed_login_shell_looks_on_the_start_path_and_logs_one_line() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks
        .login
        .expect_login_path()
        .times(1)
        .return_once(|| LoginPath::Failed(LoginFailure::Exited(Some(1))));
    mocks.logs(Failure::LoginShellFailed(LoginFailure::Exited(Some(1))));
    mocks
        .finder
        .expect_executables_named()
        .withf(|path, _| path.folders() == [PathBuf::from("/start")])
        .times(3)
        .returning(|_, program| vec![PathBuf::from(format!("/start/{program}"))]);
    let desk = mocks.open_on(&["/start"]);
    desk.first_look();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn a_timed_out_login_shell_does_the_same() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks
        .login
        .expect_login_path()
        .times(1)
        .return_once(|| LoginPath::Failed(LoginFailure::TimedOut));
    mocks.logs(Failure::LoginShellFailed(LoginFailure::TimedOut));
    mocks.finder_missing("claude", 0);
    let desk = mocks.open_on(&["/start"]);
    desk.first_look();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn a_missing_instance_gets_no_core_lookup() {
    let mut mocks = Mocks::new().reading(loaded(&["/gone"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.instances_present(&[]);
    let desk = mocks.open();
    desk.first_look();
    let view = desk.wait_for_view(None);
    let Body::ProjectList { instances } = view.body else {
        panic!("a missing instance is listed");
    };
    assert_eq!(instances[0].missing.as_deref(), Some(words::MISSING));
}

#[test]
fn the_first_look_ends_with_the_body_that_cp_2_gives() {
    let mut mocks = Mocks::new().reading(loaded(&["/here"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.instances_present(&["/here"]);
    mocks
        .cores
        .expect_core_line()
        .return_const(CoreLine::Absent);
    mocks.cores.expect_own_core_folder().return_const(None);
    mocks.logs(Failure::CoreNotFound {
        instance: PathBuf::from("/here"),
    });
    let desk = mocks.open();
    desk.first_look();
    let view = desk.wait_for_view(None);
    assert!(matches!(view.body, Body::CoreChoosing { .. }));
    assert_eq!(view.title, words::TITLE_CORE_CHOOSING);
}

#[test]
fn a_desk_built_with_a_shared_log_writes_a_failure_through_it() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", usize::MAX);
    let mut log = MockLog::new();
    log.expect_failure()
        .withf(|failure| failure.what() == "tool_missing")
        .times(1)
        .return_const(());
    let shared: Arc<dyn Log> = Arc::new(log);
    let mut ports = mocks.ports();
    ports.log = Arc::clone(&shared);

    let desk = Desk::open(ports, SearchPath::default());
    desk.first_look();
    drop(desk);

    // The test now holds the one log the desk wrote through; dropping it checks the expectation.
    assert_eq!(Arc::strong_count(&shared), 1);
}

#[test]
fn a_missing_tool_is_logged_once_and_named() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", usize::MAX);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = mocks.open();
    desk.first_look();
    let Body::MissingTools { tools, .. } = desk.wait_for_view(None).body else {
        panic!("a missing tool shows its screen");
    };
    assert_eq!(
        tools
            .iter()
            .map(|tool| tool.name.as_str())
            .collect::<Vec<_>>(),
        ["uv"]
    );
}

#[test]
fn check_again_never_calls_login_path_again() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", 1);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = mocks.open();
    desk.first_look();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::MissingTools { .. }
    ));
    desk.check_tools_again();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn check_again_shows_the_checking_line_while_it_looks_then_follows_cp_2() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let looks = AtomicUsize::new(0);
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    mocks
        .finder
        .expect_executables_named()
        .returning(move |_, program| {
            if program != "uv" {
                return vec![PathBuf::from(format!("/bin/{program}"))];
            }
            match looks.fetch_add(1, Ordering::SeqCst) {
                0 => Vec::new(),
                _ => {
                    entered_tx.send(()).ok();
                    release_rx.recv().ok();
                    vec![PathBuf::from("/bin/uv")]
                }
            }
        });
    let desk = mocks.open();
    desk.first_look();
    let before = desk.wait_for_view(None).revision;
    std::thread::scope(|scope| {
        let again = scope.spawn(|| desk.check_tools_again());
        entered_rx.recv().expect("the second look began");
        let during = desk.wait_for_view(Some(before));
        let Body::MissingTools { looking, .. } = during.body else {
            panic!("the screen stays while it looks");
        };
        assert_eq!(looking.as_deref(), Some(words::CHECKING_AGAIN));
        release_tx.send(()).expect("the look is waiting");
        again.join().expect("the look ended");
    });
    let after = desk.wait_for_view(None);
    assert_eq!(after.revision, before + 2);
    assert!(matches!(after.body, Body::FirstUse { .. }));
}

// CP-11: "each time ka-desk's window comes to the front, ka-desk looks for each tool again… While
// it looks, the screen says it is checking", and change_text.md gives the line for both triggers.
#[test]
fn coming_to_the_front_shows_the_checking_line_while_it_looks_then_follows_cp_2() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let looks = AtomicUsize::new(0);
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    mocks
        .finder
        .expect_executables_named()
        .returning(move |_, program| {
            if program != "uv" {
                return vec![PathBuf::from(format!("/bin/{program}"))];
            }
            match looks.fetch_add(1, Ordering::SeqCst) {
                0 => Vec::new(),
                _ => {
                    entered_tx.send(()).ok();
                    release_rx.recv().ok();
                    vec![PathBuf::from("/bin/uv")]
                }
            }
        });
    let desk = mocks.open();
    desk.first_look();
    let before = desk.wait_for_view(None).revision;
    std::thread::scope(|scope| {
        // Owned here, so a failed assertion drops it and the waiting look ends with the scope.
        let release_tx = release_tx;
        let front = scope.spawn(|| desk.window_came_to_front());
        entered_rx.recv().expect("the second look began");
        // The checking line is published before the look starts, so it is the view now.
        let during = desk.wait_for_view(None);
        assert_eq!(during.revision, before + 1);
        let Body::MissingTools { looking, .. } = during.body else {
            panic!("the screen stays while it looks");
        };
        assert_eq!(looking.as_deref(), Some(words::CHECKING_AGAIN));
        release_tx.send(()).expect("the look is waiting");
        front.join().expect("the look ended");
    });
    let after = desk.wait_for_view(None);
    assert_eq!(after.revision, before + 2);
    assert!(matches!(after.body, Body::FirstUse { .. }));
}

#[test]
fn coming_to_the_front_looks_again_only_while_a_tool_is_missing() {
    let mut nothing_missing = Mocks::new().reading(SettingRead::Absent);
    nothing_missing.login_taking(&["/bin"]);
    nothing_missing
        .finder
        .expect_executables_named()
        .times(3)
        .returning(|_, program| vec![PathBuf::from(format!("/bin/{program}"))]);
    let desk = nothing_missing.open();
    desk.first_look();
    desk.window_came_to_front();

    let mut one_missing = Mocks::new().reading(SettingRead::Absent);
    one_missing.login_taking(&["/bin"]);
    one_missing.finder_missing("uv", 1);
    one_missing.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = one_missing.open();
    desk.first_look();
    desk.window_came_to_front();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn coming_to_the_front_before_the_first_look_ends_does_nothing() {
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    desk.window_came_to_front();
    assert_eq!(desk.wait_for_view(None).revision, 1);
}

#[test]
fn while_the_first_look_waits_in_the_login_port_other_commands_are_served() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks
        .login
        .expect_login_path()
        .times(1)
        .return_once(move || {
            entered_tx.send(()).ok();
            release_rx.recv().ok();
            LoginPath::Taken(SearchPath::new(vec![PathBuf::from("/bin")]))
        });
    mocks.finder_missing("claude", 0);
    mocks
        .clipboard
        .expect_copy_text()
        .times(1)
        .returning(|_| Ok(()));
    let desk = mocks.open();
    std::thread::scope(|scope| {
        let look = scope.spawn(|| desk.first_look());
        entered_rx
            .recv()
            .expect("the first look reached the login port");
        let read = desk.handle(Command::ReadView {
            after: None,
            ask: None,
        });
        let Reply::View(view) = read else {
            panic!("read_view answers with the view");
        };
        assert!(matches!(view.body, Body::CheckingTools { .. }));
        let copy = desk.handle(Command::CopyPath {
            target: CopyTarget::KensaiappAddress,
        });
        assert_eq!(copy, Reply::Outcome(Outcome::Done));
        release_tx.send(()).expect("the login port is waiting");
        look.join().expect("the first look ended");
    });
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}
