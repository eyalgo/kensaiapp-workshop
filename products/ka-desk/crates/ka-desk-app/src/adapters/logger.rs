//! Writes each failure the core names as one line to the system log, mirrored to standard error
//! (NFDR § 7, QC-36).

use std::io::{self, Write};

use ka_desk_core::{Failure, Log, Warning};
use oslog::OsLog;

/// The subsystem the system log files ka-desk's lines under.
pub const BUNDLE_IDENTIFIER: &str = "app.kensaiapp.ka-desk";
/// The category of every line this logger writes to the system log.
const CATEGORY: &str = "failure";

/// Where a line of the log goes.
pub trait LogSink: Send + Sync {
    /// A failure's line.
    fn write_line(&self, line: &str);

    /// A `warn` line. A sink with no level of its own writes it as it writes any line.
    fn write_warning_line(&self, line: &str) {
        self.write_line(line);
    }
}

/// The macOS unified log. Its lines are marked public, because the log hides a dynamic string as
/// `<private>` otherwise; the `oslog` crate passes each message through a `%{public}s` format.
pub struct SystemLogSink {
    log: OsLog,
}

impl SystemLogSink {
    pub fn new(subsystem: &str) -> Self {
        Self {
            log: OsLog::new(subsystem, CATEGORY),
        }
    }
}

impl LogSink for SystemLogSink {
    fn write_line(&self, line: &str) {
        self.log.error(line);
    }

    /// The system log has no `warn` level, so a warning takes its default level and a failure
    /// keeps `error`.
    fn write_warning_line(&self, line: &str) {
        self.log.default(line);
    }
}

/// The process's standard error.
#[derive(Debug, Clone, Copy, Default)]
pub struct StandardErrorSink;

impl LogSink for StandardErrorSink {
    fn write_line(&self, line: &str) {
        // A sink that cannot write its own line has nowhere to report it (CP-94's one exception).
        writeln!(io::stderr().lock(), "{line}").ok();
    }
}

/// The core's [`Log`], writing one line per failure or warning to both sinks.
pub struct Logger {
    system: Box<dyn LogSink>,
    standard_error: Box<dyn LogSink>,
}

impl Logger {
    pub fn new(system: Box<dyn LogSink>, standard_error: Box<dyn LogSink>) -> Self {
        Self {
            system,
            standard_error,
        }
    }
}

impl Log for Logger {
    fn failure(&self, failure: &Failure) {
        let line = line_of(failure);
        self.system.write_line(&line);
        self.standard_error.write_line(&line);
    }

    fn warning(&self, warning: &Warning) {
        let line = warning_line_of(warning);
        self.system.write_warning_line(&line);
        self.standard_error.write_warning_line(&line);
    }
}

/// The word that starts a warning's line.
const WARN: &str = "warn";

/// `warn`, the adapter, what failed and `because=` why continuing is correct, then the context
/// as `key=value`.
fn warning_line_of(warning: &Warning) -> String {
    let mut line = format!("{WARN} {} {} because=", warning.adapter, warning.failed);
    push_value(&mut line, warning.continuing_because);
    for (key, value) in &warning.context {
        line.push(' ');
        line.push_str(key);
        line.push('=');
        push_value(&mut line, value);
    }
    line
}

/// `what` followed by `key=value` for each field, in the order the failure gives them.
fn line_of(failure: &Failure) -> String {
    let mut line = failure.what().to_owned();
    for (key, value) in failure.fields() {
        line.push(' ');
        line.push_str(key);
        line.push('=');
        push_value(&mut line, &value);
    }
    line
}

/// A value as it is, or in quotes when a space, a quote or an `=` would blur where it ends.
fn push_value(line: &mut String, value: &str) {
    let plain = !value.is_empty()
        && !value
            .chars()
            .any(|character| character.is_whitespace() || matches!(character, '"' | '\\' | '='));
    if plain {
        line.push_str(value);
        return;
    }
    line.push('"');
    for character in value.chars() {
        match character {
            '"' | '\\' => {
                line.push('\\');
                line.push(character);
            }
            '\n' => line.push_str("\\n"),
            _ => line.push(character),
        }
    }
    line.push('"');
}
