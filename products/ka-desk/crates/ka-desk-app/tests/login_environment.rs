//! Layer 2: the login-shell adapter over fake shells and a fake `xcode-select` the test writes
//! into its temporary folder.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ka_desk_app::adapters::login_environment::{
    LOGIN_SHELL_LIMIT, LoginShell, PATH_BEGIN, PATH_END, XCODE_SELECT,
};
use ka_desk_core::{DeveloperTools, LoginEnvironment, LoginFailure, LoginPath, SearchPath};
use nix::errno::Errno;
use nix::sys::signal::kill;
use nix::unistd::Pid;

use common::{RecordingLog, TempDir};

/// Writing a program and starting another from a second thread can make the kernel refuse the
/// start as "text file busy", so each test runs its programs one at a time.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn fake_program(folder: &Path, name: &str, body: &str) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("program is written");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("mode is set");
    path
}

fn shell_printing(root: &TempDir, body: &str) -> LoginShell {
    let shell = fake_program(root.path(), "fake-shell", body);
    LoginShell::new(
        shell,
        root.path().join("no-xcode-select"),
        Duration::from_secs(5),
        Arc::new(RecordingLog::default()),
    )
}

fn marked(path_value: &str) -> String {
    format!("echo {PATH_BEGIN}\necho '{path_value}'\necho {PATH_END}")
}

#[test]
fn noise_around_the_markers_gives_only_path() {
    let _alone = one_at_a_time();
    let root = TempDir::new("noise");
    let body = format!(
        "echo 'Last login: today'\necho 'motd noise'\n{}\necho 'goodbye'",
        marked("/usr/bin:/opt/uv/bin")
    );

    let path = shell_printing(&root, &body).login_path();

    assert_eq!(
        path,
        LoginPath::Taken(SearchPath::new(vec![
            PathBuf::from("/usr/bin"),
            PathBuf::from("/opt/uv/bin")
        ]))
    );
}

#[test]
fn an_exit_with_an_error_gives_exited() {
    let _alone = one_at_a_time();
    let root = TempDir::new("exit-error");
    let body = format!("{}\nexit 3", marked("/usr/bin"));

    assert_eq!(
        shell_printing(&root, &body).login_path(),
        LoginPath::Failed(LoginFailure::Exited(Some(3)))
    );
}

#[test]
fn a_shell_printing_no_markers_gives_printed_no_path() {
    let _alone = one_at_a_time();
    let root = TempDir::new("no-markers");

    assert_eq!(
        shell_printing(&root, "echo '/usr/bin:/bin'").login_path(),
        LoginPath::Failed(LoginFailure::PrintedNoPath)
    );
}

#[test]
fn a_shell_printing_the_begin_marker_only_gives_printed_no_path() {
    let _alone = one_at_a_time();
    let root = TempDir::new("begin-only");
    let body = format!("echo {PATH_BEGIN}\necho '/usr/bin'");

    assert_eq!(
        shell_printing(&root, &body).login_path(),
        LoginPath::Failed(LoginFailure::PrintedNoPath)
    );
}

#[test]
fn an_empty_value_between_the_markers_gives_printed_no_path() {
    let _alone = one_at_a_time();
    let root = TempDir::new("empty-path");

    assert_eq!(
        shell_printing(&root, &marked("")).login_path(),
        LoginPath::Failed(LoginFailure::PrintedNoPath)
    );
}

/// Waits for the process to be gone: a killed one that is not our child is reaped by init.
fn wait_until_gone(pid: i32) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if kill(Pid::from_raw(pid), None) == Err(Errno::ESRCH) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn a_shell_that_never_exits_gives_timed_out_within_the_limit_and_a_margin_and_its_group_is_ended() {
    let _alone = one_at_a_time();
    let root = TempDir::new("never-exits");
    let pid_file = root.path().join("grandchild.pid");
    let body = format!("sleep 1000 &\necho $! > '{}'\nwait", pid_file.display());
    // Use the real start budget, rather than assuming the fixture starts within 600ms (CP-9).
    let limit = LOGIN_SHELL_LIMIT;
    let shell = fake_program(root.path(), "fake-shell", &body);
    let login = LoginShell::new(
        shell,
        root.path().join("no-xcode-select"),
        limit,
        Arc::new(RecordingLog::default()),
    );

    let started = Instant::now();
    let path = login.login_path();
    let took = started.elapsed();

    assert_eq!(path, LoginPath::Failed(LoginFailure::TimedOut));
    assert!(took >= limit, "gave up early, after {took:?}");
    assert!(took < limit + Duration::from_secs(3), "took {took:?}");
    let pid: i32 = fs::read_to_string(&pid_file)
        .expect("the shell started a child before the limit")
        .trim()
        .parse()
        .expect("the child's number");
    assert!(wait_until_gone(pid), "the shell's child is still running");
}

#[test]
fn a_shell_that_cannot_start_gives_could_not_start() {
    let _alone = one_at_a_time();
    let root = TempDir::new("cannot-start");
    let not_a_program = root.path().join("not-a-program");
    fs::write(&not_a_program, "text").expect("file is written");
    let login = LoginShell::new(
        not_a_program,
        root.path().join("no-xcode-select"),
        Duration::from_secs(5),
        Arc::new(RecordingLog::default()),
    );

    assert!(matches!(
        login.login_path(),
        LoginPath::Failed(LoginFailure::CouldNotStart(_))
    ));
}

