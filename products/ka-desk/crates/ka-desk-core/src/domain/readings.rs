//! The typed values of the journey server's three readings and of each answer's outcome.
//!
//! Only what the project view draws is held (QC-31), and every closed value set is an enum.

use std::path::PathBuf;

/// The server process an answer came from; it rises with each start of a core's server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Generation(pub u64);

/// Where one reading is taken: the core whose server answers, the instance and the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingAt {
    pub core: PathBuf,
    pub instance: PathBuf,
    pub project: String,
}

/// Which of the three readings a core's server lists as a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Offers {
    pub journey: bool,
    pub change_step: bool,
    pub walk_states: bool,
}

/// Why a server stopped answering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LossCause {
    DidNotStart,
    Exited,
    NoAnswer,
    Unrecoverable,
}

/// How an answer could not be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnusableKind {
    NotJson,
    MissingField,
    WrongType,
    ProtocolError,
}

/// What asking a core's server for its tools found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offered {
    Connected {
        generation: Generation,
        offers: Offers,
    },
    Unreachable {
        cause: LossCause,
    },
}

/// The outcome of one reading. `T` is owned so the port can be mocked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer<T> {
    Read {
        generation: Generation,
        value: T,
    },
    Refused {
        generation: Generation,
        text: String,
    },
    Unusable {
        generation: Generation,
        kind: UnusableKind,
    },
    NotOffered,
    Lost {
        cause: LossCause,
    },
}

impl<T> Answer<T> {
    /// The server process the answer came from, when it came from one.
    pub fn generation(&self) -> Option<Generation> {
        match self {
            Self::Read { generation, .. }
            | Self::Refused { generation, .. }
            | Self::Unusable { generation, .. } => Some(*generation),
            Self::NotOffered | Self::Lost { .. } => None,
        }
    }
}

/// One of the three readings, with a stable name for a log line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reading {
    Journey,
    ChangeStep,
    WalkStates,
}

impl Reading {
    /// The reading's name in a log line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Journey => "journey",
            Self::ChangeStep => "change_step",
            Self::WalkStates => "walk_states",
        }
    }
}

/// A station the project has open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenStation {
    pub name: String,
    pub path: String,
    pub reached_when: Option<String>,
}

/// One station on the picked seed's checklist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedStation {
    pub name: String,
    pub ticked: bool,
    pub path: String,
}

/// Whether a seed is picked, and its stations when it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedState {
    NotPicked,
    Picked {
        path: Option<String>,
        stations: Vec<SeedStation>,
    },
}

/// What `read_journey` gives and the view draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journey {
    pub seed: SeedState,
    pub trail_entries: usize,
    pub open_stations: Vec<OpenStation>,
}

/// What the change walk's state file says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeStatus {
    Running,
    NoStateFile,
    Unreadable,
    NotAChangeWalk,
    Ended,
    NothingPending,
}

/// A step the change walk waits on, with the run that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRun {
    pub step: String,
    pub run: String,
}

/// What `read_change_step` gives and the view draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeStep {
    pub state_file: String,
    pub status: ChangeStatus,
    pub change: Option<String>,
    pub steps: Vec<StepRun>,
}

/// The kind of walk a state file belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkKind {
    Walk,
    Change,
    BuildIdea,
    ProductDocs,
}

/// Whether a walk's state file is there, readable, of its kind, ended or running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkCase {
    NoStateFile,
    Unreadable,
    NotAWalkOfItsKind,
    Ended,
    Running,
}

/// A step a walk is on; each property is the kind's own, so each is optional.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WalkStep {
    pub step: Option<String>,
    pub run: Option<String>,
    pub row: Option<String>,
    pub move_name: Option<String>,
    pub document: Option<String>,
}

/// One walk of the four state files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walk {
    pub kind: WalkKind,
    pub state_file: String,
    pub case: WalkCase,
    pub steps: Vec<WalkStep>,
}

/// What `read_walk_states` gives and the view draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkStates {
    pub walks: Vec<Walk>,
}
