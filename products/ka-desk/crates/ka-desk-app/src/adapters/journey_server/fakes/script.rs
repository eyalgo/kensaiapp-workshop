//! What a scripted server is told to do: its actions, and the script that gives them.

/// What a scripted server does after a line it was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Writes this text, then a newline.
    Write(String),
    /// Ends: its output closes, as a server that exited does.
    Exit,
}

/// A scripted server: the actions it takes for each line it is sent, in order. No action is a
/// server that never answers.
pub type Script = Box<dyn FnMut(&str) -> Vec<Action> + Send>;
