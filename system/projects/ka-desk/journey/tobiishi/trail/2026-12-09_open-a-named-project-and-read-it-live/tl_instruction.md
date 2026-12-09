# Tech Lead instruction — open-a-named-project-and-read-it-live: ka-desk opens a project the owner names and keeps reading it live

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet README.md opened, and its seven concern files read; TypeScript — step 1, `project.md` `Languages:` — packet README.md opened, and its seven concern files read
**Product root:** `products/ka-desk` — every path below is relative to it.
**Scope:** the reading direction end to end: the core's reading and clock ports, the open project's held readings with their freshness, the opening and reopening of a typed project name, the follow loop, the project-view body, the journey-server and clock adapters, `warn` lines through the `Log` port in every adapter, the `open_project` command, and the page's field, project view and project-list layer.

Paths in `crates/…`, `web/…` and `.behave/…` are under the product root. `CP-n` is a rule of `change_spec.md`; `QC-n` is an NFDR entry; `ADR-n` is a record in `docs/adr/`.

**Every string the change publishes comes verbatim from `change_text.md`.** A task below that adds words to `crates/ka-desk-core/src/domain/words.rs` takes each from that file and invents none. A test asserts the labels `change_spec.md` pins (Gap 15) and the facts each other line carries, never the free wording of a line.

---

## Project layout

```
products/ka-desk/
  Cargo.toml                                              (unchanged — workspace root)
  crates/ka-desk-core/src/
    ports.rs                                              ← modified (re-exports)
    ports/journey.rs                                      ← new (the reading port)
    ports/journey/tests.rs                                ← new
    ports/native.rs                                       ← modified (Clock, Moment, Log::warning)
    ports/environment.rs                                  ← modified (InstanceCores::canonical_folder)
    domain.rs                                             ← modified (re-exports)
    domain/readings.rs                                    ← new
    domain/warning.rs                                     ← new
    domain/failure.rs                                     ← modified (+4 variants)
    domain/project.rs                                     ← new (held readings, freshness)
    domain/project/tests.rs                               ← new
    domain/connections.rs                                 ← new (per-core connection state)
    domain/connections/tests.rs                           ← new
    domain/project_screen.rs                              ← new
    domain/project_screen/running.rs                      ← new
    domain/project_screen/stands.rs                       ← new
    domain/project_screen/tests.rs                        ← new
    domain/session.rs                                     ← modified (new state, last-open setter)
    domain/session/opening.rs                             ← new
    domain/view.rs                                        ← modified (Body::ProjectView, Row fields)
    domain/view/project.rs                                ← new (serialized records)
    domain/screen.rs                                      ← modified (CP-59 order, row field, open-now)
    domain/command.rs                                     ← modified (OpenProject, ShownPath, CloseList)
    domain/desk.rs                                        ← modified (DeskPorts, follow)
    domain/desk/following.rs                              ← new (the follow tick)
    domain/desk/opening.rs                                ← new (opening, reopening)
    domain/desk/instances.rs, environment.rs, requests.rs ← modified
    domain/words.rs                                       ← modified (new strings)
  crates/ka-desk-app/
    Cargo.toml                                            ← modified (objc2 features, `testing` feature)
    build.rs, capabilities/default.json                   ← modified (seventh command)
    src/main.rs                                           ← modified (shared log, new ports, follow thread, handler)
    src/adapters.rs                                       ← modified (declares the new adapters)
    src/adapters/journey_server.rs                        ← new
    src/adapters/journey_server/{transport,shapes,launcher}.rs  ← new
    src/adapters/journey_server/fakes.rs                  ← new (behind `testing`)
    src/adapters/system_clock.rs                          ← new
    src/adapters/{logger,settings_file,login_environment,folder_dialog,window_title,test_bridge,instance_core}.rs  ← modified
    src/entrypoints/commands.rs                           ← modified
    tests/{journey_server,journey_launcher,journey_recovery,system_clock}.rs  ← new
    tests/{architecture,configuration,entrypoints,instance_core,logger,login_environment,native_fakes,responsiveness,settings_file}.rs  ← modified
  web/src/bridge/{port,tauri,loopback}.ts                 ← modified
  web/src/view/{header,list-layer,project-field,project-view}.ts  ← new
  web/src/view/{renderer,project-list}.ts, web/src/style.css      ← modified
  web/tests/unit, web/tests/ui, web/tests/e2e             ← new and modified files named per task
```

`docs/SDD.md` § 3 has a parts table, and every new unit above sits in the module holding its part's `Lives in` entry. The generated Tauri files (`crates/ka-desk-app/permissions/autogenerated/`, `crates/ka-desk-app/gen/schemas/`) are written by the build; commit what Task 22's build writes there.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Atomic-landing edge carried as two landings, Tasks 5 and 9.** `change_design.md` §3 joins sub-job A, the logger and five constructors of C, and E into one landing. As one task it would also have to hold the journey-server and clock adapters, because `main.rs` must supply `DeskPorts.journey` and `DeskPorts.clock`, and those adapters need `Log::warning` for their own `warn` lines. The pieces that have no green point between them stay together: Task 5 holds `Log::warning`, the shared `Arc<dyn Log>`, `Logger`, the five constructors and their call sites in `main.rs`. Task 9 holds the two new `DeskPorts` fields and the `main.rs` wiring of the two new adapters. Between the two, Tasks 6 to 8 add the adapters, which break nothing on their own. Each landing leaves the workspace compiling and the suite green.
- **A's additive pieces are cut out of the landing and ordered first (Tasks 1, 2, 3, 10).** The reading port with its value types, the `Clock` port, `Warning`, the four new `Failure` variants and the project-view records add only new items, so they need no landing with anyone. `InstanceCores::canonical_folder` has one implementor, `instance_core`, so the two are one task (Task 3).
- **A's three command variants move to the tasks that handle them.** `Command::OpenProject` is in Task 19, and `CopyTarget::ShownPath` and `ViewAsk::CloseList` are in Task 20. Each is matched exhaustively by the dispatch in `desk/requests.rs`, so adding one without its handler does not compile. Each task carries that variant's wire-name round-trip test from `change_design.md` §5.
- **`Desk::follow` and `Desk::follow_once` are written in Task 21, not Task 1.** §3 makes the names contract and leaves the bodies to sub-job B. A body-less declaration would have to be a stub, so the names land with their bodies and their tests.
- **Sub-job C is cut into Tasks 6, 7 and 8, and the project-screen builder into Tasks 15, 16 and 17.** The clock adapter, the launcher seam with its fakes, and the server adapter are three responsibilities, and `journey_launcher.rs` tests the seam alone. The project screen's header, running and stands builders are three units in `change_design.md` §2, each over its own readings.
- **Spec coverage — a dropped error CP-94 does not list.** CP-94 lists nine sites by line, and its rule covers every failure an adapter continues past. The base also drops errors at `crates/ka-desk-app/src/adapters/login_environment.rs` lines 47 and 95 (`.ok()` on the account lookup and on the pid conversion) and at `crates/ka-desk-app/src/adapters/folder_dialog/scripted.rs` line 22 (`.ok()?` on the answer file). Task 5 asks the developer to decide each as a failure continued past, which gets a `warn` line, or as an ordinary absence, which gets none, and to record each in Developer Review Notes. The sweep is listed under `#### Held by review` in Task 5.
- **Behaviour added, `project_screen` (Tasks 16 and 17).** `change_design.md` §5 omits three cases CP-82 and CP-83 state: a running `read_change_step` that gives no key, which says the change cannot be shown; a walk whose case is `unreadable` or `not-a-walk-of-its-kind`, which says that walk's state cannot be shown with its state file's path; and a seed station whose path matches no open station, which is not marked (Gap 2). Each is added to the task that builds the part.
- **Behaviour added, refusal as text only (Task 27).** CP-86 names "a refusal" among what is drawn as text only. §5's `text-only.test.ts` row draws only a station. The field task adds a refusal that holds markup.
- **Behaviour added, `follow` pauses (Task 21).** §5 asserts `follow_once` only. `follow` is the only unit that calls `Clock::pause`, so one test pins the interval it pauses for.
- **Behaviour added, `ports/journey/tests.rs` (Task 1).** The mock of the reading port is the one thing §4's hint for sub-job A is about (`T` owned and `'static`). A layer-1 test makes the hint checkable, so Task 1 is a test-first task, not a declaration-only one. The test sits in the child file layer 1 requires for a new module.
- **Task shape, Task 9.** Landing the two `DeskPorts` fields and their wiring adds no behaviour of its own: the existing suites are its check. Task 9 uses the no-test marker.
- **Task shape, Task 23.** The follow thread in `main.rs` has no unit that a test can reach; the end-to-end timing test in Task 29 proves it end to end. Task 23 uses the review-verified shape.
- **A one-change check stays out of the suite.** Nothing in this plan pins a file unchanged against the base. `web/tests/architecture` and the first unit's 53 Behave scenarios are existing tests that must keep passing; none is added to, and none is a task.
- **Behave layer: no task.** `change_design.md` §5 and §6 say the Developer changes nothing under `.behave/`. QA's red scenarios (`qa_record.md`) turn green as the tasks land, and the close runs every committed scenario. Task 29's end-to-end support is the nearest the plan comes to them, and it drives the same scripted server.
- **Gate commands.** The card names no unit-tier command (`gate_suite.py unit-tier` exits 1). Every gate is narrower than the card's whole `Test command:`: a Rust gate runs one crate's library tests or one `--test` file, and a web gate runs named Vitest files with the type check. Each form was run once at the base and ran tests: `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::failure::tests` (5 passed), `… -p ka-desk-app --test settings_file` (12 passed), and `pnpm --dir products/ka-desk/web exec vitest run tests/ui/project-list.test.ts` (12 passed). `pnpm --dir products/ka-desk/web exec tsc --noEmit` exits 0 at the base.
- **Budget watch, `domain/words.rs`.** It is 114 lines with 50 constants at the base, so it has room for this change's strings, and no file named in this plan is over its budget at the base. If the new strings pass 400 lines, the developer stops and surfaces it rather than splitting without a task.
- **Reorder against §3.** §3 lets B, C, D and F start together after A. The plan orders them by what each builds on: the adapters before the landing that wires them (Tasks 6 to 9), and the screens before the opening that is tested through them (Tasks 18 and 19).

## Corrections owed while there

- `crates/ka-desk-core/src/domain/desk.rs:1` and `:24` — the module doc says "the nine ports", and the struct doc says "The nine ports a desk works through" → the count after this change is eleven. Rides Task 9 (that task already opens this file).
- `crates/ka-desk-core/src/domain/desk.rs:5` — "There is no timeout and no clock: a wait ends when a publish passes it" → a wait still has no timeout, and the desk now holds a clock port that only `follow` uses to pause. Rides Task 21.
- `crates/ka-desk-core/src/ports/native.rs:1` — the module doc lists "the chooser, the clipboard, the help handoff, the window, the log" → add the clock. Rides Task 2. The `Log` doc, "Where each failure is written, once", then gains the warning. Rides Task 5.
- `crates/ka-desk-app/src/main.rs:53` — "The settings store, the instance reader, the tool finder and the log: the ports both builds make the same way" → the shared log is one `Arc`, and the two new ports are made the same way in both builds. Rides Task 9.
- `crates/ka-desk-app/tests/architecture.rs:90` — the test is named `process_is_named_only_in_login_environment_and_the_env_path_only_in_instance_core` and asserts `std::process` only in `login_environment` → after the widening it must name `journey_server` too. Rides Task 8.
- `web/src/bridge/port.ts:105` — "The six things the page may ask of the core, and nothing else (QC-26)" → seven. Rides Task 25.

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {
    "finding": "readable",
    "runners": [
      {"platform": "linux",
       "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml",
                  "anchor": "runs-on: ubuntu-24.04"}}
    ]
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [
    {"language": "rust",
     "image": "docker.io/library/rust",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "`docker.io/library/rust`"}},
    {"language": "typescript",
     "image": "docker.io/library/node",
     "tag": "24",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/typescript/environment.md",
                      "anchor": "docker.io/library/node"},
     "tag_source": {"file": "products/ka-desk/web/.nvmrc",
                    "anchor": "24"}}
  ],
  "guest": null
}
```

