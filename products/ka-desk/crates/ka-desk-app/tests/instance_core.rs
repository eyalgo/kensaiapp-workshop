//! Layer 2: the instance-core adapter over fixture instances in the test's temporary folder.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ka_desk_app::adapters::instance_core::InstanceCoreFiles;
use ka_desk_core::{CoreCheck, CoreLine, InstanceCores, Warning};

use common::{RecordingLog, TempDir};

const LOCKED_PYTHON: &str = "tools/locked_python.sh";
const SERVER: &str = "mcp/kensaiapp_server.py";

/// The adapter with a log whose warnings the case does not read.
fn quiet() -> InstanceCoreFiles {
    InstanceCoreFiles::new(Arc::new(RecordingLog::default()))
}

fn write_file(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a folder")).expect("folder is made");
    fs::write(path, text).expect("file is written");
}

/// A core folder holding the two entries ka-desk checks for.
fn make_core(folder: &Path) {
    write_file(&folder.join(LOCKED_PYTHON), "#!/bin/sh\n");
    write_file(&folder.join(SERVER), "");
}

/// An instance folder under `root` whose `.env` holds `env`, when it is given.
fn make_instance(root: &Path, name: &str, env: Option<&str>) -> PathBuf {
    let instance = root.join(name);
    fs::create_dir_all(&instance).expect("instance folder is made");
    if let Some(text) = env {
        write_file(&instance.join(".env"), text);
    }
    instance
}

#[test]
fn a_host_instance_reports_its_core_dir() {
    let root = TempDir::new("host");
    let host = make_instance(root.path(), "host", None);
    make_core(&host.join("core"));
    let adapter = quiet();

    assert!(adapter.instance_present(&host));
    assert_eq!(adapter.own_core_folder(&host), Some(host.join("core")));
    assert_eq!(adapter.core_line(&host), CoreLine::Absent);
}

#[test]
fn an_instance_with_no_core_folder_reports_none() {
    let root = TempDir::new("no-core-dir");
    let instance = make_instance(root.path(), "plain", None);
    write_file(&instance.join("core"), "a file, not a folder");

    assert_eq!(quiet().own_core_folder(&instance), None);
    assert!(!quiet().instance_present(&root.path().join("gone")));
}

#[test]
fn a_satellite_with_a_quoted_value_names_its_core() {
    let root = TempDir::new("satellite");
    let core = root.path().join("shared-core");
    let satellite = make_instance(
        root.path(),
        "satellite",
        Some(&format!("OTHER=1\nCORE=\"{}\"\n", core.display())),
    );

    assert_eq!(quiet().core_line(&satellite), CoreLine::Names(core));
}

#[test]
fn a_single_quoted_value_and_spaces_are_trimmed() {
    let root = TempDir::new("single-quoted");
    let core = root.path().join("shared-core");
    let satellite = make_instance(
        root.path(),
        "satellite",
        Some(&format!("  CORE = '{}'  \n", core.display())),
    );

    assert_eq!(quiet().core_line(&satellite), CoreLine::Names(core));
}

#[test]
fn a_relative_value_is_resolved_from_the_instances_folder() {
    let root = TempDir::new("relative");
    let satellite = make_instance(root.path(), "satellite", Some("CORE=../shared/core\n"));

    assert_eq!(
        quiet().core_line(&satellite),
        CoreLine::Names(satellite.join("../shared/core"))
    );
}

#[test]
fn a_commented_out_line_is_no_line() {
    let root = TempDir::new("commented");
    let satellite = make_instance(root.path(), "satellite", Some("# CORE=/somewhere/core\n"));

    assert_eq!(quiet().core_line(&satellite), CoreLine::Absent);
}

#[test]
fn an_instance_with_no_env_has_no_line() {
    let root = TempDir::new("no-env");
    let instance = make_instance(root.path(), "plain", None);

    assert_eq!(quiet().core_line(&instance), CoreLine::Absent);
}

#[test]
fn a_line_naming_a_gone_core_still_reports_the_name() {
    let root = TempDir::new("gone-core");
    let satellite = make_instance(root.path(), "satellite", Some("CORE=/no/such/core\n"));

    assert_eq!(
        quiet().core_line(&satellite),
        CoreLine::Names(PathBuf::from("/no/such/core"))
    );
}

#[test]
fn an_empty_value_is_no_line() {
    let root = TempDir::new("empty-value");
    for text in ["CORE=\n", "CORE=\"\"\n", "CORE=  \n", "CORE=''\n"] {
        let satellite = make_instance(root.path(), "satellite", Some(text));

        assert_eq!(quiet().core_line(&satellite), CoreLine::Absent, "{text:?}");
    }
}

#[test]
fn only_the_first_core_line_is_read() {
    let root = TempDir::new("first-line");
    let satellite = make_instance(root.path(), "satellite", Some("CORE=\nCORE=/second/core\n"));
    assert_eq!(quiet().core_line(&satellite), CoreLine::Absent);

    let satellite = make_instance(
        root.path(),
        "another",
        Some("CORE=/first/core\nCORE=/second/core\n"),
    );
    assert_eq!(
        quiet().core_line(&satellite),
        CoreLine::Names(PathBuf::from("/first/core"))
    );
}

