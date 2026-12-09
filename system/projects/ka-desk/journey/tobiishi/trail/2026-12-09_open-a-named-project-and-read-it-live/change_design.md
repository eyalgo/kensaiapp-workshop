# Change Design — ka-desk opens a project the owner names and keeps reading it live

**Date:** 2026-12-09
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the project list's "Project name" field, its "Open the project" control and the lines under each instance (being read, the reason the control is withdrawn, an answer that could not be used, the project open now); the project view's five parts and every line in them; the header's project state and its "old" mark; the line under the header when the journey server cannot be reached, and "Reading again"; the window's title on the project view
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build spans both Rust crates and the web package, across the core's ports and domain, two new adapters and a logging change in every existing adapter, the composition root, the command handlers and the page, with an ordering edge and an atomic-landing edge between them.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened

Paths below are relative to the product's folder, `products/ka-desk`, which `system/projects/ka-desk/project.md` `Product path:` names. Every `CP-n` is a rule of this change's `change_spec.md`.

---

## 1. Change Summary

The reading direction is built end to end. The core (`ka-desk-core`) gains two ports: the **reading port** `JourneyServer`, which `project-view` owns (SDD § 3, the `journey-connection` ↔ `project-view` seam), and a **`Clock`** port among the native services. It gains the open project's state with per-part freshness, the per-core connection state, the opening and reopening of a named project, a follow loop that asks the server again every 500 ms, and the project-view body with its five parts, header state and title. The app crate gains the `journey_server` adapter: one child process per canonical core path, started through the core's own start line, speaking MCP over stdio one request at a time, with a 5-second reading deadline. It checks each answer against the declared shape before handing a typed value to the core. The app crate also gains the `system_clock` adapter. Every adapter that drops an error today writes a `warn` line through the `Log` port, which the composition root now hands to each adapter. The command list gains `open_project`. The page gains the field and its lines under each instance, the project view drawn from the view's records, and the project list as a layer below the header, which the page opens and closes itself. Nothing on the screen asks for a move, and ka-desk reads no journey file. Motion, the scene and the approved look's dressing stay out (spec § Out of Scope).

---

## 2. Blast Radius

The modules are those of NFDR § 1.2. New logic is placed by SDD § 3's parts table, in the module holding each part's `Lives in` unit.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` (`domain` + `ports`) | Modified | **`project-view`**: the reading port `JourneyServer` and the reading value types; the open project's held readings, with their freshness, old marks and read times, the late-reply checks (CP-78) and the recovery to "Reading again" (CP-77, CP-91, CP-92); the per-core connection state and the log line written once per loss (CP-63, CP-73, CP-91, CP-93); the follow loop on a fixed interval (CP-74, CP-79); the project-view body's five parts, the header's state words and the window title (CP-80 to CP-90). **`instance-session`**: the opening of a typed name, the replacement token, and each instance's being-read, refusal and unusable lines (CP-61 to CP-68, CP-70); setting the last-open selection (CP-69); reopening the last project (CP-71); closing the project when its instance is removed (CP-59). **`native-services`** (core side): the `Clock` port, a `warning` method and the `Warning` value on the `Log` port (CP-94), and new `Failure` variants (CP-93). **`app-entry`** (core side): `Command::OpenProject`, `CopyTarget::ShownPath`, `ViewAsk::CloseList` and the body order of CP-59. `InstanceCores` gains `canonical_folder` (CP-72's canonical core path). |
| `crates/ka-desk-app/src/adapters/` | Modified | **`journey-connection`**: a new `journey_server` adapter covering process lifecycle, the start line, the MCP stdio transport, capability discovery, the declared-shape check and mapping to core types (CP-72, CP-73, CP-77, CP-91, QC-17, QC-39). **`native-services`**: a new `system_clock` adapter (QC-12); `logger` writes `warn` lines; `window_title`, `folder_dialog` and `test_bridge` each take the `Log` and write a `warn` line at their dropped-error sites (CP-94). **`local-settings`**: `settings_file` takes the `Log` and writes `warn` lines at its three sites. **`local-environment`**: `login_environment` takes the `Log` and writes `warn` lines at its four sites, and its time limit no longer reads the clock (see Architect Review Notes); `instance_core` implements `canonical_folder`. |
| `crates/ka-desk-app/src/entrypoints/` | Modified | **`app-entry`**: the `open_project` handler, which only delegates, and `REGISTERED` grows to seven names (CP-95, QC-26). |
| `crates/ka-desk-app/src/main.rs` | Modified | **`app-entry`**: builds one shared `Log`, hands it to every adapter, builds `JourneyServer` and `SystemClock`, starts the follow loop on a thread of its own in both builds, and registers `open_project`. |
| `web/src/bridge/` | Modified | **`surface-bridge`**: the view types for the project-view body and the row's field, `openProject`, `CopyTarget` `shown_path` and `ViewAsk` `close_list`, in the port and both adapters. |
| `web/src/view/` | Modified | **`view-renderer`**: the header's instance and project controls with the state words; the "Project name" field, its control and its lines in each row; the project view drawn from the view's part records; the project list as a layer below the header, opened and closed by the page, with Escape and the focus rules of CP-60, CP-64 and CP-67; live regions for the refusal, the loss and "Reading again". |
| `web/src/motion/` | Unchanged | — (it does not exist yet; `motion-controller` is out of scope) |
| `web/src/main.ts`, `web/src/logger.ts` | Unchanged | — |

**Transitive check (NFDR § 1.2).** The core's public surface changes: `DeskPorts` gains two fields, `Log` gains a method, and `Command`, `CopyTarget`, `ViewAsk`, `Body` and `Row` gain variants or fields. Every module importing the core is listed above: the adapters, the entrypoints and `main.rs` (QC-6, QC-7). `web/src/bridge/` mirrors the JSON, and `web/src/view/` imports its types (QC-8). `test_bridge` deserializes `Command` and needs no change for the new variant. Its own change is CP-94's `warn` line.

**Files inside each part**

Rust and TypeScript budgets are those of each packet's `conventions.md` § *File and function budget*: a production file is at most 400 lines, and a function at most 50. No file named here is over budget at the base. The largest are `domain/screen.rs` with 199 lines, `domain/session.rs` with 194 and `main.rs` with 174. CSS has no registered language.

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/ports/journey.rs` (new) | Declares the reading port the journey server adapter implements. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/readings.rs` (new) | Holds the typed values of the three readings and of each answer's outcome. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/project.rs` (new) | Keeps the open project's held readings with their freshness. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/connections.rs` (new) | Tracks each core's reachability and offered readings across ticks. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` (new) | Builds the project-view body's header state, title, lost line and the waits, next and walked parts. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/running.rs` (new) | Builds the lines of *What is running now*. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/stands.rs` (new) | Builds the lines of *Where the project stands*. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/view/project.rs` (new) | Declares the serialized records of the project-view body and the row's field. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/desk/following.rs` (new) | Runs one tick of the follow loop over the cores in use and the project read on the interval. | Rust, within 400 |
| `project-view` | `crates/ka-desk-core/src/domain/view.rs` | Declares the view the page draws. | Rust, within 400 |
| `instance-session` | `crates/ka-desk-core/src/domain/session/opening.rs` (new) | Holds the opening in flight with each instance's project-name lines. | Rust, within 400 |
| `instance-session` | `crates/ka-desk-core/src/domain/session.rs` | Holds the listed instances with the session's transient state. | Rust, within 400 |
| `instance-session` | `crates/ka-desk-core/src/domain/desk/opening.rs` (new) | Carries out the opening of a typed name and the reopening of the last project. | Rust, within 400 |
| `instance-session` | `crates/ka-desk-core/src/domain/desk/instances.rs` | Carries out the add, choose-a-core and remove intents with their save. | Rust, within 400 |
| `instance-session` | `crates/ka-desk-core/src/domain/desk/environment.rs` | Looks for the tools with each instance's core. | Rust, within 400 |
| `native-services` | `crates/ka-desk-core/src/ports/native.rs` | Declares the chooser, clipboard, help, window title, clock and log ports. | Rust, within 400 |
| `native-services` | `crates/ka-desk-core/src/domain/warning.rs` (new) | Holds the value an adapter logs at `warn` when it continues past a failure. | Rust, within 400 |
| `native-services` | `crates/ka-desk-core/src/domain/failure.rs` | Names each failure the core logs with its safe fields. | Rust, within 400 |
| `local-environment` | `crates/ka-desk-core/src/ports/environment.rs` | Declares the instance-core, login and tool-finder ports. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-core/src/domain/command.rs` | Declares the page's commands with their replies. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-core/src/domain/desk/requests.rs` | Dispatches each command to its intent. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-core/src/domain/desk.rs` | Owns the session lock, the ports and the revisioned view. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-core/src/domain/screen.rs` | Picks the body in CP-59's order, then builds it. | Rust, within 400 |
| all core parts | `crates/ka-desk-core/src/domain/words.rs` | Holds every string ka-desk publishes. | Rust, within 400 |
| all core parts | `crates/ka-desk-core/src/domain.rs`, `src/ports.rs` | Re-export the core's surface. | Rust, within 400 |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server.rs` (new) | Implements the reading port over one child server per canonical core path. | Rust, within 400 |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/transport.rs` (new) | Exchanges one JSON-RPC request with its reply over a server's standard input and output. | Rust, within 400 |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/shapes.rs` (new) | Parses each reading's answer against its declared output shape into the core's types. | Rust, within 400 |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/launcher.rs` (new) | Starts a core's server process from the one start line. | Rust, within 400 |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/fakes.rs` (new, behind `#[cfg(feature = "testing")]`) | Gives the tests a launcher that records each start and runs a scripted server over pipes. | Rust, within 400 |
| `native-services` | `crates/ka-desk-app/src/adapters/system_clock.rs` (new) | Implements the clock port. | Rust, within 400 |
| `native-services` | `crates/ka-desk-app/src/adapters/logger.rs` | Writes each failure or warning as one line to both sinks. | Rust, within 400 |
| `native-services` | `crates/ka-desk-app/src/adapters/window_title.rs` | Sets the window's title. | Rust, within 400 |
| `native-services` | `crates/ka-desk-app/src/adapters/folder_dialog.rs` | Opens macOS's folder chooser. | Rust, within 400 |
| `native-services` | `crates/ka-desk-app/src/adapters/test_bridge.rs` | Serves the test build's page with its command endpoint on the loopback address. | Rust, within 400 |
| `local-settings` | `crates/ka-desk-app/src/adapters/settings_file.rs` | Reads or replaces the one settings file. | Rust, within 400 |
| `local-environment` | `crates/ka-desk-app/src/adapters/login_environment.rs` | Takes `PATH` from the owner's login shell under a time limit. | Rust, within 400 |
| `local-environment` | `crates/ka-desk-app/src/adapters/instance_core.rs` | Reads an instance's core location from its folder. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-app/src/adapters.rs` | Declares the adapter modules. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-app/src/entrypoints/commands.rs` | Delegates each page command to the desk. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-app/src/main.rs` | Composes every adapter into the desk for each build. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-app/build.rs` | Builds the page, then the Tauri context naming the commands. | Rust, within 400 |
| `app-entry` | `crates/ka-desk-app/capabilities/default.json` | Grants the page the registered commands. | no budget (JSON) |
| `app-entry` | `crates/ka-desk-app/Cargo.toml` | Declares the app crate's dependencies. | no budget (TOML) |
| `surface-bridge` | `web/src/bridge/port.ts` | Declares the page's view types with the bridge port. | TypeScript, within 400 |
| `surface-bridge` | `web/src/bridge/tauri.ts` | Maps the bridge port onto Tauri's invoke. | TypeScript, within 400 |
| `surface-bridge` | `web/src/bridge/loopback.ts` | Maps the bridge port onto the test build's command endpoint. | TypeScript, within 400 |
| `view-renderer` | `web/src/view/renderer.ts` | Draws each view into the page's slots. | TypeScript, within 400 |
| `view-renderer` | `web/src/view/header.ts` (new) | Draws the header with its instance and project controls. | TypeScript, within 400 |
| `view-renderer` | `web/src/view/list-layer.ts` (new) | Opens the project list as a layer below the header over the project view. | TypeScript, within 400 |
| `view-renderer` | `web/src/view/project-list.ts` | Draws the project list's rows. | TypeScript, within 400 |
| `view-renderer` | `web/src/view/project-field.ts` (new) | Draws one row's "Project name" field, with its control and its lines. | TypeScript, within 400 |
| `view-renderer` | `web/src/view/project-view.ts` (new) | Draws the project-view body from its part records. | TypeScript, within 400 |
| `view-renderer` | `web/src/style.css` | Lays out the page's elements. | no budget (CSS) |