The Rust candidate carries no tag: `rust-toolchain.toml` names `channel = "stable"`, which states no version, and the workflow names no Rust. The workflow is a code-quality measurement job, so it states no test version for either language.

---

### Task 1: Reading port and its value types (`crates/ka-desk-core/src/ports/journey.rs`, `crates/ka-desk-core/src/domain/readings.rs`, `crates/ka-desk-core/src/ports.rs`, `crates/ka-desk-core/src/domain.rs`)

**Dependencies:** None

**What to build:** the `JourneyServer` port, which `project-view` owns (SDD § 3, the `journey-connection` ↔ `project-view` seam), and the typed values of the three readings and of each answer's outcome. All of it is `change_design.md` §3, sub-job A, `ports/journey.rs` and `domain/readings.rs`. Nothing else.
- `pub trait JourneyServer: Send + Sync` with `offers`, `read_journey`, `read_change_step` and `read_walk_states`, automocked as the existing ports are. It has no move, launcher or answer method (CP-73, CP-96).
- `Generation`, `ReadingAt`, `Offered`, `Offers`, `Answer<T>`, `LossCause`, `UnusableKind`, `Reading` with a stable name for log lines, `Journey` with `SeedState`, `OpenStation` and `SeedStation`, `ChangeStep` with `ChangeStatus` and `StepRun`, and `WalkStates` with `Walk`, `WalkKind`, `WalkCase` and `WalkStep`. Each closed value set is an enum (`WalkStep.move_name` and `document` are optional). Only what the view draws is held (QC-31).
- Re-export the surface from `ports.rs` and `domain.rs`, with the mock under the same `cfg` the existing mocks use.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/ports/journey/tests.rs`, new, declared from `ports/journey.rs`)

- `the_reading_port_can_be_mocked_with_owned_answers` — layer 1 Unit — fakes: `MockJourneyServer` handed in as a `Box<dyn JourneyServer>` — each of the three reading methods returns an owned `Answer::Read` for a value built in the test, and `offers` returns `Offered::Connected`.
- `a_mocked_port_returns_each_non_read_answer` — layer 1 Unit — fakes: `MockJourneyServer` — a mock returns `Refused`, `Unusable`, `NotOffered` and `Lost` for the same call, so every `Answer` variant crosses the port.
- `each_reading_has_its_own_stable_name` — layer 1 Unit — fakes: none — `Reading::Journey`, `Reading::ChangeStep` and `Reading::WalkStates` name three different non-empty strings, each lower-case with underscores.

#### Implement

Infer from failing tests.

# Hint: `Answer<T>` is generic, so `automock` needs it to be `'static`. Keep `T` owned.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- ports::journey::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's three tests pass and clippy exits 0.

---

### Task 2: The clock port, the warning value and the four new failures (`crates/ka-desk-core/src/ports/native.rs`, `crates/ka-desk-core/src/domain/warning.rs`, `crates/ka-desk-core/src/domain/failure.rs`, `crates/ka-desk-core/src/ports.rs`, `crates/ka-desk-core/src/domain.rs`)

**Dependencies:** Task 1 (the failures name a `Reading` and the loss and unusable kinds)

**What to build:** the `Clock` port with `Moment`, the `Warning` value, and four `Failure` variants. The `Log` port is not touched in this task.
- `pub trait Clock: Send + Sync { fn now(&self) -> Moment; fn pause(&self, length: Duration); }`, automocked. `Moment { since_start: Duration, clock_time: String }`.
- `Warning { adapter: &'static str, failed: &'static str, continuing_because: &'static str, context: Vec<(&'static str, String)> }`. The three `&'static str` fields are constants the adapter declares, never runtime text. `context` holds only CP-93's safe values.
- `Failure::JourneyServerDidNotStart { core, cause }`, `JourneyServerLost { core, instance: Option, project: Option, reading: Option, cause }`, `AnswerUnusable { instance, project, reading, kind }` and `ProjectRefused { instance, project }`, each with its `what()` and `fields()`. No variant holds a refusal's text or an answer's body (CP-93).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/failure/tests.rs`)

- `each_new_failure_has_its_own_stable_name` — layer 1 Unit — fakes: none — the four names are distinct from each other and from the nine existing ones.
- `a_journey_server_that_did_not_start_names_its_core_and_the_cause` — layer 1 Unit — fakes: none — fields are the core's folder and a cause category.
- `a_lost_server_names_the_core_the_project_the_reading_and_the_cause_when_it_has_them` — layer 1 Unit — fakes: none — the instance, project and reading fields are present when given and absent when `None`.
- `an_unusable_answer_names_the_reading_and_the_kind_and_carries_no_body` — layer 1 Unit — fakes: none — the fields are instance, project, reading and kind; no field holds text.
- `a_refused_project_names_the_instance_and_the_project_and_carries_no_text` — layer 1 Unit — fakes: none — CP-93: the refusal's words never reach `fields()`.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::failure::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests and the five existing failure tests pass, and clippy exits 0.

---

### Task 3: The canonical core folder (`crates/ka-desk-core/src/ports/environment.rs`, `crates/ka-desk-app/src/adapters/instance_core.rs`)

**Dependencies:** None

**What to build:** `InstanceCores::canonical_folder(&self, folder: &Path) -> PathBuf`, which returns the folder as given when it cannot be resolved (CP-72), and its one implementor, `InstanceCoreFiles`, which resolves it with `std::fs::canonicalize`. `instance_core` already owns `std::fs`. The trait and its implementor change together, because the workspace does not compile with one and not the other.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/instance_core.rs`)

- `a_symlinked_core_resolves_to_the_same_path_as_its_target` — layer 2 Integration — fakes: none (fixture folders and a symlink in the test's temporary folder) — `canonical_folder` of the link equals `canonical_folder` of its target.
- `a_folder_that_cannot_be_resolved_is_returned_as_given` — layer 2 Integration — fakes: none — a path with no folder behind it comes back unchanged.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test instance_core` and `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- ports::environment::tests`.

Pass criteria: this task's tests and the existing ones in both files pass.

---

### Task 4: The login-shell time limit waits on one event, and the clock has one owner (`crates/ka-desk-app/src/adapters/login_environment.rs`, `crates/ka-desk-app/tests/architecture.rs`)

**Dependencies:** None

**What to build:** `login_environment`'s time limit reads no clock (QC-12). Its wait becomes one `recv_timeout(limit)` on one combined event, so `Instant::now` leaves the file. `architecture.rs` gains the assertion that `SystemTime::now`, `Instant::now` and `NSDate` are named only in `adapters/system_clock` (QC-12, CP-99). `login_environment` is the one place that names the clock today, so the assertion is red until the rewrite lands. The kill of the process group on a timeout stays.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/architecture.rs`)

- `the_clock_is_named_only_in_system_clock` — layer 6 Architecture — fakes: none — no file under `src/adapters/` other than `system_clock.rs` names `SystemTime::now`, `Instant::now` or `NSDate`, and no file outside `adapters/` does.

Existing tests that must stay green, unchanged: the never-exits timeout test and every other test in `crates/ka-desk-app/tests/login_environment.rs` (the limit still kills the group and reports `TimedOut`).

#### Implement

Infer from failing tests.

# Hint: One thread reads the output and then waits on the child, sending a single event. The caller does one `recv_timeout(limit)`. This keeps the kill of the process group on timeout.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test architecture --test login_environment`.

Pass criteria: `the_clock_is_named_only_in_system_clock` passes, and every other test in both files passes.

---

### Task 5: Warnings through the `Log` port, one shared log, and the adapters that write them — first landing (`crates/ka-desk-core/src/ports/native.rs`, `crates/ka-desk-core/src/domain/desk.rs`, `crates/ka-desk-app/src/adapters/logger.rs`, `crates/ka-desk-app/src/adapters/settings_file.rs`, `crates/ka-desk-app/src/adapters/login_environment.rs`, `crates/ka-desk-app/src/adapters/folder_dialog.rs`, `crates/ka-desk-app/src/adapters/folder_dialog/scripted.rs`, `crates/ka-desk-app/src/adapters/window_title.rs`, `crates/ka-desk-app/src/adapters/test_bridge.rs`, `crates/ka-desk-app/src/main.rs`)

**Dependencies:** Task 2 (`Warning`, and the new `Failure` variants the logger test writes)

**What to build:** the first of the two landings §3's atomic edge asks for. Everything here changes together, because `Log` gains a required method, `DeskPorts.log` changes type, and five constructors change their parameters, and `main.rs` and every fixture that builds them must follow before the workspace compiles.
- `Log` gains `fn warning(&self, warning: &Warning);`. `DeskPorts.log` becomes `Arc<dyn Log>`, so the composition root shares one log with every adapter.
- `Logger::warning` writes one `warn` line to each sink. The line names the adapter, what failed and why continuing is correct, then the safe context (CP-94).
- `SettingsFile`, `LoginShell`, `NativeFolderDialog`, `TauriWindowTitle` and the test bridge's `serve` take the `Arc<dyn Log>`, and each writes one `Warning` at each site CP-94 lists: `settings_file.rs` lines 63, 82 and 98; `login_environment.rs` lines 100, 103, 115 and 117; `folder_dialog.rs` line 37; `window_title.rs` line 24; `test_bridge.rs` line 45. `logger.rs`'s own `StandardErrorSink` drop (line 46) stays, with its comment saying a sink that cannot write its own line has nowhere to report it.
- `main.rs` builds one `Arc<Logger>` in `shared_ports`, hands it to `DeskPorts.log` and to each constructor above, in both builds. `ScriptedFolderChooser` takes it too if the developer's sweep (below) finds a failure it continues past.
- Every existing fixture that builds `DeskPorts` (`crates/ka-desk-core/src/domain/desk/tests.rs` `ports()`, `crates/ka-desk-app/tests/responsiveness.rs`) hands `Arc<dyn Log>`. The existing adapter tests build the changed constructors with a recording `Log`.

#### Behaviours to verify (developer adds tests to the files named, each existing unless marked)

- `a_warning_writes_one_warn_line_to_both_sinks_naming_the_adapter_what_failed_and_why_continuing_is_correct` — layer 2 Integration — fakes: the two recording sinks already in `tests/logger.rs` — `crates/ka-desk-app/tests/logger.rs`.
- `each_new_failure_writes_one_line_with_its_safe_fields_to_both_sinks` — layer 2 Integration — fakes: the two recording sinks — `tests/logger.rs`, over the four variants of Task 2 (CP-93).
- `an_injected_secret_a_refusal_text_and_an_answer_body_appear_in_neither_sink` — layer 2 Integration — fakes: the two recording sinks, with a fake secret, refusal text and answer body in the test's own values — `tests/logger.rs` (CP-93, QC-22).
- `each_of_the_three_settings_removal_failures_writes_a_warn_line` — layer 2 Integration — fakes: the existing filesystem seam's failing disk, and a recording `Log` handed to `SettingsFile::new` — `crates/ka-desk-app/tests/settings_file.rs` (lines 63, 82 and 98).
- `the_login_shell_failures_a_test_can_make_happen_each_write_a_warn_line` — layer 2 Integration — fakes: the existing fake shells, and a recording `Log` — `crates/ka-desk-app/tests/login_environment.rs`, for the output-send and exit-send sites (lines 100 and 103).
- `the_test_bridges_failed_respond_writes_a_warn_line` — layer 2 Integration — fakes: a recording `Log`, and a request whose respond fails — `crates/ka-desk-app/tests/native_fakes.rs` (line 45).
- `a_desk_built_with_a_shared_log_writes_a_failure_through_it` — layer 1 Unit — fakes: `MockLog` as `Arc<dyn Log>` through `DeskPorts` — `crates/ka-desk-core/src/domain/desk/tests.rs`: an existing failure path still reaches `log.failure` through the `Arc`.

