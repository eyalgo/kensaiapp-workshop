use std::path::{Path, PathBuf};

use super::{CoreDecision, FoundBy, decide_core};
use crate::ports::{CoreCheck, CoreLine, MockInstanceCores};

const INSTANCE: &str = "/work/inst";

/// A mock that answers the line, `core/` and each folder's check from the given table; a
/// folder the table does not name is gone.
fn cores(line: CoreLine, own: Option<&str>, checks: &[(&str, CoreCheck)]) -> MockInstanceCores {
    let mut mock = MockInstanceCores::new();
    let own = own.map(PathBuf::from);
    let table: Vec<(PathBuf, CoreCheck)> =
        checks.iter().map(|(p, c)| (PathBuf::from(p), *c)).collect();
    mock.expect_core_line().return_const(line);
    mock.expect_own_core_folder()
        .returning(move |_| own.clone());
    mock.expect_check_core().returning(move |folder| {
        table
            .iter()
            .find(|(path, _)| path == folder)
            .map_or(CoreCheck::Gone, |(_, check)| *check)
    });
    mock
}

fn names(path: &str) -> CoreLine {
    CoreLine::Names(PathBuf::from(path))
}

fn found(path: &str, by: FoundBy) -> CoreDecision {
    CoreDecision {
        found: Some((PathBuf::from(path), by)),
        kept_unusable: false,
    }
}

fn not_found(kept_unusable: bool) -> CoreDecision {
    CoreDecision {
        found: None,
        kept_unusable,
    }
}

fn decide(mock: &MockInstanceCores, kept: Option<&str>) -> CoreDecision {
    decide_core(mock, Path::new(INSTANCE), kept.map(Path::new))
}

#[test]
fn a_usable_core_line_decides() {
    let mut mock = MockInstanceCores::new();
    mock.expect_core_line().return_const(names("/core/a"));
    mock.expect_check_core().return_const(CoreCheck::Usable);
    mock.expect_own_core_folder().never();
    assert_eq!(decide(&mock, None), found("/core/a", FoundBy::CoreLine));
}

#[test]
fn a_core_line_naming_a_gone_folder_is_not_found_and_never_falls_back_to_core_dir() {
    let mut mock = MockInstanceCores::new();
    mock.expect_core_line().return_const(names("/core/gone"));
    mock.expect_own_core_folder().never();
    mock.expect_check_core().returning(|folder| {
        if folder == Path::new("/kept") {
            CoreCheck::Usable
        } else {
            CoreCheck::Gone
        }
    });
    assert_eq!(
        decide(&mock, Some("/kept")),
        found("/kept", FoundBy::KeptFolder)
    );

    let none_kept = cores(
        names("/core/gone"),
        Some("/work/inst/core"),
        &[("/work/inst/core", CoreCheck::Usable)],
    );
    assert_eq!(decide(&none_kept, None), not_found(false));
}

#[test]
fn an_empty_or_commented_line_gives_the_core_dir() {
    let mock = cores(
        CoreLine::Absent,
        Some("/work/inst/core"),
        &[("/work/inst/core", CoreCheck::Usable)],
    );
    assert_eq!(
        decide(&mock, None),
        found("/work/inst/core", FoundBy::CoreDir)
    );
}

#[test]
fn a_core_dir_lacking_an_entry_gives_the_kept_folder_else_not_found() {
    let checks = [
        ("/work/inst/core", CoreCheck::LacksEntries),
        ("/kept", CoreCheck::Usable),
    ];
    let mock = cores(CoreLine::Absent, Some("/work/inst/core"), &checks);
    assert_eq!(
        decide(&mock, Some("/kept")),
        found("/kept", FoundBy::KeptFolder)
    );
    assert_eq!(decide(&mock, None), not_found(false));
}

#[test]
fn a_found_core_is_used_while_a_kept_one_exists_and_the_kept_one_is_unchanged() {
    let checks = [("/core/a", CoreCheck::Usable), ("/kept", CoreCheck::Gone)];
    let mock = cores(names("/core/a"), None, &checks);
    let kept = PathBuf::from("/kept");
    let decision = decide_core(&mock, Path::new(INSTANCE), Some(kept.as_path()));
    assert_eq!(decision, found("/core/a", FoundBy::CoreLine));
    assert_eq!(kept, PathBuf::from("/kept"));
}

#[test]
fn a_kept_folder_that_fails_gives_not_found_marked_unusable() {
    for failure in [
        CoreCheck::Gone,
        CoreCheck::NotAFolder,
        CoreCheck::LacksEntries,
        CoreCheck::Relative,
    ] {
        let mock = cores(CoreLine::Absent, None, &[("/kept", failure)]);
        assert_eq!(decide(&mock, Some("/kept")), not_found(true), "{failure:?}");
    }
}

#[test]
fn no_line_no_core_dir_no_kept_folder_is_not_found_unmarked() {
    let mock = cores(CoreLine::Absent, None, &[]);
    assert_eq!(decide(&mock, None), not_found(false));
}
