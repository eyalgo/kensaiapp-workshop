use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::{Tool, missing_tools};
use crate::ports::{DeveloperTools, MockLoginEnvironment, MockToolFinder, SearchPath};

const STUB_GIT: &str = "/usr/bin/git";

type Table = &'static [(&'static str, &'static [&'static str])];

fn finder_with(present: Table) -> MockToolFinder {
    let mut finder = MockToolFinder::new();
    finder
        .expect_executables_named()
        .returning(move |_, program| {
            present
                .iter()
                .find(|(name, _)| *name == program)
                .map(|(_, matches)| matches.iter().map(PathBuf::from).collect())
                .unwrap_or_default()
        });
    finder
}

fn login_with(tools: DeveloperTools) -> MockLoginEnvironment {
    let mut login = MockLoginEnvironment::new();
    login.expect_developer_tools().return_const(tools);
    login
}

fn all_present() -> Vec<(&'static str, &'static [&'static str])> {
    vec![
        ("claude", &["/bin/claude"][..]),
        ("git", &["/opt/git"][..]),
        ("uv", &["/bin/uv"][..]),
    ]
}

fn missing(finder: &MockToolFinder, login: &MockLoginEnvironment) -> Vec<Tool> {
    missing_tools(finder, login, &SearchPath::from_path_value("/bin"))
}

#[test]
fn each_tool_missing_in_turn_is_named_alone() {
    let tables: [(Table, Tool); 3] = [
        (
            &[("git", &["/opt/git"]), ("uv", &["/bin/uv"])],
            Tool::Claude,
        ),
        (
            &[("claude", &["/bin/claude"]), ("uv", &["/bin/uv"])],
            Tool::Git,
        ),
        (
            &[("claude", &["/bin/claude"]), ("git", &["/opt/git"])],
            Tool::Uv,
        ),
    ];
    for (table, expected) in tables {
        let finder = finder_with(table);
        let login = login_with(DeveloperTools::Present);
        assert_eq!(missing(&finder, &login), vec![expected]);
    }
}

#[test]
fn all_tools_present_names_none() {
    let table: Table = Vec::leak(all_present());
    assert!(missing(&finder_with(table), &login_with(DeveloperTools::Present)).is_empty());
}

#[test]
fn only_the_stub_git_with_developer_tools_absent_names_git() {
    let table: Table = &[
        ("claude", &["/bin/claude"]),
        ("git", &[STUB_GIT]),
        ("uv", &["/bin/uv"]),
    ];
    let missing = missing(&finder_with(table), &login_with(DeveloperTools::Absent));
    assert_eq!(missing, vec![Tool::Git]);
}

#[test]
fn only_the_stub_git_with_developer_tools_present_names_none() {
    let table: Table = &[
        ("claude", &["/bin/claude"]),
        ("git", &[STUB_GIT]),
        ("uv", &["/bin/uv"]),
    ];
    assert!(missing(&finder_with(table), &login_with(DeveloperTools::Present)).is_empty());
}

#[test]
fn the_stub_git_with_a_second_git_never_asks_for_developer_tools() {
    let table: Table = &[
        ("claude", &["/bin/claude"]),
        ("git", &[STUB_GIT, "/opt/git"]),
        ("uv", &["/bin/uv"]),
    ];
    let mut login = MockLoginEnvironment::new();
    login.expect_developer_tools().never();
    assert!(missing(&finder_with(table), &login).is_empty());
}

#[test]
fn only_claude_git_and_uv_are_asked_for() {
    let asked = Arc::new(Mutex::new(Vec::<String>::new()));
    let record = Arc::clone(&asked);
    let mut finder = MockToolFinder::new();
    finder
        .expect_executables_named()
        .returning(move |_, program| {
            record
                .lock()
                .expect("the test's own lock")
                .push(program.to_string());
            vec![PathBuf::from("/opt/tool")]
        });
    let _ = missing(&finder, &login_with(DeveloperTools::Present));
    let mut names = asked.lock().expect("the test's own lock").clone();
    names.sort();
    assert_eq!(names, vec!["claude", "git", "uv"]);
}