Existing tests that must stay green, unchanged apart from handing the new constructor parameter: every test in the five files above, and all of `domain/desk/tests.rs`.

#### Held by review (omit when every rule of this task reaches a test)

- The kill of a login shell's process group already past its limit, and the reap after it (`login_environment.rs` lines 115 and 117), and the title refused by a real window (`window_title.rs` line 24) — no test can make them happen (CP-102). Each carries its `warn` line in code, and QC-36's review gate at `development-implementation` reads the diff for it.
- The unlisted sites: `login_environment.rs` lines 47 and 95, and `folder_dialog/scripted.rs` line 22. The developer decides each one as a failure the adapter continues past, which gets a `warn` line through the same `Log`, or as an ordinary absence, which does not, and records the decision per site in Developer Review Notes.
- A final sweep over `crates/ka-desk-app/src/adapters/` for `.ok()`, `let _ =`, `.unwrap_or*` and `if let Ok` that drop an error, run on the finished diff.

#### Implement

Infer from failing tests.

# Hint: The line starts with `warn`, then the adapter, what failed and `because="…"`, then the `key=value` context through the existing `push_value`. The system log has no warn level: write it with the `oslog` default level, so a failure line keeps `error`.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib`, `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test logger --test settings_file --test login_environment --test native_fakes --test responsiveness`, and `cargo check --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge --all-targets`.

Pass criteria: every test in those files passes, and both builds (release and `test-bridge`) compile.

---

### Task 6: The system clock (`crates/ka-desk-app/src/adapters/system_clock.rs`, `crates/ka-desk-app/src/adapters.rs`, `crates/ka-desk-app/Cargo.toml`)

**Dependencies:** Task 2 (`Clock`, `Moment`)

**What to build:** `SystemClock::new()`, the one owner of the clock (QC-12), implementing `Clock`. `now` gives a `Moment` whose `since_start` is monotonic and whose `clock_time` is the local time of day as macOS formats it for the owner. `pause` waits at least its length. `Cargo.toml` enables `objc2-foundation`'s `NSDate`, `NSDateFormatter` and `NSFormatter` features and adds no crate (QC-24).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/system_clock.rs`, new)

- `since_start_never_decreases` — layer 2 Integration — fakes: none — two reads in a row, the second no less than the first.
- `the_clock_time_is_not_empty` — layer 2 Integration — fakes: none — `clock_time` holds text.
- `pause_waits_at_least_its_length` — layer 2 Integration — fakes: none — a short pause, with `since_start` before and after showing at least that length passed.

#### Implement

Infer from failing tests.

# Hint: `since_start` comes from an `Instant` taken when the adapter is made. `clock_time` comes from `NSDateFormatter` with `timeStyle` short and `dateStyle` none, over `NSDate::now()`. The formatter is not `Send`, so make one per call. `pause` is `std::thread::sleep`.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test system_clock --test architecture`.

Pass criteria: this task's tests pass, and the architecture test of Task 4 now finds `NSDate` and `Instant::now` only in `system_clock.rs`.

---

### Task 7: The journey server's process launcher and its fakes (`crates/ka-desk-app/src/adapters/journey_server/launcher.rs`, `crates/ka-desk-app/src/adapters/journey_server/fakes.rs`, `crates/ka-desk-app/src/adapters/journey_server.rs`, `crates/ka-desk-app/src/adapters.rs`, `crates/ka-desk-app/Cargo.toml`)

**Dependencies:** None

**What to build:** the seam the adapter starts a server through, so no test starts the real core's server (NFDR § 9).
- `ProcessLauncher`, an adapter-local trait: `fn start(&self, spec: &StartSpec) -> io::Result<ServerProcess>`. `StartSpec { program: PathBuf, args: Vec<OsString>, path: OsString }`. `ServerProcess` holds a line writer to standard input, a line reader of standard output, and an end handle that kills and reaps the process.
- `ChildLauncher`, the real implementation, and `launcher::start_line(core)`, the one place the adapter names the start contract, QC-42: the program `<core>/tools/locked_python.sh` with the one argument `<core>/mcp/kensaiapp_server.py`.
- `fakes.rs`, behind `#[cfg(feature = "testing")]`: a `RecordingLauncher` that records each `StartSpec` and runs a scripted MCP server in-process over anonymous pipes, using `std` only.
- `journey_server.rs` holds only the module declarations at this point: `launcher`, and `pub mod fakes` behind the feature. Task 8 adds `transport` and `shapes` with the files themselves. `Cargo.toml` adds a `testing = []` feature that is not in `default`, and names the crate itself under `[dev-dependencies]` with that feature, as `ka-desk-core` does, so `tests/` reaches `journey_server::fakes`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/journey_launcher.rs`, new)

- `the_start_is_given_its_program_arguments_and_path` — layer 2 Integration — fakes: none for `ChildLauncher` (a fixture core in the test's temporary folder whose `tools/locked_python.sh` is a `/bin/sh` script that echoes its arguments, `PATH` and each input line); the `RecordingLauncher` for the second run — the contract suite, run against both launchers. The echo shows the one argument and the `PATH` given.
- `a_line_written_to_standard_input_is_answered_by_one_line_on_standard_output` — layer 2 Integration — fakes: as above — the echo script echoes it; the scripted server answers a `ping`.
- `ending_the_process_closes_its_output` — layer 2 Integration — fakes: as above — after the end handle runs, the next read of the reader gives end-of-file.
- `no_environment_is_set_or_removed_but_path` — layer 2 Integration — fakes: the fixture core — the echoed environment of the child holds the `PATH` given and no `KENSAIAPP_SEAT` set by the launcher (the launcher neither sets nor removes it; CP-72).
- `start_line_names_the_locked_python_and_the_server_under_the_core` — layer 2 Integration — fakes: none — `start_line` is the QC-21 pair and carries no `--role`.

The contract suite is a generic function over `ProcessLauncher`, called from two `#[test]` functions, one with the real launcher and one with the `RecordingLauncher`, as `languages/rust/testing.md` says of a fake and its port.

#### Implement

Infer from failing tests.

# Hint: `start_line(core)` returns the program `<core>/tools/locked_python.sh` and the one argument `<core>/mcp/kensaiapp_server.py`. `ChildLauncher` uses `std::process::Command`: `.env("PATH", …)` and nothing else, so no `env_clear` and no `env_remove`. Standard input and output are piped, standard error is null, and it runs in a process group of its own. No `--role` is passed.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test journey_launcher --test architecture`.

Pass criteria: this task's tests pass, and the existing architecture tests pass. The `testing` feature is in no default feature (`the_test_build_is_behind_its_feature_and_default_lacks_it` stays green), and no test starts the real core's server.

---

### Task 8: The journey server adapter (`crates/ka-desk-app/src/adapters/journey_server.rs`, `crates/ka-desk-app/src/adapters/journey_server/transport.rs`, `crates/ka-desk-app/src/adapters/journey_server/shapes.rs`, `crates/ka-desk-app/tests/architecture.rs`)

**Dependencies:** Task 1 (the port and its values), Task 2 (`Failure`, `Warning`), Task 5 (`Log::warning`, for the kill-and-reap `warn` line), Task 7 (`ProcessLauncher`, `RecordingLauncher`)

**What to build:** `JourneyServers`, implementing the `JourneyServer` port over one child server per canonical core path (CP-72, CP-73, CP-77, CP-91, QC-17, QC-39).
- `JourneyServers::new(launcher: Box<dyn ProcessLauncher>, log: Arc<dyn Log>, deadlines: Deadlines)`. `Deadlines::default()` gives 5 s for a reading and 20 s for the start handshake. Public surface: `JourneyServers`, `Deadlines`, `ChildLauncher` (from Task 7).
- The process table keeps one live process per core path with the generation it was given at start. Calls to one process are serialized, one request and reply at a time.
- `offers` starts the core's server when none is live, runs `initialize`, the `initialized` notification and `tools/list`, and returns what the list offers. A reading is a `tools/call` with `instance_root` and `project`, sent only when the tool was in the process's latest list. Nothing but the three readings is called.
- Each answer is parsed against the declared output shape before anything is returned. `shapes.rs` mirrors the shapes in the server's source (required fields non-optional, enums closed, the walk step's properties optional) and maps to the core's types. ka-desk does not compare the `outputSchema` of `tools/list` at run time (that would need a new crate, QC-24).
- On loss the process is ended (killed, then reaped) and dropped from the table, so the next `offers` starts a new one with the next generation. The kill and reap carry a `warn` line through the `Log` (CP-94).
- `architecture.rs`'s process assertion is widened to name `journey_server` and its submodules as well (QC-1), and its name follows.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/journey_server.rs`, new, and `crates/ka-desk-app/tests/architecture.rs`)

- `a_reading_with_a_field_missing_is_unusable_of_that_kind` — layer 2 Integration — fakes: the `RecordingLauncher` and its scripted server, handed to `JourneyServers::new` — for each of the three readings: `Unusable { MissingField }` (QC-17, CP-77).
- `a_reading_with_a_value_of_the_wrong_type_is_unusable_of_that_kind` — layer 2 Integration — fakes: as above — `Unusable { WrongType }`, for each reading.
- `a_line_that_is_not_json_is_unusable_not_json` — layer 2 Integration — fakes: as above — `Unusable { NotJson }`, for each reading.
- `an_error_object_is_unusable_protocol_error` — layer 2 Integration — fakes: as above — `Unusable { ProtocolError }`, for each reading.
- `is_error_true_is_refused_with_the_text_exactly` — layer 2 Integration — fakes: as above — the `content` items of type `text`, joined, with nothing added.
- `a_valid_answer_is_read_with_its_generation` — layer 2 Integration — fakes: as above — `Read { generation, value }` for each reading, with the typed value.
- `a_notification_with_no_id_is_skipped_while_waiting_for_the_reply` — layer 2 Integration — fakes: as above — a notification line before the reply does not become the answer.
- `the_start_is_the_locked_python_pair_under_the_core_with_path_only` — layer 2 Integration — fakes: `RecordingLauncher` — the recorded `StartSpec` is QC-21's pair, with no `--role`, and the `PATH` the caller gave (QC-39, CP-72).
- `two_instances_of_one_core_share_one_start_and_two_cores_start_two` — layer 2 Integration — fakes: `RecordingLauncher` — one start for two `ReadingAt`s on one core path, two starts for two core paths.
- `every_call_names_instance_root_and_project` — layer 2 Integration — fakes: scripted server recording its calls — each `tools/call` carries `instance_root` and `project` as given.
- `a_reading_absent_and_then_listed_is_used_only_once_listed` — layer 2 Integration — fakes: scripted server whose tool list changes — before: `NotOffered` and no call is sent; after the next `offers`: the reading is read (CP-73).
- `a_listed_move_or_launcher_tool_is_never_called` — layer 2 Integration — fakes: scripted server listing `ask_shukuba_retire` and `start_walk` — no call names either (CP-73, CP-96).
- `a_server_that_exits_mid_run_is_lost_and_the_next_offers_starts_a_new_process_with_a_higher_generation` — layer 2 Integration — fakes: two scripted servers on two cores, one exiting — its call is `Lost`, the next `offers` gives a higher `Generation`, and the other server's answers are unaffected (QC-33).
- `a_server_that_never_answers_is_lost_with_no_answer_after_the_deadline` — layer 2 Integration — fakes: a scripted server that never replies, and a short `Deadlines` handed to the constructor — `Lost { NoAnswer }` (CP-91).
- `a_line_past_the_size_cap_is_lost` — layer 2 Integration — fakes: scripted server writing a line past 8 MiB — `Lost`, and the process is ended.
- `process_is_named_only_in_journey_server_and_login_environment_and_the_env_path_only_in_instance_core` — layer 6 Architecture — fakes: none — `std::process`, `process::{` and `tokio::process` are named only in `src/adapters/journey_server.rs`, `src/adapters/login_environment.rs` and their submodules (QC-1). This renames and widens the existing assertion.

