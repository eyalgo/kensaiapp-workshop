# Tech Lead instruction — start-keyboard-reading-on-the-leading-line

**Category:** bug
**Behaviour:** changing
**Language resolution:** Rust — step 1, project card Languages — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, project card Languages — `<CORE>/doctrine/engineering/languages/typescript/README.md`; all seven routed concern files of each packet read.
**Product root:** products/ka-desk — every product path below is relative to it; paths explicitly marked instance-relative start at the change worktree.
**Scope:** Implement the received S-1 project's keyboard-opening operation, with its live-reading regressions and required architecture proof, per `change_spec.md` CP-526–CP-539 and `change_design.md` §§ 2–5.

## Project layout

Only added or modified files are listed, per `change_design.md` § 2. Create the new module/test directories shown below; no crate, package, port or application part is added.

```text
products/ka-desk/
  Cargo.lock                                             ← modified only by Cargo if needed
  crates/ka-desk-core/
    Cargo.toml                                           ← modified
    src/error.rs                                         ← modified
    src/error/tests.rs                                   ← new
    src/domain.rs                                        ← modified
    src/domain/project_screen.rs                         ← modified
    src/domain/project_screen/{running,stands,changed}.rs ← modified
    src/domain/reading_view.rs                           ← new
    src/domain/reading_view/tests.rs                      ← new
    src/domain/scene.rs                                  ← modified
    src/domain/screen.rs                                 ← modified
    src/domain/screen/project.rs                         ← modified
    src/domain/screen/instance_rows.rs                   ← new
    src/domain/screen/instance_rows/tests.rs             ← new
    src/domain/screen/display_path.rs                    ← new
    src/domain/screen/display_path/tests.rs              ← new
    tests/architecture.rs                                ← new
  crates/ka-desk-app/
    src/adapters/journey_server.rs                       ← modified
    src/adapters/journey_server/shapes.rs                ← modified
    src/adapters/login_environment.rs                    ← modified
    src/adapters/login_environment/developer_tools.rs    ← modified
    src/adapters/login_environment/process.rs            ← new
    src/adapters/login_environment/process/tests.rs      ← new
    tests/architecture.rs                                ← modified
  web/
    src/view/{project-view,renderer,panel}.ts             ← modified
    src/style.css                                        ← modified
    tests/ui/{project-view,renderer,list-layer}.test.ts   ← modified
    tests/ui/{project-field,change-marks,motion}.test.ts   ← modified
    tests/architecture/imports.test.ts                   ← modified, coverage gap below
    tests/e2e/{look-and-read,project}.spec.ts              ← modified
system/projects/ka-desk/project.md                       ← modified, instance-relative
```

Placement follows the parts table in `docs/SDD.md:L114-L154`: presentation policy stays in core `project-view`; parser layout stays in `journey-connection`; bounded process work stays in `local-environment`; DOM lifetime, focus, document order and static styling stay in `view-renderer`; effect algorithms stay in `motion-controller`. `docs/nfdr.md:L93-L156` supplies the imports: core uses its own types and permitted pure dependencies; adapters use core ports and their own internals, never another adapter or entrypoint; view uses its own modules, motion, bridge types and logger; motion uses its own modules and logger; bridge reaches neither view nor motion; logger imports no product module. The private leaves preserve these edges and public paths.

Rust/TypeScript production files finish within 400 physical lines; test files within 800, per each packet's `conventions.md` § File and function budget. CSS, TOML and Markdown have no registered-language budget. Intake `wc -l` gave 211/143/12 for project-view/renderer/panel, 199/274/339/272/517/725 for the six UI files above, 187/103 for the two browser files, and at most 326 for the named existing Rust files. No intake shrink is needed. Keep extra opening-operation cases out of the 725-line motion file; its scope is the existing expectation repair, as the design requires.

**Execution context.** The card's execution type is headless; its whole test command combines both Rust crates, workspace Clippy, Vitest and Playwright (`system/projects/ka-desk/project.md:L8-L15`, instance-relative). The read-only `gate_suite.py unit-tier --worktree <change-worktree> --project ka-desk` call exited 1: `gate_suite: project ka-desk names no unit-tier command on its card.` Each task below therefore has a narrowed gate; none is the whole card command. Planning checked the existing replacement-focus test from `web/` with `pnpm exec vitest run tests/ui/project-view.test.ts -t a_newer_view_moves_no_focus_and_a_focused_line_that_goes_hands_focus_to_its_replacement --reporter=verbose`: exit 0, 1 passed, 9 skipped. Skipped tests establish no result. This was a Browser Mode baseline check, not the new opening assertion or native acceptance.