---

## 3. Sub-jobs

Six modules are affected, so there is one sub-job each. The core module, `ka-desk-core`, holds two seams with a real ordering edge between them. Its ports, value types and view records (A) are the contract that the adapters, the entrypoints and the page build against. Its domain logic (B) builds on that contract. So A and B are cut below module granularity.

### Sub-job A — `crates/ka-desk-core`: ports, value types and view records
**Scope:** the types and traits below, with their re-exports. No intent and no screen logic.
**Exposes:**

- **`ports/journey.rs`** — `pub trait JourneyServer: Send + Sync`, automocked like the existing ports:
  - `fn offers(&self, core: &Path, path: &SearchPath) -> Offered;` starts the core's server when none is live, then asks it for its tool list. No other method starts a process.
  - `fn read_journey(&self, at: &ReadingAt) -> Answer<Journey>;`
  - `fn read_change_step(&self, at: &ReadingAt) -> Answer<ChangeStep>;`
  - `fn read_walk_states(&self, at: &ReadingAt) -> Answer<WalkStates>;`
  - The port has no move, launcher or answer method (CP-73, CP-96).
- **`domain/readings.rs`**:
  - `Generation(u64)`: the server process an answer came from, rising with each start.
  - `ReadingAt { core: PathBuf, instance: PathBuf, project: String }`.
  - `Offered = Connected { generation, offers: Offers } | Unreachable { cause: LossCause }`, and `Offers { journey: bool, change_step: bool, walk_states: bool }`.
  - `Answer<T> = Read { generation, value: T } | Refused { generation, text: String } | Unusable { generation, kind: UnusableKind } | NotOffered | Lost { cause: LossCause }`.
  - `LossCause = DidNotStart | Exited | NoAnswer | Unrecoverable`.
  - `UnusableKind = NotJson | MissingField | WrongType | ProtocolError`.
  - `Reading = Journey | ChangeStep | WalkStates`, with a stable name for log lines.
  - `Journey { seed: SeedState, trail_entries: usize, open_stations: Vec<OpenStation { name, path, reached_when: Option<String> }> }`, where `SeedState = NotPicked | Picked { path: Option<String>, stations: Vec<SeedStation { name, ticked: bool, path }> }`.
  - `ChangeStep { state_file: String, status: ChangeStatus, change: Option<String>, steps: Vec<StepRun { step, run }> }`, where `ChangeStatus = Running | NoStateFile | Unreadable | NotAChangeWalk | Ended | NothingPending`.
  - `WalkStates { walks: Vec<Walk { kind: WalkKind, state_file: String, case: WalkCase, steps: Vec<WalkStep { step, run, row, move_name, document: Option<String> each }> }> }`, where `WalkKind = Walk | Change | BuildIdea | ProductDocs` and `WalkCase = NoStateFile | Unreadable | NotAWalkOfItsKind | Ended | Running`.
  - Only what the view draws is kept, so nothing more is held (QC-31).
