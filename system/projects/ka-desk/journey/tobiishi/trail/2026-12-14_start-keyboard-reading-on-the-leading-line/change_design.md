# Change Design — Start keyboard reading on the leading line

**Date:** 2026-12-14; amended 2026-12-23 for the close halt `close-suite-red` (§ 2 *Rust import graph repair*)
**Category:** bug
**Behaviour:** changing
**Publishes text:** no
<!-- The existing supplied reading and status messages are retained verbatim; no published string is added or changed. -->
**Needs a plan:** yes — The renderer and motion-test contract must land together, while missing Rust architecture proof needs tool setup and private layout repairs before the required gates can pass.
**Language resolution:** Rust — step 1, project card Languages — `<CORE>/doctrine/engineering/languages/rust/README.md` opened; TypeScript — step 1, project card Languages — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened; all seven routed concern files of each packet read.

---

## 1. Change Summary

Make the supplied leading reading line the project body's opening-focus target, then realize the keyboard route through document order and an immediate focus treatment independent of input modality. This implements CP-526–CP-532 without adding an action to the reading line (`change_spec.md:L21-L30`).

The focus behavior delta belongs to `view-renderer`, whose responsibilities include keyed DOM lifetime, semantic controls, focus and announcements; entrance effects remain `motion-controller`'s responsibility (`products/ka-desk/docs/SDD.md:L117-L154`). Keep the existing core-supplied refusal and connection messages: their templates already name the refused project or the affected instance and observed connection outcome (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs:L185-L187,L287-L289`). CP-538 and CP-539 therefore require explicit regression proof here, without a new core field or a second message composer in the page (`change_spec.md:L31-L40`).

The Rust changes below make CP-535's existing architecture obligations executable while preserving product behavior (`change_spec.md:L38`).

All product paths below are relative to `products/ka-desk/`. The design's home is the active change folder, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § 2, `journey/tobiishi/<key>/`.

## 2. Blast Radius