#### Held by review (omit when every rule of this task reaches a test)

- The kill and reap of a lost process — the `warn` line at that site cannot be made to happen by a test (CP-94, CP-102). QC-36's review gate at `development-implementation` finds it written.

#### Implement

Infer from failing tests.

# Hint: MCP over stdio. Send `initialize` with a supported `protocolVersion` such as `2025-06-18`, then the `notifications/initialized` notification, then `tools/list`. A reading is `tools/call` with `name` and `arguments { instance_root, project }`. Requests are serialized per process, so each line read belongs to the one request in flight. A line that is not JSON is that request's `Unusable { NotJson }`. A JSON line with no `id` is a notification, so skip it and keep waiting. An `error` object is `Unusable { ProtocolError }`. `result.isError: true` is `Refused`, and its text is the `content` items of type `text`, joined. Otherwise `result.structuredContent` is parsed. A reader thread per process sends each line into a channel. The deadline is `recv_timeout(READING_DEADLINE)` on that channel, 5 s for a reading and 20 s for the start handshake, so the adapter reads no clock. End-of-file, a failed write, or a line past an 8 MiB cap is `Lost`. On `Lost`, end the process (kill, then wait) and drop it from the table.
# Hint: Typed `serde` structs mirror each tool's declared output shape: required fields are non-optional, enums are closed, and the walk step's properties are `Option`. Parse into them, then map to the core's types. A missing field or a wrong type is `Unusable { MissingField / WrongType }`, by the error's category.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test journey_server --test journey_launcher --test architecture`.

Pass criteria: this task's tests pass, the launcher contract suite of Task 7 still passes, and the architecture tests pass over the new modules.

---

### Task 9: The desk takes the reading port and the clock — second landing (`crates/ka-desk-core/src/domain/desk.rs`, `crates/ka-desk-app/src/main.rs`)

**Dependencies:** Task 2 (`Clock`), Task 5 (the shared `Arc<Logger>`), Task 6 (`SystemClock`), Task 8 (`JourneyServers`, `ChildLauncher`, `Deadlines`)

**What to build:** the second of the two landings. `DeskPorts` gains `journey: Box<dyn JourneyServer>` and `clock: Box<dyn Clock>`, which makes it eleven ports. `main.rs` builds `JourneyServers::new(Box::new(ChildLauncher), log, Deadlines::default())` and `SystemClock::new()` in `shared_ports` and hands them to `DeskPorts` in both builds, with the same `Arc<Logger>` as before. Every fixture that builds `DeskPorts` follows: the core's `ports()` in `domain/desk/tests.rs` hands `MockJourneyServer` and `MockClock` with no expectations, and `crates/ka-desk-app/tests/responsiveness.rs` hands a `RecordingLauncher`-backed server and a `MockClock`. No new behaviour: the existing suites are the check.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib`, `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test responsiveness --test entrypoints --test configuration`, and `cargo check --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge --all-targets`.

Pass criteria: every existing test in those runs passes, both builds compile, and the task's gate has no new failures. It never says "this task's tests pass": the task has none.

---

### Task 10: The project-view records (`crates/ka-desk-core/src/domain/view/project.rs`, `crates/ka-desk-core/src/domain/view.rs`, `crates/ka-desk-core/src/domain/screen.rs`, `crates/ka-desk-core/src/domain.rs`)

**Dependencies:** None

**What to build:** the JSON the page draws, as serde records, from `change_design.md` §3 sub-job A. An unset field is absent, as the existing records do.
- `Body::ProjectView { instance: InstanceRef, project: String, state: String, old: Option<String>, lost: Option<String>, reading_again: Option<String>, parts: Vec<Part>, list: Vec<Row> }`, wire tag `project_view`. `list` is the project list for the layer.
- `Part { key: PartKey, heading: String, lines: Vec<Line> }`, `PartKey = waits | running | stands | next | walked`, `Line { key: String, text: String, path: Option<String>, old: Option<String>, lines: Vec<Line> }`.
- `Row` gains `field: Option<ProjectField>` and `open_now: Option<OpenNow>`. `ProjectField { label, open, offered: bool, withdrawn: Option<String>, reading: Option<String>, refusal: Option<String>, unusable: Option<String> }`, `OpenNow { project: String, text: String }`.
- `screen.rs`'s `row()` sets the two new fields to `None`, so every existing screen and test stays as it was.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/view/tests.rs`)

- `a_project_view_body_serializes_with_its_wire_names` — layer 1 Unit — fakes: none — the `screen` tag is `project_view`, the part keys are `waits`, `running`, `stands`, `next`, `walked`.
- `an_unset_field_of_the_project_view_is_absent` — layer 1 Unit — fakes: none — `old`, `lost`, `reading_again`, and a line's `path`, `old` and `lines` leave no key when unset.
- `a_row_with_a_field_and_an_open_now_line_serializes_them_and_a_row_without_them_does_not` — layer 1 Unit — fakes: none — `ProjectField` and `OpenNow` carry their wire names; a row built as today has neither key.
- `every_view_round_trips_through_json` — layer 1 Unit — fakes: none — a view with a project-view body deserializes to what was serialized.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::view::tests domain::screen::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass, and the existing screen tests pass unchanged.

---

### Task 11: The open project's held readings and their freshness (`crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain/session.rs`)

**Dependencies:** Task 1 (the reading values), Task 2 (`Moment`)

**What to build:** the open project's held values, in `domain/project.rs`, held on the `Session`. One held slot per reading (journey, change step, walk states) with `read_at: Option<Moment>`, `old: bool` and the `Generation` it came from. The project also holds an `open_serial`, `lost_since` and `reading_again_until`. `READING_AGAIN_FOR` is 5 s. These transitions apply (CP-77, CP-78, CP-91, CP-92; QC-33):
- A valid answer replaces the slot and clears that part's old mark.
- An unusable answer keeps the held value and marks it old with its read time. With none held, the part stays unavailable and never becomes empty.
- A loss marks every part old, and records when. A part never read stays unread.
- The first valid answer after a loss starts "Reading again", clears the lost state, and clears that part's old mark. Another part clears on its own answer.
- An answer from a generation older than the core's current one, or for an `open_serial` that has changed, changes nothing (CP-78).
- "Reading again" ends once the time given reaches `reading_again_until`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project/tests.rs`, new, declared from `project.rs`)

- `a_valid_answer_is_held_with_its_read_time_and_is_not_old` — layer 1 Unit — fakes: none (readings built in the test, `Moment`s given) — the slot holds the value, its time and its generation.
- `an_unusable_answer_with_a_previous_value_keeps_it_marked_old_with_its_time` — layer 1 Unit — fakes: none — CP-77.
- `an_unusable_answer_with_no_previous_value_leaves_the_part_unavailable` — layer 1 Unit — fakes: none — the slot is unread, not empty.
- `a_loss_marks_every_held_part_old_and_leaves_a_never_read_part_unread` — layer 1 Unit — fakes: none — CP-91.
- `the_first_valid_answer_after_a_loss_ends_the_lost_state_and_starts_reading_again` — layer 1 Unit — fakes: none — CP-92: the lost state clears, "Reading again" is live until `reading_again_until`, and that part's old mark is gone.
- `another_part_clears_its_old_mark_only_on_its_own_valid_answer` — layer 1 Unit — fakes: none — QC-33: after one part recovers, a part not yet answered is still old.
- `an_answer_from_an_older_generation_changes_nothing` — layer 1 Unit — fakes: none — CP-78.
- `an_answer_for_a_changed_open_serial_changes_nothing` — layer 1 Unit — fakes: none — CP-78.
- `reading_again_ends_once_its_time_has_passed` — layer 1 Unit — fakes: none — before `reading_again_until` it holds, at and after it ends.

#### Implement

Infer from failing tests.

# Hint: Each held reading is one generic slot, a value with its read time, old flag and generation. All three parts share it. The late-reply check is one comparison done after the port call returns and the lock is taken again: answer generation against the core's current generation, and `open_serial` against the one captured before the call.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::project::tests domain::session::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass, and the existing session tests pass.

---

### Task 12: Each core's connection state (`crates/ka-desk-core/src/domain/connections.rs`, `crates/ka-desk-core/src/domain/session.rs`)

**Dependencies:** Task 1 (`Offered`, `Offers`, `LossCause`, `Generation`), Task 2 (the connection failures)

**What to build:** `Connections`, held on the `Session`, tracking each core path across ticks: `NotYet`, `Connected { generation, offers }` or `Unreachable`. It decides the one `Failure` line per run of failures: a line when a core passes from `NotYet` or `Connected` into `Unreachable`, and none for further failed attempts while it stays there (`change_design.md` Architect Review Notes). It answers whether a core's server is connected and offers `read_journey`, which Task 18 uses to offer or withdraw the control.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/connections/tests.rs`, new)

- `a_core_starts_as_not_yet_and_connects_on_an_offered_list` — layer 1 Unit — fakes: none — `NotYet`, then `Connected` with the generation and the offers.
- `a_core_that_cannot_be_reached_becomes_unreachable_and_returns_one_failure` — layer 1 Unit — fakes: none — `DidNotStart` from `NotYet` yields a `JourneyServerDidNotStart` failure to log; a loss from `Connected` yields a `JourneyServerLost`.
- `repeated_failed_attempts_while_unreachable_return_no_further_failure` — layer 1 Unit — fakes: none — three failed attempts in a row return one failure in total.
- `an_unreachable_core_that_connects_and_fails_again_returns_a_new_failure` — layer 1 Unit — fakes: none — the second passage into `Unreachable` is a new run.
- `the_offers_change_across_ticks_while_connected` — layer 1 Unit — fakes: none — a reading absent then listed (and the reverse) changes the held offers, with no reconnect (CP-73).
- `a_new_generation_replaces_the_held_one` — layer 1 Unit — fakes: none — a restarted server's higher generation is the current one.
- `a_core_with_no_attempt_yet_offers_no_reading` — layer 1 Unit — fakes: none — `NotYet` reports neither connected nor offering `read_journey`.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::connections::tests domain::session::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests and the existing session tests pass.

---

### Task 13: The opening in flight, and the last-open selection (`crates/ka-desk-core/src/domain/session/opening.rs`, `crates/ka-desk-core/src/domain/session.rs`)

**Dependencies:** None