- **`ports/native.rs`**:
  - `pub trait Clock: Send + Sync { fn now(&self) -> Moment; fn pause(&self, length: Duration); }`
  - `Moment { since_start: Duration, clock_time: String }`. `since_start` is monotonic. `clock_time` is the local time of day as macOS formats it for the owner, which the core shows in an old mark.
  - `Log` gains `fn warning(&self, warning: &Warning);`
- **`domain/warning.rs`** — `Warning { adapter: &'static str, failed: &'static str, continuing_because: &'static str, context: Vec<(&'static str, String)> }`. The three `&'static str` fields are constants the adapter declares, never runtime text. `context` holds only CP-93's safe values: a folder or path, or an error category.
- **`domain/failure.rs`** gains four variants, each with its `what()` and `fields()`, holding no refusal text and no answer body (CP-93):
  - `JourneyServerDidNotStart { core, cause }`
  - `JourneyServerLost { core, instance: Option, project: Option, reading: Option, cause }`
  - `AnswerUnusable { instance, project, reading, kind }`
  - `ProjectRefused { instance, project }`
- **`ports/environment.rs`** — `InstanceCores` gains `fn canonical_folder(&self, folder: &Path) -> PathBuf;`, which returns the folder as given when it cannot be resolved.
- **`domain/command.rs`**:
  - `Command::OpenProject { instance: PathBuf, project: String }`, with the wire name `open_project`.
  - `CopyTarget::ShownPath(String)`, with the wire name `shown_path`.
  - `ViewAsk::CloseList`, with the wire name `close_list`.
- **`domain/view.rs` and `domain/view/project.rs`** (the JSON the page draws; serde as today, an unset field absent):
  - `Body::ProjectView { instance: InstanceRef, project: String, state: String, old: Option<String>, lost: Option<String>, reading_again: Option<String>, parts: Vec<Part>, list: Vec<Row> }`. The wire tag is `project_view`. `list` is the project list for the layer.
  - `Part { key: PartKey, heading: String, lines: Vec<Line> }`. There are always five parts, in CP-80's order. `PartKey = waits | running | stands | next | walked`.
  - `Line { key: String, text: String, path: Option<String>, old: Option<String>, lines: Vec<Line> }`. `key` is unique within its parent and stable across readings. `lines` nests a seed's stations or a step's run.
  - `Row` gains `field: Option<ProjectField>` and `open_now: Option<OpenNow>`.
  - `ProjectField { label, open, offered: bool, withdrawn: Option<String>, reading: Option<String>, refusal: Option<String>, unusable: Option<String> }`.
  - `OpenNow { project: String, text: String }`.
- **`DeskPorts`** gains `journey: Box<dyn JourneyServer>` and `clock: Box<dyn Clock>`. `log` becomes `Arc<dyn Log>`, so the composition root shares one log with every adapter.
- **`Desk`** gains `pub fn follow(&self) -> !`, which loops forever: one tick, then `clock.pause(FOLLOW_INTERVAL)`. It also gains `pub fn follow_once(&self)`, which runs one tick. `handle` takes the new commands. These two method names are contract now, and their bodies are sub-job B's.
- **Constants** in the core: `FOLLOW_INTERVAL = 500 ms` and `READING_AGAIN_FOR = 5 s`.

**Depends on:** none.

### Sub-job B — `crates/ka-desk-core`: intents, freshness, screens and words
**Scope:**
- **The open project's freshness (`domain/project.rs`).** One held value per reading, with `read_at: Option<Moment>`, `old: bool` and the generation it came from. It also holds `open_serial`, `lost_since` and `reading_again_until`. These transitions apply:
  - A valid answer clears that part's old mark.
  - An unusable answer keeps the held value and marks it old (CP-77).
  - A loss marks every part old (CP-91).
  - The first valid answer after a loss starts "Reading again" and clears the lost line (CP-92).
  - An answer from a generation older than the core's current one, or for an `open_serial` that has changed, changes nothing (CP-78).
- **Per-core connection state (`domain/connections.rs`).** Each core is `NotYet`, `Connected { generation, offers }` or `Unreachable`. One `Failure` line is written when a core passes from `NotYet` or `Connected` to `Unreachable`, and none for further failed attempts while it stays unreachable (Architect Review Notes).
- **The follow tick (`desk/following.rs`).** The tick does nothing until the first look has ended. It then does these, in order:
  1. Calls `offers` once for each distinct canonical core among the listed instances that are present and have a found core, passing the `PATH` CP-9 took.
  2. Reads the open project's offered readings in the order journey, change step, walk states, skipping a reading of the same project still in flight (CP-74). While a reopening is pending (CP-71), it reads that project's `read_journey` instead.
  3. Ends a "Reading again" that has run its time.
  4. Publishes only when the built view differs from the last one, ignoring the revision.
- **The opening and reopening (`desk/opening.rs`, `session/opening.rs`).**
  - `open_project` refuses a name made only of spaces. It also refuses an instance that is not listed, is marked "Missing", has no core, or whose core is not `Connected` with `read_journey` offered.
  - Otherwise it records the opening with a new token, publishes the being-read line, calls `read_journey` and applies the answer under the token, as CP-65 to CP-69 and CP-77 say. It returns `Done` once the answer is applied or dropped.
  - The reopening starts pending when the setting's last-open instance is listed, present and has a core. It resolves as CP-71 says. A refusal or an unusable answer ends it, and a loss leaves it pending for the next tick.
  - Opening sets `last_open` and saves through the existing save (CP-69). A refusal saves nothing.
  - `remove_instance` closes the open project, drops an opening and drops a pending reopening on that instance (CP-59, CP-65).
  - `ViewAsk::CloseList` clears every instance's refusal and unusable line (CP-68, "or until the list closes").
- **Copying a shown path.** `CopyTarget::ShownPath` copies only a path the open project's current body shows. Any other path is refused.
- **The screens.** `screen.rs` picks the project view after core-choosing and before the list (CP-59), and gives each eligible row its `field` and `open_now` (CP-61, CP-63, CP-70). `project_screen*` build the five parts, the header state and old mark, the lost line and the title (CP-80 to CP-92).
- **Canonical cores.** `found_core` holds the canonical folder from `canonical_folder`, set where `desk/environment.rs` and `desk/instances.rs` set it today.
- **Words.** Every new string goes in `words.rs`, verbatim from `change_text.md`.

**Exposes:** nothing beyond sub-job A's contract.
**Depends on:** Sub-job A, for every type and trait above.

### Sub-job C — `crates/ka-desk-app/src/adapters/`
**Scope:**
- **`journey_server` with its submodules**: the struct `JourneyServers` implements the `JourneyServer` port. It is given a `ProcessLauncher`, an `Arc<dyn Log>` and its `Deadlines` at construction:
  - **The launcher seam.** `ProcessLauncher` is an adapter-local trait, `fn start(&self, spec: &StartSpec) -> io::Result<ServerProcess>`. `StartSpec { program: PathBuf, args: Vec<OsString>, path: OsString }`. `ServerProcess` holds a line writer to standard input, a line reader of standard output, and an end handle that kills and reaps the process.
  - **The start line.** `ChildLauncher` is the real implementation, and `launcher::start_line(core)` is the one place the adapter names the start contract.
  - **The process table.** One live process is kept per core path, each with the generation it was given at start.
  - **The exchange.** Calls to one process are serialized, one request and reply at a time.
  - **Readings.** Each reading is a `tools/call` with `instance_root` and `project`. It is sent only when the tool was in the process's latest list.
  - **Validation.** Each answer is parsed against the declared shape before anything is returned.
- **`system_clock`**, implementing `Clock`.
- **`logger`** implements `Log::warning` as one `warn` line to each sink.
- **The `warn` sites.** `settings_file`, `login_environment`, `folder_dialog`, `window_title` and `test_bridge` take the `Arc<dyn Log>` in their constructors, or in `serve` for the bridge. Each writes one `Warning` at each site CP-94 lists. `logger.rs`'s own `StandardErrorSink` keeps its drop, with its comment.
- **The time limit.** `login_environment`'s limit waits on one combined event through a single `recv_timeout(limit)`, and no longer calls `Instant::now`.
- **`instance_core`** implements `canonical_folder` with `std::fs::canonicalize`. It already owns `std::fs`.

