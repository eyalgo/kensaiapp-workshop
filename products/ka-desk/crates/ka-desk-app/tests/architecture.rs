//! Layer 6: the import and access rules the NFDR states for the program's source (CP-45). Each
//! test reads the committed source and manifests, and asserts one entry's *verified by*.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A source file of this crate: its path below `src/`, with `/` between components, and its text.
struct Source {
    path: String,
    text: String,
}

fn crate_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rust_files_below(folder: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{}: {error}", folder.display()))
        .map(|entry| entry.expect("an entry is readable").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files_below(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// Every `.rs` file under `src/`.
fn sources() -> Vec<Source> {
    let root = crate_folder().join("src");
    let mut files = Vec::new();
    rust_files_below(&root, &mut files);
    files
        .into_iter()
        .map(|file| Source {
            path: file
                .strip_prefix(&root)
                .expect("a file is under src")
                .to_string_lossy()
                .replace('\\', "/"),
            text: fs::read_to_string(&file).expect("a source file is readable"),
        })
        .collect()
}

/// The adapter a file belongs to: `adapters/login_environment/developer_tools.rs` and
/// `adapters/login_environment.rs` both belong to `login_environment`.
fn adapter_of(path: &str) -> Option<&str> {
    let below = path.strip_prefix("adapters/")?;
    let name = below.split('/').next()?;
    Some(name.strip_suffix(".rs").unwrap_or(name))
}

/// The lines of a file that are code or a `use`, not a comment.
fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_start)
        .filter(|line| !line.starts_with("//"))
}

fn files_naming<'a>(sources: &'a [Source], needle: &str) -> Vec<&'a str> {
    sources
        .iter()
        .filter(|source| code_lines(&source.text).any(|line| line.contains(needle)))
        .map(|source| source.path.as_str())
        .collect()
}

/// The dependency names the core's manifest lists under its `[dependencies]` table.
fn core_dependencies() -> Vec<String> {
    let manifest = fs::read_to_string(crate_folder().join("../ka-desk-core/Cargo.toml"))
        .expect("the core manifest is readable");
    let mut in_table = false;
    let mut names = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_table = line == "[dependencies]";
        } else if in_table && let Some((name, _)) = line.split_once('=') {
            names.push(name.trim().to_owned());
        }
    }
    names
}

/// The two adapters that start a process (QC-1), each with its submodules.
const PROCESS_OWNERS: [&str; 2] = ["journey_server", "login_environment"];

#[test]
fn process_is_named_only_in_journey_server_and_login_environment_and_the_env_path_only_in_instance_core()
 {
    let sources = sources();

    for needle in ["std::process", "process::{", "tokio::process"] {
        for file in files_naming(&sources, needle) {
            let owner = adapter_of(file).unwrap_or_default();
            assert!(PROCESS_OWNERS.contains(&owner), "{file} names {needle}");
        }
    }
    let env_path = files_naming(&sources, "\".env\"");
    assert_eq!(env_path, ["adapters/instance_core.rs"]);
}

#[test]
fn the_core_manifest_names_none_of_the_forbidden_crates() {
    let forbidden_exact = [
        "ka-desk-app",
        "tokio",
        "reqwest",
        "hyper",
        "ureq",
        "curl",
        "isahc",
        "tiny_http",
        "duct",
        "subprocess",
        "rfd",
        "arboard",
        "oslog",
        "objc2",
        "nix",
        "log",
        "tracing",
    ];
    let names = core_dependencies();

    assert!(names.contains(&"serde".to_owned()), "{names:?}");
    for name in &names {
        assert!(!name.starts_with("tauri"), "{name} is a tauri crate");
        assert!(!forbidden_exact.contains(&name.as_str()), "{name}");
        assert!(!name.starts_with("objc2"), "{name}");
    }
}

#[test]
fn no_adapter_imports_an_entrypoint_main_or_another_adapter() {
    for source in sources() {
        let Some(own) = adapter_of(&source.path) else {
            continue;
        };
        for line in code_lines(&source.text) {
            assert!(!line.contains("entrypoints"), "{}: {line}", source.path);
            assert!(!line.contains("crate::main"), "{}: {line}", source.path);
            for other in sources_adapter_names(own) {
                let reaches = format!("adapters::{other}");
                assert!(!line.contains(&reaches), "{}: {line}", source.path);
            }
        }
    }
}

/// The names of every adapter other than `own`.
fn sources_adapter_names(own: &str) -> Vec<String> {
    let mut names: Vec<String> = sources()
        .iter()
        .filter_map(|source| adapter_of(&source.path).map(str::to_owned))
        .filter(|name| name != own)
        .collect();
    names.sort();
    names.dedup();
    names
}