**What to build:** the state of one opening and of each instance's project-name lines, held on the `Session` (CP-61 to CP-70).
- `session/opening.rs` holds an opening in flight (the instance, the typed name, a replacement token) and each instance's lines: being read, the server's refusal, and "could not use the answer".
- `Session` gains `set_last_open(instance, project)` (CP-69) and a way to read it for the screen. A refusal and the other lifecycle events do not set it. `the_session_never_sets_the_last_open_selection` stays as it is: adding and removing still leave it as it stands.
- A token counter replaces an opening: a second opening, under any instance, replaces the first (CP-65). Removing an instance drops an opening and a pending reopening on that instance.
- Clearing every instance's refusal and unusable line (`close_list`, CP-68) is one call on the session.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/session/tests.rs`)

- `the_session_never_sets_the_last_open_selection` — layer 1 Unit — fakes: none — unchanged: adding and removing leave it as it stands.
- `opening_a_project_sets_the_last_open_selection` — layer 1 Unit — fakes: none — instance and name (CP-69).
- `a_refused_opening_leaves_the_last_open_selection_as_it_is` — layer 1 Unit — fakes: none — CP-69.
- `a_second_opening_replaces_the_first_and_the_first_tokens_answer_no_longer_counts` — layer 1 Unit — fakes: none — CP-65: the older token is not current.
- `removing_an_instance_drops_its_opening_and_its_pending_reopening` — layer 1 Unit — fakes: none — CP-65.
- `a_refusal_shows_until_the_next_opening_under_that_instance_or_the_list_closes` — layer 1 Unit — fakes: none — CP-68: a new opening under the instance clears it, so does clearing on close.
- `clearing_on_close_clears_every_instances_refusal_and_unusable_line` — layer 1 Unit — fakes: none — CP-68.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::session::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass and the existing session tests pass.

---

### Task 14: The canonical core path kept in the session (`crates/ka-desk-core/src/domain/desk/environment.rs`, `crates/ka-desk-core/src/domain/desk/instances.rs`)

**Dependencies:** Task 3 (`canonical_folder`), Task 9 (the fixtures that build `DeskPorts`)

**What to build:** `found_core` holds the canonical folder `InstanceCores::canonical_folder` returns, set where `desk/environment.rs` (the look) and `desk/instances.rs` (choosing a core) set it today. Everything downstream, from `ReadingAt.core` to the one-server-per-core rule, then compares canonical paths (CP-72).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/core_order/tests.rs` and `crates/ka-desk-core/src/domain/desk/tests.rs`)

- `found_core_holds_what_canonical_folder_returns_after_the_look` — layer 1 Unit — fakes: `MockInstanceCores` handed through `DeskPorts`, its `canonical_folder` returning a different path from the one it was given — the session's `found_core` is that path.
- `found_core_holds_what_canonical_folder_returns_after_choosing_a_core` — layer 1 Unit — fakes: `MockInstanceCores` — the same, on `choose_instance_core`.
- `two_instances_with_cores_that_share_a_canonical_path_hold_the_same_found_core` — layer 1 Unit — fakes: `MockInstanceCores` — equal canonical paths from two different given paths.

Existing tests stay green: `core_order` decisions are unchanged.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::core_order::tests domain::desk::tests`.

Pass criteria: this task's tests and every existing test in both modules pass.

---

### Task 15: The project screen — header, title, lost line, waits, next and walked (`crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/words.rs`)

**Dependencies:** Task 10 (the records), Task 11 (the held readings)

**What to build:** `project_screen.rs`, which builds from the open project's held readings the project-view body's header state, the window title, the lost line, and the *waits*, *next* and *walked* parts (CP-80, CP-81, CP-84, CP-85, CP-88 to CP-92). New strings go in `words.rs` verbatim from `change_text.md`.
- The state reads "Walk running" when the latest `read_walk_states` answer that passed CP-77 reads any walk as `running`, and otherwise "State cannot be shown yet", which covers before any answer and while the reading is not offered. It never reads "Resting", "<n> waiting on you", "No journey yet" or "Not read yet". The "old" mark sits beside it while the reading is old.
- The title names the project, the state and the old mark.
- *Waits* leads with "Nothing waits on you that ka-desk can show", then one line for each of the four kinds, each saying it cannot be shown yet. No count, and no waiting colour is named.
- *Next* says the seeds not yet picked cannot be shown yet.
- *Walked* shows the trail count `read_journey` gives, zero included, and one line each for the trail's seeds and changes, saying they cannot be shown yet. It never reads "Nothing has been walked yet".
- The lost line names the last-read time, and a part never read says the server cannot be reached. "Reading again" shows while it is live.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project_screen/tests.rs`, new)

- `the_state_reads_walk_running_when_any_walk_is_running` — layer 1 Unit — fakes: none (readings built in the test) — CP-88.
- `the_state_cannot_be_shown_before_an_answer_while_not_offered_and_when_no_walk_runs` — layer 1 Unit — fakes: none — CP-88: three cases, each "State cannot be shown yet".
- `the_state_never_reads_resting` — layer 1 Unit — fakes: none — over every state built above.
- `the_old_mark_shows_beside_the_state_while_the_reading_is_old` — layer 1 Unit — fakes: none — CP-89.
- `the_title_names_the_project_the_state_and_the_old_mark` — layer 1 Unit — fakes: none — CP-90.
- `waits_leads_with_the_fixed_words_above_four_lines_and_no_count` — layer 1 Unit — fakes: none — CP-81.
- `next_says_the_unpicked_seeds_cannot_be_shown_yet_and_never_that_there_are_none` — layer 1 Unit — fakes: none — CP-84.
- `walked_shows_seventy_nine_stations_with_the_two_lines` — layer 1 Unit — fakes: none — CP-85.
- `walked_shows_zero_stations_with_the_two_lines_and_never_nothing_walked_yet` — layer 1 Unit — fakes: none — CP-85.
- `a_lost_server_shows_the_lost_line_with_the_last_read_time` — layer 1 Unit — fakes: none — CP-91.
- `a_part_never_read_says_the_server_cannot_be_reached` — layer 1 Unit — fakes: none — CP-91.
- `a_recovered_server_shows_reading_again_and_no_lost_line` — layer 1 Unit — fakes: none — CP-92.
- `five_parts_come_in_the_fixed_order_and_none_is_hidden` — layer 1 Unit — fakes: none — CP-80: waits, running, stands, next, walked.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::project_screen::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass, and clippy exits 0.

---

### Task 16: The project screen — what is running now (`crates/ka-desk-core/src/domain/project_screen/running.rs`, `crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/words.rs`)

**Dependencies:** Task 10, Task 11, Task 15 (`project_screen.rs`, which declares the submodule)

**What to build:** the lines of *What is running now*, from `read_change_step` and `read_walk_states` (CP-82). Words are verbatim from `change_text.md`.
- When `read_change_step` gives `running`, name the change by the key the server gives (with no key, the line says the change cannot be shown), then each step the walk waits on by name in the server's order, with its run where two share a name. For each step, say its place in the chain cannot be shown yet. No role is named, and none is inferred from a step's name.
- Name each walk `read_walk_states` reads as `running` by its kind in words. A running build-idea queue shows the move of each row it waits on, or the row's number when the server gives no move. A running product-docs walk shows its document. A running walk that waits on no step says so.
- A state the server could not read (`unreadable`, `not-a-change-walk`, and a walk's `unreadable` or `not-a-walk-of-its-kind`) says that state cannot be shown, with the state file's path on a line that gets "Copy path".
- Before either reading answers, the part says the journey is being read, never "Nothing is running". "Nothing is running" shows only once both readings' latest answers passed CP-77 and nothing else applies. A reading not offered, or unusable with no previous value, says so.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project_screen/tests.rs`)

- `a_running_change_names_its_key_and_its_step_and_says_the_place_cannot_be_shown_and_names_no_role` — layer 1 Unit — fakes: none — CP-82.
- `a_running_change_with_no_key_says_the_change_cannot_be_shown_and_still_lists_its_steps` — layer 1 Unit — fakes: none — added by this plan (CP-82).
- `two_steps_named_audit_each_show_their_run` — layer 1 Unit — fakes: none — CP-82.
- `a_running_build_idea_queue_waiting_on_row_three_with_no_move_shows_row_three` — layer 1 Unit — fakes: none — CP-82.
- `a_running_build_idea_queue_with_a_move_shows_the_move` — layer 1 Unit — fakes: none — CP-82.
- `a_running_product_docs_walk_shows_its_document` — layer 1 Unit — fakes: none — CP-82.
- `a_running_walk_waiting_on_no_step_says_so` — layer 1 Unit — fakes: none — CP-82.
- `an_unreadable_change_state_and_a_not_a_change_walk_state_show_the_state_file_path` — layer 1 Unit — fakes: none — CP-82: the line carries the path.
- `a_walk_whose_case_is_unreadable_or_not_a_walk_of_its_kind_says_that_walks_state_cannot_be_shown_with_its_path` — layer 1 Unit — fakes: none — added by this plan (CP-82).
- `before_an_answer_the_part_says_it_is_being_read_never_nothing_is_running` — layer 1 Unit — fakes: none — CP-82.
- `nothing_is_running_shows_once_both_readings_answered_with_nothing_running` — layer 1 Unit — fakes: none — CP-82.
- `a_reading_not_offered_says_so_and_never_says_nothing_is_running` — layer 1 Unit — fakes: none — CP-82.
- `a_walk_that_reads_as_running_shows_as_running_with_no_launch_check` — layer 1 Unit — fakes: none — CP-82 (the disk reads it; ka-desk checks nothing).

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::project_screen::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests and Task 15's pass, and clippy exits 0.

---

### Task 17: The project screen — where the project stands (`crates/ka-desk-core/src/domain/project_screen/stands.rs`, `crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/words.rs`)

**Dependencies:** Task 10, Task 11, Task 15

**What to build:** the lines of *Where the project stands*, from `read_journey` (CP-83). Words are verbatim from `change_text.md`.
- Each open station in the server's order: its name, its path with "Copy path", its "Reached when" text exactly as given, or a line saying it has none.
- A picked seed is named by the last part of its path, shows that path with "Copy path", then its stations in the server's order, each saying in words whether it is ticked, with a station whose path is an open station's path in the same answer marked "open" in words. A count says how many are ticked out of how many. A seed picked with a null path says its name cannot be shown and still lists its stations.
- With no open station: "No station is open". With no seed picked: "No seed is picked". The finish line says it cannot be shown yet.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project_screen/tests.rs`)

- `an_open_station_shows_its_name_its_path_and_its_reached_when_as_given` — layer 1 Unit — fakes: none — CP-83.
- `an_open_station_with_a_null_reached_when_says_it_has_none` — layer 1 Unit — fakes: none — CP-83.
- `a_picked_seed_with_five_stations_two_ticked_the_third_open_shows_two_of_five_and_marks_the_third_open` — layer 1 Unit — fakes: none — CP-83.
- `a_seed_is_named_by_the_last_part_of_its_path` — layer 1 Unit — fakes: none — CP-83.
- `a_seed_station_whose_path_matches_no_open_station_is_not_marked` — layer 1 Unit — fakes: none — added by this plan (Gap 2).
- `a_picked_seed_with_a_null_path_says_its_name_cannot_be_shown_and_lists_its_stations` — layer 1 Unit — fakes: none — `change_design.md` Architect Review Notes.
- `no_open_station_and_no_picked_seed_say_so_and_the_finish_line_cannot_be_shown_yet` — layer 1 Unit — fakes: none — CP-83.
- `each_path_the_part_shows_carries_its_copy_target` — layer 1 Unit — fakes: none — the line's `path` is set for each open station and for the seed (CP-87).

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::project_screen::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests and those of Tasks 15 and 16 pass, and clippy exits 0.

---

### Task 18: The screens — body order, each row's field and open-now line (`crates/ka-desk-core/src/domain/screen.rs`, `crates/ka-desk-core/src/domain/words.rs`)

**Dependencies:** Task 10 (the records), Task 11 (the open project), Task 12 (connection state), Task 13 (the opening lines), Task 15, Task 16 and Task 17 (the part builders)

**What to build:** `screen.rs` picks the body in CP-59's order — checking, missing tools, first use, looking for core, core-choosing (each as it stands), then the project view while a project is open, else the project list — and builds it (CP-59 to CP-70, CP-90). New strings are verbatim from `change_text.md`.
- Each row of the list that is present and has a core gets a `field` with the label "Project name" and the control "Open the project" (CP-61), `offered` only when its core is connected and offers `read_journey` (CP-62, CP-63), a `withdrawn` line when not (one line for a server that cannot be reached, another for one that does not offer `read_journey`), a `reading` line naming the project while it is being read (CP-65, CP-71), the server's `refusal` and an `unusable` line (CP-68, CP-77). A missing row, or one with no core, gets none.
- While a project is open, its instance's row gets an `open_now` line above the field (CP-70).
- The project-view body is built by the `project_screen` builders. Its `list` carries the rows for the layer.
- With no project open the six titles are unchanged and none names a project or a state word (CP-90).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/screen/tests.rs`)