**Exposes:** `JourneyServers::new(launcher: Box<dyn ProcessLauncher>, log: Arc<dyn Log>, deadlines: Deadlines)`, with `Deadlines::default()` giving 5 s for a reading and 20 s for the start handshake; `ChildLauncher`; `SystemClock::new()`; the changed constructors of the five adapters, each gaining `log: Arc<dyn Log>`; and, behind the crate's new `testing` feature, `adapters::journey_server::fakes`, which holds a `RecordingLauncher` that records each `StartSpec` and runs a scripted MCP server in-process over anonymous pipes.
**Depends on:** Sub-job A, for `JourneyServer`, `Clock`, `Moment`, `Warning`, the reading types and `canonical_folder`.

### Sub-job D — `crates/ka-desk-app/src/entrypoints/`
**Scope:** an `open_project(desk, instance: PathBuf, project: String)` handler that delegates through `delegate` like the other six. `REGISTERED` holds seven names.
**Exposes:** the handler for `main.rs` to register.
**Depends on:** Sub-job A, for `Command::OpenProject`.

### Sub-job E — `crates/ka-desk-app/src/main.rs` (with `build.rs`, `capabilities/default.json`, `Cargo.toml`)
**Scope:**
- **One shared log.** `main.rs` builds one `Arc<Logger>` and hands it to `DeskPorts.log` and to every adapter.
- **New ports.** It builds `JourneyServers` over `ChildLauncher` with `Deadlines::default()`, and `SystemClock`.
- **The follow loop.** `open_and_look` starts `desk.follow()` on a thread of its own beside `first_look`, in both builds.
- **The handler.** It registers `commands::open_project`.
- **Build and grants.** `build.rs` `COMMANDS` and the capability's `allow-open-project` name the seventh command.
- **Dependencies.** `Cargo.toml` adds the `objc2-foundation` features `NSDate`, `NSDateFormatter` and `NSFormatter`. It also adds a `testing = []` feature, which is not in `default`, and names the crate itself under `[dev-dependencies]` with that feature, as `ka-desk-core` does, so the `tests/` files reach `journey_server::fakes`.

**Exposes:** nothing.
**Depends on:** Sub-job C, for the adapters' constructors; Sub-job D, for the handler; Sub-job A, for `DeskPorts`.

### Sub-job F — `web/src/bridge/`
**Scope:** `port.ts` mirrors sub-job A's JSON:
- the `project_view` body, `Part`, `Line`, `ProjectField` and `OpenNow`;
- `Row.field` and `Row.open_now`;
- `CopyTarget` `{ shown_path: string }`;
- `ViewAsk` `"close_list"`.

`DeskBridge` gains `openProject: (instance: string, project: string) => Promise<Reply>`, with a mapping in `tauri.ts` and `loopback.ts`.
**Exposes:** those types, with `openProject`.
**Depends on:** Sub-job A, for the JSON shape. That is a contract dependency, not a build one.

### Sub-job G — `web/src/view/`
**Scope:**
- **The header (`header.ts`).** On the project view, it draws the instance's name and the project as buttons, followed by the state and its old mark.
- **The field (`project-field.ts`).** Under each row with a `field`, it draws the labelled text field with "Open the project", the withdrawn line, the being-read line, the refusal and the unusable line.
- **The project view (`project-view.ts`).** It draws the five parts with their nested lines. A line with a `path` gets the existing path line with "Copy path", whose target is `{ shown_path }`. A line with an `old` mark shows it in words.
- **The layer (`list-layer.ts`).** It opens the project list as a layer below the header, over the project view, from either header button. Escape closes it, focus returns to the button that opened it, and the page sends `readView(null, "close_list")`, handling the promise's rejection through `logger.ts`.
- **The renderer (`renderer.ts`).** It routes the `project_view` screen and keeps the title from `view.title`. The project list is still rebuilt only when the screen changes.

**Exposes:** nothing.
**Depends on:** Sub-job F, for the types and `openProject`.

**Build sequence:**
```
Parallel start: A
After A: B, C, D, F   [parallel]
After C + D: E
After F: G
Atomic-landing edge: A + C (logger.rs, and the five constructors) + E — no green point between them: A adds a required method to the `Log` port and two fields to `DeskPorts`, and `Logger` and `main.rs` must supply them before the workspace compiles, which the card's test command needs.
```

The ordering edges match NFDR § 1.2. The adapters and entrypoints import the core (QC-6, QC-7). Only `main.rs` imports adapters (QC-7). The view imports the bridge's types (QC-8). B before C is a preference, not an edge: C builds against A's contract alone.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — ports, value types, view records | `JourneyServer`, `Clock` and the changed `Log` take `#[cfg_attr(any(test, feature = "testing"), mockall::automock)]` as the existing ports do. `Answer<T>` is generic, so `automock` needs it to be `'static`. Keep `T` owned. |
| B — the open project's freshness | Each held reading is one generic slot, a value with its read time, old flag and generation. All three parts share it. The late-reply check is one comparison done after the port call returns and the lock is taken again: answer generation against the core's current generation, and `open_serial` against the one captured before the call. |
| B — the follow tick | Keep the lock rule `desk.rs` states. Copy what the tick needs out of the session, drop the lock, call the port, then take the lock to apply. The "publish only when changed" check compares the freshly built view with `state.view` with the revision set equal. Without it the page redraws on every tick. |
| B — opening, reopening, removal | The opening token is a counter in the session. A reply whose token is no longer current, or whose instance is no longer listed, is dropped before anything is applied. That one check covers both CP-65 cases, the second opening and the removal. |
| B — the parts and the header | None |
| B — canonical cores | None |
| C — `journey_server`: transport | MCP over stdio. Send `initialize` with a supported `protocolVersion` such as `2025-06-18`, then the `notifications/initialized` notification, then `tools/list`. A reading is `tools/call` with `name` and `arguments { instance_root, project }`. Requests are serialized per process, so each line read belongs to the one request in flight: <br>• A line that is not JSON is that request's `Unusable { NotJson }`. <br>• A JSON line with no `id` is a notification, so skip it and keep waiting. <br>• An `error` object is `Unusable { ProtocolError }`. <br>• `result.isError: true` is `Refused`, and its text is the `content` items of type `text`, joined. <br>• Otherwise `result.structuredContent` is parsed. <br>A reader thread per process sends each line into a channel. The deadline is `recv_timeout(READING_DEADLINE)` on that channel, 5 s for a reading and 20 s for the start handshake, so the adapter reads no clock. End-of-file, a failed write, or a line past an 8 MiB cap is `Lost`. On `Lost`, end the process (kill, then wait) and drop it from the table, so the next `offers` starts a new one with the next generation. |
| C — `journey_server`: shapes | Typed `serde` structs mirroring each tool's declared output shape: required fields are non-optional, enums are closed, and the walk step's properties are `Option`. Parse into them, then map to the core's types. A missing field or a wrong type is `Unusable { MissingField / WrongType }`, by the error's category. |
| C — `journey_server`: launcher | `start_line(core)` returns the program `<core>/tools/locked_python.sh` and the one argument `<core>/mcp/kensaiapp_server.py`. `ChildLauncher` uses `std::process::Command`: `.env("PATH", …)` and nothing else, so no `env_clear` and no `env_remove`. Standard input and output are piped, standard error is null, and it runs in a process group of its own. No `--role` is passed. |
| C — `system_clock` | `since_start` comes from an `Instant` taken when the adapter is made. `clock_time` comes from `NSDateFormatter` with `timeStyle` short and `dateStyle` none, over `NSDate::now()`. The formatter is not `Send`, so make one per call. `pause` is `std::thread::sleep`. |
| C — `logger` `warn` lines | The line starts with `warn`, then the adapter, what failed and `because="…"`, then the `key=value` context through the existing `push_value`. The system log has no warn level: write it with the `oslog` default level, so a failure line keeps `error`. |
| C — `login_environment` time limit | One thread reads the output and then waits on the child, sending a single event. The caller does one `recv_timeout(limit)`. This keeps the kill of the process group on timeout. |
| C — the other `warn` sites | None |
| D — `open_project` handler | None |
| E — composition root | None |
| F — bridge types and `openProject` | None |
| G — the project field | The page draws the field and keeps what the owner types. It is never refilled from a view. The page offers "Open the project" when `field.offered` is true and its own text holds a character other than a space. Enter does what the control does, under the same condition. When a newer view of the same row shows a refusal or an unusable line, put focus in that row's field. |
| G — the project view | Update by `Line.key` the way `project-list.ts` updates rows by id, so a new reading moves no focus and keeps a "Copied" label. When a keyed line that held focus goes, focus goes to the line that takes its place (CP-79). Draw the lost line, "Reading again" and each refusal inside a `role="status"` live region, so each one is announced. |
| G — the layer | The layer reuses the project list's rows from `body.list`. When it opens, the page empties each field. Focus goes to the row's open-now line, which gets `tabindex="-1"`, else the first field, else CP-42's first control. The field and the open-now line exist in the DOM only while the layer is open. |

