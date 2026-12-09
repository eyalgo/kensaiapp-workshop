//! The needed-tools rule (CP-8): which of `claude`, `git` and `uv` a search path lacks.

use std::path::Path;

use crate::ports::{DeveloperTools, LoginEnvironment, SearchPath, ToolFinder};

/// The `git` macOS puts in `/usr/bin` before any developer tools are installed.
const STUB_GIT: &str = "/usr/bin/git";

/// A program KensaiApp needs on the owner's `PATH`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Claude,
    Git,
    Uv,
}

impl Tool {
    /// Every needed tool, in the order the screen names them.
    pub const ALL: [Tool; 3] = [Tool::Claude, Tool::Git, Tool::Uv];

    /// The program's name as the finder is asked for it.
    ///
    /// ```
    /// use ka_desk_core::Tool;
    /// let names: Vec<_> = Tool::ALL.into_iter().map(Tool::program).collect();
    /// assert_eq!(names, ["claude", "git", "uv"]);
    /// ```
    pub fn program(self) -> &'static str {
        match self {
            Tool::Claude => "claude",
            Tool::Git => "git",
            Tool::Uv => "uv",
        }
    }
}

/// The needed tools the search path lacks, in the order of [`Tool::ALL`].
pub fn missing_tools(
    finder: &dyn ToolFinder,
    login: &dyn LoginEnvironment,
    path: &SearchPath,
) -> Vec<Tool> {
    Tool::ALL
        .into_iter()
        .filter(|tool| !is_present(finder, login, path, *tool))
        .collect()
}

fn is_present(
    finder: &dyn ToolFinder,
    login: &dyn LoginEnvironment,
    path: &SearchPath,
    tool: Tool,
) -> bool {
    let matches = finder.executables_named(path, tool.program());
    if matches.is_empty() {
        return false;
    }
    if tool != Tool::Git || matches.iter().any(|found| found != Path::new(STUB_GIT)) {
        return true;
    }
    // Only the stub: it is a real git only once the developer tools stand behind it.
    login.developer_tools() == DeveloperTools::Present
}

#[cfg(test)]
mod tests;