**Change-wide proof, outside the per-task gates.** CP-534–CP-537 and design § 5 T11–T14/T16 require the complete card suite at the finished revision in the macOS guest of NFDR QC-49, with the card's dependencies and committed toolchains. Missing guest, failed installation or refused setup leaves that proof unestablished; it authorizes no fallback to the owner's Mac. The required command outcomes include, from this product root:

- `cargo test -p ka-desk-core`
- `cargo test -p ka-desk-app`
- `cargo test -p ka-desk-core --test architecture`
- `cargo test -p ka-desk-app --test architecture`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `pnpm --dir web exec vitest run`
- `pnpm --dir web exec vitest run tests/architecture`
- `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`
- `pnpm --dir web exec playwright test`

Each required file must exist, collect at least one test and pass; absent, empty or skipped required checks are unproved. Rust quality checks include `cargo fmt --all --check`, then `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `cargo check --workspace --all-targets --locked`. From `web/`, the TypeScript checks are `pnpm exec oxfmt --check`, `pnpm exec oxlint --type-aware --deny-warnings`, then `pnpm exec tsc --noEmit`, in that order. Security evidence includes the change-diff secrets scan, `cargo audit` and `pnpm --dir web audit --audit-level critical`, judged under NFDR QC-22/QC-23 rather than a new exception policy. These are required outcomes, not results of this planning run (`change_spec.md:L37-L41`; both packets' `quality_gates.md` § The gates).

The specification layer remains the committed `.behave/` browser scenarios, including `ka_desk_starts_keyboard_reading_on_the_leading_line.feature`, `ka_desk_preserves_keyboard_reading_through_live_updates.feature` and `ka_desk_keeps_independent_mark_ages_while_reading.feature`. Their existing runner is `uv run --locked behave` from `.behave/` (`.behave/README.md:L10-L23`); no task edits that folder. Browser proof uses ADR-0009's built page, real core and scripted services. Real Mac window/focus/clipboard/reduced-motion behavior and the real-server visual/timing sign-off remain separate owner checks; no automatic result supplies them (`docs/nfdr.md:L639-L672`; `docs/SDD.md` § 6 S-1).

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {
    "finding": "readable",
    "runners": [
      {"platform": "linux", "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml", "anchor": "runs-on: ubuntu-24.04"}}
    ]
  },
  "decisions": {
    "override": {
      "environment": "macos-guest",
      "source": {"file": "products/ka-desk/docs/nfdr.md", "anchor": "runs in the macOS guest — `environment: macos-guest`."}
    },
    "amd64": null
  },
  "candidates": [
    {
      "language": "rust",
      "image": "docker.io/library/rust",
      "image_source": {"root": "core", "file": "doctrine/engineering/languages/rust/environment.md", "anchor": "`docker.io/library/rust`, at the toolchain `rust-toolchain.toml` names, by the command"}
    },
    {
      "language": "typescript",
      "image": "docker.io/library/node",
      "tag": "26.10.0",
      "image_source": {"root": "core", "file": "doctrine/engineering/languages/typescript/environment.md", "anchor": "`docker.io/library/node`, tagged with CI's Node version, by the command"},
      "tag_source": {"file": "products/ka-desk/.github/workflows/code-quality.yml", "anchor": "curl -fsSL https://nodejs.org/dist/v26.10.0/node-v26.10.0-linux-x64.tar.xz -o .quality-tools/downloads/node.tar.xz"}
    }
  ],
  "guest": null
}
```

## TL Review Notes