- `the_project_view_comes_after_core_choosing_and_before_the_list` — layer 1 Unit — fakes: none (a `Session` built in the test) — CP-59.
- `a_row_gets_a_field_only_when_it_is_present_and_has_a_core` — layer 1 Unit — fakes: none — CP-61: a "Missing" row, and one with no core, get none.
- `the_field_is_withdrawn_with_each_line_of_cp_63_and_not_offered_while_the_core_is_not_yet` — layer 1 Unit — fakes: none — unreachable, no `read_journey` offered, and `NotYet` give three different lines or none, never `offered`.
- `the_control_is_offered_only_while_the_core_is_connected_and_offers_read_journey` — layer 1 Unit — fakes: none — CP-63.
- `the_being_read_line_names_the_project_for_an_opening_and_for_a_reopening` — layer 1 Unit — fakes: none — CP-65, CP-71.
- `the_open_now_line_shows_above_the_field_for_the_open_projects_instance_only` — layer 1 Unit — fakes: none — CP-70.
- `a_refusal_and_an_unusable_line_show_under_their_instance_as_given` — layer 1 Unit — fakes: none — CP-68, CP-77.
- `the_six_titles_test_stays_green_with_no_project_open` — layer 1 Unit — fakes: none — the existing `the_six_bodies_have_six_titles_and_none_names_a_project_or_state_word`, unchanged.
- `the_project_view_body_carries_the_project_name_the_list_and_the_five_parts` — layer 1 Unit — fakes: none — CP-67.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::screen::tests domain::project_screen::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass, the existing screen tests pass unchanged, and clippy exits 0.

---

### Task 19: Opening a named project (`crates/ka-desk-core/src/domain/desk/opening.rs`, `crates/ka-desk-core/src/domain/desk/requests.rs`, `crates/ka-desk-core/src/domain/desk/instances.rs`, `crates/ka-desk-core/src/domain/command.rs`)

**Dependencies:** Task 9 (the ports on the desk), Task 11, Task 12, Task 13, Task 14, Task 18 (the screens the opening is read through)

**What to build:** `Command::OpenProject { instance: PathBuf, project: String }`, wire name `open_project`, and the opening it carries out (CP-62 to CP-69, CP-77, CP-78, CP-93; `change_design.md` §3 sub-job B).
- `open_project` refuses a name made only of spaces, and an instance that is not listed, is marked "Missing", has no core, or whose core is not `Connected` with `read_journey` offered. Each refusal makes no reading.
- Otherwise it records the opening with a new token, publishes the being-read line, calls `read_journey` through the port with the name as typed, and applies the answer under the token. A `Read` opens the project, sets the last-open selection and saves it through the existing save, once. A `Refused` shows the server's words under the instance, marks the instance as it was (not missing), saves nothing and logs one `ProjectRefused` with no text. An `Unusable` opens nothing, shows the "could not use" line and logs one `AnswerUnusable`. A `Lost` opens nothing and shows the unreachable line. The command returns `Done` once the answer is applied or dropped.
- A reply whose token is no longer current, or whose instance is no longer listed, is dropped before anything is applied. That one check covers a second opening and a removal.
- `read_change_step` and `read_walk_states` are not called for a name `read_journey` refused, and nothing either answers shows (CP-66). They are called only on the tick (Task 21).
- `remove_instance` closes the open project, and drops an opening, on that instance. The last-open selection stays as it stands (CP-59, CP-69).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/command/tests.rs` and `crates/ka-desk-core/src/domain/desk/tests.rs`)

- `open_project_round_trips_on_the_wire_and_a_field_it_does_not_name_is_refused` — layer 1 Unit — fakes: none — `crates/ka-desk-core/src/domain/command/tests.rs` (CP-95).
- `a_name_of_spaces_is_refused_with_no_port_call` — layer 1 Unit — fakes: `MockJourneyServer` with no expectation, through `DeskPorts` — CP-62.
- `an_instance_that_is_unlisted_missing_or_without_a_core_is_refused_with_no_reading` — layer 1 Unit — fakes: `MockJourneyServer` with no expectation — CP-61.
- `an_unreachable_or_not_offering_core_refuses_the_opening_with_no_reading` — layer 1 Unit — fakes: `MockJourneyServer` with no expectation — CP-63.
- `enter_on_tracker18_shows_the_being_read_line_then_the_project_view_with_last_open_set_and_saved_once` — layer 1 Unit — fakes: `MockJourneyServer`, `MockSettingsStore` expecting one save, `MockClock` — CP-65, CP-67, CP-69.
- `a_refusal_shows_the_servers_words_marks_no_instance_missing_saves_nothing_and_logs_one_refusal_with_no_text` — layer 1 Unit — fakes: `MockJourneyServer`, `MockSettingsStore` expecting no save, `MockLog` expecting one `ProjectRefused` — CP-68, CP-69, CP-93.
- `opening_alpha_then_beta_opens_only_beta_and_never_shows_alphas_answer_or_refusal` — layer 1 Unit — fakes: `MockJourneyServer` whose `read_journey` expectation for alpha itself calls `open_project(beta)` — CP-65, CP-78.
- `removing_the_instance_inside_the_read_opens_nothing_and_shows_no_refusal` — layer 1 Unit — fakes: `MockJourneyServer` whose expectation removes the instance — CP-65.
- `a_refused_name_reads_nothing_else_for_it` — layer 1 Unit — fakes: `MockJourneyServer` with `read_change_step` and `read_walk_states` expected zero times — CP-66.
- `an_unusable_opening_answer_opens_nothing_and_shows_the_could_not_use_line_and_logs_one_line` — layer 1 Unit — fakes: `MockJourneyServer`, `MockLog` — CP-77.
- `removing_the_open_projects_instance_closes_the_project_and_keeps_the_last_open_selection` — layer 1 Unit — fakes: `MockSettingsStore` — CP-59, CP-69.
- `the_settings_save_failing_after_an_opening_shows_the_save_failed_line` — layer 1 Unit — fakes: `MockSettingsStore` failing — CP-69 (CP-30's line stands).

#### Implement

Infer from failing tests.

# Hint: The opening token is a counter in the session. A reply whose token is no longer current, or whose instance is no longer listed, is dropped before anything is applied. That one check covers both CP-65 cases, the second opening and the removal.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::command::tests domain::desk::tests domain::session::tests` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass, every existing test in those modules passes, and clippy exits 0.

---

### Task 20: Copying a shown path, and closing the list (`crates/ka-desk-core/src/domain/command.rs`, `crates/ka-desk-core/src/domain/desk/requests.rs`)

