//! Required core dependency boundary.
#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "NFDR QC-47 requires this layer-6 test crate to inspect sources and run crawk; production core stays machine-free"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[test]
fn core_production_dependencies_follow_qc5() {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("metadata is JSON");
    let package = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"] == "ka-desk-core")
        .unwrap();
    for dependency in package["dependencies"].as_array().unwrap() {
        if !dependency["kind"].is_null() {
            continue;
        }
        let name = dependency["name"].as_str().unwrap();
        if name == "mockall" {
            assert_eq!(dependency["optional"], true);
            assert_eq!(
                package["features"]["testing"],
                serde_json::json!(["dep:mockall"])
            );
            assert!(
                package["features"]["default"].is_null(),
                "testing mocks must not be enabled by default"
            );
        } else {
            assert_eq!(name, "serde", "QC-5 forbids production dependency {name}");
        }
    }
}

fn cycle_rules() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("crawk.toml")
}

/// Runs `program` as the cycle command over this crate, with its rules read from `rules`.
fn run_cycle_command(program: &Path, rules: &Path) -> std::io::Result<Output> {
    Command::new(program)
        .arg("-p")
        .arg(env!("CARGO_MANIFEST_DIR"))
        .args(["check", "-c"])
        .arg(rules)
        .output()
}

#[test]
fn core_modules_form_no_import_cycle() {
    let output = run_cycle_command(Path::new("crawk"), &cycle_rules())
        .expect("the required crawk tool starts");
    assert!(
        output.status.success(),
        "crawk refused the crate ({}):\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_missing_cycle_configuration_is_an_error() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/architecture/no-such.toml");
    let output =
        run_cycle_command(Path::new("crawk"), &missing).expect("the required crawk tool starts");
    assert_eq!(output.status.code(), Some(2), "{output:?}");
}

/// The lines of a configuration that state something: no blank line and no comment.
fn stated_rules(configuration: &str) -> Vec<&str> {
    configuration
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

#[test]
fn the_cycle_configuration_denies_every_loop_and_allows_none() {
    let configuration = std::fs::read_to_string(cycle_rules()).expect("crawk.toml is readable");
    assert_eq!(
        stated_rules(&configuration),
        [
            "[check]",
            "deny-cycles = true",
            "deny-parent-child-cycles = true"
        ]
    );
}

fn public_declarations(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if !line.starts_with("pub ") {
            continue;
        }
        let mut declaration = line.to_string();
        let is_type = ["pub struct ", "pub enum ", "pub trait "]
            .iter()
            .any(|prefix| line.starts_with(prefix));
        let mut depth = line.matches('{').count() as isize - line.matches('}').count() as isize;
        if is_type && depth > 0 {
            for next in lines.by_ref() {
                let next = next.trim();
                if next.starts_with("//") {
                    continue;
                }
                declaration.push(' ');
                declaration.push_str(next);
                depth += next.matches('{').count() as isize - next.matches('}').count() as isize;
                if depth == 0 {
                    break;
                }
            }
        } else if line.starts_with("pub use ") {
            while !declaration.ends_with(';') {
                let Some(next) = lines.next() else {
                    panic!("incomplete public use");
                };
                declaration.push(' ');
                declaration.push_str(next.trim());
            }
        } else if line.contains("fn ") {
            while !declaration.contains('{') && !declaration.ends_with(';') {
                let Some(next) = lines.next() else {
                    panic!("incomplete public function");
                };
                declaration.push(' ');
                declaration.push_str(next.trim());
            }
            declaration = declaration.split('{').next().unwrap().trim().to_owned();
        } else if line.starts_with("pub const ") || line.starts_with("pub static ") {
            declaration = line.split('=').next().unwrap().trim().to_owned();
        }
        found.push(declaration);
    }
    found
}

fn inventory_below(root: &Path, relative: &Path, found: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(root.join(relative))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        let below = path.strip_prefix(root).unwrap();
        if path.file_name().unwrap() == "tests" || path.file_name().unwrap() == "tests.rs" {
            continue;
        }
        if path.is_dir() {
            inventory_below(root, below, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            for declaration in public_declarations(&std::fs::read_to_string(&path).unwrap()) {
                found.push(format!("{}:{declaration}", below.display()));
            }
        }
    }
}

#[test]
fn core_public_items_match_the_committed_inventory() {
    let mut observed = Vec::new();
    inventory_below(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        Path::new(""),
        &mut observed,
    );
    observed.sort();
    let expected: Vec<_> = include_str!("architecture/core-public-items.txt")
        .lines()
        .collect();
    assert_eq!(
        observed, expected,
        "public declarations, including type members, changed"
    );
}

#[test]
fn public_inventory_detects_additions_removals_and_members() {
    assert_ne!(
        public_declarations("pub struct Item { pub value: u8 }"),
        public_declarations("pub struct Item { pub value: u8, pub added: u8 }")
    );
    assert_ne!(
        public_declarations("pub enum State { One, Two }"),
        public_declarations("pub enum State { One }")
    );
    assert_ne!(
        public_declarations("pub fn added() {}"),
        public_declarations("")
    );
}