#[test]
fn entrypoints_import_only_the_core_and_tauri_and_only_main_imports_an_adapter() {
    let sources = sources();
    let lib = sources
        .iter()
        .find(|source| source.path == "lib.rs")
        .expect("the library root exists");
    for line in code_lines(&lib.text).filter(|line| !line.is_empty()) {
        assert!(line.starts_with("pub mod "), "lib.rs: {line}");
    }

    let entrypoints: Vec<&Source> = sources
        .iter()
        .filter(|source| source.path.starts_with("entrypoints"))
        .collect();
    assert!(!entrypoints.is_empty());
    for source in entrypoints {
        for line in code_lines(&source.text).filter(|line| line.starts_with("use ")) {
            let root = line.trim_start_matches("use ").split("::").next();
            assert!(
                matches!(root, Some("std" | "ka_desk_core" | "tauri")),
                "{}: {line}",
                source.path
            );
        }
    }

    for source in &sources {
        let is_main = source.path == "main.rs";
        let is_adapter = adapter_of(&source.path).is_some() || source.path == "adapters.rs";
        let names_one = code_lines(&source.text).any(|line| line.contains("adapters::"));
        if names_one && !is_main && !is_adapter {
            panic!("{} imports an adapter", source.path);
        }
    }
}

#[test]
fn fs_is_confined_and_the_three_test_build_exceptions_sit_behind_the_feature() {
    let sources = sources();
    let owners = ["settings_file", "instance_core", "tool_finder"];
    let exceptions = [
        (
            "adapters/folder_dialog/scripted.rs",
            "adapters/folder_dialog.rs",
        ),
        ("adapters/help/recorded.rs", "adapters/help.rs"),
        (
            "adapters/reduced_motion/scripted.rs",
            "adapters/reduced_motion.rs",
        ),
    ];

    for file in files_naming(&sources, "std::fs") {
        let owned = adapter_of(file).is_some_and(|adapter| owners.contains(&adapter));
        let excepted = exceptions.iter().any(|(path, _)| *path == file);
        assert!(owned || excepted, "{file} names std::fs");
    }
    for (path, declaring) in exceptions {
        assert!(
            files_naming(&sources, "std::fs").contains(&path),
            "{path} no longer names std::fs; drop the exception"
        );
        let module = Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("a module name");
        let owner = sources
            .iter()
            .find(|source| source.path == declaring)
            .expect("the declaring module exists");
        assert_declared_behind_the_feature(&owner.text, module, declaring);
    }
}

/// `mod <module>;` in `text` sits directly under the test-bridge attribute.
fn assert_declared_behind_the_feature(text: &str, module: &str, declaring: &str) {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let declared = lines
        .iter()
        .position(|line| *line == format!("mod {module};") || *line == format!("pub mod {module};"))
        .unwrap_or_else(|| panic!("{declaring} does not declare {module}"));
    assert_eq!(
        lines[declared - 1],
        "#[cfg(feature = \"test-bridge\")]",
        "{declaring}: {module} is not behind the feature"
    );
}

#[test]
fn env_var_is_named_only_in_main() {
    let sources = sources();
    for needle in ["env::var", "env::vars", "env::var_os", "env::args"] {
        for file in files_naming(&sources, needle) {
            assert_eq!(file, "main.rs", "{file} names {needle}");
        }
    }
}

#[test]
fn the_test_build_is_behind_its_feature_and_default_lacks_it() {
    let sources = sources();
    let adapters = sources
        .iter()
        .find(|source| source.path == "adapters.rs")
        .expect("the adapters root exists");
    assert_declared_behind_the_feature(&adapters.text, "test_bridge", "adapters.rs");

    for (path, module) in [
        ("adapters/clipboard.rs", "held"),
        ("adapters/folder_dialog.rs", "scripted"),
        ("adapters/help.rs", "recorded"),
        ("adapters/reduced_motion.rs", "scripted"),
    ] {
        let owner = sources
            .iter()
            .find(|source| source.path == path)
            .expect("the owning module exists");
        assert_declared_behind_the_feature(&owner.text, module, path);
    }

    let manifest = fs::read_to_string(crate_folder().join("Cargo.toml")).expect("a manifest");
    let default = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("default"))
        .expect("default features are stated");
    assert!(
        !default.contains("test-bridge"),
        "default names the test build"
    );
}

#[test]
fn no_module_starts_git_claude_or_uv() {
    let sources = sources();
    for program in ["git", "claude", "uv"] {
        let quoted = format!("\"{program}\"");
        let started = files_naming(&sources, &quoted);
        assert!(started.is_empty(), "{started:?} name {quoted}");
    }
}

#[test]
fn the_clock_is_named_only_in_system_clock() {
    let sources = sources();
    for needle in ["SystemTime::now", "Instant::now", "NSDate"] {
        for file in files_naming(&sources, needle) {
            assert_eq!(file, "adapters/system_clock.rs", "{file} names {needle}");
        }
    }
}

#[test]
fn the_reduced_motion_call_is_named_only_in_reduced_motion() {
    let sources = sources();

    let naming = files_naming(&sources, "accessibilityDisplayShouldReduceMotion");

    assert_eq!(naming, ["adapters/reduced_motion.rs"]);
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
fn app_library_public_items_match_the_committed_inventory() {
    let mut observed = Vec::new();
    inventory_below(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        std::path::Path::new(""),
        &mut observed,
    );
    observed.sort();
    let expected: Vec<_> = include_str!("architecture/app-public-items.txt")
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
fn app_library_modules_form_no_import_cycle() {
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