#[test]
fn an_exported_token_is_in_no_result() {
    let _alone = one_at_a_time();
    let root = TempDir::new("token");
    let leaking = "export API_TOKEN=fake-token-777\necho \"$API_TOKEN\"\nenv";
    let taken = format!("{leaking}\n{}\necho \"$API_TOKEN\"", marked("/usr/bin"));
    let failed = format!("{leaking}\nexit 2");
    let printed_nothing = format!("{leaking}\necho {PATH_BEGIN}\necho \"$API_TOKEN\"");

    for body in [taken, failed, printed_nothing] {
        let shown = format!("{:?}", shell_printing(&root, &body).login_path());
        assert!(!shown.contains("fake-token"), "{shown}");
    }
}

fn login_with_xcode_select(root: &TempDir, body: &str) -> LoginShell {
    let xcode_select = fake_program(root.path(), "xcode-select", body);
    LoginShell::new(
        root.path().join("no-shell"),
        xcode_select,
        Duration::from_secs(5),
        Arc::new(RecordingLog::default()),
    )
}

#[test]
fn a_failing_xcode_select_gives_absent() {
    let _alone = one_at_a_time();
    let root = TempDir::new("xcode-fails");
    let tools = root.path().join("tools");
    fs::create_dir_all(tools.join("usr/bin")).expect("folder is made");
    fs::write(tools.join("usr/bin/git"), "").expect("git is written");
    let body = format!("echo '{}'\nexit 1", tools.display());

    assert_eq!(
        login_with_xcode_select(&root, &body).developer_tools(),
        DeveloperTools::Absent
    );
}

#[test]
fn xcode_select_printing_a_folder_without_usr_bin_git_gives_absent() {
    let _alone = one_at_a_time();
    let root = TempDir::new("xcode-no-git");
    let tools = root.path().join("tools");
    fs::create_dir_all(tools.join("usr/bin")).expect("folder is made");
    let body = format!("echo '{}'", tools.display());

    assert_eq!(
        login_with_xcode_select(&root, &body).developer_tools(),
        DeveloperTools::Absent
    );
}

#[test]
fn xcode_select_printing_a_folder_with_usr_bin_git_gives_present() {
    let _alone = one_at_a_time();
    let root = TempDir::new("xcode-with-git");
    let tools = root.path().join("tools");
    fs::create_dir_all(tools.join("usr/bin")).expect("folder is made");
    fs::write(tools.join("usr/bin/git"), "").expect("git is written");
    let body = format!("[ \"$1\" = \"-p\" ] || exit 9\necho '{}'", tools.display());

    assert_eq!(
        login_with_xcode_select(&root, &body).developer_tools(),
        DeveloperTools::Present
    );
}

#[test]
fn an_xcode_select_that_cannot_start_gives_absent() {
    let _alone = one_at_a_time();
    let root = TempDir::new("xcode-gone");
    let login = LoginShell::new(
        root.path().join("no-shell"),
        root.path().join("no-xcode-select"),
        Duration::from_secs(5),
        Arc::new(RecordingLog::default()),
    );

    assert_eq!(login.developer_tools(), DeveloperTools::Absent);
}

#[test]
fn the_real_defaults_are_the_documented_ones() {
    assert_eq!(XCODE_SELECT, "/usr/bin/xcode-select");
    assert_eq!(LOGIN_SHELL_LIMIT, Duration::from_secs(10));
    if let Some(shell) = LoginShell::account_shell(&RecordingLog::default()) {
        assert!(shell.is_absolute(), "{shell:?}");
    }
}

#[test]
fn the_login_shell_failures_a_test_can_make_happen_each_write_a_warn_line() {
    let _alone = one_at_a_time();
    let root = TempDir::new("warn-xcode-select");
    let never_exits = fake_program(root.path(), "xcode-select-hangs", "sleep 1000");
    let cannot_start = root.path().join("no-xcode-select");

    for (label, program, category) in [
        ("cannot start", cannot_start, "could_not_start"),
        ("never exits", never_exits, "timed_out"),
    ] {
        let log = RecordingLog::default();
        let login = LoginShell::new(
            root.path().join("no-shell"),
            program,
            Duration::from_millis(300),
            Arc::new(log.clone()),
        );

        assert_eq!(login.developer_tools(), DeveloperTools::Absent, "{label}");

        let warnings = log.warnings();
        assert_eq!(warnings.len(), 1, "{label}: {warnings:?}");
        assert_eq!(warnings[0].adapter, "login_environment", "{label}");
        assert!(!warnings[0].failed.is_empty(), "{label}");
        assert!(!warnings[0].continuing_because.is_empty(), "{label}");
        assert!(
            warnings[0]
                .context
                .contains(&("category", category.to_owned())),
            "{label}: {warnings:?}"
        );
    }
}

#[test]
fn an_xcode_select_that_runs_and_says_no_is_an_answer_and_writes_no_warn_line() {
    let _alone = one_at_a_time();
    let root = TempDir::new("no-warn-xcode-select");
    let log = RecordingLog::default();
    let xcode_select = fake_program(root.path(), "xcode-select", "exit 1");
    let login = LoginShell::new(
        root.path().join("no-shell"),
        xcode_select,
        Duration::from_secs(5),
        Arc::new(log.clone()),
    );

    assert_eq!(login.developer_tools(), DeveloperTools::Absent);

    assert_eq!(log.warnings(), vec![]);
}