---

## 5. Test Additions

Layers are those of `testing_doctrine.md` as NFDR § 9 realizes them. "Mock" is `mockall`'s checked mock of the named port, handed through `DeskPorts`. Layer 1 tests touch nothing real.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `crates/ka-desk-core/src/domain/command/tests.rs` | 1 — Unit | none | `open_project`, `shown_path` and `close_list` round-trip on the wire. A field `open_project` does not name is refused (CP-95). |
| A | `crates/ka-desk-core/src/domain/view/tests.rs` | 1 — Unit | none | The `project_view` body, `Part`, `Line`, `ProjectField` and `OpenNow` serialize with their wire names, and an unset field is absent. |
| A | `crates/ka-desk-core/src/domain/failure/tests.rs` | 1 — Unit | none | Each new `Failure` names its `what` and safe fields. `ProjectRefused` and `AnswerUnusable` carry no text field (CP-93). |
| B | `crates/ka-desk-core/src/domain/screen/tests.rs` | 1 — Unit | none (a `Session` built in the test) | CP-59's order, with the project view after core-choosing. A row gets a `field` only when present with a core (CP-61). A missing row, or one with no core, gets none. The field is withdrawn with each line of CP-63, and not offered while the core is `NotYet`. The being-read line names the project (CP-65, CP-71). The open-now line shows above the field (CP-70). The six-titles test stays green with no project open (CP-90). |
| B | `crates/ka-desk-core/src/domain/project/tests.rs` (new) | 1 — Unit | none | Freshness transitions: valid, unusable with a previous value (kept, old, timed), unusable with none (cannot be shown), loss (every part old), first valid answer after a loss (that part clears, the lost line ends, "Reading again" starts), and a later part clearing on its own answer (CP-77, CP-91, CP-92, QC-33). A reply from an older generation, or for a changed `open_serial`, changes nothing (CP-78). |
| B | `crates/ka-desk-core/src/domain/connections/tests.rs` (new) | 1 — Unit | none | `NotYet` to `Connected` to `Unreachable` and back. One failure is logged per passage into `Unreachable`, and none for repeated failed attempts. Offers change across ticks (CP-73). |
| B | `crates/ka-desk-core/src/domain/project_screen/tests.rs` (new) | 1 — Unit | none (readings built in the test) | **Header.** "Walk running" when any walk is `running`. "State cannot be shown yet" before an answer, while not offered, and otherwise. It never reads "Resting". The old mark shows while lost (CP-88, CP-89). The title names the project, the state and the old mark (CP-90). <br>**Waits.** The fixed lead with four lines, and no count (CP-81). <br>**Running.** The change key with step `specs`, its place cannot be shown, and no role. Two steps named `audit` each show their run. The build-idea queue waiting on row 3 with no move shows row 3. A product-docs walk shows its document. A running walk with no step says so. `unreadable` and `not-a-change-walk` show the state file path. Before an answer, "being read" shows, never "Nothing is running". "Nothing is running" shows after both readings answer with nothing running. A reading not offered says so (CP-82). <br>**Stands.** An open station with reached-when, and one with null. A picked seed with five stations, two ticked, the third marked "open" by path, and the count "2 of 5". No station is open and no seed is picked. The finish line cannot be shown yet. A picked seed with a null path (CP-83). <br>**Next.** It cannot be shown yet (CP-84). <br>**Walked.** 79 stations, and 0 stations, each with two lines, never "Nothing has been walked yet" (CP-85). <br>**Lost.** The lost line with the last-read time, and a part never read saying the server cannot be reached (CP-91). <br>**Recovered.** "Reading again" (CP-92). |
| B | `crates/ka-desk-core/src/domain/desk/tests.rs` (extend), or a new child file `desk/following/tests.rs` and `desk/opening/tests.rs` if it grows past easy reading | 1 — Unit | `MockJourneyServer`, `MockClock`, `MockLog`, `MockSettingsStore`, `MockInstanceCores` and the existing port mocks, all through `DeskPorts` | **Opening (CP-62, CP-65, CP-67, CP-69).** A name of spaces is refused with no port call. Enter on "tracker18": the being-read line, then the project view, with `last_open` set and saved once. <br>**Refusal (CP-68, CP-69, CP-93).** The server's words show exactly. The instance is not missing and no save is made. One `ProjectRefused` is logged, with no text. <br>**Two openings (CP-65, CP-78).** Alpha, then beta, where the alpha `read_journey` expectation itself calls `open_project(beta)`. Only beta opens, and alpha's answer or refusal never shows. <br>**Removal mid-opening (CP-65).** The instance is removed inside the expectation, and nothing opens or shows. <br>**Refused name, other readings (CP-66).** The `read_journey` mock refuses, and `read_change_step` and `read_walk_states` are expected zero times. <br>**Unusable opening (CP-77).** No project opens, and the unusable line and the log line show. <br>**Unreachable (CP-63).** `open_project` is refused with no reading. <br>**Tick (CP-74, CP-79).** Reads the open project's three offered readings and no other project. A reading not offered is not called (CP-73). A loss marks old, and the next tick's `offers` starts again (CP-91, CP-92). One `offers` call for two instances whose canonical cores are equal (CP-72). An unchanged view publishes nothing. <br>**Reopen (CP-71).** Opens with no press. A refusal keeps the list with an empty field and the setting unchanged. An unlisted instance makes no reading. An unreachable server retries each tick, then opens. <br>**Removal of the open project (CP-59, CP-69).** The project closes and `last_open` is kept as it stands. <br>**`close_list` (CP-68).** Clears the refusal. <br>**`ShownPath` (CP-87).** Copies a shown path and refuses an unshown one. <br>**Lock rule (CP-75).** A `read_journey` expectation that blocks until a second thread's `copy_path` returns `Done`. |
| B | `crates/ka-desk-core/src/domain/session/tests.rs` | 1 — Unit | none | `the_session_never_sets_the_last_open_selection` stays as it is: adding and removing still leave it as it stands. New: opening sets it (CP-69). A refusal leaves it as it is. |
| B | `crates/ka-desk-core/src/domain/core_order/tests.rs`, `desk/tests.rs` | 1 — Unit | `MockInstanceCores` | `found_core` holds what `canonical_folder` returns, both on look and on choose. |
| C | `crates/ka-desk-app/tests/journey_server.rs` (new) | 2 — Integration | the `RecordingLauncher` of `adapters::journey_server::fakes`, which implements `ProcessLauncher`, records each `StartSpec` and runs a scripted MCP stdio server in-process over anonymous pipes | **Bad answers (QC-17, CP-77).** For each reading: a field missing, a wrong type, a line that is not JSON, and an `error` object, each giving `Unusable` of its kind. `isError` gives `Refused` with the text exactly. A valid answer gives `Read`. <br>**Start line (QC-39, CP-72).** The `StartSpec` is the QC-21 pair under the core, with no `--role` and with `PATH` only. One start for two instances of one core. Two starts for two cores. Every `tools/call` names `instance_root` and `project`. <br>**Offers (CP-73).** A reading absent and then listed is used only once listed. `ask_shukuba_retire` and `start_walk` are listed and never called. <br>**Process loss (QC-33).** Two servers, one exiting mid-run: its call is `Lost`, the next `offers` starts a new process with a higher generation, and the other server's answers are unaffected. <br>**Deadline (CP-91).** A server that never answers gives `Lost { NoAnswer }` after the deadline, with a short `Deadlines` handed to the constructor. |
| C | `crates/ka-desk-app/tests/journey_launcher.rs` (new) | 2 — Integration | none — a fixture core in the test's temporary folder whose `tools/locked_python.sh` is a `/bin/sh` script that echoes its arguments, `PATH` and each input line | Contract suite for `ProcessLauncher`, run against `ChildLauncher` and against the `RecordingLauncher`: the start is given its arguments and `PATH`, a line written to standard input is answered by one line on standard output (the echo script echoes it; the scripted server answers a `ping`), and ending the process closes the output. No test starts the real core's server (NFDR § 9). |
| C | `crates/ka-desk-app/tests/responsiveness.rs` | 2 — Integration | the scripted server set to never answer, through the `RecordingLauncher`; the existing fakes | QC-34: while the desk's opening waits on a server that never answers, a second command (`copy_path`) is served. |
| C | `crates/ka-desk-app/tests/journey_recovery.rs` (new) | 2 — Integration | the scripted servers through the `RecordingLauncher`; `MockClock`; the existing fakes | QC-33, composed through the real `Desk`. An open project's readings are kept and marked old when its server exits. A new process answers at the next tick, and "Reading again" shows. An instance on another core keeps its connected state. |
| C | `crates/ka-desk-app/tests/logger.rs` | 2 — Integration | the two recording sinks already there | Each new `Failure` writes one line with its safe fields to both sinks. An injected fake secret, refusal text and answer body appear in neither. A `Warning` writes one `warn` line to both sinks, naming the adapter, what failed and why continuing is correct (CP-93, CP-94). |
| C | `crates/ka-desk-app/tests/settings_file.rs` | 2 — Integration | the existing filesystem seam's failing disk; a recording `Log` | CP-94: each of the three removal failures, injected, writes its `warn` line. QC-29: after a project opens, the file holds exactly `instances` and `last_open`, with that project. |
| C | `crates/ka-desk-app/tests/login_environment.rs` | 2 — Integration | the existing fake shells; a recording `Log` | CP-94: the sites a test can make happen, injected, each with its `warn` line. The existing timeout test passes with the single-event wait. |
| C | `crates/ka-desk-app/tests/native_fakes.rs` | 2 — Integration | a recording `Log` | The test bridge's failed respond writes a `warn` line. |
| C | `crates/ka-desk-app/tests/instance_core.rs` | 2 — Integration | fixture folders | `canonical_folder` resolves a symlinked core to the same path as its target, and returns an unresolvable folder as given. |
| C | `crates/ka-desk-app/tests/system_clock.rs` (new) | 2 — Integration | none | `since_start` never decreases, `clock_time` is not empty, and `pause` waits at least its length. |
| C | `crates/ka-desk-app/tests/architecture.rs` | 6 — Architecture | none | CP-99. `std::process` and `process::{` are named only under `adapters/journey_server` and `adapters/login_environment`, and `tokio::process` nowhere else (QC-1). `SystemTime::now`, `Instant::now` and `NSDate` are named only in `adapters/system_clock` (QC-12). The existing import, `std::fs`, environment and test-build checks keep passing over the new modules. |
| D, E | `crates/ka-desk-app/tests/configuration.rs`, `tests/entrypoints.rs` | 2 — Integration | none | The registered list and the capability's grants are QC-26's seven, with `open_project` (CP-95, QC-26). |
| F | `web/tests/unit/loopback.test.ts`, `web/tests/unit/tauri.test.ts` | 1 — Unit | the handed-in fetcher or invoke | `openProject` sends `open_project` with `instance` and `project`. `copyPath({ shown_path })` and `readView(null, "close_list")` carry their names. |
| G | `web/tests/ui/project-field.test.ts` (new) for the field's own behaviour, and `web/tests/ui/project-list.test.ts` for the row's tab order | 4 — UI | a stub `DeskBridge` from `tests/ui/support` | **Field and control (CP-61, CP-62, CP-97).** The field has the visible label "Project name" as its accessible name. The control is offered only with `offered` true and non-space text. A field of spaces with Enter calls nothing. Enter calls `openProject` with the text exactly. <br>**Withdrawn (CP-63).** The withdrawn line keeps the typed text. <br>**Refusal (CP-68).** It shows as text inside a live region, the field keeps its text, and focus goes to the field. <br>**Keyed redraw (CP-79).** A newer view never clears the text or moves focus. <br>**Focus (CP-64).** Focus goes to the first field when the list becomes the body. <br>**Keyboard (CP-97).** Tab order through name, path, field, control and removal. |
| G | `web/tests/ui/project-view.test.ts` (new) | 4 — UI | a stub `DeskBridge` | **Drawing (CP-80, CP-87).** Five parts in the given order, with nested lines. Each line with a path gets "Copy path", and pressing it calls `copyPath({ shown_path })`. <br>**Old marks (CP-98).** An old mark in words. <br>**Live regions (CP-91, CP-92).** The lost line and "Reading again" inside a live region. <br>**Keyed redraw (CP-79).** Moves no focus. A focused line that goes hands focus to its replacement. <br>**No moves (CP-96).** No move control and no answer field: no `textbox` in the body. |
| G | `web/tests/ui/list-layer.test.ts` (new) | 4 — UI | a stub `DeskBridge` | **Opening (CP-60, CP-64, CP-70, CP-90).** Either header button opens the layer below the header with fields empty and focus on the open-now line. The title is unchanged. <br>**Escape (CP-60).** Closes the layer, returns focus to the opening button, and sends `close_list`. Escape with the list as the body changes nothing. <br>**Opening a project (CP-67).** Focus is inside the project view, never on `body`. |
| G | `web/tests/ui/text-only.test.ts` | 4 — UI | a stub `DeskBridge` | CP-86 and CP-104: a station named `<img src=x onerror=alert(1)>` shows those characters and adds no element. |
| G | `web/tests/ui/reflow-and-contrast.test.ts`, `web/tests/ui/styles.test.ts` | 4 — UI | none | CP-97: the list with its field at 320 CSS px and 200% text, uncut and with no horizontal scroll. CP-98: old marks and the project view's text hold 4.5 to 1. CP-81: no project-view element uses the waiting colours. |
| G | `web/tests/ui/header.test.ts` (new) for the header's buttons, and `web/tests/ui/renderer.test.ts` for the routing and the title | 4 — UI | a stub `DeskBridge` | The `project_view` screen is routed, `document.title` follows `view.title`, and the header draws its two buttons only on the project view (CP-88, CP-90). |
| E, G | `web/tests/e2e/support/scripted-journey-server.mjs` (new) and `web/tests/e2e/support/test-build.ts` | 5 — End-to-End | a Node script committed beside the tests, started through a fixture core's `tools/locked_python.sh`, answering the three readings from a control file the test writes | Support for the three CP-105 runs. `test-build.ts` makes the fixture core with this start line, and reads the server's start and call records. |
| E, G | `web/tests/e2e/project.spec.ts` (new) | 5 — End-to-End | the test build, a fake login shell and the scripted server above | QC-32's timing test at tracker18's size and at 79 trail stations with 28 unpicked seeds on its disk: the answer changes at a known moment, and the page shows it within 2 seconds (CP-79, CP-105). Golden path: open, refusal, lost, then recovered. |
| E, G | `web/tests/e2e/no-network.spec.ts` | 5 — End-to-End | as above, with both font hosts blocked | QC-27: only the login shell, the developer-tools check and one scripted server per core were started. No network connection was made, and only the settings file was written. QC-35: the list with its field and the project view are drawn in a system typeface, and each control works (CP-105). |
| — | `.behave/features/` | 7 — Specification | QA's scripted journey server | QA's red scenarios turn green. The first unit's 53 kept scenarios stay green (CP-106). No change by the Developer. |

