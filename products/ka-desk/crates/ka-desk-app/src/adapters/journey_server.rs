//! Reads a core's journey through the one server KensaiApp starts for it (QC-17, QC-21, QC-39).
//! This module and its children are the only ones, besides `login_environment`, that start a
//! process (QC-1).

#[cfg(feature = "testing")]
pub mod fakes;
pub mod launcher;
mod shapes;
mod transport;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ka_desk_core::{
    Answer, ChangeStep, Generation, Journey, JourneyServer, Log, LossCause, Offered, Offers,
    ReadingAt, SearchPath, UnusableKind, WalkStates, Warning,
};
use serde_json::{Value, json};

use launcher::StartSpec;
pub use launcher::{ChildLauncher, ProcessLauncher};
use shapes::ToolResult;
use transport::{Connection, Exchange};

/// The tool names of the three readings, as the server lists them.
const JOURNEY: &str = "read_journey";
const CHANGE_STEP: &str = "read_change_step";
const WALK_STATES: &str = "read_walk_states";
/// How long a reading waits for its answer.
const READING_DEADLINE: Duration = Duration::from_secs(5);
/// How long the start's handshake waits for each answer.
const HANDSHAKE_DEADLINE: Duration = Duration::from_secs(20);
/// The name this adapter gives its warnings.
const ADAPTER: &str = "journey_server";

/// How long the adapter waits, in place of a clock it does not read (QC-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadlines {
    pub reading: Duration,
    pub handshake: Duration,
}

impl Default for Deadlines {
    fn default() -> Self {
        Self {
            reading: READING_DEADLINE,
            handshake: HANDSHAKE_DEADLINE,
        }
    }
}

/// A started server and what its latest tool list offers.
struct Live {
    connection: Connection,
    generation: Generation,
    offers: Offers,
}

/// What one core holds: its live process, if any, and how many it has started.
#[derive(Default)]
struct CoreSlot {
    live: Option<Live>,
    started: u64,
}

/// One child server per canonical core path. Calls to one process are serialized, one request
/// and reply at a time; two cores are independent.
pub struct JourneyServers {
    launcher: Box<dyn ProcessLauncher>,
    log: Arc<dyn Log>,
    deadlines: Deadlines,
    table: Mutex<HashMap<PathBuf, Arc<Mutex<CoreSlot>>>>,
}

impl JourneyServers {
    pub fn new(
        launcher: Box<dyn ProcessLauncher>,
        log: Arc<dyn Log>,
        deadlines: Deadlines,
    ) -> Self {
        Self {
            launcher,
            log,
            deadlines,
            table: Mutex::new(HashMap::new()),
        }
    }

    fn slot(&self, core: &Path) -> Arc<Mutex<CoreSlot>> {
        let mut table = self.table.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(table.entry(core.to_path_buf()).or_default())
    }

    /// Starts the core's server and runs its handshake, leaving it live.
    fn start(&self, core: &Path, path: &SearchPath, slot: &mut CoreSlot) -> Result<(), LossCause> {
        let joined = std::env::join_paths(path.folders()).map_err(|_| LossCause::DidNotStart)?;
        let spec = StartSpec::for_core(core, joined);
        let process = self
            .launcher
            .start(&spec)
            .map_err(|_| LossCause::DidNotStart)?;
        let mut connection = Connection::new(process);
        if let Err(cause) = connection.handshake(self.deadlines.handshake) {
            self.end(&mut connection);
            return Err(cause);
        }
        slot.started += 1;
        slot.live = Some(Live {
            connection,
            generation: Generation(slot.started),
            offers: Offers::default(),
        });
        Ok(())
    }

    /// Ends a process: killed, then reaped. A failure of either is written as a `warn` line, and
    /// the process is dropped all the same (CP-94).
    fn end(&self, connection: &mut Connection) {
        if let Err(error) = connection.end() {
            self.log.warning(&Warning {
                adapter: ADAPTER,
                failed: "end_the_server_process",
                continuing_because: "the process is dropped and the next start makes a new one",
                context: vec![("category", error.kind().to_string())],
            });
        }
    }

