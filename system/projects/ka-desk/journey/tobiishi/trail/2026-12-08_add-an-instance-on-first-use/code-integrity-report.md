# Code integrity report — 2026-12-08_add-an-instance-on-first-use

Integrity: pass

The code does what its intent says after three code fixes. The first two were bugs that new tests,
written from the spec, caught. In the first, the window coming to the front showed no checking line.
In the second, focus stayed on the page after a removal on the real page. The third fix splits a
function that was over its length budget. The red commit `7cb5e56a` holds the failing tests. The
green commit holds the fixes and this report.

## Deferrals

**None.** The newest closing marker, `875542cd` ("developer: 2026-12-08_add-an-instance-on-first-use
— implementation complete"), carries no `Deferred:` line.

## What was reviewed

Every source file the change added or edited under the product path `products/ka-desk`, from the
merge base `6dd9209b` to the branch tip:

- `crates/ka-desk-core`: `ports/` (environment, native, settings) and `domain/` (setting,
  core_order, tools, failure, command, view, session, screen, words, desk, and the desk's
  environment, instances and requests modules), with `clippy.toml` and `Cargo.toml`.
- `crates/ka-desk-app`: the adapters (settings_file and its format and disk children,
  instance_core, tool_finder, login_environment and developer_tools, logger, help and recorded,
  folder_dialog and scripted, clipboard and held, window_title, test_bridge), the entrypoints
  (commands, window_events) and `main.rs`.
- `web/src`: `main.ts`, `font-stylesheet.ts`, `logger.ts`, `bridge/` (index, port, view-feed,
  loopback, reply, tauri) and `view/` (index, element, panel, reply-outcome, announcer,
  shared-controls, removal, setup-screens, project-list, renderer).
- The tests that reach them, as each finding below names.

## The intent it was checked against

- `tl_instruction.md`, all 44 tasks: the primary intent.
- `change_spec.md`, CP-1 to CP-58: the behaviour behind it.
- `change_text.md`: every published string. Each one appears word for word in
  `crates/ka-desk-core/src/domain/words.rs`, and the `{instance path}` placeholder is filled from
  data.
- `change_design.md`.
- The product's `docs/fdr.md`, `docs/nfdr.md` and `docs/SDD.md` § 3, the parts table.

## The tests added or fixed

All are in the red commit `7cb5e56a`.

1. **`domain::desk::tests::coming_to_the_front_shows_the_checking_line_while_it_looks_then_follows_cp_2`**,
   in `crates/ka-desk-core/src/domain/desk/tests.rs`.
   - **Intent:** CP-11 says "When the owner presses 'Check again', and each time ka-desk's window
     comes to the front, ka-desk looks for each tool again… While it looks, the screen says it is
     checking." `change_text.md` gives "Checking for the tools again" for both of these.
   - **What the test does:** a tool is missing and the window comes to the front. While the second
     look is held, the test expects the view one revision on, still the missing-tools screen, with
     the checking line. After the look ends, it expects the first-use screen (CP-2).
   - **Red:** before the fix, the view had not moved (`left: 2, right: 3`).
   - The test owns the release side of the held look. A failed assertion therefore ends the look,
     and the test fails instead of hanging.
2. **`focus > removing_the_first_row_focuses_the_next_one_when_the_renderer_draws_on_the_body`**, in
   `web/tests/ui/renderer.test.ts`.
   - **Intent:** CP-27 says "Focus then goes to the next instance on the list, else to the one
     before."
   - **What the test does:** `web/src/main.ts` draws the renderer on the document's body. The
     existing tests mount it on a child `div`, so they never reach this case. This test draws on
     the body, removes the first of two rows, draws the shorter list, and expects focus on the
     remaining row's "Copy path".
   - **Red:** before the fix, focus stayed on the body.
3. **Worked doc examples.** The Rust packet's conventions say "A `///` on a public item carries a
   worked example, and the example is a test". This run added one to each of:
   - `words::with_instance` and `words::with_tool`;
   - `Tool::program`;
   - `Session::is_listed`, `Session::add_instance` and `Session::remove_instance`.

   They state the existing contracts and pass. See **Calls made** (b) for why these six and not
   the rest.

## The finding

Three code fixes, one record handed on, and no misplacement:

1. **Bug, CP-11: no checking line when the window comes to the front.** `Desk::window_came_to_front`
   looked again without publishing the checking line, while `check_tools_again` published it.
   - **Fix:** both now call one private `look_again`, in
     `crates/ka-desk-core/src/domain/desk/environment.rs`. It publishes the checking line, looks,
     then publishes the result.
   - **After the fix:** `cargo test --locked -p ka-desk-core --lib domain::desk::` gives 47 passed,
     0 failed.
2. **Bug, CP-27: focus stays on the page after a removal.** `focusAfterRemoval` in
   `web/src/view/renderer.ts` moved focus only when the focused element was outside the root.
   - **The cause:** on the real page, the root is the body. Hiding the confirmation drops focus to
     the body, which is inside the root, so focus never moved.
   - **Fix:** focus on the body, or no focus at all, now counts as fallen with the row.
3. **Over budget: `createRemoval` in `web/src/view/removal.ts`.** It was 60 lines, and the
   TypeScript packet's function budget is 50.
   - **Fix:** it is cut into named helpers in the same file: `buildParts`, `setOpen`,
     `wireOpenAndKeep` and `showWords`. `createRemoval` is now 21 lines and the file is 93.
     Behaviour is unchanged.
   - **Tests before and after:**
     `vitest run tests/ui/removal.test.ts tests/ui/project-list.test.ts tests/ui/setup-screens.test.ts tests/ui/renderer.test.ts`.
     Before the cut and fix 2, it gave 52 passed and 1 failed (the new red test, test 2). After
     both, it gave 53 passed and 0 failed. Every case that was green before stayed green.
4. **Handed on: dropped errors.** Several adapters in the app crate drop an error without a log line,
   against the Rust packet's "An error is never discarded". Logging them needs a changed interface,
   so this is a packet departure, written to `deferred_decisions.md` § *Errors the app's adapters
   drop without a log line*.

**Gates after the fixes:**

- `cargo test --locked -p ka-desk-core --doc`: 7 passed.
- `cargo clippy --locked -p ka-desk-core --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- `tsc --noEmit`, `oxlint --type-aware --deny-warnings` and `oxfmt --check`: clean.

## Calls made

- **(a) Can the view import the page's logger?** `web/src/view/shared-controls.ts` imports
  `web/src/logger.ts` for `reportFailure`.
  - **The readings:** NFDR QC-8 lists what `web/src/view/` may import, and what it must not. Its
    forbidden list is `@tauri-apps/*`, bridge adapters and `main.ts`, and the logger is not on it.
    One reading takes the allowed list as the whole list. The other forbids only what is named.
  - **Taken:** the import is allowed. `arch_defaults.md` § *Dependency Graph Rules* says "Forbidden
    imports are stated explicitly — never inferred from the allowed-imports list alone." The
    developer raised the same point.
  - **Owner:** the Architect, through NFDR QC-8.
  - **If reversed:** the view would be handed a failure reporter by the renderer's caller instead of
    importing it.
- **(b) How far do the worked doc examples reach?** The packet asks for one on every documented
  public item. The two crates have 43 public functions.
  - **What else the packet says:** the Rust `testing.md` § *Doc tests sit outside the seven layers*
    says a doc test that grows assertions about behaviour "has become a layer-1 test written in the
    wrong place".
  - **Taken:** this run added examples to the six core functions whose contract is a plain value in
    and a value out.
  - **Left out:** `Desk`'s methods, `missing_tools`, `decide_core` and `screen` need the ports wired
    with mocks to show anything. The app's adapters and commands need a real resource or a Tauri
    handle. Their behaviour is proved by the layer-1 and layer-2 tests.
  - **Owner:** the Rust packet's owner, who can confirm or widen this.
  - **If reversed:** each of those items gains an example, written as `no_run` where it touches the
    platform.
- **(c) Does the window coming to the front show the checking line?** The developer's notes read
  Task 12 as a quiet look on coming to the front.
  - **Taken:** it shows the line, because CP-11 and `change_text.md` name both triggers.
  - **Owner:** the PM, through the spec.
  - **If reversed:** the extra publish is dropped and the new core test is removed.
- **(d) What counts as focus falling with the row?** Focus on the document's body counts as fallen
  even when the root is the body. That is the only root `main.ts` draws on.
  - **Owner:** the UX record behind CP-27.
  - **If reversed:** CP-27 would not hold on the real page.

## Placement

Every piece of logic the change's code commits added was walked against `docs/SDD.md` § 3, and each
is already in its owning part. **No placement commit.**

- **`ka-desk-core`:** project-view (`screen`, `words`, `view`) and request-state (`command`,
  `desk/requests`). instance-session holds `session`, `setting`, `core_order`, `tools`, `failure`,
  `desk` and the desk's environment and instances modules.
- **`ka-desk-app`:** journey-connection has nothing yet. local-settings holds `settings_file`.
  local-environment holds `instance_core`, `tool_finder` and `login_environment`. native-services
  holds the logger, help, folder dialog, clipboard and window title. app-entry holds the
  entrypoints, `main.rs` and `test_bridge`.
- **`web`:** surface-bridge holds `bridge/`. view-renderer holds `view/`. motion-controller has
  nothing yet.

## Split

**none.** No production file the change or this run touched is over its language's 400-line file
budget. The largest are `web/src/view/setup-screens.ts` at 217 lines and
`crates/ka-desk-core/src/domain/screen.rs` at 199. The one function over its 50-line budget,
`createRemoval`, is fixed under **The finding**, item 3.

## The language resolution

- **The languages:** Rust and TypeScript, answered at step 1 of the chain, from `project.md`
  `Languages:`.
- **The Rust packet:** its README, `conventions.md`, `layout.md`, `testing.md`,
  `errors_logging.md`, `quality_gates.md`, `toolchain.md` and `environment.md`.
- **The TypeScript packet:** the same eight files.
- **Beside them:**
  - `arch_defaults.md`;
  - `testing_doctrine.md`;
  - `developer_standards.md`;
  - `languages/README.md`: § Precedence, and § *A fix that hands a collaborator in is not a
    topology decision*.
- **What the run found against them:**
  - No code builds its own collaborators. The composition roots are `main.rs` and `web/src/main.ts`.
  - No unit test touches a real resource. The core's tests use the ports' mocks. The adapter tests
    that touch disk, processes or the network are at layer 2.