**Examples → rows.** Each Example in `change_spec.md` maps to these rows:

| Example | Row |
|---|---|
| List with empty field, focus, not offered | `screen/tests.rs`; `project-list.test.ts` |
| "tracker18" typed, so offered | `project-list.test.ts` |
| Spaces, so not offered and Enter does nothing | `project-list.test.ts`; `desk/tests.rs` (refused) |
| Enter opens, being read, `last_open` set | `desk/tests.rs` opening; `settings_file.rs`; `list-layer.test.ts` focus |
| Refusal in the server's words | `desk/tests.rs` refusal; `project-list.test.ts` refusal; `logger.rs` |
| `read_journey` refuses, others answer | `desk/tests.rs` refused name, other readings |
| Alpha, then beta | `desk/tests.rs` two openings |
| Removal mid-opening | `desk/tests.rs` removal mid-opening |
| Missing or no core, so no field | `screen/tests.rs` |
| Unreachable | `screen/tests.rs`; `project-list.test.ts`; `desk/tests.rs` |
| Not offering `read_journey` | `screen/tests.rs` |
| Header opens the layer | `list-layer.test.ts` |
| Escape in the layer | `list-layer.test.ts` |
| Escape as the body | `list-layer.test.ts` |
| Walk running, header and title | `project_screen/tests.rs` header |
| No walk, or not answered | `project_screen/tests.rs` header |
| Waits part | `project_screen/tests.rs` waits; `styles.test.ts` |
| Change running with `specs` | `project_screen/tests.rs` running |
| Two steps named `audit` | `project_screen/tests.rs` running |
| Build-idea row 3 | `project_screen/tests.rs` running |
| `unreadable` with copy | `project_screen/tests.rs`; `project-view.test.ts` |
| Just opened | `project_screen/tests.rs` running and header |
| Nothing running | `project_screen/tests.rs` |
| Picked seed with five stations | `project_screen/tests.rs` stands |
| Reached-when null | `project_screen/tests.rs` stands |
| No station, no seed, finish line | `project_screen/tests.rs` stands |
| What comes next | `project_screen/tests.rs` next |
| 79 trail entries | `project_screen/tests.rs` walked |
| 0 trail entries | `project_screen/tests.rs` walked |
| `<img…>` station | `text-only.test.ts` |
| Copy the seed's path | `desk/tests.rs` `ShownPath`; `project-view.test.ts` |
| Station ticked on disk within 2 s | `project.spec.ts` timing; `project-view.test.ts` keyed redraw; `desk/tests.rs` tick |
| Step with no `run` | `journey_server.rs` bad answers; `project/tests.rs` |
| Opening answered with a line that is not JSON | `journey_server.rs`; `desk/tests.rs` unusable opening |
| Process exits | `project/tests.rs`; `project_screen/tests.rs` lost; `project-view.test.ts` live regions; `journey_recovery.rs` |
| New process answers | `journey_recovery.rs`; `project/tests.rs` |
| Never answers | `journey_server.rs` deadline; `responsiveness.rs` |
| `read_walk_states` dropped, then offered again | `journey_server.rs` offers; `desk/tests.rs` tick; `connections/tests.rs` |
| Move tools listed | `journey_server.rs` offers; `project-view.test.ts` no moves |
| Reopen answers | `desk/tests.rs` reopen |
| Reopen while unreachable | `desk/tests.rs` reopen; Behave CP-71 |
| Reopen refused | `desk/tests.rs` reopen |
| Reopen with the instance unlisted | `desk/tests.rs` reopen |
| Two instances sharing a core | `journey_server.rs` start line; `desk/tests.rs` tick |
| Fake launcher records | `journey_server.rs`; `journey_launcher.rs` |
| Session reads no file, opens no network | `no-network.spec.ts`; `architecture.rs` |
| Removing the open project's instance | `desk/tests.rs` removal of the open project |
| Adapter failures injected | `settings_file.rs`, `login_environment.rs`, `native_fakes.rs` |
| A dropped error no test can make | the review gate at `development-implementation` (Architect Review Notes lists the sites) |
| Keyboard alone | `project-list.test.ts` |
| 320 px at 200% | `reflow-and-contrast.test.ts` |
| Old in words, with contrast | `reflow-and-contrast.test.ts`; `project-view.test.ts` |
| A command outside the list | `configuration.rs`; `command/tests.rs` |
| Architecture checks | `architecture.rs`; the web `tests/architecture` unchanged and passing |
| The suites run | the rows above |
| UI tests | the `tests/ui` rows |
| End-to-end tests | the `e2e` rows |
| Behave | `.behave` |
| Security | `development-security` |
| Design reviewed | Architect Review Notes |
| Card's test command | all of the above |