    /// Drops the slot's live process after ending it.
    fn lose(&self, slot: &mut CoreSlot) {
        if let Some(mut live) = slot.live.take() {
            self.end(&mut live.connection);
        }
    }

    /// One reading: a `tools/call` when the reading was in the latest list, parsed whole.
    fn read<T>(
        &self,
        at: &ReadingAt,
        tool: &str,
        listed: fn(&Offers) -> bool,
        parse: fn(&Value) -> Result<T, UnusableKind>,
    ) -> Answer<T> {
        let slot = self.slot(&at.core);
        let mut slot = lock(&slot);
        let Some(live) = slot.live.as_mut() else {
            return Answer::Lost {
                cause: LossCause::Exited,
            };
        };
        if !listed(&live.offers) {
            return Answer::NotOffered;
        }
        let generation = live.generation;
        let params = json!({
            "name": tool,
            "arguments": {
                "instance_root": at.instance.to_string_lossy(),
                "project": at.project,
            },
        });
        let exchange = live
            .connection
            .request("tools/call", params, self.deadlines.reading);
        match exchange {
            Exchange::Lost(cause) => {
                self.lose(&mut slot);
                Answer::Lost { cause }
            }
            Exchange::Unusable(kind) => Answer::Unusable { generation, kind },
            Exchange::Result(result) => answer_of(generation, &result, parse),
        }
    }
}

fn lock(slot: &Mutex<CoreSlot>) -> MutexGuard<'_, CoreSlot> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a `tools/call` result is as an answer.
fn answer_of<T>(
    generation: Generation,
    result: &Value,
    parse: fn(&Value) -> Result<T, UnusableKind>,
) -> Answer<T> {
    let unusable = |kind| Answer::Unusable { generation, kind };
    match shapes::tool_result(result) {
        Err(kind) => unusable(kind),
        Ok(ToolResult::Refused(text)) => Answer::Refused { generation, text },
        Ok(ToolResult::Structured(value)) => match parse(&value) {
            Ok(value) => Answer::Read { generation, value },
            Err(kind) => unusable(kind),
        },
    }
}

impl JourneyServer for JourneyServers {
    fn offers(&self, core: &Path, path: &SearchPath) -> Offered {
        let slot = self.slot(core);
        let mut slot = lock(&slot);
        let fresh = slot.live.is_none();
        if fresh && let Err(cause) = self.start(core, path, &mut slot) {
            return Offered::Unreachable { cause };
        }
        let deadline = if fresh {
            self.deadlines.handshake
        } else {
            self.deadlines.reading
        };
        let live = slot.live.as_mut().expect("the server is live");
        let listed = match live.connection.request("tools/list", json!({}), deadline) {
            Exchange::Result(result) => {
                shapes::offers_of(&result).map_err(|_| LossCause::Unrecoverable)
            }
            Exchange::Unusable(_) => Err(LossCause::Unrecoverable),
            Exchange::Lost(cause) => Err(cause),
        };
        match listed {
            Ok(offers) => {
                live.offers = offers;
                Offered::Connected {
                    generation: live.generation,
                    offers,
                }
            }
            Err(cause) => {
                self.lose(&mut slot);
                Offered::Unreachable { cause }
            }
        }
    }

    fn read_journey(&self, at: &ReadingAt) -> Answer<Journey> {
        self.read(at, JOURNEY, |offers| offers.journey, shapes::journey)
    }

    fn read_change_step(&self, at: &ReadingAt) -> Answer<ChangeStep> {
        self.read(
            at,
            CHANGE_STEP,
            |offers| offers.change_step,
            shapes::change_step,
        )
    }

    fn read_walk_states(&self, at: &ReadingAt) -> Answer<WalkStates> {
        self.read(
            at,
            WALK_STATES,
            |offers| offers.walk_states,
            shapes::walk_states,
        )
    }
}