Place target selection, opening recognition, document order and focus styling in `view-renderer`; its SDD row owns these responsibilities (`products/ka-desk/docs/SDD.md:L117-L154`). No journey classification, mark age calculation, connection policy or animation algorithm moves into that part; those boundaries follow the SDD and NFDR QC-2/QC-13 (`products/ka-desk/docs/SDD.md:L117-L154`; `products/ka-desk/docs/nfdr.md:L68-L73,L186-L199`).

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` — domain + ports | Modified, private layout + architecture proof only | Keep all supplied behavior; add the missing `tests/architecture.rs` required by CP-535/QC-47, with a public-item inventory and no-cycle check. Remove the parent/child helper dependencies described below, and the import loops *Rust import graph repair* names, without changing exported signatures or any crate-root path (`change_spec.md:L38`; `products/ka-desk/docs/nfdr.md` version 14, QC-5 and QC-47; `rg --files products/ka-desk/crates/ka-desk-core/tests` → `No such file or directory`). |
| `crates/ka-desk-app/src/adapters/` | Modified, private layout only | Keep adapter behavior and public interfaces; remove the journey-parser tool-name back edge, the developer-tools/process back edge, the help/recorded-help loop and the scripted-server fakes loop so the required crate cycle test can be enabled (`crates/ka-desk-app/src/adapters/journey_server/shapes.rs:L57-L71`; `crates/ka-desk-app/src/adapters/login_environment/developer_tools.rs:L9-L18`). |
| `crates/ka-desk-app/src/entrypoints/` + `src/main.rs` | Unchanged | No new command, composition seam or production listener (CP-534/CP-536, `change_spec.md:L37-L39`). |
| `web/src/bridge/` | Unchanged | Consume the existing view and `open_serial`; the field already denotes successful openings including reopening the same project (`web/src/bridge/port.ts:L165-L178`). |
| `web/src/view/` — `view-renderer` | Modified | Change the project body's initial-target contract; distinguish successful openings from ordinary updates; place project reading controls before banner controls in document order; prove preserved announcements and keyed updates (CP-526–CP-533/CP-538/CP-539, `change_spec.md:L21-L40`). |
| `web/src/style.css` — `view-renderer` presentation | Modified | Give programmatically focused reading lines their immediate full ring; preserve the banner's visual position after the document-order repair (CP-527/CP-528, `change_spec.md:L22-L23`). |
| `web/src/motion/` — `motion-controller` | Modified in tests only | Replace the initial-copy expectation in the motion integration test with the leading-target expectation; preserve entrance, copy, rise, turn and cancellation proof (`change_spec.md:L62-L65`). |
| `web/src/logger.ts` | Unchanged | No new logging or dependency (NFDR QC-48, `products/ka-desk/docs/nfdr.md:L149-L156`). |
| `web/src/main.ts` | Unchanged | Keep the existing injected bridge and motion collaborators (`web/src/view/renderer.ts:L86-L96`). |
| `web` package — architecture | Existing tests retained | Run `tests/architecture/imports.test.ts`, `surface-reach.test.ts` and `cycles.test.ts`; the last checks cycles and public items, with forbidden edges covered by the first (`web/tests/architecture/cycles.test.ts:L1-L6,L30-L58`). No new unit or package-public item is proposed. |
| `crates/ka-desk-app/tests/architecture.rs` | Modified | Add the library cycle/public-item clauses to the existing forbidden-import/access checks; the cycle clause runs crawk, as NFDR version 14 QC-47 requires. |
| `crates/ka-desk-core/crawk.toml`, `crates/ka-desk-app/crawk.toml` | New | The cycle check's rules, one hand-written file in each crate folder (NFDR version 14, QC-47). |
| Project card — instance-relative `system/projects/ka-desk/project.md` | `main`'s version taken whole | `main` already installs `crawk` 0.7.1, locked, in both `Setup command:` and `Dependencies command:`. Bringing `main` in replaces this branch's two install lines for the replaced tool; no further card edit belongs to this change (NFDR version 14, QC-47). |

**Files inside each part**

Budgets below use each packet's `conventions.md` § File and function budget; new or currently within-budget TypeScript production/test files must finish within 400/800 physical lines respectively. No named TypeScript file is over that ceiling at intake: production counts are 211/143/12, and the named UI/browser tests range from 103 to 725 (`wc -l web/src/view/{project-view,renderer,panel}.ts` → `211, 143, 12`; `wc -l web/tests/ui/*.ts web/tests/e2e/*.ts` → the named files' counts, maximum `725 web/tests/ui/motion.test.ts`). CSS has no registered-language budget (`<CORE>/doctrine/engineering/languages/README.md` § The language registry).

| Part | File | Job | Budget |
|---|---|---|---|
| `view-renderer` | `web/src/view/project-view.ts` | Expose the supplied leading reading node as the opening target. | 400 lines |
| `view-renderer` | `web/src/view/panel.ts` | Define a body's initial-focus contract. | 400 lines |
| `view-renderer` | `web/src/view/renderer.ts` | Coordinate the lifetime of a displayed screen. | 400 lines |
| `view-renderer` | `web/src/style.css` | Present the static page surfaces. | No registered-language budget |
| `view-renderer` | `web/tests/ui/project-view.test.ts` | Check the given project's keyed reading representation. | 800 lines |
| `view-renderer` | `web/tests/ui/renderer.test.ts` | Check screen-level focus progression. | 800 lines |
| `view-renderer` | `web/tests/ui/list-layer.test.ts` | Check project-list dismissal outcomes. | 800 lines |
| `view-renderer` | `web/tests/ui/project-field.test.ts` | Check typed-project refusal behavior. | 800 lines |
| `view-renderer` | `web/tests/ui/change-marks.test.ts` | Check stable mark rendering across supplied revisions. | 800 lines |
| `motion-controller` | `web/tests/ui/motion.test.ts` | Check effects around usable reading surfaces. | 800 lines; keep additions bounded to the opening expectation repair, placing additional renderer-operation proof in `renderer.test.ts`. |
| `view-renderer` | `web/tests/e2e/look-and-read.spec.ts` | Prove keyboard opening through the built page. | 800 lines |
| `view-renderer` | `web/tests/e2e/project.spec.ts` | Prove live-project behavior through the real core. | 800 lines |
| `project-view` | `crates/ka-desk-core/src/domain.rs` | Declare the domain's modules. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` | Compose a project's reading parts. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/reading_view.rs` — new | Interpret held reading availability for presentation. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/running.rs` | Draw the running part. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/stands.rs` | Draw the standing part. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/changed.rs` | Draw reading-availability change lines. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/scene.rs` | Build the redundant scene record. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/screen.rs` | Compose the session's screen. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/screen/project.rs` | Compose the open project's body. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/screen/instance_rows.rs` — new | Build the instance rows shown beside a project. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/screen/display_path.rs` — new | Render a path as supplied display text. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/reading_view/tests.rs` — new | Characterize held-reading presentation primitives. | 800 lines |
| `project-view` | `crates/ka-desk-core/src/domain/screen/instance_rows/tests.rs` — new | Characterize instance-row presentation. | 800 lines |
| `project-view` | `crates/ka-desk-core/src/domain/screen/display_path/tests.rs` — new | Characterize display-path conversion. | 800 lines |
| `project-view` | `crates/ka-desk-core/src/ports/readings.rs` — moved from `domain/readings.rs` | Hold the values the reading port carries. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/ports/journey.rs` | Declare the reading port. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/view.rs` | Define the view the page draws. | 400 lines |
| `project-view` | `crates/ka-desk-core/src/domain/command.rs` | Define the page's commands with their replies. | 400 lines |
| `instance-session` | `crates/ka-desk-core/src/ports/settings.rs` | Declare the settings port beside its values. | 400 lines |
| `instance-session` | `crates/ka-desk-core/src/domain/setting.rs` | Name a listed instance from its folder. | 400 lines |
| Core log boundary | `crates/ka-desk-core/src/ports/log.rs` — new | Declare the log port. | 400 lines |
| Core log boundary | `crates/ka-desk-core/src/ports/failure.rs` — moved from `domain/failure.rs` | Describe a failure the log port carries. | 400 lines |
| Core log boundary | `crates/ka-desk-core/src/ports/failure/tests.rs` — moved from `domain/failure/tests.rs` | Check each failure's log fields. | 800 lines |
| Core log boundary | `crates/ka-desk-core/src/ports/warning.rs` — moved from `domain/warning.rs` | Describe a warning the log port carries. | 400 lines |
| Core native boundary | `crates/ka-desk-core/src/ports/native.rs` | Declare the native-service ports. | 400 lines |
| Core ports | `crates/ka-desk-core/src/ports.rs` | Declare the ports' modules. | 400 lines |
| `native-services` | `crates/ka-desk-app/src/adapters/help.rs` | Hand the fixed address to the browser. | 400 lines |
| `native-services` | `crates/ka-desk-app/src/adapters/help/browser.rs` — new | Declare the address-opening seam. | 400 lines |
| `native-services` | `crates/ka-desk-app/src/adapters/help/recorded.rs` | Record addresses for the test build. | 400 lines |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/fakes.rs` | Launch scripted servers in tests. | 400 lines |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/fakes/script.rs` — new | Define what a scripted server is told to do. | 400 lines |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/fakes/mcp.rs` | Script an MCP server's answers. | 400 lines |
| Core unit verification | `crates/ka-desk-core/tests/architecture.rs` — new | Enforce the core crate's architecture contract. | 800 lines |
| Core error boundary | `crates/ka-desk-core/src/error.rs` | Define the crate's base error type. | 400 lines |
| Core error boundary | `crates/ka-desk-core/src/error/tests.rs` — new | Check the base error's trait contract. | 800 lines |
| Core dependency boundary | `crates/ka-desk-core/Cargo.toml`; `Cargo.lock` if Cargo changes it | Declare the locked core dependency set. | No registered-language budget |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server.rs` | Serve typed journey readings through MCP. | 400 lines |
| `journey-connection` | `crates/ka-desk-app/src/adapters/journey_server/shapes.rs` | Validate the server's reading shapes. | 400 lines |
| `local-environment` | `crates/ka-desk-app/src/adapters/login_environment.rs` | Obtain the bounded login environment. | 400 lines |
| `local-environment` | `crates/ka-desk-app/src/adapters/login_environment/developer_tools.rs` | Check the developer-tools answer. | 400 lines |
| `local-environment` | `crates/ka-desk-app/src/adapters/login_environment/process.rs` — new | Run one bounded environment-inspection process. | 400 lines |
| `local-environment` | `crates/ka-desk-app/src/adapters/login_environment/process/tests.rs` — new | Characterize process-output primitives with in-memory inputs. | 800 lines |
| App unit verification | `crates/ka-desk-app/tests/architecture.rs` | Enforce the app library's architecture contract. | 800 lines |
| Core and app unit verification | `crates/ka-desk-core/tests/architecture/core-public-items.txt`; `crates/ka-desk-app/tests/architecture/app-public-items.txt` | Hold each unit's public-item list. | No registered-language budget |
| Core and app unit verification | `crates/ka-desk-core/crawk.toml`; `crates/ka-desk-app/crawk.toml` — new | State the cycle check's rules. | No registered-language budget |

The files whose import lines alone change are listed under *Rust import graph repair*; each keeps its job and stays inside its budget.

**Required Rust proof and bounded layout repair.** CP-535 requires both Rust architecture commands, and QC-47 requires cycles/public items as well as forbidden edges; the core test folder is absent and the app test currently contains only its older structural checks (`change_spec.md:L38`; `products/ka-desk/docs/nfdr.md:L138-L155`; the directory inventory and `rg` checks above). Treat these as missing implementation of an existing check, not a conflict between records or a behavior handed on. They are part of this change's required proof.

Keep every crate-root path and signature identical. In `project-view`, move `Status`, `status`, `journey_status`, `change_status`, `is_open`, `plain`, `answered_group`, `old_mark`, `old_since` and `read_at_mark` from `project_screen.rs` to `domain/reading_view.rs`; redirect `project_screen`, its three children and `scene` to that owner. This removes the parent-to-child-to-parent helper path while leaving reading policy in its existing SDD part (`crates/ka-desk-core/src/domain/project_screen.rs:L5-L17,L65-L166`; `crates/ka-desk-core/src/domain/project_screen/running.rs:L5-L7`; `crates/ka-desk-core/src/domain/scene.rs:L5-L8`). Remove the `OpenProject` import through the parent in `changed.rs`; reach its defining module directly (`crates/ka-desk-core/src/domain/project_screen/changed.rs:L6-L9`).

Also within `project-view`, move `rows`, `row`, `removal` and the field/open-now helpers from `screen.rs` and `screen/project.rs` into `screen/instance_rows.rs`; move `path_text` into `screen/display_path.rs`. `screen` and `screen/project` consume those sibling leaves, which consume session/setting/view types directly, never the composing parent or each other in a cycle. Keep their existing parameter/result shapes and output unchanged (`crates/ka-desk-core/src/domain/screen.rs:L147-L195,L224-L231`; `crates/ka-desk-core/src/domain/screen/project.rs:L4-L12,L65-L126`). This is presentation layout, not a new instance-selection rule.

For `journey-connection`, move the three tool-name constants into `journey_server/shapes.rs`, where parsing already uses them, and let the parent import them from there; the parser must no longer import its composing parent (`crates/ka-desk-app/src/adapters/journey_server.rs:L24-L30,L235-L255`; `crates/ka-desk-app/src/adapters/journey_server/shapes.rs:L57-L71`). For `local-environment`, move `Finished`, `Event`, `run_limited`, `group_of`, `end_group`, `join_worker`, `warn`, `read_kept`, `OUTPUT_KEPT` and `ADAPTER` into `login_environment/process.rs`; the parent and `developer_tools` consume that leaf. Retain the public login adapter, limits, marker constants and all existing external behavior (`crates/ka-desk-app/src/adapters/login_environment.rs:L1-L229`; `crates/ka-desk-app/src/adapters/login_environment/developer_tools.rs:L9-L35`). No adapter imports another adapter.

Keep the existing aggregate screen/project-screen and adapter integration assertions unchanged; their direct subjects remain at their old public surfaces. New leaf characterization tests exercise pure data or in-memory inputs with checked port mocks where needed; they start no real process. If an assertion directly names a moved primitive, move that assertion unchanged to its new mirror test file in the same landing, per `<CORE>/doctrine/engineering/testing_doctrine.md` § Layers 1–5, “A moved piece's tests move with it”. No packet departure or new topology is needed for these relocations.

QC-5's production dependency allowlist also excludes the scaffold's `thiserror` import (`products/ka-desk/docs/nfdr.md:L100-L108`; `crates/ka-desk-core/src/error.rs:L1-L9`). In C, retain the public empty `Error` enum and its error/display/debug trait contract using standard-library implementations, remove the core's `thiserror` dependency through Cargo, and move its inline harness assertion to `error/tests.rs`. Add compile-time trait-contract coverage there; introduce no error variant or message. This follows the narrower product constraint over the Rust packet's usual derive choice (`<CORE>/doctrine/engineering/languages/README.md` § Precedence). Test-only `mockall` remains behind the existing `testing` feature, as NFDR's layer-1 strategy requires; do not broaden production imports to admit it (`crates/ka-desk-core/Cargo.toml:L8-L19`; `products/ka-desk/docs/nfdr.md:L629`).

**Rust import graph repair** *(amended 2026-12-23)*. NFDR version 14 states the target: `ports` imports nothing of `domain`, a value a port's signature carries is declared in `ports` (QC-5), and no module cycle stands, a loop between a module and its own submodule included (QC-47). Measured at e6d5269b with crawk 0.7.1, both `[check]` keys on, no allow entry and no `-t`: 69 `CYCLE` rows in `ka-desk-core` and 4 in `ka-desk-app`. They are four loops. Loop 1 gives 67 of the core's rows, because one back edge joins every module between `domain` and `ports`; loop 2 gives the other 2; loops 3 and 4 give 2 each.

| Loop | The imports that close it | Decision |
|---|---|---|
| 1. `domain` ↔ `ports` | `ports/journey.rs:L6`, `ports/native.rs:L7` and `ports/settings.rs:L6` import from `domain`; `domain/failure.rs:L6` imports from its own parent `domain`; `ports/journey.rs:L7` imports from its own parent `ports` | Move the values the ports carry into `ports`, as the next table says. Files under `ports/` import each other by sibling module, never through `ports` itself. |
| 2. `domain::view` ↔ `domain::command` | `view.rs:L8` takes `Revision`; `command.rs:L7` takes `View` | `Revision` moves to `view.rs`, since it is a view's revision. `command` imports `view`; `view` imports nothing of `command`. |
| 3. `adapters::help` ↔ `help::recorded` | `help.rs:L12-L13` re-exports `RecordedHelp`; `recorded.rs:L9` takes `BrowserService` from the parent | `BrowserService` moves to the private leaf `help/browser.rs`. `help` and `recorded` both import the leaf; `help` re-exports it. |
| 4. `journey_server::fakes` ↔ `fakes::mcp` | `fakes.rs:L14` re-exports the scripted server; `mcp.rs:L8` takes `Action` and `Script` from the parent | `Action` and `Script` move to the private leaf `fakes/script.rs`. `fakes` and `mcp` both import the leaf; `fakes` re-exports them. |

Loop 1's moves. Names, fields, derives, serde attributes, doc text and bodies stay byte for byte:

| Item | From | To | Its imports afterwards |
|---|---|---|---|
| The whole file: `Generation`, `ReadingAt`, `Offers`, `LossCause`, `UnusableKind`, `Offered`, `Answer`, `Reading`, `OpenStation`, `SeedStation`, `SeedState`, `Journey`, `ChangeStatus`, `StepRun`, `ChangeStep`, `WalkKind`, `WalkCase`, `WalkStep`, `Walk`, `WalkStates` | `domain/readings.rs` | `ports/readings.rs` | none in the crate |
| `Failure`, its private helpers and its tests | `domain/failure.rs`, `domain/failure/tests.rs` | `ports/failure.rs`, `ports/failure/tests.rs` | `super::environment`, `super::native`, `super::readings`, `super::settings` |
| `Warning` | `domain/warning.rs` | `ports/warning.rs` | none in the crate |
| `Log`, with its `automock` attribute | `ports/native.rs` | `ports/log.rs` | `super::failure`, `super::warning` |
| `Setting`, `InstanceEntry`, `LastOpen` | `domain/setting.rs` | `ports/settings.rs`, beside `SettingsStore` | none in the crate |

`Log` needs its own file: `Failure` carries `NativeFailure`, so leaving `Log` in `native.rs` would make a new loop between `native` and `failure`. `instance_name` stays in `domain/setting.rs`, because no port carries it; correct that file's header comment to say what it now holds. `ports/journey.rs` imports `super::environment::SearchPath` and `super::readings`.

`domain.rs` drops the three moved module declarations and the re-exports of the 25 moved types; it re-exports `Revision` from `view`. `ports.rs` declares `failure`, `log`, `readings` and `warning`, and re-exports the moved types, `Log` and `MockLog` (the mock behind the same `cfg` as its siblings). `domain` does not re-export a `ports` type. `src/lib.rs` does not change, so every type keeps its `ka_desk_core::<Name>` path, which is the only path the app and its tests use. The 25 types' longer path changes from `ka_desk_core::domain::<Name>` to `ka_desk_core::ports::<Name>`; nothing in the workspace names it.

Import lines alone change in these files, each taking the moved types from `crate::ports` and `Revision` from `view`. Under `crates/ka-desk-core/src/domain/`: `connections.rs`, `desk.rs`, `desk/{environment,following,instances,opening,requests}.rs`, `project.rs`, `project_screen.rs`, `project_screen/{running,stands}.rs`, `reading_view.rs`, `scene.rs`, `screen.rs`, `screen/project.rs`, `session.rs`; and the tests `connections/tests.rs`, `desk/tests.rs`, `desk/tests/{change_marks,copying}.rs`, `desk/following/tests.rs`, `desk/opening/tests.rs`, `project/tests.rs`, `project_screen/tests.rs`, `project_screen/tests/walked_and_change_ages.rs`, `reading_view/tests.rs`, `scene/tests.rs`, `screen/tests.rs`, `screen/instance_rows/tests.rs`, `session/tests.rs`. Under `ports/`: `journey/tests.rs` and the moved `failure/tests.rs`. Only paths change in a test; no assertion does.

**The resulting order.** A module imports only from what stands before it; `domain/desk/following.rs` also reads `domain`'s own re-export, and nothing imports it back.

| Crate | Order, lowest first |
|---|---|
| `ka-desk-core`, `ports` | `environment`, `native`, `readings`, `settings`, `warning` → `failure`, `journey` → `log` → `ports` |
| `ka-desk-core`, `domain` | `words`, `setting`, `view::project`, `screen::display_path`, `session::opening` → `age`, `view` → `command`, `change_marks::snapshot` → `change_marks::{compare, place}` → `change_marks`, `connections`, `core_order`, `project`, `tools` → `reading_view`, `session` → `scene`, `screen::instance_rows`, `project_screen::{changed, running}` → `project_screen::stands` → `project_screen` → `screen::project` → `screen` → `desk` → `desk`'s children, `domain` → the crate root |
| `ka-desk-app`, the two repaired adapters | `help::browser` → `help::recorded` → `help`; `journey_server::{fakes::script, launcher, shapes}` → `transport` → `fakes::mcp` → `fakes` |

Proved on a disposable copy of e6d5269b with these moves applied: crawk exits 0 on both crates with no row; no edge runs from `ports` to `domain`; the 376 core unit tests, the 20 doc tests, the whole app suite and clippy with warnings denied pass with only import paths changed in tests. No product file was changed by this design.

**Changed surface and callers.** Keep the `BodyPanel.firstControl` property and its callable shape. Broaden its documentation from “control” to initial-focus target: a reading body may return a non-action reading node. Setup and project-list bodies keep their existing target behavior; renderer body replacement and the list's `focusProject` hook consume the new project-body result through the existing calls (`web/src/view/panel.ts:L3-L12`; `web/src/view/renderer.ts:L91-L95,L117-L122`). No exported signature changes are proposed; internal Rust caller changes are listed in the required-proof layout above, and the permitted imports remain those of NFDR § 1.2 (`products/ka-desk/docs/nfdr.md:L93-L156`).

**Opening contract.** For the received S-1 view, return the actual first top-level reading line under the supplied parts, in supplied order. Retain the line's native list semantics, textual content and programmatic-only focusability; do not make a button, add a positive tabindex, or choose by matching the published sentence. The existing line representation already has a stable element and `tabIndex = -1` (`web/src/view/project-view.ts:L32-L38`; CP-526–CP-528, `change_spec.md:L21-L23`). Preserve the whole-section fallback only for a body with no reading line; it is defensive handling outside the received S-1 form, not a new obligatory keyboard stop (`web/src/view/project-view.ts:L205-L210`; `change_spec.md:L95-L96`).

**Renderer lifetime.** Recognize a successful project opening from the supplied instance/project identity plus `open_serial`, rather than the arrival of any newer revision or a command acknowledgment. Update the DOM, dismiss any successfully completed list layer, uncover the body, then focus its leading target before any entrance starts. This must also work for a new project body, an identity change while the body screen stays the same, and reopening the same project from the list (CP-526/CP-531/CP-532, `change_spec.md:L21,L29-L30`; existing list success detection: `web/src/view/list-layer.ts:L89-L106`). An unchanged opening identity/serial never calls the opening-focus path, so ordinary updates retain the current node and scroll; use the existing item-replacement path when the focused item actually leaves (`web/src/view/project-view.ts:L85-L130`).

Keep entrance scheduling separate from the successful-opening focus token. Preserve the existing entrance policy for screen/project-identity changes; incrementing a same-project success serial restores focus without introducing a second same-screen entrance. An ordinary revision must not enter again (`web/src/view/renderer.ts:L26-L30,L136-L140`; CP-531, `change_spec.md:L29-L30`).

**Keyboard order by construction.** In project-view mode place the body’s reading controls before the banner’s controls in the document. Use static layout on the renderer root to keep the banner visually above the content and the list layer below the banner. Keep the banner a direct-root landmark, the underlying slots inert while the list covers them, and pause reachable. Apply this mode only on screen transitions; do not move the header node on a poll. Other screens retain their current document order. This realizes CP-528 without positive tabindex, a Tab trap, or a new shortcut (`change_spec.md:L23`; banner/layer contracts: `web/src/view/renderer.ts:L91-L103`; `web/src/view/list-layer.ts:L47-L84`).

**Focus presentation.** Share the existing ink/paper focus treatment with a reading line's `:focus`, not only `:focus-visible`, so pointer-initiated programmatic focus has the same complete ring. Keep its outline and separator outside the line box, within the panel's available padding and visible viewport; no new overflow clipping, opacity or transition belongs here. Retain the design's tokens and dimensions rather than choosing a new treatment (`web/src/style.css:L321-L326`; CP-527, `change_spec.md:L22`).

**Live content.** Keep the existing keyed lists, mark keys, core-supplied ages and status-message nodes. Connection status belongs only in the dedicated project status region, refusal in the field's status region; neither part lists nor counting marks become live regions. `createStatusMessage` already retains unchanged messages without rewriting their text, and these status regions already exist (`web/src/view/element.ts:L41-L57`; `web/src/view/project-view.ts:L170-L188`; `web/src/view/project-field.ts:L62-L65,L87-L108`). Prove event announcements and quiet repeated readings under T7/T8, rather than adding a second announcement channel or deriving connection meaning in TypeScript (CP-538/CP-539, `change_spec.md:L31-L32`).

## 3. Sub-jobs

### Sub-job A — `web/src/view/`, including its static stylesheet

**Scope:** Implement § 2's project opening target, renderer lifetime, document order and focus treatment, with the view/UI/browser tests named in § 5.

**Exposes:** The existing `BodyPanel.firstControl()` callable returns the project's leading non-action reading line after the body is updated; it remains a focusable DOM element, without a new action. The renderer exposes the same `draw(view)` API. The motion seam receives panels in supplied reading order after focus has landed, with content and focus still owned by the renderer (`web/src/view/panel.ts:L3-L12`; `web/src/view/renderer.ts:L125-L140`; `products/ka-desk/docs/SDD.md:L143-L154`).

**Depends on:** none; consume the existing bridge view, opening serial and injected motion API.

### Sub-job B — `web/src/motion/` integration proof

**Scope:** Amend the named motion UI test's opening expectations and retain its copy/rise/turn coverage; production motion remains as found (CP-529/CP-530 and Existing tests that change, `change_spec.md:L27-L28,L62-L65`).

**Exposes:** Proof that the panel holding A's reading target rises fully opaque, with visible focus, and that actual first input both ends entrance and performs its normal action. No new production interface.

**Depends on:** A's initial-target contract, consumed through the real renderer.

**Build sequence:** A exposes the target and document-order contract; B checks that contract through the unchanged motion seam. **Atomic-landing edge:** A + B — no green point between them: A invalidates the motion test's old initial-copy assertion, while B's leading-target assertion fails with the old selector (`web/tests/ui/motion.test.ts:L566-L605`; `web/src/view/project-view.ts:L205-L210`; `change_spec.md:L62`).

### Sub-job C — `crates/ka-desk-core`

**Scope:** Add the required core architecture test, private presentation relocations, scaffold-error dependency repair and loops 1 and 2 of *Rust import graph repair*, all named in § 2. Add the named leaf/trait characterization tests; keep aggregate behavior assertions unchanged.

**Exposes:** The same crate-root public items, signatures, part order, words, identities and mark ages. The architecture test enforces forbidden dependencies, the one-way edge from `domain` to `ports`, acyclicity and an explicit public-item inventory (NFDR version 14, QC-5 and QC-47).

**Depends on:** G's installed pinned architecture tool for the new test to pass; no dependency on A's focus representation.

### Sub-job D — `crates/ka-desk-app/src/adapters/journey_server`

**Scope:** Move the reading-tool constants into the parser's leaf module, and break loop 4 of *Rust import graph repair*, with no wire-format or public adapter change.

**Exposes:** The same `JourneyServers`/launcher API and tool names, with no shapes-to-parent back edge (`crates/ka-desk-app/src/adapters/journey_server.rs:L24-L30,L235-L255`; `crates/ka-desk-app/src/adapters/journey_server/shapes.rs:L57-L71`).

**Depends on:** none.

### Sub-job E — `crates/ka-desk-app/src/adapters/login_environment`

**Scope:** Move the bounded-process primitives to the named private leaf, preserving the public login adapter and all limits/failure outputs. Add pure leaf characterization; keep existing scripted-shell integration assertions unchanged.

**Exposes:** The same `LoginShell` API, with parent and developer-tools code depending on the process leaf instead of each other (`crates/ka-desk-app/src/adapters/login_environment.rs:L1-L229`; `crates/ka-desk-app/src/adapters/login_environment/developer_tools.rs:L9-L35`).

**Depends on:** none.

### Sub-job H — `crates/ka-desk-app/src/adapters/help` *(added 2026-12-23)*

**Scope:** Break loop 3 of *Rust import graph repair*.

**Exposes:** The same `help::BrowserService`, `Help`, `WorkspaceBrowser` and, behind `test-bridge`, `RecordedHelp`. `mod recorded;` stays directly under its feature attribute, which the app architecture test reads.

**Depends on:** none.

### Sub-job F — `crates/ka-desk-app/tests/architecture.rs`

**Scope:** Extend the existing architecture target with the app library's no-cycle check and complete public-item inventory, retaining every current structural assertion.

**Exposes:** QC-47 proof for the app crate folder, using `crawk -p <crate root> check -c <crate root>/crawk.toml`, one run for the library and the binary together, with a missing tool treated as failure (NFDR version 14, QC-47).

**Depends on:** D, E and H's acyclic private layout; G's installed tool.

### Sub-job G — project-card gate setup

**Scope:** Take `main`'s two install-bearing card fields, which install `crawk` 0.7.1 with Cargo's locked install, in place of this branch's. Preserve the web/Chromium setup and the card-owned whole-suite command as `main` holds them.

**Exposes:** `crawk` available before C and F's checks in each prescribed environment (NFDR version 14, QC-47). No test silently installs a tool.

**Depends on:** `main` brought into the branch.

**Combined sequence:** G establishes the verification prerequisite. C, D, E, H and the atomic A+B pair have no product-interface dependency on each other. F follows D+E+H+G. A–E are built at e6d5269b; what the amendment adds is loops 1–4, both `crawk.toml` files, both cycle clauses, the core's direction check and both inventories, and it lands as one repair. Then run the combined UI, architecture, whole-suite and real-core browser proof at the finished revision. The order derives from the contracts above; setup alone proves no product behavior.

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — opening target + styling | A native programmatically focusable reading line plus a `:focus` treatment avoids dependence on the browser's pointer/keyboard focus-visible heuristic. Keep replacement-focus selection separate from opening-target selection. |
| A — renderer lifetime + keyboard route | Separate the supplied successful-opening token from entrance scheduling. Realize the reading-before-header route with document order; preserve visual placement through static root layout. |
| A — marks + announcements | None; retain the supplied messages, identities and existing dedicated regions, with discriminating regression assertions. |
| B — motion integration proof | Observe the renderer opening before the first painted frame, then use real browser input. Focusing a later copy control is itself first input, so it cannot also prove a still-running entrance. |
| C — core architecture + private layout | Direct shared presentation primitives into sibling leaves; keep crate-root public paths stable. The architecture inventory must detect additions/removals, not bless the current tree on each run. |
| C — loops 1 and 2 | Move files with `git mv` so their history follows. Add the new checks before the moves and see them fail on the old layout, then move. |
| C — scaffold error | Preserve the uninhabited error type's standard trait contracts without a production derive dependency the NFDR excludes. |
| D — journey-parser leaf; loop 4 | None |
| H — loop 3 | None |
| E — bounded-process leaf | None |
| F — app architecture target | Run the NFDR's crawk command on the crate folder, as a child process; retain current assertions beside the new cycle/public-item clauses. |
| G — gate setup | Resolve the card's conflict to `main`'s lines when `main` comes in; the install runs before architecture proof, never from a test. |

The production motion seam needs no change: entrance already reads which panel holds focus before constructing its opacity frames, and its capture listeners finish entrance without preventing input (`web/src/motion/entrance.ts:L25-L63`). No write into another repository is proposed.

## 5. Test Additions

Every row is a required check to implement or retain, not a result of this design run. Use the NFDR's layer boundary and committed-fixture isolation (`products/ka-desk/docs/nfdr.md:L627-L672`). At layer 4 keep the real renderer, stylesheet and motion controller; hand in the existing checked `DeskBridge` mock through `createRenderer`. A typed `Motion` mock may record the active target at `enter` for the ordering assertion, but it does not replace the real-motion first-frame tests (`web/tests/ui/support/fixtures.ts:L62-L76`; `web/src/view/renderer.ts:L86`).

| Row / sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| T1 / A | `web/tests/ui/project-view.test.ts`; `renderer.test.ts` | 4 — UI | Checked bridge through renderer/surface; typed motion recorder only for call-order proof | E1/E7; CP-526/CP-527/CP-533. Open with several later path-copy buttons and assert the actual line, exact supplied text, non-action semantics and programmatic-only focusability. At `enter`, focus is already on that line. Pointer and keyboard openings both have the full immediate ring. Prove the new assertion fails against the old selector and passes with the repair. |
| T2 / A | `web/tests/ui/renderer.test.ts` | 4 — UI | Checked bridge through renderer | E2; CP-528. Real forward/reverse Tab visits all offered reading controls in supplied order, then header controls; cover no control in a part and no controls anywhere in the reading. No positive tabindex, scene stop or trap. Enter/Space activate real actions but send no command from the non-action reading line; do not suppress ordinary non-action key behavior. Include both a renderer on the body and one on a nested root. |
| T3 / B | `web/tests/ui/motion.test.ts`, with additional opening-operation cases in `renderer.test.ts` | 4 — UI | Checked bridge through renderer; real motion controller | E3/E7; CP-529/CP-533. Replace the named opening-copy expectation. Inspect the first frame and stagger with focus on the waiting panel, retaining all entrance geometry/timing values. A real immediate Tab both finishes entrance and reaches the next offered control; real activation then copies. Retain keydown/pointerdown/wheel/focus-change interruption and pointer-movement non-interruption. Keep copy/rise/turn/unobscured-ring proof. |
| T4 / A + B | `web/tests/ui/renderer.test.ts`; retained motion/reduced-motion/header tests | 4 — UI; existing motion-state tests remain layer 1 | Checked bridge; real motion; supplied reduced-motion view | E4; CP-530. Pause before opening and reduced motion before opening separately; assert same target/ring/route with no running effect. Enable reduced motion while focused, then turn pause off while reduced motion stays on. Pause responds by keyboard; focus remains usable. |
| T5 / A | `web/tests/ui/renderer.test.ts`; `project-view.test.ts` | 4 — UI | Checked bridge; supplied revisions | E5; CP-531. For the opening line and a later copy control separately, start at nonzero scroll, draw an unchanged poll, age change, loss and recovery; retain exact focus node and scroll, without entrance replay. Add a mark to the focused line. Remove the focused item with a successor, with only a predecessor, and with no remaining line; retain reachable replacement/part fallback instead of body focus. An update elsewhere never returns focus to the lead. |
| T6 / A | `web/tests/ui/list-layer.test.ts`; `renderer.test.ts` | 4 — UI | Checked bridge through renderer | E6; CP-532. Strengthen both named success cases to the exact leading line, retaining command/dismissal assertions. Include changed project identity with the same body screen, same-project success with incremented serial, and `done` acknowledgment before the successful view. Escape returns to the opener; refusal retains layer, typed value and field focus. Polling while the layer is open does not dismiss it or focus the covered project. |
| T7 / A | `web/tests/ui/project-field.test.ts`; `project-view.test.ts`; `renderer.test.ts` | 4 — UI | Checked bridge; supplied refusal/loss/recovery views | E13; CP-539. Observe live-region text mutations: a named-project refusal and instance-specific loss/recovery convey object and outcome, with no second announcement channel. Repeated identical status views, clock ticks and running-step progress do not change status content. Retain field focus on refusal and each surviving focus/scroll target on loss/recovery. |
| T8 / A | `web/tests/ui/change-marks.test.ts` | 4 — UI | Checked bridge; independent supplied mark keys/age strings | E12/E13; CP-538/CP-539. Show A then B, age both independently, update B again, poll unchanged and lose/recover. Preserve each item's node and focus. The renderer shows the supplied marks and ages under E12, including the loss and recovery readings. A newly marked focused line keeps focus; no clock or progress narration. Repeat with motion running, pause on and reduced motion on. The real age calculation is proved by T10, not a renderer fixture. |
| T9 / A | `web/tests/e2e/look-and-read.spec.ts` | 5 — End-to-End | Existing scripted servers/native services through test-build composition | E1–E4/E6–E8/E11. Extend the named S-1 spec with first-frame focus observation installed before opening, pointer/Enter opening, actual forward/reverse keys, immediate input, same/different project list success and visible full-ring checks under scene turn. Cover initial window, 320 CSS-pixel narrow reflow and 200% text without enlarging the window to pass. Use the built page and real core, never a fabricated view feed. |
| T10 / A | `web/tests/e2e/project.spec.ts` | 5 — End-to-End | Existing scripted servers and isolated test-build services | E5/E6/E12/E13. Extend real-core proof for focus/scroll during updates, loss/recovery and contextual announcements; keep refusal text/field focus. Drive separate item differences and subsequent polls to prove independent first-shown ages and persistent words under both stopping controls. Retain two-second changed-answer tests at tracker18's size and 28 seeds/79 trail stations. |
| T11 / retained | `web/tests/e2e/no-network.spec.ts`; existing setup/scene/frame/reflow tests | 5 — End-to-End; 4 — UI | Existing scripted build/services at layer 5; checked bridge at layer 4 | E11; CP-537. Run both font-host refusal and unanswered modes, drawing every delivered screen and exercising every offered control. Retain native-size, reflow, full focus geometry, scene exclusion and responsive recovery checks. No unrelated font/layout feature is added. |
| T12 / architecture | Retained `web/tests/architecture/{imports,surface-reach,cycles}.test.ts`; new core `tests/architecture.rs`; extended app `tests/architecture.rs` | 6 — Architecture | none — inspect the committed tree; use required pinned tools | E9; CP-535. Run all forbidden-edge, text-only rendering, ownership, no-framework/WebGL, cycle and public-item checks. Keep the web tests; add the missing core test and extend the app test with no-cycle/public-item checks. Run the exact NFDR crawk command on each crate folder, fail on any non-zero exit and on a missing tool, and compare the complete public surface against a committed inventory held in each test, never a self-generated expected list. |
| T13 / required gates | Card-owned suite plus the commands below | Respective layers + quality/security gates | NFDR isolation; native results remain separate | E8–E10; CP-534–CP-536. Collect nonempty required tests and record command outcomes separately from unavailable environment/setup and security findings. Run the complete card suite in the macOS guest; keep the native owner check unclaimed. |
| T14 / existing QA scenarios | `.behave/features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature`, `ka_desk_preserves_keyboard_reading_through_live_updates.feature`, `ka_desk_keeps_independent_mark_ages_while_reading.feature`, plus the whole committed scenario set | 7 — Specification | Existing scripted test build through NFDR's browser way in | E1–E13 across T1–T13 and QA's scenarios. Run the committed scenarios against the real core/page. No developer edit to QA's scenario folder is part of this design. |
| T15 / C + E | New `reading_view/tests.rs`, `screen/instance_rows/tests.rs`, `screen/display_path/tests.rs` and `login_environment/process/tests.rs` at their § 2 mirror paths | 1 — Unit | Constructed session/reading values; checked port mocks where called; in-memory byte readers for process-output primitives | Characterize each moved leaf without changing its input/output behavior. Keep the existing aggregate screen/project-screen assertions and scripted-shell integration suite. A real process is not a unit-test collaborator. |
| T16 / C–G | Core/app architecture targets; existing core unit suite and app adapter integration suite | 6 — Architecture; 1 — Unit; 2 — Integration | Committed sources for structure; existing checked core mocks and scripted adapter fixtures | E9/E10; CP-535/CP-536. Establish the missing core target collects; show cycle failures identify modules/edges, missing tool fails, and a public-item mismatch fails. Run the complete required checks after private relocation and setup, with all prior aggregate assertions unchanged. |
| T18 / C + F | Core and app `tests/architecture.rs`; both `crawk.toml` | 6 — Architecture | none | E9; CP-535. Each crate's cycle clause runs `crawk -p <crate root> check -c <crate root>/crawk.toml`, with neither `-t` nor `--include-tests`, and fails, printing crawk's output, on any non-zero exit and when crawk cannot start. A second clause points the same run at a configuration path that does not exist and requires a failure (crawk exits 2). A third reads the crate's `crawk.toml` and requires one `[check]` table with `deny-cycles = true` and `deny-parent-child-cycles = true` and nothing else, so an `[[check.allow-cycle]]` entry fails. These replace the two clauses that call the replaced tool; name it nowhere in either file, the core file's lint-expectation reason included. Red first: 69 rows and 4 rows on the old layout. |
| T19 / C | `crates/ka-desk-core/tests/architecture.rs` | 6 — Architecture | none | E9; CP-535; NFDR version 14, QC-5. `ports_import_nothing_of_domain` reads `src/ports.rs` and every file below `src/ports/`, tests included, skips comment lines, and names each offending file and line. A `crate::` path must continue with `ports`, which catches `crate::domain`, a type re-exported at the crate root, a root glob and a grouped root import. `super::domain`, any `super` path that climbs to the crate root, and `ka_desk_core::` in code also fail. Hand the detector one line of each forbidden form and one of each allowed form (`crate::ports::…`, `super::environment::…`), and assert each verdict. Red first: `ports/journey.rs`, `ports/native.rs`, `ports/settings.rs` and `ports/journey/tests.rs`. crawk alone passes a lone `ports` → `domain::words` edge; this check does not. |
| T20 / C + D + H | Both public-item lists | 6 — Architecture | none | E9; CP-535. The lists are keyed by file, so a move changes a line's file prefix. Edit the lists by hand from the two tables of *Rust import graph repair*, then run the comparison. Core, 380 lines to 381: the moved declarations change prefix, `domain.rs` and `ports.rs` re-exports change as § 2 says, and nothing is added or lost as an item. App, 111 to 113: `BrowserService`, `Action` and `Script` change prefix, and `help.rs` and `fakes.rs` each gain one re-export line. Any other difference is a defect in the move. |
| T17 / C | `crates/ka-desk-core/src/error/tests.rs` | 1 — Unit | none | Retain the moved harness assertion; compile-check that the public empty error type still implements its existing standard error/display/debug contracts, with no added variant or string. |

**Coverage walk.** E1 → T1/T9; E2 → T2/T9; E3 → T3/T9; E4 → T4/T9; E5 → T5/T10; E6 → T6/T9/T10; E7 → T1/T3; E8 → T9/T13/T14; E9 → T12/T13 and the design review below; E10 → T13/T14; E11 → T9/T11; E12 → T8/T10/T14; E13 → T7/T8/T10. These are the spec's full Example set (`change_spec.md:L46-L58`). Rule-implied empty/control-free paths are T2/T5; stale/refused/acknowledgment-only paths are T5–T7/T10; input modality, first-frame/stagger and motion-stop edges are T1/T3/T4/T9; mark identity/age/quiet-event edges are T7/T8/T10. No rule-implied path is handed on.

**Assertions retired or changed.** Retire only the named motion test's initial-copy assertion, re-proving opening focus in T1/T3/T9; its later copy/rise/turn clauses remain in T3. The old expectation of a running entrance after changing focus to the copy control must become an input-interruption check: that focus change now legitimately finishes entrance under CP-529. T3 separately proves the running entrance before input and the action after input (`web/tests/ui/motion.test.ts:L566-L605`; `change_spec.md:L27,L62-L65`). Strengthen, rather than remove, the list success assertion in T6 (`change_spec.md:L63-L65`). No other existing assertion is released.

**Commands and environment.** Carry CP-534's complete S-1 machine bar, CP-535's architecture/toolchain/security checks and CP-536's guest restriction into the plan; these are required outcomes, not checks executed by this architect (`change_spec.md:L37-L40`). From the product root, run:

- `cargo test -p ka-desk-core`
- `cargo test -p ka-desk-app`
- `cargo test -p ka-desk-core --test architecture`
- `cargo test -p ka-desk-app --test architecture`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `pnpm --dir web exec vitest run`
- `pnpm --dir web exec vitest run tests/architecture`
- `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`
- `pnpm --dir web exec playwright test`

Run the TypeScript gates from `web/`, in order: `pnpm exec oxfmt --check`, `pnpm exec oxlint --type-aware --deny-warnings`, `pnpm exec tsc --noEmit`; retain the Rust packet's format/locked-build gates as applicable. Security runs its diff secrets scan, `cargo audit` and `pnpm --dir web audit --audit-level critical` under NFDR QC-22/QC-23 (`change_spec.md:L38`; `products/ka-desk/docs/nfdr.md:L296-L315`; `<CORE>/doctrine/engineering/languages/rust/quality_gates.md` § The gates). The complete card-owned suite uses NFDR QC-49's macOS guest with the card's dependency command and pinned toolchains, including required architecture tools; an unavailable guest/dependency or refused setup is unproved, not an assertion failure or permission to fall back to the owner's Mac (`products/ka-desk/docs/nfdr.md:L509-L521`; `change_spec.md:L39`). Behave runs through its existing committed runner and test-only browser bridge, per NFDR § 9; native window/focus/clipboard/reduced-motion and real-server owner sign-off stay separate (`products/ka-desk/docs/nfdr.md:L640-L672`; `change_spec.md:L37-L39`).

## Testing the change from outside the code

Use the recorded **browser** way in, with the real Rust core behind the existing test-only bridge (`products/ka-desk/docs/nfdr.md:L674-L679`; ADR-0009 Decision). Open a named project with later copy controls, observe the first painted target and ring, traverse the actual controls, close/reopen the list, refuse a name, and change or interrupt the scripted server while retaining a focused target. The QA opening and retention scenarios already enter through this route (`.behave/features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:L1-L47`; `.behave/features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:L1-L35`). No extra production endpoint or test-only selector contract is needed.

## Records this change makes false

None — read `docs/adr/` and its index, `docs/nfdr.md`, `docs/fdr.md` and `docs/SDD.md` § 3; this delta implements their existing focus/content/motion separation and keyboard obligations rather than changing them (`products/ka-desk/docs/SDD.md:L117-L154`; `products/ka-desk/docs/nfdr.md:L68-L73,L113-L156,L196-L209`; `products/ka-desk/docs/fdr.md:L217-L225`; ADR-0004/0006/0007/0008 Decisions). The earlier waiting-item/resting-form hand-on remains the spec's own boundary (`change_spec.md:L95-L98`); no new deferred entry is written.

## Architect Review Notes

- **Amendment, 2026-12-23 — the close halt:** The unit halted `close-suite-red`: the Rust cycle check called a tool that was not installed and that also counts a type and its own methods as a loop. NFDR version 14 replaced it with crawk and stated QC-5's direction, so this design now decides how each standing loop is broken (§ 2 *Rust import graph repair*). `change_spec.md` CP-535 and `tl_instruction.md` Tasks 1, 5 and 8 still name `cargo-modules`; where they do, NFDR version 14 and this design govern, and the obligation they carry, a passing QC-47 check, is unchanged.
- **Amendment — values move, the port stays:** For `Log` and `Failure`, and for the settings store and `Setting`, QC-5 allows either side to move: the value into `ports`, or the abstraction into `domain`. The values move, because each names only `ports` values or the standard library, and moving the abstraction would take a port out of the layer ADR-0008 lists it in.
- **Amendment — no compatibility re-export:** `domain` does not re-export the 25 moved types. Nothing names the longer path, and the re-export would let a file under `ports/` reach a `ports` type through `domain`, the edge QC-5 forbids.
- **Amendment — no record goes false:** ADR-0008's superseded reason is already recorded in NFDR version 14 (RN-38), and RN-31's list of standing loops names the state on 2026-12-23. No live record names the moved files as their home.

- **(b) Opening by supplied structure:** Choose the leading top-level line from the view's given order, rather than searching for a sentence or a copy control. This realizes CP-526 explicitly while leaving state and priority in the core (`change_spec.md:L21`; `products/ka-desk/docs/nfdr.md:L68-L73`). Retain the existing no-line section fallback without inventing future waiting/resting forms (`web/src/view/project-view.ts:L205-L210`; `change_spec.md:L95-L96`).
- **(b) Pointer-visible focus:** Use the reading line's `:focus` treatment to make CP-527 hold regardless of `:focus-visible` heuristics. The current stylesheet supplies that treatment only under `:focus-visible`, so merely changing the selector would leave the pointer-opening requirement dependent on browser modality (`web/src/style.css:L321-L326`; `change_spec.md:L22`).
- **(b) Header traversal:** Put reading controls before banner controls in document order while retaining visual banner placement. This implements CP-528 deliberately instead of relying on the browser to wrap past the end of the document; the current root appends the header before the body (`web/src/view/renderer.ts:L103`; `change_spec.md:L23`). Keep non-project screens' ordering unchanged.
- **(b) Success versus refresh:** Use identity plus successful-opening serial for focus, while keeping entrance scheduling distinct. The list already distinguishes same-project success with that serial; ordinary revisions are insufficient evidence of an opening (`web/src/view/list-layer.ts:L89-L106`; `web/src/bridge/port.ts:L165-L178`; `change_spec.md:L29-L30`). This conservative choice retains the existing no-entrance-on-same-screen behavior rather than adding an effect the request does not require (`web/src/view/renderer.ts:L136-L140`).
- **Text verdict:** `Publishes text: no` means no new or changed product words. Retain the qualified leading text, refusal template and connection templates verbatim from the core; accessible target semantics and status-event coverage add no copy (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs:L185-L187,L201,L287-L289`; CP-527/CP-539, `change_spec.md:L22,L32`).
- **(b) Required proof is implementation too:** The first draft assumed both Rust architecture targets existed. The directory check disproved that for the core, and the app test's source had no cycle/public-item clauses. C–G supply CP-535/QC-47's existing checks plus the private relocations needed by their dependency rule; they add no waiting/action feature. Keep the request's adjacent-work boundary without using it to waive the named required proof (`change_spec.md:L38,L97`). The first draft's edges were source findings; the amendment's are crawk's own output.
- **(e) Shared error support:** The SDD parts table assigns application responsibilities but names no owner for the generic scaffold error type. Keep that support at its current crate-level `error.rs` boundary; only remove its disallowed derive dependency while preserving the type's public contract. This creates no new application part or policy (`products/ka-desk/docs/SDD.md:L117-L139`; `crates/ka-desk-core/src/error.rs:L1-L9`; `products/ka-desk/docs/nfdr.md:L100-L108`).
- **NFDR delegated reviews:** QC-2 passes for this blueprint: selection follows supplied order, and neither waiting truth, availability nor event wording is derived in TypeScript. QC-24 requires no dependency decision because none is proposed. QC-14 and QC-42 pass for the adapter layout repair: no server schema, start contract, core-finding fact or port changes; tool-name constants only change their private owner. QC-15 is not triggered because the settings store is unchanged. QC-25/QC-31 are not triggered: no entry point, setting field or view field is added (`products/ka-desk/docs/nfdr.md:L68-L73,L218-L241,L317-L334,L409-L413`).
- **Cold read:** Walked all eleven changing-mode checks against this blueprint: source/caller coverage, target contract, atomic edge, E1–E13 plus rule edges, explicit ordering/focus construction, recorded interpretations, records zero form, both header verdicts, no foreign-repository writes and packet-compatible placement. The architecture tests are retained, all named TypeScript files have budgets, and production animation remains in its owner (development-design `prompts/design.md` § Step 7; `products/ka-desk/docs/nfdr.md:L113-L156,L196-L209`). This is design review only; the product suite and native acceptance remain to be executed.