**Rule-implied edges.**
- A newly offered `read_journey` lifts the withdrawal: covered by the `connections/tests.rs` row and the `screen/tests.rs` withdrawn rows.
- A refusal clears at the next opening under the instance: `desk/tests.rs` opening.
- A refusal clears when the list closes: `close_list`.
- Before any connection, the control is not offered: `screen/tests.rs`.
- A `Read` for a project already closed: `project/tests.rs` `open_serial`.
- A reopening's instance is removed while pending: `desk/tests.rs`, the removal mid-opening case, run with the reopening.

**What this change stops proving.**
- `architecture.rs`'s `process_is_named_only_in_login_environment…` assertion that only `login_environment` names `std::process` is widened to `journey_server` as well. QC-1 is re-proved by the widened assertion.
- `the_registered_commands_are_within_qc_26s_list` now expects seven names, not six. Same clause, same test.
- `login_environment`'s timeout is still proved by its existing never-exits test.
- No other assertion is retired.

---

## Testing the change from outside the code

The way in is `browser`, from NFDR § 9's `Behave way in:` line.

- **Opening a named project** (CP-61 to CP-71) — reached through the browser way in: a scenario types the name into the "Project name" field of the test build's page, presses Enter, and reads the project view and the settings file. QA's `ka_desk_opens_a_project_the_owner_names.feature` and `ka_desk_returns_to_the_last_project.feature` do this.
- **The project view's parts, header and title** (CP-80 to CP-90) — reached through the browser way in: a scenario scripts the journey server's three readings and reads the page's text, its live regions and `document.title`. See `ka_desk_shows_an_open_projects_journey.feature`.
- **Live updates, loss and recovery** (CP-74, CP-75, CP-79, CP-91, CP-92) — reached through the browser way in: a scenario changes the scripted answer, or downs or hangs the scripted server, and watches the page within the time bars. See `ka_desk_keeps_an_open_project_live.feature`.
- **Starting the core's own server** (CP-72, CP-73) — reached through the browser way in: the scripted server records its starts and calls in its control folder, and the scenario reads them. See `ka_desk_reads_through_the_cores_own_journey_server.feature`.