#[test]
fn an_unreadable_env_counts_as_no_line() {
    let root = TempDir::new("unreadable-env");
    let instance = make_instance(root.path(), "plain", None);
    fs::create_dir(instance.join(".env")).expect("a folder stands where the file would");
    let not_text = make_instance(root.path(), "binary", None);
    fs::write(not_text.join(".env"), [0xff, 0xfe, 0x00]).expect("bytes are written");

    assert_eq!(quiet().core_line(&instance), CoreLine::Absent);
    assert_eq!(quiet().core_line(&not_text), CoreLine::Absent);
}

#[test]
fn check_core_names_each_failure() {
    let root = TempDir::new("check-core");
    let adapter = quiet();

    let usable = root.path().join("usable");
    make_core(&usable);
    assert_eq!(adapter.check_core(&usable), CoreCheck::Usable);

    let no_server = root.path().join("no-server");
    write_file(&no_server.join(LOCKED_PYTHON), "");
    assert_eq!(adapter.check_core(&no_server), CoreCheck::LacksEntries);

    let no_launcher = root.path().join("no-launcher");
    write_file(&no_launcher.join(SERVER), "");
    assert_eq!(adapter.check_core(&no_launcher), CoreCheck::LacksEntries);

    let entry_a_folder = root.path().join("entry-a-folder");
    fs::create_dir_all(entry_a_folder.join(LOCKED_PYTHON)).expect("folder is made");
    write_file(&entry_a_folder.join(SERVER), "");
    assert_eq!(adapter.check_core(&entry_a_folder), CoreCheck::LacksEntries);

    let former_layout = root.path().join("former-layout");
    write_file(
        &former_layout.join("mcp/kensai_mcp/entrypoints/kensaiapp/server.py"),
        "",
    );
    assert_eq!(adapter.check_core(&former_layout), CoreCheck::LacksEntries);

    let a_file = root.path().join("a-file");
    write_file(&a_file, "not a folder");
    assert_eq!(adapter.check_core(&a_file), CoreCheck::NotAFolder);

    assert_eq!(
        adapter.check_core(&root.path().join("gone")),
        CoreCheck::Gone
    );
    assert_eq!(
        adapter.check_core(Path::new("relative/core")),
        CoreCheck::Relative
    );
}

#[test]
fn a_fake_token_beside_the_core_line_appears_in_no_returned_value() {
    let root = TempDir::new("token");
    let core = root.path().join("core");
    make_core(&core);
    let satellite = make_instance(
        root.path(),
        "satellite",
        Some(&format!(
            "API_TOKEN=fake-token-1234\nCORE={}\nOTHER_TOKEN=fake-token-5678\n",
            core.display()
        )),
    );
    let adapter = quiet();

    let returned = format!(
        "{:?} {:?} {:?} {:?}",
        adapter.core_line(&satellite),
        adapter.own_core_folder(&satellite),
        adapter.check_core(&core),
        adapter.instance_present(&satellite),
    );

    assert!(!returned.contains("fake-token"), "{returned}");
}

#[test]
fn a_symlinked_core_resolves_to_the_same_path_as_its_target() {
    let root = TempDir::new("canonical");
    let target = root.path().join("real-core");
    make_core(&target);
    let link = root.path().join("linked-core");
    std::os::unix::fs::symlink(&target, &link).expect("the link is made");

    let cores = quiet();

    assert_eq!(
        cores.canonical_folder(&link),
        cores.canonical_folder(&target)
    );
}

#[test]
fn a_folder_that_cannot_be_resolved_is_returned_as_given() {
    let root = TempDir::new("unresolved");
    let nowhere = root.path().join("no-folder-behind-this");

    assert_eq!(quiet().canonical_folder(&nowhere), nowhere);
}

#[test]
fn a_folder_that_cannot_be_resolved_is_returned_as_given_and_warned_of_once() {
    let log = RecordingLog::default();
    let adapter = InstanceCoreFiles::new(Arc::new(log.clone()));
    let root = TempDir::new("unresolvable");
    let nowhere = root.path().join("gone");

    assert_eq!(adapter.canonical_folder(&nowhere), nowhere);

    assert_eq!(
        log.warnings(),
        vec![Warning {
            adapter: "instance_core",
            failed: "find_the_real_folder",
            continuing_because: "the folder is kept as given, which still names the core",
            context: vec![
                ("path", nowhere.display().to_string()),
                ("category", "entity not found".to_owned()),
            ],
        }]
    );
}

#[test]
fn a_folder_that_resolves_writes_no_warning() {
    let log = RecordingLog::default();
    let adapter = InstanceCoreFiles::new(Arc::new(log.clone()));
    let root = TempDir::new("resolvable");

    let found = adapter.canonical_folder(root.path());

    assert_eq!(
        found,
        fs::canonicalize(root.path()).expect("the folder exists")
    );
    assert!(log.warnings().is_empty());
}
