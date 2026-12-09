//! Layer 2: the tool finder over a fixture `PATH` of temporary folders.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ka_desk_app::adapters::tool_finder::PathToolFinder;
use ka_desk_core::{SearchPath, ToolFinder};

use common::TempDir;

const TOOLS: [&str; 3] = ["claude", "git", "uv"];

fn make_program(folder: &Path, name: &str, mode: u32) -> PathBuf {
    fs::create_dir_all(folder).expect("folder is made");
    let path = folder.join(name);
    fs::write(&path, "#!/bin/sh\n").expect("file is written");
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).expect("mode is set");
    path
}

fn search_path(folders: &[&Path]) -> SearchPath {
    SearchPath::new(folders.iter().map(|folder| folder.to_path_buf()).collect())
}

#[test]
fn each_tool_taken_away_in_turn_is_not_found() {
    let root = TempDir::new("each-tool");
    let bin = root.path().join("bin");
    for tool in TOOLS {
        make_program(&bin, tool, 0o755);
    }
    let path = search_path(&[&bin]);

    for missing in TOOLS {
        fs::remove_file(bin.join(missing)).expect("tool is taken away");
        for tool in TOOLS {
            let found = PathToolFinder.executables_named(&path, tool);
            if tool == missing {
                assert!(found.is_empty(), "{tool} found after it was taken away");
            } else {
                assert_eq!(found, vec![bin.join(tool)]);
            }
        }
        make_program(&bin, missing, 0o755);
    }
}

#[test]
fn a_file_that_is_not_executable_is_not_a_match() {
    let root = TempDir::new("not-executable");
    let bin = root.path().join("bin");
    make_program(&bin, "uv", 0o644);

    assert!(
        PathToolFinder
            .executables_named(&search_path(&[&bin]), "uv")
            .is_empty()
    );
}

#[test]
fn a_folder_named_like_a_tool_is_not_a_match() {
    let root = TempDir::new("folder-named-uv");
    let bin = root.path().join("bin");
    fs::create_dir_all(bin.join("uv")).expect("folder is made");

    assert!(
        PathToolFinder
            .executables_named(&search_path(&[&bin]), "uv")
            .is_empty()
    );
}

#[test]
fn every_match_is_returned_in_search_order() {
    let root = TempDir::new("order");
    let (first, second, third) = (
        root.path().join("first"),
        root.path().join("second"),
        root.path().join("third"),
    );
    let in_first = make_program(&first, "git", 0o755);
    let in_third = make_program(&third, "git", 0o700);
    make_program(&second, "uv", 0o755);

    let found = PathToolFinder.executables_named(&search_path(&[&first, &second, &third]), "git");

    assert_eq!(found, vec![in_first, in_third]);
}

#[test]
fn a_search_path_folder_that_is_gone_is_skipped() {
    let root = TempDir::new("gone-folder");
    let bin = root.path().join("bin");
    let in_bin = make_program(&bin, "claude", 0o755);
    let gone = root.path().join("gone");

    let found = PathToolFinder.executables_named(&search_path(&[&gone, &bin]), "claude");

    assert_eq!(found, vec![in_bin]);
}