**Dependencies:** Task 13 (the line-clearing call), Task 18 (the body the shown paths come from), Task 19 (the commands' dispatch)

**What to build:** `CopyTarget::ShownPath(String)`, wire name `shown_path`, which copies a path only when the open project's current body shows it; any other path is refused (CP-87, `change_design.md` Architect Review Notes). `ViewAsk::CloseList`, wire name `close_list`, carried by the existing `read_view`, which clears every instance's refusal and unusable line (CP-68, "or until the list closes"). Neither adds a command to the list (CP-95).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/command/tests.rs` and `crates/ka-desk-core/src/domain/desk/tests.rs`)

- `shown_path_and_close_list_round_trip_on_the_wire` — layer 1 Unit — fakes: none — `command/tests.rs` (CP-95).
- `a_shown_path_is_copied` — layer 1 Unit — fakes: `MockClipboard` expecting the path — CP-87.
- `a_path_the_body_does_not_show_is_refused_and_copies_nothing` — layer 1 Unit — fakes: `MockClipboard` expecting no call — CP-87.
- `close_list_clears_a_refusal_so_the_next_view_has_none` — layer 1 Unit — fakes: `MockJourneyServer` refusing once — CP-68.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::command::tests domain::desk::tests`.

Pass criteria: this task's tests and every existing test in both modules pass.

---

### Task 21: The follow tick and the reopening (`crates/ka-desk-core/src/domain/desk/following.rs`, `crates/ka-desk-core/src/domain/desk/opening.rs`, `crates/ka-desk-core/src/domain/desk.rs`)

**Dependencies:** Task 9 (the ports), Task 11 (held readings), Task 12 (connections), Task 14 (canonical cores), Task 18 (the view the tick builds), Task 19 (the opening and its state)

**What to build:** `Desk::follow(&self) -> !`, which loops forever: one tick, then `clock.pause(FOLLOW_INTERVAL)`, and `Desk::follow_once(&self)`, which runs one tick. `FOLLOW_INTERVAL` is 500 ms. The tick does nothing until the first look has ended, then does these, in order (CP-71, CP-73, CP-74, CP-79, CP-91, CP-92):
1. Calls `offers` once for each distinct canonical core among the listed instances that are present and have a found core, passing the `PATH` CP-9 took, and records each outcome in the connections (writing the one failure line a passage into `Unreachable` returns).
2. Reads the open project's offered readings in the order journey, change step, walk states, never a reading not offered and never a project other than the open one, and skipping a reading of the same project still in flight. While a reopening is pending (CP-71), reads that project's `read_journey` instead.
3. Ends a "Reading again" that has run its time.
4. Publishes only when the built view differs from the last one, ignoring the revision.

The reopening starts pending when the setting's last-open instance is listed, present and has a core, and resolves as CP-71 says. A `Read` opens the project as a press would (no save needed beyond what is held). A refusal or an unusable answer ends it, keeps the setting, and shows the refusal under the instance with the field empty. A loss leaves it pending for the next tick. An unlisted or "Missing" instance makes no reading. `desk.rs` gets the corrections in § *Corrections owed*.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/tests.rs`, extended, or child files `desk/following/tests.rs` and `desk/opening/tests.rs` if it grows past easy reading)

- `the_tick_does_nothing_until_the_first_look_has_ended` — layer 1 Unit — fakes: `MockJourneyServer` with no expectation, `MockClock` — CP-74.
- `the_tick_reads_the_open_projects_three_offered_readings_and_no_other_project` — layer 1 Unit — fakes: `MockJourneyServer`, `MockClock` — CP-74, CP-79.
- `a_reading_not_offered_is_not_called` — layer 1 Unit — fakes: `MockJourneyServer` whose `offers` leaves out `read_walk_states` and which expects no `read_walk_states` call — CP-73.
- `a_loss_marks_every_part_old_and_the_next_tick_starts_again` — layer 1 Unit — fakes: `MockJourneyServer` returning `Lost`, then `Connected` with a higher generation and answers — CP-91, CP-92.
- `one_offers_call_serves_two_instances_whose_canonical_cores_are_equal` — layer 1 Unit — fakes: `MockInstanceCores` with equal `canonical_folder` results, `MockJourneyServer` expecting one `offers` — CP-72.
- `an_unchanged_view_is_not_published_again` — layer 1 Unit — fakes: `MockJourneyServer`, `MockClock` — the revision does not rise on a tick that changes nothing.
- `a_reading_again_ends_after_its_time_on_a_later_tick` — layer 1 Unit — fakes: `MockClock` giving later moments — CP-92 (the five seconds).
- `a_reopening_opens_the_last_project_with_no_press` — layer 1 Unit — fakes: `MockJourneyServer`, `MockSettingsStore` holding the last-open selection, `MockClock` — CP-71.
- `a_reopening_refused_keeps_the_list_with_an_empty_field_and_the_setting_unchanged` — layer 1 Unit — fakes: `MockJourneyServer` refusing, `MockSettingsStore` expecting no save — CP-71.
- `a_reopening_for_an_unlisted_or_missing_instance_makes_no_reading` — layer 1 Unit — fakes: `MockJourneyServer` with no expectation — CP-71.
- `a_reopening_while_the_server_cannot_be_reached_retries_each_tick_then_opens` — layer 1 Unit — fakes: `MockJourneyServer` unreachable twice and then answering — CP-71, CP-74.
- `removing_the_instance_of_a_pending_reopening_drops_it` — layer 1 Unit — fakes: `MockJourneyServer` — CP-65.
- `the_tick_reads_nothing_of_a_project_whose_same_reading_is_in_flight` — layer 1 Unit — fakes: `MockJourneyServer` whose opening `read_journey` blocks on a second thread — CP-74.
- `a_read_journey_expectation_that_blocks_until_a_second_threads_copy_path_returns_done` — layer 1 Unit — fakes: `MockJourneyServer` blocking, `MockClipboard` — CP-75, the lock rule.
- `follow_pauses_for_the_interval_after_each_tick` — layer 1 Unit — fakes: `MockClock` expecting `pause(500 ms)` once and refusing a second call, `MockJourneyServer` — a test catches the unwinding of the mock's refused second `pause`, which is the only way out of `-> !`.

#### Implement

Infer from failing tests.

# Hint: Keep the lock rule `desk.rs` states. Copy what the tick needs out of the session, drop the lock, call the port, then take the lock to apply. The "publish only when changed" check compares the freshly built view with `state.view`, with the revision set equal. Without it the page redraws on every tick.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::desk` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass, every existing desk test passes, and clippy exits 0.

---

### Task 22: The `open_project` command is registered (`crates/ka-desk-app/src/entrypoints/commands.rs`, `crates/ka-desk-app/build.rs`, `crates/ka-desk-app/capabilities/default.json`, `crates/ka-desk-app/src/main.rs`)

**Dependencies:** Task 19 (`Command::OpenProject`)

**What to build:** an `open_project(desk, instance: PathBuf, project: String)` handler that only delegates, through `delegate`, like the other six (CP-95, QC-26). `REGISTERED` holds seven names. `build.rs`'s `COMMANDS` and the capability's `allow-open-project` name the seventh, and `main.rs`'s `generate_handler!` lists it. Commit what the Tauri build writes under `permissions/autogenerated/` and `gen/schemas/`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/configuration.rs` and `crates/ka-desk-app/tests/entrypoints.rs`)

- `the_registered_commands_are_within_qc_26s_list` — layer 2 Integration — fakes: none — expects seven names, `open_project` among them (the same test, with its expected set changed).
- `the_capability_grants_exactly_the_seven_registered_commands` — layer 2 Integration — fakes: none — the capability file names `allow-open-project` and no permission of the `shell`, `fs`, `http`, `process`, `opener` or `updater` plugins (CP-95).
- `open_project_delegates_to_the_desk_and_holds_no_branching` — layer 2 Integration — fakes: a desk over the existing fakes — the handler hands the typed name through untouched and returns what the desk returns.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test configuration --test entrypoints --test architecture`.

Pass criteria: this task's tests and the existing ones in all three files pass.

---

### Task 23: The follow loop starts in both builds (`crates/ka-desk-app/src/main.rs`)

**Dependencies:** Task 21 (`Desk::follow`), Task 22 (the handler, so `main.rs` is final)

**What to build:** `open_and_look` starts `desk.follow()` on a thread of its own beside `first_look`, in both builds. No other change to `main.rs`.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `crates/ka-desk-app/src/main.rs` `open_and_look` starts a second thread running `desk.follow()` — read on the diff: one `thread::spawn` for `first_look` and one for `follow`, both on clones of the same `Arc<Desk>`.
- Both builds reach it — read on the diff: the release `main` and the `test-bridge` `main` both call `open_and_look`, and no `cfg` gates the follow thread.

#### Implement

Verified by review — no test.

#### Verification gate

Run `cargo check --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --all-targets` and `cargo check --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge --all-targets`.

Pass criteria: every criterion above is met on reading the diff; both builds compile and the task's gate has no new failures. The timing test of Task 29 is what proves the loop runs.

---

### Task 24: The adapters composed through the real desk (`crates/ka-desk-app/tests/responsiveness.rs`, `crates/ka-desk-app/tests/journey_recovery.rs`, `crates/ka-desk-app/tests/settings_file.rs`)

**Dependencies:** Task 8 (the adapter and its `RecordingLauncher`), Task 9 (the desk's ports), Task 19 (the opening), Task 21 (the tick)

**What to build:** layer-2 tests only, composed through the real `Desk` with the real `JourneyServers` over the `RecordingLauncher`. No production file changes in this task unless a test finds a defect; one found is fixed in the file that owns it and recorded in Developer Review Notes.

#### Behaviours to verify (developer adds tests to the files named)

- `while_an_opening_waits_on_a_server_that_never_answers_a_second_command_is_served` — layer 2 Integration — fakes: the scripted server set to never answer, through the `RecordingLauncher`, with a short `Deadlines`, and the existing fakes — `crates/ka-desk-app/tests/responsiveness.rs` (QC-34, CP-75).
- `an_open_projects_readings_are_kept_and_marked_old_when_its_server_exits` — layer 2 Integration — fakes: scripted servers through the `RecordingLauncher`, `MockClock` — `crates/ka-desk-app/tests/journey_recovery.rs`, new (QC-33, CP-91).
- `a_new_process_answers_at_the_next_tick_and_reading_again_shows` — layer 2 Integration — fakes: as above — the same file (CP-92).
- `an_instance_on_another_core_keeps_its_connected_state` — layer 2 Integration — fakes: two scripted servers, one exiting — the same file (QC-33).
- `after_a_project_opens_the_settings_file_holds_exactly_instances_and_last_open_with_that_project` — layer 2 Integration — fakes: scripted server through the `RecordingLauncher`, the real `SettingsFile` over a temporary folder — `crates/ka-desk-app/tests/settings_file.rs` (QC-29, CP-69).

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test responsiveness --test journey_recovery --test settings_file`.

Pass criteria: this task's tests pass and the existing ones in the three files pass.

---

### Task 25: The bridge carries the project view and `openProject` (`web/src/bridge/port.ts`, `web/src/bridge/tauri.ts`, `web/src/bridge/loopback.ts`)

**Dependencies:** Task 10 (the JSON the types mirror), Task 19 (the `open_project` command), Task 20 (`shown_path` and `close_list`)

**What to build:** `port.ts` mirrors the core's JSON by field name, from `change_design.md` §3 sub-job F: the `project_view` body, `Part`, `Line`, `ProjectField` and `OpenNow`; `Row.field` and `Row.open_now`; `CopyTarget` gains `{ shown_path: string }`; `ViewAsk` gains `"close_list"`. A closed set is a union of string literals (`PartKey`). `DeskBridge` gains `openProject: (instance: string, project: string) => Promise<Reply>`, mapped in `tauri.ts` (`invoke("open_project", { instance, project })`) and in `loopback.ts` (the same command name and fields through the test build's command endpoint). The sentence on `port.ts` that counts the commands says seven.

#### Behaviours to verify (developer adds tests to `web/tests/unit/tauri.test.ts` and `web/tests/unit/loopback.test.ts`)

- `open_project_sends_the_command_with_instance_and_project_through_invoke` — layer 1 Unit — fakes: the handed-in `invoke` — `tauri.test.ts`: the project is sent exactly as given, spaces and all.
- `open_project_sends_the_command_with_instance_and_project_through_the_loopback_endpoint` — layer 1 Unit — fakes: the handed-in fetcher — `loopback.test.ts`.
- `copy_path_carries_a_shown_path_target` — layer 1 Unit — fakes: the handed-in `invoke` and fetcher — the body names `shown_path` and the string.
- `read_view_carries_the_close_list_ask` — layer 1 Unit — fakes: the handed-in `invoke` and fetcher — `readView(null, "close_list")` sends `close_list`.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/unit/tauri.test.ts tests/unit/loopback.test.ts tests/unit/view-feed.test.ts tests/architecture` and `pnpm --dir products/ka-desk/web exec tsc --noEmit`.

Pass criteria: this task's tests pass, the existing ones in those files pass, `tests/architecture` passes, and the type check exits 0.

---

### Task 26: The header, the project view, and the routing (`web/src/view/header.ts`, `web/src/view/project-view.ts`, `web/src/view/renderer.ts`, `web/src/style.css`)

**Dependencies:** Task 25 (the types)

**What to build:** the page draws the project-view body from the view's records, and only from them (QC-2). The page decides nothing a journey rule decides.
- `header.ts`: on the project view the header draws the instance's name and the project as two buttons, followed by the state and its old mark in the words the view gives. The buttons are inert here; Task 28 attaches what they open. On any other screen the header is as it is today.
- `project-view.ts`: draws the five parts with their nested lines, updating by `Line.key`. A line with a `path` gets the existing path line with "Copy path", whose target is `{ shown_path }`. A line with an `old` mark shows it in words. The lost line, "Reading again" and each refusal sit inside a `role="status"` live region, so each is announced. No move control and no answer field is drawn.
- `renderer.ts` routes the `project_view` screen and keeps `document.title` from `view.title`. The project list is still rebuilt only when the screen changes.
- `style.css` lays out the new elements. Colours: old marks and the project view's text hold 4.5 to 1 against what is behind them, and no project-view element uses the waiting colours.

#### Behaviours to verify (developer adds tests to the files named, each under `web/tests/ui/`)

- `five_parts_are_drawn_in_the_given_order_with_nested_lines` — layer 4 UI — fakes: a stub `DeskBridge` from `tests/ui/support` — `project-view.test.ts`, new (CP-80).
- `each_line_with_a_path_gets_copy_path_and_pressing_it_calls_copy_path_with_the_shown_path` — layer 4 UI — fakes: stub `DeskBridge` — `project-view.test.ts` (CP-87).
- `an_old_mark_shows_in_words` — layer 4 UI — fakes: stub `DeskBridge` — `project-view.test.ts` (CP-98).
- `the_lost_line_and_reading_again_are_inside_a_live_region` — layer 4 UI — fakes: stub `DeskBridge` — `project-view.test.ts` (CP-91, CP-92).
- `a_newer_view_moves_no_focus_and_a_focused_line_that_goes_hands_focus_to_its_replacement` — layer 4 UI — fakes: stub `DeskBridge` — `project-view.test.ts` (CP-79).
- `a_labelled_copied_stays_while_a_newer_view_arrives` — layer 4 UI — fakes: stub `DeskBridge` — `project-view.test.ts` (CP-79, the existing behaviour for paths, kept by keyed updates).
- `the_body_holds_no_move_control_and_no_textbox` — layer 4 UI — fakes: stub `DeskBridge` — `project-view.test.ts` (CP-96).
- `a_station_named_as_markup_shows_those_characters_and_adds_no_element` — layer 4 UI — fakes: stub `DeskBridge` — `text-only.test.ts` with `<img src=x onerror=alert(1)>` (CP-86, CP-104).
- `the_project_view_screen_is_routed_and_the_title_follows_the_view` — layer 4 UI — fakes: stub `DeskBridge` — `renderer.test.ts` (CP-90).
- `the_header_draws_its_two_buttons_only_on_the_project_view` — layer 4 UI — fakes: stub `DeskBridge` — `header.test.ts`, new (CP-88).
- `no_project_view_element_uses_the_waiting_colours` — layer 4 UI — fakes: none — `styles.test.ts` (CP-81).
- `old_marks_and_the_project_views_text_hold_four_point_five_to_one` — layer 4 UI — fakes: none — `reflow-and-contrast.test.ts` (CP-98).

#### Implement

Infer from failing tests.

# Hint: Update by `Line.key` the way `project-list.ts` updates rows by id, so a new reading moves no focus and keeps a "Copied" label. When a keyed line that held focus goes, focus goes to the line that takes its place (CP-79). Draw the lost line, "Reading again" and each refusal inside a `role="status"` live region, so each one is announced.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/project-view.test.ts tests/ui/text-only.test.ts tests/ui/renderer.test.ts tests/ui/header.test.ts tests/ui/styles.test.ts tests/ui/reflow-and-contrast.test.ts tests/architecture` and `pnpm --dir products/ka-desk/web exec tsc --noEmit`.