#[test]
fn a_missing_architecture_tool_is_an_error() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/architecture/no-such-tool");
    let error = run_cycle_command(&missing, &cycle_rules())
        .expect_err("a missing tool cannot pass or skip");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

/// Every `.rs` file below `folder`, its test files included.
fn rust_files_below(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("a source folder is readable") {
        let path = entry.expect("an entry is readable").path();
        if path.is_dir() {
            rust_files_below(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// A line's identifiers, its `::` separators and its other characters, in order.
fn tokens(line: &str) -> Vec<&str> {
    let is_word = |character: char| character.is_alphanumeric() || character == '_';
    let mut found = Vec::new();
    let mut rest = line.trim_start();
    while let Some(first) = rest.chars().next() {
        let length = if is_word(first) {
            rest.find(|character| !is_word(character))
                .unwrap_or(rest.len())
        } else if rest.starts_with("::") {
            2
        } else {
            first.len_utf8()
        };
        let (token, after) = rest.split_at(length);
        found.push(token);
        rest = after.trim_start();
    }
    found
}

/// The numbers of the lines whose path leaves `ports`: through the crate root, through a sibling
/// named `domain`, or through the crate's own name. `steps_to_root` is how many `super` steps lead
/// from the module that holds `source` to the crate root.
fn lines_leaving_ports(source: &str, steps_to_root: usize) -> Vec<usize> {
    let mut leaving = Vec::new();
    // How many `super` steps each open brace's own path has taken, so a grouped import counts on.
    let mut open_braces: Vec<usize> = Vec::new();
    for (index, line) in source.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        let tokens = tokens(line);
        let mut at = 0;
        let mut leaves = false;
        while at < tokens.len() {
            let mut steps = 0;
            match tokens[at] {
                "ka_desk_core" => leaves = true,
                // `pub(crate)` states a visibility and names no path.
                "crate" if tokens.get(at + 1) != Some(&")") => {
                    leaves |= !tokens[at + 1..].starts_with(&["::", "ports"]);
                }
                "super" => {
                    steps = 1 + open_braces.last().copied().unwrap_or(0);
                    while tokens[at + 1..].starts_with(&["::", "super"]) {
                        at += 2;
                        steps += 1;
                    }
                    let is_visibility = tokens.get(at + 1) == Some(&")");
                    leaves |= steps >= steps_to_root && !is_visibility;
                    leaves |= tokens[at + 1..].starts_with(&["::", "domain"]);
                }
                _ => {}
            }
            if tokens[at + 1..].starts_with(&["::", "{"]) {
                at += 2;
            }
            match tokens[at] {
                "{" => open_braces.push(steps),
                "}" => {
                    open_braces.pop();
                }
                _ => {}
            }
            at += 1;
        }
        if leaves {
            leaving.push(index + 1);
        }
    }
    leaving
}

#[test]
fn ports_import_nothing_of_domain() {
    let source_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![source_root.join("ports.rs")];
    rust_files_below(&source_root.join("ports"), &mut files);
    files.sort();
    let mut offending = Vec::new();
    for file in files {
        let below = file.strip_prefix(&source_root).expect("a file under src");
        let source = std::fs::read_to_string(&file).expect("a source file is readable");
        for number in lines_leaving_ports(&source, below.components().count()) {
            let line = source.lines().nth(number - 1).unwrap_or_default().trim();
            offending.push(format!("{}:{number}: {line}", below.display()));
        }
    }
    assert!(
        offending.is_empty(),
        "QC-5: ports reaches outside itself:\n{}",
        offending.join("\n")
    );
}

#[test]
fn the_ports_check_catches_each_way_out_and_passes_each_way_within() {
    // Read as a file directly below `src/ports/`, two steps from the crate root.
    for forbidden in [
        "use crate::domain::Failure;",
        "use crate::Failure;",
        "use crate::*;",
        "use crate::{domain::Failure, ports::SearchPath};",
        "use crate as root;",
        "use super::domain::Failure;",
        "use super::super::Failure;",
        "use super::super::domain::Failure;",
        "use super::{environment::SearchPath, super::Failure};",
        "use super::{\n    super::Failure,\n};",
        "use ka_desk_core::Failure;",
        "fn failure(&self, failure: &crate::domain::Failure);",
    ] {
        assert!(
            !lines_leaving_ports(forbidden, 2).is_empty(),
            "passed: {forbidden}"
        );
    }
    for allowed in [
        "use crate::ports::SearchPath;",
        "use crate::ports::{Moment, SearchPath};",
        "use super::environment::SearchPath;",
        "use super::readings::{Answer, Journey};",
        "use std::path::{Path, PathBuf};",
        "pub(crate) fn category(&self) -> &'static str {",
        "// use crate::domain::Failure;",
        "/// Answers what `crate::domain` asks.",
    ] {
        assert!(
            lines_leaving_ports(allowed, 2).is_empty(),
            "refused: {allowed}"
        );
    }
    // `ports.rs` itself is one step from the root, and a port's test file three.
    assert_eq!(lines_leaving_ports("use super::Failure;", 1), [1]);
    assert!(lines_leaving_ports("use super::super::SearchPath;", 3).is_empty());
}
