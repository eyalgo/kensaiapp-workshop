//! Required core dependency boundary.
#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "NFDR QC-47 requires this layer-6 test crate to inspect sources and run cargo-modules; production core stays machine-free"
)]

use std::process::Command;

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

#[test]
fn core_modules_form_no_import_cycle() {
    let output = Command::new("cargo")
        .args([
            "modules",
            "dependencies",
            "--lib",
            "--acyclic",
            "-p",
            "ka-desk-core",
        ])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("required cargo-modules tool starts");
    assert!(
        output.status.success(),
        "cargo-modules failed: {}",
        String::from_utf8_lossy(&output.stderr)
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

fn inventory_below(root: &std::path::Path, relative: &std::path::Path, found: &mut Vec<String>) {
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
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        std::path::Path::new(""),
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
    let missing =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/architecture/no-such-tool");
    let error = Command::new(missing)
        .arg("dependencies")
        .output()
        .expect_err("a missing tool cannot pass or skip");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}