Pass criteria: this task's tests pass, the existing ones in those files pass, and the type check exits 0.

---

### Task 27: Each row's "Project name" field (`web/src/view/project-field.ts`, `web/src/view/project-list.ts`, `web/src/style.css`)

**Dependencies:** Task 25 (the types and `openProject`)

**What to build:** under each row with a `field`, the page draws a labelled text field and the control, then the withdrawn line, the being-read line, the refusal and the unusable line (CP-61 to CP-64, CP-68, CP-97).
- The page keeps what the owner types and never refills the field from a view. It offers the control when `field.offered` is true and its own text holds a character other than a space. Enter does what the control does, under the same condition, and sends the text exactly as typed through `openProject`.
- A newer view of the same row never clears the text or moves focus. When a newer view shows a refusal or an unusable line for the row, focus goes into that row's field. The refusal shows as text inside a live region.
- Tab order through a row: name, path, field, control, removal.
- `style.css` keeps the project list uncut at 320 CSS pixels and at 200% text with the field in it.

#### Behaviours to verify (developer adds tests to `web/tests/ui/project-field.test.ts`, new, and `web/tests/ui/project-list.test.ts`, `web/tests/ui/text-only.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts`)

- `the_field_has_the_visible_label_project_name_as_its_accessible_name` — layer 4 UI — fakes: a stub `DeskBridge` — `project-field.test.ts` (CP-97).
- `the_control_is_offered_only_when_offered_is_true_and_the_text_holds_a_non_space_character` — layer 4 UI — fakes: stub `DeskBridge` — `project-field.test.ts` (CP-62).
- `a_field_of_spaces_with_enter_calls_nothing` — layer 4 UI — fakes: stub `DeskBridge` — `project-field.test.ts` (CP-62).
- `enter_calls_open_project_with_the_text_exactly_as_typed` — layer 4 UI — fakes: stub `DeskBridge` — `project-field.test.ts` (CP-62).
- `the_withdrawn_line_shows_and_keeps_the_typed_text` — layer 4 UI — fakes: stub `DeskBridge` — `project-field.test.ts` (CP-63).
- `a_refusal_shows_as_text_inside_a_live_region_the_field_keeps_its_text_and_takes_focus` — layer 4 UI — fakes: stub `DeskBridge` — `project-field.test.ts` (CP-68).
- `a_refusal_that_holds_markup_shows_those_characters_and_adds_no_element` — layer 4 UI — fakes: stub `DeskBridge` — `text-only.test.ts` (CP-86, added by this plan).
- `a_newer_view_never_clears_the_text_or_moves_focus` — layer 4 UI — fakes: stub `DeskBridge` — `project-field.test.ts` (CP-79).
- `focus_goes_to_the_first_field_when_the_list_becomes_the_body` — layer 4 UI — fakes: stub `DeskBridge` — `project-field.test.ts` (CP-64).
- `tab_reaches_name_path_field_control_and_removal_in_that_order` — layer 4 UI — fakes: stub `DeskBridge` — `project-list.test.ts` (CP-97); the existing `the_first_control_is_the_first_rows_copy_path` stays green.
- `the_list_with_its_field_is_uncut_at_320_pixels_and_200_percent_text` — layer 4 UI — fakes: none — `reflow-and-contrast.test.ts` (CP-97).

#### Implement

Infer from failing tests.

# Hint: The page draws the field and keeps what the owner types. It is never refilled from a view. The page offers "Open the project" when `field.offered` is true and its own text holds a character other than a space. Enter does what the control does, under the same condition. When a newer view of the same row shows a refusal or an unusable line, put focus in that row's field.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/project-field.test.ts tests/ui/project-list.test.ts tests/ui/text-only.test.ts tests/ui/reflow-and-contrast.test.ts tests/architecture` and `pnpm --dir products/ka-desk/web exec tsc --noEmit`.

Pass criteria: this task's tests pass, the existing ones in those files pass, and the type check exits 0.

---

### Task 28: The project list as a layer over the project view (`web/src/view/list-layer.ts`, `web/src/view/renderer.ts`, `web/src/view/header.ts`)

**Dependencies:** Task 26 (the header buttons, the project view), Task 27 (the field the layer reuses)

**What to build:** either header button opens the project list as a layer below the header, over the project view, and the header stays visible above it (CP-60). The layer reuses the project list's rows from the body's `list`. Escape closes it, returns focus to the button that opened it, and sends `readView(null, "close_list")`, handling the promise's rejection through `logger.ts`. When the project list is the body, Escape does nothing. Opening the layer sends nothing and does not change the window's title. When the layer opens, the page empties each field. Focus goes to the row's open-now line, which gets `tabindex="-1"`, else the first field, else CP-42's first control. The field and the open-now line exist in the DOM only while the layer is open. When a project opens from the layer, focus moves into the project view, never to `body` (CP-67).

#### Behaviours to verify (developer adds tests to `web/tests/ui/list-layer.test.ts`, new)

- `either_header_button_opens_the_layer_with_empty_fields_and_focus_on_the_open_now_line` — layer 4 UI — fakes: stub `DeskBridge` — CP-60, CP-64, CP-70.
- `opening_the_layer_leaves_the_title_unchanged_and_sends_no_command` — layer 4 UI — fakes: stub `DeskBridge` expecting no call — CP-90.
- `escape_closes_the_layer_returns_focus_to_the_opening_button_and_sends_close_list` — layer 4 UI — fakes: stub `DeskBridge` — CP-60.
- `escape_with_the_list_as_the_body_changes_nothing` — layer 4 UI — fakes: stub `DeskBridge` — CP-60.
- `a_failed_close_list_is_handled_through_the_logger_not_left_floating` — layer 4 UI — fakes: stub `DeskBridge` rejecting, a recording logger — the rejection is logged and no unhandled rejection reaches the page.
- `opening_a_project_from_the_layer_moves_focus_into_the_project_view_and_never_to_body` — layer 4 UI — fakes: stub `DeskBridge` — CP-67.

#### Implement

Infer from failing tests.

# Hint: The layer reuses the project list's rows from `body.list`. When it opens, the page empties each field. Focus goes to the row's open-now line, which gets `tabindex="-1"`, else the first field, else CP-42's first control. The field and the open-now line exist in the DOM only while the layer is open.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui tests/architecture` and `pnpm --dir products/ka-desk/web exec tsc --noEmit`.

Pass criteria: this task's tests pass, every other test under `tests/ui` passes, `tests/architecture` passes, and the type check exits 0.

---

### Task 29: The scripted server for the test build, the timing test and the golden path (`web/tests/e2e/support/scripted-journey-server.mjs`, `web/tests/e2e/support/test-build.ts`, `web/tests/e2e/project.spec.ts`)

**Dependencies:** Task 23 (the follow loop, so the build reads on its own), Task 24, Task 28 (the page end to end)

**What to build:** the support the three CP-105 runs share, and the first two runs.
- `scripted-journey-server.mjs`, a Node script committed beside the tests and started through a fixture core's `tools/locked_python.sh`. It speaks MCP over stdio, answers the three readings from a control file the test writes, and records each start and call in its control folder.
- `test-build.ts` makes the fixture core with the QC-21 pair, and reads the server's start and call records.
- `project.spec.ts`: QC-32's timing test at two sizes, and the golden path.

#### Behaviours to verify (developer adds tests to `web/tests/e2e/project.spec.ts`, new)

- `a_change_on_disk_shows_within_two_seconds_at_trackers_size` — layer 5 End-to-End — fakes: the test build, a fake login shell and the scripted server — the scripted server changes its answer at a known moment and the page shows it within 2 seconds of that moment, with focus and the field's text unmoved (CP-79, CP-105).
- `a_change_on_disk_shows_within_two_seconds_with_seventy_nine_trail_stations_and_twenty_eight_unpicked_seeds_on_its_disk` — layer 5 End-to-End — fakes: as above — the 28 seeds are on the fixture's disk and no reading carries them (CP-105).
- `the_golden_path_opens_a_project_shows_a_refusal_loses_the_server_and_recovers` — layer 5 End-to-End — fakes: as above — open, then a refusal in the server's words, then the server downed (the lost line and the old marks), then restarted ("Reading again" and the marks clear).

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/project.spec.ts`.

Pass criteria: this task's three tests pass.

---

### Task 30: No network, only the started processes, and the system typeface (`web/tests/e2e/no-network.spec.ts`)

**Dependencies:** Task 29 (the scripted server and the test build's support)

**What to build:** QC-27's run and QC-35's run (CP-105), over the screens this change draws, as the existing `no-network.spec.ts` does over the first unit's.

#### Behaviours to verify (developer adds tests to `web/tests/e2e/no-network.spec.ts`)

- `a_session_that_opens_a_project_starts_only_the_login_shell_the_tools_check_and_one_scripted_server_per_core` — layer 5 End-to-End — fakes: the test build, a fake login shell, the scripted server — QC-27, CP-76, CP-96.
- `a_session_that_opens_a_project_makes_no_network_connection_and_writes_only_the_settings_file` — layer 5 End-to-End — fakes: as above — QC-27.
- `with_both_font_hosts_blocked_the_project_list_with_its_field_and_the_project_view_are_drawn_in_a_system_typeface_and_each_control_works` — layer 5 End-to-End — fakes: as above, with the font hosts refusing their requests and, in a second run, leaving them unanswered — QC-35, CP-105.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/no-network.spec.ts`.

Pass criteria: this task's tests pass and the existing tests in the file pass.
