//! Layer 2: the seam the journey adapter starts a server through. One contract suite runs against
//! the real launcher, over a fixture core's `/bin/sh` script, and against the recording launcher
//! the other tests use. No test starts the real core's server (NFDR § 9).

mod common;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ka_desk_app::adapters::journey_server::fakes::RecordingLauncher;
use ka_desk_app::adapters::journey_server::launcher::{
    ChildLauncher, ProcessLauncher, ServerProcess, StartSpec, start_line,
};

use common::TempDir;

/// The `PATH` the tests hand a start.
const GIVEN_PATH: &str = "/usr/bin:/bin";
/// What the fixture script prints before it echoes input: its arguments, then its `PATH`.
const ARGUMENTS_PREFIX: &str = "arguments=";
const PATH_PREFIX: &str = "path=";
const ENVIRONMENT_PREFIX: &str = "environment:";
const ECHO_PREFIX: &str = "echo:";

/// Writing a program and starting another from a second thread can make the kernel refuse the
/// start as "text file busy", so each test that starts one runs it alone.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A fixture core whose `tools/locked_python.sh` echoes its argument, its `PATH`, its environment
/// and each line it is sent.
fn fixture_core(root: &TempDir) -> std::path::PathBuf {
    let core = root.path().join("core");
    fs::create_dir_all(core.join("tools")).expect("the tools folder is made");
    fs::create_dir_all(core.join("mcp")).expect("the mcp folder is made");
    fs::write(core.join("mcp/kensaiapp_server.py"), "").expect("the server file is written");
    let script = core.join("tools/locked_python.sh");
    fs::write(
        &script,
        format!(
            "#!/bin/sh\n\
             echo \"{ARGUMENTS_PREFIX}$*\"\n\
             echo \"{PATH_PREFIX}$PATH\"\n\
             /usr/bin/env | while read -r variable; do echo \"{ENVIRONMENT_PREFIX}$variable\"; done\n\
             while read -r line; do echo \"{ECHO_PREFIX}$line\"; done\n"
        ),
    )
    .expect("the script is written");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("mode is set");
    core
}

fn spec_for(core: &Path) -> StartSpec {
    StartSpec::for_core(core, OsString::from(GIVEN_PATH))
}

/// The lines the process printed up to and including the first one that begins with `prefix`.
fn lines_until(reader: &mut dyn BufRead, prefix: &str) -> Vec<String> {
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).expect("a line is read");
        assert!(read > 0, "the output ended before {prefix}: {lines:?}");
        let line = line.trim_end().to_owned();
        let found = line.starts_with(prefix);
        lines.push(line);
        if found {
            return lines;
        }
    }
}

/// The contract every launcher meets: a line written is answered by one line that holds it.
fn answers_a_line_with_one_line(launcher: &dyn ProcessLauncher, spec: &StartSpec) {
    let ServerProcess {
        mut writer,
        mut reader,
        end,
    } = launcher.start(spec).expect("the process starts");

    writeln!(writer, "ping").expect("the line is written");
    let seen = lines_until(&mut reader, ECHO_PREFIX);

    assert_eq!(
        seen.last().map(String::as_str),
        Some("echo:ping"),
        "{seen:?}"
    );
    end().expect("the process ends");
}

/// The contract every launcher meets: once ended, the output reaches its end.
fn ends_with_the_output_closed(launcher: &dyn ProcessLauncher, spec: &StartSpec) {
    let ServerProcess {
        writer: _writer,
        mut reader,
        end,
    } = launcher.start(spec).expect("the process starts");

    end().expect("the process ends");

    let mut rest = String::new();
    reader
        .read_to_string(&mut rest)
        .expect("the output is read to its end");
}

#[test]
fn the_start_is_given_its_program_arguments_and_path() {
    let _alone = one_at_a_time();
    let root = TempDir::new("launcher-spec");
    let core = fixture_core(&root);
    let spec = spec_for(&core);

    // The real launcher: the script echoes what it was started with.
    let ServerProcess {
        writer: _writer,
        mut reader,
        end,
    } = ChildLauncher.start(&spec).expect("the fixture starts");
    let seen = lines_until(&mut reader, PATH_PREFIX);
    end().expect("the process ends");
    assert_eq!(
        seen,
        vec![
            format!(
                "{ARGUMENTS_PREFIX}{}",
                core.join("mcp/kensaiapp_server.py").display()
            ),
            format!("{PATH_PREFIX}{GIVEN_PATH}"),
        ]
    );

    // The recording launcher: it records the spec it was handed.
    let recording = RecordingLauncher::echoing();
    let process = recording.start(&spec).expect("the scripted server starts");
    (process.end)().expect("the scripted server ends");
    assert_eq!(recording.starts(), vec![spec]);
}

#[test]
fn a_line_written_to_standard_input_is_answered_by_one_line_on_standard_output() {
    let _alone = one_at_a_time();
    let root = TempDir::new("launcher-answers");
    let spec = spec_for(&fixture_core(&root));

    answers_a_line_with_one_line(&ChildLauncher, &spec);
    answers_a_line_with_one_line(&RecordingLauncher::echoing(), &spec);
}

#[test]
fn ending_the_process_closes_its_output() {
    let _alone = one_at_a_time();
    let root = TempDir::new("launcher-ends");
    let spec = spec_for(&fixture_core(&root));

    ends_with_the_output_closed(&ChildLauncher, &spec);
    ends_with_the_output_closed(&RecordingLauncher::echoing(), &spec);
}

#[test]
fn no_environment_is_set_or_removed_but_path() {
    let _alone = one_at_a_time();
    let root = TempDir::new("launcher-environment");
    let spec = spec_for(&fixture_core(&root));
    let ServerProcess {
        mut writer,
        mut reader,
        end,
    } = ChildLauncher.start(&spec).expect("the fixture starts");

    // `ping` is answered after the environment was printed, which marks its end.
    writeln!(writer, "ping").expect("the line is written");
    let seen = lines_until(&mut reader, "echo:ping");
    end().expect("the process ends");

    let child: BTreeMap<String, String> = seen
        .iter()
        .filter_map(|line| line.strip_prefix(ENVIRONMENT_PREFIX))
        .filter_map(|variable| variable.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    assert_eq!(child.get("PATH").map(String::as_str), Some(GIVEN_PATH));
    // What this process has, the child has too: nothing is removed. The shell adds its own.
    for (name, value) in std::env::vars().filter(|(name, _)| name != "PATH") {
        // The shell drops `DYLD_*` variables and resets these four itself, and a value that
        // holds a newline is printed over several lines.
        let shell_managed =
            name.starts_with("DYLD_") || ["PWD", "OLDPWD", "SHLVL", "_"].contains(&name.as_str());
        if shell_managed || value.contains('\n') {
            continue;
        }
        assert_eq!(
            child.get(&name),
            Some(&value),
            "{name} was changed or removed"
        );
    }
    // Nothing is set: no seat is named unless this process names one.
    assert_eq!(
        child.contains_key("KENSAIAPP_SEAT"),
        std::env::var_os("KENSAIAPP_SEAT").is_some()
    );
}

#[test]
fn start_line_names_the_locked_python_and_the_server_under_the_core() {
    let core = Path::new("/work/kensai/core");

    let (program, arguments) = start_line(core);

    assert_eq!(program, core.join("tools/locked_python.sh"));
    assert_eq!(
        arguments,
        vec![core.join("mcp/kensaiapp_server.py").into_os_string()]
    );
    assert!(
        arguments.iter().all(|argument| argument != "--role"),
        "{arguments:?}"
    );
}