- **Task split and lanes:** C contains private presentation relocation, an error dependency repair and architecture enforcement; Tasks 2–5 separate those responsibilities. D stays a green relocation (Task 6). E's relocation plus pure characterization is Task 7. A+B stay together in Task 10 because design § 3 states their atomic-landing edge; built-page proof is Task 11, using Task 10's result rather than another production responsibility.
- **Existing behavior is not a fabricated red:** Tasks 2, 3 and 7 characterize relocated logic already present at `crates/ka-desk-core/src/domain/project_screen.rs:L65-L166`, `crates/ka-desk-core/src/domain/screen.rs:L147-L231`, `crates/ka-desk-core/src/domain/screen/project.rs:L65-L126` and `crates/ka-desk-app/src/adapters/login_environment.rs:L97-L229`; they use the already-green marker. Their aggregate tests stay at their existing subjects. Tasks 5 and 8 add cycle/inventory coverage after the preceding layout repairs; their reason names that prerequisite. Task 11 asserts the opening contract Task 10 supplies. No task is moved to manufacture a red.
- **A real red for the error repair:** Task 4 adds the strict core dependency assertion to the required core architecture target as well as retaining trait tests. The baseline manifest includes `thiserror` (`crates/ka-desk-core/Cargo.toml:L8-L11`), contrary to NFDR QC-5's production allowlist. That assertion gives the dependency repair a discriminating red; the trait checks alone would already be green under the existing derive (`crates/ka-desk-core/src/error.rs:L1-L9`). The NFDR's narrower constraint overrides the Rust packet's normal `thiserror` choice.
- **Required-check gap:** Design T12 says retained web checks cover QC-48, but `web/tests/architecture/imports.test.ts:L27-L98` never checks the logger's own imports; the production logger currently imports nothing (`web/src/logger.ts:L1-L31`). Task 9 adds that assertion in the existing, design-named architecture file. This is coverage of CP-535/NFDR QC-48, not a new product module or a change to the graph.
- **Hints adapted to the lane:** The design's C/G/F hints concern private relocation, standard trait preservation, a pinned tool and static inventories. Their approach is in each task's deliverable; Tasks 1/2/3/5/8 keep their exact non-TDD markers without a hint block. Task 4 and the atomic focus task carry the applicable hints. D/E have no added hint. This avoids turning a configuration check or existing behavior into invented failing tests.
- **Precision added:** Task 10 explicitly tests the first part having no lines before a later part's leading line, the all-lines-empty section fallback, an unchanged poll while the list covers the project, and the absence of a command acknowledgment as opening evidence. These distinguish supplied order and opening identity from selector coincidence, without adding waiting/resting forms (design § 2 Opening contract/Renderer lifetime; CP-526/CP-531/CP-532).
- **Environment evidence:** The tracked product CI inventory found only `.github/workflows/code-quality.yml`; it has one Linux runner, no referenced reusable workflow or matrix, and installs Node 26.10.0. The Rust file says `channel = "stable"`, so the Rust candidate has no invented numeric tag. The worktree's sourced override is QC-49; `guest` stays null. The read-only gate check of this JSON, with a fresh path contract, tracked-file list and main decision record, exited 0: `resolves — macos-guest: the product's gates run in the macOS guest`. It established resolution only, not readiness or a suite result (`.github/workflows/code-quality.yml:L1-L48`; `rust-toolchain.toml:L1-L3`; `docs/nfdr.md:L509-L521`).
- **Scope and records:** The records' focus/content/motion requirements can hold together with this design; no new records defect was found. The design's “Records this change makes false” has its zero form. The spec's existing waiting/resting hand-on stays as recorded in `deferred_decisions.md`; no task implements that missing form (`change_spec.md:L95-L98`). There is no correction outside these tasks to carry.

### Task 1: Pin the architecture tool (`system/projects/ka-desk/project.md`, instance-relative)

**Dependencies:** None

**What to build:** Supply G's verification prerequisite through both install-bearing card fields. Select and verify one exact `cargo-modules` release compatible with the committed Rust toolchain, and use that same version with Cargo's locked install in Setup and Dependencies. Preserve the existing web install, Chromium install, product binding and whole-suite command. No test installs a tool (design § 3 G; NFDR QC-47).

#### Deliverables verified by review

- The card's Setup and Dependencies commands install the same exact compatible release before architecture proof, using locked installation; the compatibility evidence names the selected release and actual toolchain.
- `git diff -- system/projects/ka-desk/project.md`, run at the instance worktree root, shows only the install-field change; existing dependency steps and the test command are retained.

#### Implement

Verified by review — no test.

#### Verification gate

From the product root, `cargo modules --version` reports the pinned version after the authorized setup. Review the card diff above and the installation/compatibility output. Pass: both fields agree, the tool is callable, and all review criteria hold. Installation refusal/failure is setup evidence, not a test assertion result.

### Task 2: Relocate held-reading presentation (`crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/project_screen/running.rs`, `crates/ka-desk-core/src/domain/project_screen/stands.rs`, `crates/ka-desk-core/src/domain/project_screen/changed.rs`, `crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/src/domain/reading_view.rs`, `crates/ka-desk-core/src/domain/reading_view/tests.rs`)

**Dependencies:** None

**What to build:** Move `Status`, `status`, `journey_status`, `change_status`, `is_open`, `plain`, `answered_group`, `old_mark`, `old_since` and `read_at_mark` into the private `reading_view` leaf. Redirect all named consumers to it; `changed.rs` reaches `OpenProject` at its defining module. Keep aggregate project-screen/scene contracts and crate-root public paths unchanged. Move any existing assertion directly testing a moved primitive unchanged into its new mirror test file; aggregate assertions stay with their aggregate subject (design § 2 Required Rust proof).

#### Behaviours to verify

- `held_reading_presentation_keeps_each_availability_case` — layer 1 Unit; fakes: none, constructed held readings/offers — preserve held/unread/unusable/not-offered/lost results, including the returning-journey exclusion.
- `presentation_primitives_preserve_order_identity_and_old_time` — layer 1 Unit; fakes: none, supplied values and Moments — preserve open-station matching, plain-line shape, answered-key order and old/read-at text without reading a clock.
- Retain the existing `domain::project_screen::tests` and `domain::scene::tests` assertions; they verify the same public presentation after the move.

#### Implement

Tests cannot go red.

Reason: This is existing pure logic relocated without a behavior change; the original functions are in `crates/ka-desk-core/src/domain/project_screen.rs:L65-L166`. New leaf tests characterize that existing contract, not a new output.

#### Verification gate

From the product root run `cargo test --locked -p ka-desk-core --lib domain::reading_view::tests`, `cargo test --locked -p ka-desk-core --lib domain::project_screen::tests` and `cargo test --locked -p ka-desk-core --lib domain::scene::tests`. Pass: nonempty relevant collections, every case passes, aggregate assertions unchanged, and no new public item or parent back edge.

### Task 3: Relocate instance-row presentation (`crates/ka-desk-core/src/domain/screen.rs`, `crates/ka-desk-core/src/domain/screen/project.rs`, `crates/ka-desk-core/src/domain/screen/instance_rows.rs`, `crates/ka-desk-core/src/domain/screen/instance_rows/tests.rs`, `crates/ka-desk-core/src/domain/screen/display_path.rs`, `crates/ka-desk-core/src/domain/screen/display_path/tests.rs`)

**Dependencies:** None

**What to build:** Put `rows`, `row`, `removal`, `field_of`, `open_now_of` and their field helpers in `instance_rows`; put `path_text` in `display_path`. The screen composer and its project child consume these leaves without a dependency back to the composer. Retain all parameter/result contracts, supplied words and row order. The existing aggregate `screen/tests.rs` stays unchanged; any direct primitive test moves to its mirror (design § 2 Required Rust proof).

#### Behaviours to verify

- `instance_rows_preserve_missing_core_and_field_cases` — layer 1 Unit; fakes: none, constructed Sessions/connections — preserve single/several-instance names, order, removal text, missing/core distinctions and field availability.
- `project_field_and_open_now_remain_bound_to_their_instance` — layer 1 Unit; fakes: none, supplied session state — preserve refusal/reading/withdrawn/unusable text, typed-name association and the open project's instance-only open-now line.
- `display_path_keeps_the_existing_lossy_text_conversion` — layer 1 Unit; fakes: none, constructed paths — preserve ordinary and non-UTF-8 conversion without filesystem access.

#### Implement

Tests cannot go red.

Reason: The subjects already exist in `crates/ka-desk-core/src/domain/screen.rs:L147-L231` and `crates/ka-desk-core/src/domain/screen/project.rs:L65-L126`; this task pins those same outputs at their new private owners.

#### Verification gate

From the product root run `cargo test --locked -p ka-desk-core --lib domain::screen::tests`, `cargo test --locked -p ka-desk-core --lib domain::screen::instance_rows::tests` and `cargo test --locked -p ka-desk-core --lib domain::screen::display_path::tests`. Pass: each relevant collection is nonempty and green, aggregate assertions stay unchanged, and the leaves import their defining types rather than the composing parent.

### Task 4: Repair the core error dependency (`crates/ka-desk-core/src/error.rs`, `crates/ka-desk-core/src/error/tests.rs`, `crates/ka-desk-core/Cargo.toml`, `Cargo.lock` if Cargo changes it, `crates/ka-desk-core/tests/architecture.rs`)

**Dependencies:** None

**What to build:** Enforce QC-5's production dependency allowlist in the new core architecture target and remove the disallowed scaffold dependency through Cargo. Preserve the public, uninhabited `Error` enum and its standard error/display/debug contracts without a new variant or message. Move the inline harness assertion unchanged to `error/tests.rs`, adding trait-contract coverage there. The optional checked-mock dependency remains confined to the existing test feature (design § 2 C/scaffold error; NFDR QC-5 and § 9).

#### Behaviours to verify

- `core_production_dependencies_follow_qc5` — layer 6 Architecture; fakes: none, committed manifest/source — permit only the product's authorized production dependency set and keep optional test mocks behind their non-default feature; the baseline `thiserror` entry must fail this assertion.
- `the_error_type_keeps_its_standard_trait_contracts` — layer 1 Unit; fakes: none — compile-check the empty enum's `std::error::Error`, `Display` and `Debug` contracts without manufacturing an inhabitant.
- Retain `the_harness_runs_and_can_reach_the_error_type` unchanged at its mirror path.

#### Implement

Infer from failing tests.

# Hint:
Preserve the uninhabited error type's standard trait contracts without a production derive dependency the NFDR excludes.

#### Verification gate

From the product root run `cargo test --locked -p ka-desk-core --test architecture core_production_dependencies_follow_qc5` and `cargo test --locked -p ka-desk-core --lib error::tests`. Pass: the architecture assertion discriminates the removed dependency, the trait checks compile and pass, and Cargo's manifest/lock changes introduce no replacement production dependency.

### Task 5: Complete the core architecture target (`crates/ka-desk-core/tests/architecture.rs`)

**Dependencies:** Tasks 1, 2, 3, 4 — installed tool, repaired private presentation graph and the architecture target created by Task 4.

**What to build:** Complete the required core architecture check: retain the forbidden-dependency assertion, invoke `cargo modules dependencies --lib --acyclic -p ka-desk-core` from the product workspace, and compare the complete public surface reachable through `pub` paths with an explicit inventory held in this test. Missing tool, incomplete enumeration and nonzero tool exit fail; the observed tree must never generate its own expected inventory (design C/T12/T16; NFDR QC-47).

#### Behaviours to verify

- `core_modules_form_no_import_cycle` — layer 6 Architecture; fakes: none, real prescribed tool over committed production modules — report each cycle's modules/edges; do not skip when the tool is absent or filter away the crate root.
- `core_public_items_match_the_committed_inventory` — layer 6 Architecture; fakes: none, committed sources/tool output — include every publicly reachable item, including re-exports and public members; both an addition and a removal mismatch the held inventory.
- Preserve Task 4's QC-5 assertion. Check the detector's negative outcomes with isolated temporary source/command fixtures or a disposable product copy; never change the real checkout merely to make this passing subject red.

#### Implement

Tests cannot go red.

Reason: Tasks 2–4 supply the compliant graph/dependency layout before these regression assertions. This task adds its guard and fixed inventory over that repaired subject, rather than another product behavior; its baseline cycle edges and prescribed repairs are design § 2 C.

#### Verification gate

From the product root run `cargo test --locked -p ka-desk-core --test architecture`. Pass: nonempty target, all three required architecture clauses green, negative tool/inventory/cycle cases reject, no public API changed to satisfy the inventory, and missing-tool output is a failure rather than a skip.

### Task 6: Relocate reading-tool constants (`crates/ka-desk-app/src/adapters/journey_server.rs`, `crates/ka-desk-app/src/adapters/journey_server/shapes.rs`)

**Dependencies:** None

**What to move:** Move `JOURNEY`, `CHANGE_STEP` and `WALK_STATES` into the parser leaf, which consumes them directly; the composing parent imports them there. Retain visibility outside the adapter, tool bytes, schemas and launcher/adapter API. No new parser behavior is requested (design D).

#### Invariant gate

- Existing tests green before and after: `cargo test --locked -p ka-desk-app --test journey_server` and `cargo test --locked -p ka-desk-app --test journey_withdrawal`, from the product root.
- Public surface and wire behavior identical; `shapes` no longer imports constants from its parent.
- Existing assertions remain unchanged. A new existing-test failure is surfaced, not hidden by changing its expectation.

#### Implement

Restructure per the design's private layout; move any direct tests of moved constants to their owning mirror if present, with assertions unchanged. No new tests — TDD under green

#### Verification gate

Run the two narrowed commands in the invariant gate from the product root. Pass: both collect and pass with existing assertions intact; reading tools retain their exact names and no parent back edge remains.

### Task 7: Relocate bounded process support (`crates/ka-desk-app/src/adapters/login_environment.rs`, `crates/ka-desk-app/src/adapters/login_environment/developer_tools.rs`, `crates/ka-desk-app/src/adapters/login_environment/process.rs`, `crates/ka-desk-app/src/adapters/login_environment/process/tests.rs`)

**Dependencies:** None

**What to build:** Move `Finished`, `Event`, `run_limited`, `group_of`, `end_group`, `join_worker`, `warn`, `read_kept`, `OUTPUT_KEPT` and `ADAPTER` into the private process leaf. Both consumers import that owner; the leaf never reaches back to either. Keep `LoginShell`, its limits, marker constants, output/failure mapping and warnings unchanged (design E).

#### Behaviours to verify

- `kept_output_preserves_the_bound_and_drains_the_stream` — layer 1 Unit; fakes: supplied in-memory byte reader — keep exactly the existing prefix limit, drain excess, and handle empty/end-of-stream inputs.
- `kept_output_preserves_interrupted_and_failed_reads` — layer 1 Unit; fakes: in-memory reader with supplied read outcomes — retry interruption and retain the same prefix on other read errors, with no process, filesystem or clock.
- Existing `tests/login_environment.rs` scripted-shell assertions remain unchanged at layer 2 Integration. Its committed fake shell/xcode-select and supplied Log collaborator retain start failure, nonzero exit, missing markers, timeout/group cleanup, PATH-only extraction and warning coverage.

#### Implement

Tests cannot go red.

Reason: The process-output primitive and process boundary already implement these contracts at `crates/ka-desk-app/src/adapters/login_environment.rs:L97-L229`; this task relocates them and adds pure characterization, not a changed result.

#### Verification gate

From the product root run `cargo test --locked -p ka-desk-app --lib adapters::login_environment::process::tests` and `cargo test --locked -p ka-desk-app --test login_environment`. Pass: both collections are nonempty and green, no unit test starts a process, and the public adapter and integration assertions are unchanged.

### Task 8: Complete app architecture proof (`crates/ka-desk-app/tests/architecture.rs`)

**Dependencies:** Tasks 1, 6, 7 — installed tool and acyclic adapter leaves.

**What to build:** Extend the existing architecture target with `cargo modules dependencies --lib --acyclic -p ka-desk-app`, run from the product workspace, and a complete explicit public-item inventory. Retain every existing forbidden-edge/access/feature assertion. The binary remains outside this library check only under QC-47's existing single-module exemption (design F/T12/T16; NFDR QC-47).

#### Behaviours to verify

- `app_library_modules_form_no_import_cycle` — layer 6 Architecture; fakes: none, required installed tool and committed source — a missing tool or cycle fails with diagnostic context, not a skip.
- `app_library_public_items_match_the_committed_inventory` — layer 6 Architecture; fakes: none, source/tool enumeration — explicit inventory detects added/removed public items, rather than asserting against a fresh copy of the observed list.
- Existing import/access assertions remain required, including process/filesystem/env/clock/reduced-motion ownership, test-feature confinement and adapter isolation. Negative detector checks use isolated temporary fixtures or a disposable copy.

#### Implement

Tests cannot go red.

Reason: Tasks 6 and 7 remove the design-named private back edges before this check; the existing architecture assertions and public surface are retained (`crates/ka-desk-app/tests/architecture.rs:L1-L326`; design § 2 D–F).

#### Verification gate

From the product root run `cargo test --locked -p ka-desk-app --test architecture`. Pass: existing plus cycle/public-item clauses collect and pass, negative detector cases reject, and no public item or exception is changed merely to bless the tree.

### Task 9: Cover logger isolation (`web/tests/architecture/imports.test.ts`)

**Dependencies:** None

**What to build:** Add the missing QC-48 assertion to the existing graph test: the logger imports no product file, including future files under `src/`. Retain all existing graph assertions and the retained cycles/surface-reach targets (CP-535; NFDR QC-48).

#### Behaviours to verify

- `logger_imports_no_product_module` — layer 6 Architecture; fakes: none, existing committed source inventory/import parser — detect every product import by the logger without an open-ended allowlist; report the importing edge.
- Existing web import, cycle/public-item, animation/console ownership, framework/WebGL and text-only-rendering checks still pass.

#### Implement

Tests cannot go red.

Reason: The logger already imports nothing (`web/src/logger.ts:L1-L31`); this supplies missing enforcement of an existing satisfied constraint.

#### Verification gate

From the product root run `pnpm --dir web exec vitest run tests/architecture`. Pass: each required architecture file collects, the new logger clause and every retained clause pass, and none is weakened.

### Task 10: Open the leading reading line with usable motion (`web/src/view/project-view.ts`, `web/src/view/renderer.ts`, `web/src/view/panel.ts`, `web/src/style.css`, `web/tests/ui/project-view.test.ts`, `web/tests/ui/renderer.test.ts`, `web/tests/ui/list-layer.test.ts`, `web/tests/ui/project-field.test.ts`, `web/tests/ui/change-marks.test.ts`, `web/tests/ui/motion.test.ts`)

**Dependencies:** None — existing bridge view, opening serial and injected motion API are the inputs.

**What to build:** Realize A+B's atomic opening contract within `view-renderer`, retaining `BodyPanel.firstControl()` and `Renderer.draw(view)` signatures. Select the actual first top-level reading line in supplied part/line order, independently of copy controls or text matching, with the no-line section fallback. Apply the full immediate ring to that line even for pointer opening. Recognize successful openings by supplied instance/project identity plus opening serial; update and uncover the DOM before focusing, then apply the existing entrance policy separately. Project reading controls precede banner controls in document order while static layout keeps the banner visually above the body. Polls do not relocate the header. Production motion, bridge, core policy and supplied product words remain as specified in design § 2.

#### Behaviours to verify

Every case below is layer 4 UI in Vitest Browser Mode. Fakes handed in: the existing checked `DeskBridge` via `createRenderer`/Surface; real stylesheet and real motion for effects. Only the focus-before-enter ordering case may use a typed `Motion` recorder; no imported subject is patched.

- `opening_reads_the_leading_line_before_entrance` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T1; CP-526/527/533; E1/E7. With several later copy buttons, pointer and keyboard opening select the exact supplied leading line (including the S-1 punctuation); it has native reading semantics, readable text and programmatic-only focusability. Record the active target at `enter`. This new target assertion fails with the baseline first-button selector.
- `opening_follows_supplied_order_without_inventing_a_stop` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — first part empty, a later part with its first top-level line, parts with no offered control, and a body with no lines. Choose the received first line or existing section fallback; do not match a sentence, create an action, or fabricate an obligatory Tab stop.
- `keyboard_follows_reading_controls_then_header` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T2; CP-528; E2. Actual browser Tab and Shift+Tab traverse every offered reading control in supplied order, then header controls; cover a reading with no controls, nested root and document-body root. No positive tabindex, scene stop, shortcut or trap. Enter/Space activate actionable controls and cause no command from the non-action line; its ordinary non-action key behavior is retained.
- `the_complete_ring_is_visible_from_the_first_frame` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T1/T3; CP-527/529. Observe opening before another focus/input: full 2px paper separator plus 3px ink ring, no transition, clipping or covering by panels/scene/turned columns. The focused panel stays opaque through its stagger with the existing 22px rise, 800ms duration, curve, 60ms intervals and 300ms cap; other panels retain fade/rise.
- `first_input_finishes_entrance_and_still_acts` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T3; CP-529; E3/E7. A real immediate Tab ends entrance and reaches the next offered control; real activation then copies. Retain the existing keydown/pointerdown/wheel/focus-change interruption cases and pointer-movement non-interruption. Preserve later copy, rise, turn and unobscured-ring clauses in `controls_act_and_the_focus_ring_stays_visible_during_the_entrance_a_rise_and_the_turn`; changing focus to its copy control is interruption, so do not simultaneously require its old entrance to remain running.
- `pause_and_reduced_motion_preserve_the_opening_route` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T4; CP-530; E4. Test pause before opening and supplied reduced motion before opening separately, then reduced motion enabled live and pause disabled while reduction stays on. Same target/ring/route, no autonomous movement; keyboard pause remains operable. Retain existing motion-state/header checks.
- `ordinary_readings_keep_focus_scroll_and_node_identity` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T5; CP-531; E5. For the leading line and separately a later copy control, begin at nonzero scroll and supply unchanged poll, age change, loss and recovery. Keep the exact surviving node, scroll and no entrance replay; adding a mark keeps focus. Update another item without returning to the lead. Removal chooses successor, else predecessor, else reachable part fallback, never body; retain all existing replacement assertions.
- `only_successful_openings_reset_project_focus` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T6; CP-532; E6. New screen, different instance/project on the same screen, and same-project success with a new serial all land at the exact lead. Strengthen both `opening_%s_from_the_layer_moves_focus_into_the_project_view_and_never_to_body` cases without dropping command/dismissal assertions. A `done` acknowledgment alone, refusal, and ordinary polling while covered do not dismiss the list or focus its inert project. Success uncovers before focus; Escape returns to the opener; refusal keeps typed text, field focus and server reason.
- `status_events_announce_once_without_stealing_reading_focus` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T7; CP-539; E13. Observe live-region text mutations for the named-project refusal and instance-specific loss/recovery, preserving field focus or surviving reading focus/scroll. Existing core words identify object/outcome. Repeated identical status views, age ticks and running-step progress do not mutate status content or create a second channel.
- `independent_marks_keep_their_keys_words_and_ages` — layer 4 UI; fakes: checked DeskBridge handed through renderer/Surface, real motion except the typed ordering recorder — T8; CP-538/539; E12/E13. Supply independent A/B mark keys/age strings, update B again, repeat readings, advance ages, then lose/recover. Keep each mark attached to its own item. Keep the item node and assert the loss and recovery display in E12. Repeat while moving, paused and reduced. No renderer age calculation or clock/progress announcement; real age calculation is Task 11's proof.

#### Held by review

- QC-2/CP-526 — reading order, state meaning, mark ages and status wording remain core-supplied; tests cannot decide whether a TypeScript expression invents journey meaning. Read the production diff for no local classification/composer and no added published text (design § 2; `docs/nfdr.md:L68-L73`).

#### Implement

Infer from failing tests.

# Hint:
A native programmatically focusable reading line plus a `:focus` treatment avoids dependence on pointer/keyboard focus-visible heuristics. Keep replacement-focus selection separate from opening-target selection. Separate the supplied successful-opening token from entrance scheduling. Realize reading-before-header order through document order, preserving visual placement with static root layout. Observe opening before the first painted frame, then use real browser input: focusing a later copy control is itself first input and cannot prove an uninterrupted entrance.

#### Verification gate

From the product root run `pnpm --dir web exec vitest run tests/ui/project-view.test.ts tests/ui/renderer.test.ts tests/ui/list-layer.test.ts tests/ui/project-field.test.ts tests/ui/change-marks.test.ts tests/ui/motion.test.ts tests/ui/header.test.ts tests/ui/scene.test.ts tests/unit/motion-state.test.ts`.

Pass: all selected files collect and pass; the new opening assertion has a discriminating baseline failure, retained assertions remain, the held-by-review criterion is met, and file budgets hold. Browser first-frame proof and real input are required; a manually focused selector alone supplies neither.

### Task 11: Prove opening through the built page (`web/tests/e2e/look-and-read.spec.ts`, `web/tests/e2e/project.spec.ts`)

**Dependencies:** Task 10 — its renderer opening contract.

**What to build:** Extend T9/T10's layer-5 proof through the existing test build, real Rust core, scripted journey servers and isolated native-service/settings fixtures. Retain the named timing, recovery, offline and scene assertions; the existing helper composition is reused, with no fabricated view feed or production listener (design § 5; CP-534/536/537).

#### Behaviours to verify

All cases are layer 5 End-to-End; fakes: existing committed scripted journey servers, fake login/native services and isolated settings through the test-build composition. Keep the built page, core and bridge real.

- `the_opening_target_and_keyboard_route_survive_the_built_page` — layer 5 End-to-End; fakes: scripted servers/native services and isolated settings through the test-build composition — E1–E4/E6–E8/E11. Install first-frame focus observation before opening, cover pointer/Enter opening, full immediate ring during entrance/scene turn, real forward/reverse keys, immediate input, same/different project success, Escape and refusal.
- `the_leading_ring_stays_reachable_at_each_reading_size` — layer 5 End-to-End; fakes: scripted servers/native services and isolated settings through the test-build composition — E11. Use actual initial-window constraints, 320 CSS-pixel narrow reflow and 200% text. Keep the full ring and keyboard route reachable with turned columns where applicable; never enlarge the window to make a no-scroll assertion pass.
- `live_core_readings_preserve_focus_scroll_and_event_announcements` — layer 5 End-to-End; fakes: scripted servers/native services and isolated settings through the test-build composition — E5/E6/E13. Hold focus first on the opening line, then a later copy control while scripted updates, poll, loss and recovery arrive. Keep surviving nodes/scroll, context-rich single status events, field text/focus on refusal, and silence for counting clocks/progress.
- `each_core_difference_keeps_its_own_first_shown_age` — layer 5 End-to-End; fakes: scripted servers/native services and isolated settings through the test-build composition — E12/E13. Drive A then B as independently identified real-core differences; wait on observed age transitions, update B again and poll unchanged. A's first-shown age does not restart; words persist after effects and under pause/reduced motion separately. Check mark visibility and age across loss and recovery per E12. No long fixed sleep or fabricated core timestamp substitutes for the real age calculation.
- Retain both existing `a_change_on_disk_shows_within_two_seconds...` cases, at tracker18's size and 28 seeds/79 trail stations, automatic old-reading/recovery checks, and both font-host refusal/unanswered workflows in unchanged `tests/e2e/no-network.spec.ts` (T11). Exercise each offered control of the delivered workflow; a build offering no move invents none.

#### Implement

Tests cannot go red.

Reason: Task 10 supplies the opening/focus operation; the existing core supplies marks/status/time and the existing test build supplies the real page/bridge. This task strengthens proof of that implemented behavior rather than ordering another production change (`web/tests/e2e/project.spec.ts:L1-L103`; `web/tests/e2e/support/test-build.ts`; design T9–T11).

#### Verification gate

From the product root run `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts tests/e2e/project.spec.ts tests/e2e/no-network.spec.ts`.

Pass: all three required files collect and pass through the real core, each new case asserts the stated outcome, timing/recovery/offline coverage remains, and no fixture accesses the owner's shell, PATH, settings, instances, server or native motion preference. The two-second deadline remains the product's explicit performance bar; other asynchronous checks wait on the observed event with the suite's hang limit. This narrowed browser gate is neither whole-suite nor native sign-off evidence.