These scenarios need three things of this design. The deadline must be longer than 2.5 seconds, and it is 5 (QA's question 10). The field must be a `textbox` named "Project name". The lost line, "Reading again" and each refusal must sit in a live region.

---

## Records this change makes false

None — read `docs/adr/` (0001 to 0010 and the index), `docs/nfdr.md` (§§ 1 to 10), `docs/fdr.md`, searched for the rules this change's spec cites, and `docs/SDD.md` § 3 and § 6 S-1. Nothing in them goes false.
- The adapters, ports, owners and commands this change adds are the ones these records already name: `journey_server`, `system_clock`, the reading port, the clock port and "open a project" (QC-1, QC-12, QC-26, SDD § 3).
- The interval and the deadline are left to a change's design by ADR-0005 and SDD § 3.
- The capability check against the declared shape realizes QC-17 and QC-39 as written.

---

## Architect Review Notes

**The review gates delegated to this stage (CP-108; NFDR QC-2, QC-14, QC-15, QC-24, QC-25, QC-31, QC-42):**

- **QC-2 — pass.**
  - The page draws the header's words, the parts, their lines and their order exactly as the view gives them.
  - It decides only these: whether its own field holds a character other than a space, which is input and not a journey fact; whether the layer is open; and where focus goes, which the renderer owns (SDD § 3, `view-renderer`).
  - Every journey-derived word, mark and order is built in `project_screen*`.
- **QC-14 — pass.**
  - The change adds the adapter and the port together.
  - The port carries only what ka-desk shows: the three readings' kept fields, offers, generations, refusals, unusable kinds and losses.
  - A later change to the server's tools or schemas lands in `adapters/journey_server/` only, with `shapes.rs` and `transport.rs` as the seams. It touches the port only where ka-desk shows something new.
- **QC-15 — pass.**
  - The settings port is unchanged.
  - `settings_file` gains only a `Log` and three `warn` lines, and storage stays behind it.
- **QC-24 — pass.**
  - No crate and no package is added.
  - `crates/ka-desk-app/Cargo.toml` enables three features of `objc2-foundation`, which is already a dependency: `NSDate`, `NSDateFormatter` and `NSFormatter`. `system_clock` needs them to format the local time of day the way macOS does for the owner, with no time zone read of ka-desk's own.
  - `chrono`, the obvious alternative, would read `TZ` from the environment outside `main.rs` (QC-25) and add a direct dependency.
- **QC-25 — pass.**
  - The data entry points this change uses are a journey server's standard output and the commands the page sends, and both are already in QC-25's set.
  - `open_project` is on QC-26's list.
  - The clock carries no outside content and no trust assumption. Its formatted time is only shown.
  - The server child inherits ka-desk's environment, with `PATH` replaced. ka-desk reads none of it, and no `env::var` is added outside `main.rs`.
- **QC-31 — pass.**
  - The view gains the typed name; the server's names, paths, ticks, reached-when texts, walk kinds and steps; a refusal's text; and a read time of day.
  - The setting gains no key.
  - None of these is personal data. A path may hold the account's short name, shown only on the owner's own computer, as the spec's Gap 14 found.
- **QC-42 — pass.**
  - `launcher::start_line` is the one place `adapters/journey_server/` names the start contract.
  - `instance_core`'s `REQUIRED_ENTRIES` names the same pair for QC-21's validation, which QC-42 allows: "touches the `instance_core` adapter and the start line in the `journey_server` adapter only".
  - CP-108's "the only place" is read as the only place within the journey-server adapter. That reading takes nothing from QC-42, because the two adapters may not import each other (QC-6).

**Decisions beyond the spec (kind in brackets):**

- **The interval is 500 ms, the reading deadline is 5 s, and the start handshake's deadline is 20 s (b).**
  - ADR-0005 and SDD § 3 leave all three to this design.
  - 500 ms leaves 1.5 s of the 2-second bar for three readings, the publish and the page's long-poll, on the scripted servers QC-32 measures.
  - 5 s answers QA's question 10: longer than the 2.5 s the scenarios script.
  - 20 s for `initialize` allows the real core's `locked_python.sh` to prepare its environment on a first start. A slower start counts as `DidNotStart`.
- **"Reading again" shows for 5 seconds (b).** CP-92 leaves how long to the design. 5 s outlasts at least one page redraw. The movement is the motion work's.
- **Requests to one server process are serialized (b).** CP-77 must attribute a line that is not JSON to the reading it answered. With one request in flight per process, every line belongs to that request. Two openings in a row therefore wait one behind the other on the same server. CP-65 still holds, because the token decides which answer counts.
- **A server that keeps failing to start writes one log line per run of failures (b).** CP-93 says each failure writes one line, and is silent on whether each retry of a server already counted as down is a new failure. Retrying every 500 ms would write two lines a second for as long as the server is down. So `connections.rs` writes one `JourneyServerDidNotStart` or `JourneyServerLost` line when a core passes into `Unreachable`, and none for further attempts until it has connected again. Each unusable answer still writes its own line, as CP-77 states explicitly. This is reversible.
- **"Open the project" is not offered before a core's first connection attempt ends (b).** CP-63 withdraws the control while the server cannot be reached, or does not offer `read_journey`. Before the first attempt, neither is known. So the control is not offered, with no reason line, until the first tick after the first look settles it, which is at most one start handshake. Offering it then would send a reading no tick has shown the server can take.
- **A picked seed whose path is null (b).** The declared shape allows `seed_path: null` with `seed_picked: true`. CP-83 names the seed by its path's last part. So with no path, the seed's line says its name cannot be shown, and its stations are still listed, with no guess (FDR R-21).
- **The declared shape is the one in the server's source (b).**
  - CP-77 checks each answer against "the output shape the server declares".
  - `shapes.rs` mirrors the shapes the spec's Verified Claims read in the server's source: required fields, types and closed enums. It parses each answer into them.
  - ka-desk does not compare the `outputSchema` a `tools/list` carries at run time. That comparison would be a general JSON-schema check, needing a new crate (QC-24) for no behaviour the spec states.
- **Closing the layer is carried by `read_view` with the ask `close_list` (b).** CP-95 leaves which listed command, if any, carries it. CP-68 ends a refusal "until the list closes", and the refusal is core state. So the core must hear of the close, and `read_view`, already on QC-26's list, carries it. Opening the layer sends nothing.
- **"Copy path" on the project view sends the path shown, and the core copies it only when its current body shows it (b).** CP-87 copies "every path the project view shows". The existing `instance_path` target already names a path and is checked against the list, and `shown_path` follows it.
- **The project list's layer is the page's own state (d).** SDD § 3 gives layers and focus to `view-renderer`. The view carries `body.list`, and the page opens it from the header buttons. The window title does not change, because the core's view does not change (CP-90).
- **The time of day comes from macOS's formatter through the clock port (b).** CP-77 and CP-91 mark old "with the time it was read". The core reaches no clock (QC-11), so `Moment.clock_time` arrives already formatted by `system_clock`.
- **Two sub-jobs inside `ka-desk-core` (d).** The ports, types and view records are a contract that three other modules build against, and the domain logic builds on it. That is an ordering edge inside one module (Step 3's single-module exception).
- **Found while walking: `login_environment` reads the clock (e, small, fixed in place).**
  - QC-12 says "`system_clock` owns the clock … No other module of the crate does any of these", and CP-99 asserts it for the clock.
  - `login_environment.rs` calls `Instant::now()` to compute its limit's remaining time.
  - The change already edits that file for CP-94, so its wait becomes one `recv_timeout(limit)` on one combined event, which needs no clock reading. `architecture.rs` then asserts `Instant::now` only in `system_clock`.
- **CP-94's sites no test can make happen go to QC-36's review at `development-implementation` (as the spec states).** Each one is still to carry its `warn` line in code:
  - in `login_environment.rs`, the kill of a process group already past its limit, and the reap after it;
  - in `journey_server`, the kill and reap of a lost process;
  - in `window_title.rs`, a refused title, which needs a real window.

  Every other site is injected at layer 2 (§ 5).
- **No ask of QA's step.** QA's scenarios are testable through the browser way in as written. Their one open question, the deadline, is answered above.
