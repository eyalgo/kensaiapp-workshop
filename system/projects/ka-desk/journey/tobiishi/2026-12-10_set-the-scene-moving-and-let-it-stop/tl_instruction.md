# Tech Lead instruction — set-the-scene-moving-and-let-it-stop: set the scene moving, and let the owner stop it

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet README.md opened; TypeScript — step 1, `project.md` `Languages:` — packet README.md opened
**Product root:** products/ka-desk — every path below is relative to it. Every command below is run from the change worktree's root.
**Scope:** motion for the scene and the panels, the "Pause motion" control, and macOS's reduced-motion setting followed while ka-desk runs.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/src/
    ports.rs                                   ← modified
    ports/native.rs                            ← modified
    domain/desk.rs                             ← modified
    domain/desk/motion.rs                      ← new
    domain/desk/following.rs                   ← modified
    domain/desk/tests.rs                       ← modified
    domain/desk/following/tests.rs             ← modified
    domain/session.rs                          ← modified
    domain/screen.rs                           ← modified
    domain/screen/tests.rs                     ← modified
    domain/view.rs                             ← modified
    domain/view/project.rs                     ← modified
    domain/view/tests.rs                       ← modified
    domain/scene.rs                            ← modified
    domain/scene/tests.rs                      ← modified
    domain/project_screen.rs                   ← modified
    domain/project_screen/changed.rs           ← modified
    domain/project_screen/tests.rs             ← modified
    domain/words.rs                            ← modified
  crates/ka-desk-app/
    src/adapters.rs                            ← modified
    src/adapters/reduced_motion.rs             ← new
    src/adapters/reduced_motion/scripted.rs    ← new
    src/main.rs                                ← modified
    tests/reduced_motion.rs                    ← new
    tests/architecture.rs                      ← modified
    tests/common/composed.rs                   ← modified
    tests/native_fakes.rs                      ← modified
    tests/responsiveness.rs                    ← modified
  web/src/
    bridge/port.ts                             ← modified
    motion/index.ts                            ← new
    motion/state.ts                            ← new
    motion/effects.ts                          ← new
    motion/timings.ts                          ← new
    motion/ambient.ts                          ← new
    motion/turn.ts                             ← new
    motion/entrance.ts                         ← new
    motion/rise.ts                             ← new
    view/pause-control.ts                      ← new
    view/header.ts                             ← modified
    view/renderer.ts                           ← modified
    view/panel.ts                              ← modified
    view/shared-controls.ts                    ← modified (the `Surface` type only)
    view/project-view.ts                       ← modified
    view/scene.ts                              ← modified
    view/setup-screens.ts                      ← modified
    view/project-list.ts                       ← modified
    style.css                                  ← modified
    main.ts                                    ← modified
  web/tests/
    unit/motion-state.test.ts                  ← new
    unit/view-feed.test.ts                     ← modified
    ui/motion.test.ts                          ← new
    ui/header.test.ts                          ← modified
    ui/frame.test.ts                           ← modified
    ui/scene.test.ts                           ← modified
    ui/reflow-and-contrast.test.ts             ← modified
    ui/renderer.test.ts                        ← modified
    ui/support/renderer.ts                     ← modified
    ui/support/fixtures.ts                     ← modified
    ui/support/dom.ts                          ← modified
    e2e/support/test-build.ts                  ← modified
    e2e/no-network.spec.ts                     ← modified
    e2e/look-and-read.spec.ts                  ← modified (only where a geometry read needs the wait)
```

No crate and no package is added. No touched production file is over its 400-line budget today, so no task splits one.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split:** §3 Sub-job A bundled the port, the session's read of it and the two view marks. Task 1 declares the port, Task 3 follows the setting into the view, and Task 4 marks the running stones and the change lines. Only `DeskPorts.motion` is joined to the composition root by the design's atomic-landing edge, so only that part sits in Task 3 with Sub-job C. The port goes first because Sub-job B implements it.
- **Task split:** §3 Sub-job F bundled the still clouds, lanterns and balls with the wiring into motion. The still drawing needs no controller, so it is Task 7. The wiring is Task 8, with Sub-job G, as the second atomic-landing edge requires.
- **Test support moved earlier:** §5 places `tests/ui/support/fixtures.ts` in Sub-job F. Task 5 changes it, with `tests/unit/view-feed.test.ts`, because the new fields of `View` and `Controls` stop both type-checking the moment `port.ts` declares them.
- **Test files added:** `tests/ui/support/dom.ts` builds a `Surface`, and `tests/ui/renderer.test.ts` calls `createRenderer` with two arguments. §5 names neither. Both change in Task 8, or every test that draws the project view through them fails.
- **Reordered inside `draw` — overrides §4's renderer hint in one point:** the hint calls `enter(panel.panels())` after the first control is focused. When the project view comes to show another project from the list layer, focus is moved later, by `layer.update` → `focusProject`. An entrance started before that would pick the wrong focused panel, and the `focusin` that follows would finish it at once, so CP-479 would never be seen on that path. Task 8 therefore calls `enter` after both the body is drawn and `layer.update` has run.
- **Behaviour added:** `switching_project_from_the_list_layer_runs_the_entrance_after_focus_has_moved` in Task 8, for the point above.
- **Behaviour added:** Task 6 tests the controller directly on elements the test makes, in `tests/ui/motion.test.ts`. §5 reaches its effects only through the renderer, which would leave `web/src/motion/` with no failing test of its effects until Task 8.
- **Collaborators handed in:** inside `web/src/motion/`, `index.ts` makes the one effects object of `effects.ts` and hands it to `ambient`, `turn`, `entrance` and `rise`, as the TypeScript packet's rule on collaborators asks. None of the four builds its own.
- **Packet departure, kept as designed:** `createMotion` is assembled in `web/src/motion/index.ts`, although the TypeScript packet's `layout.md` line 53 says an `index.ts` holds re-exports only. Following it needs a file the design does not list. Handed on in `deferred_decisions.md`.
- **Gates carry `--features test-bridge`:** `tests/reduced_motion.rs` is built only with that feature, as `tests/native_fakes.rs` is, because the scripted reader exists only in the test build. The card's `Test command:` passes no feature, so it compiles both files to nothing. Their gates here name the feature, or they would run zero tests and pass. The same fact means the close's suite does not run them.

## Corrections owed while there

- `crates/ka-desk-core/src/ports/native.rs:1-2` — the module's doc lists the native ports without the reduced-motion setting → add it. Rides Task 1.
- `crates/ka-desk-app/tests/architecture.rs` — the test named `fs_is_confined_and_the_two_test_build_exceptions_sit_behind_the_feature` counts two exceptions → name it for three. Rides Task 2.
- `crates/ka-desk-core/src/domain/desk.rs:1` and `:27` — "the eleven ports" → twelve. Rides Task 3.
- `crates/ka-desk-core/src/domain/desk/tests.rs:18` — "The eleven ports as mocks" → twelve. Rides Task 3.
- `web/tests/e2e/support/test-build.ts:1-7` — the header's list of what the scratch Mac is made of lacks the reduced-motion file → add it. Rides Task 3.
- `web/src/style.css:3-4` — "Nothing here moves: there is no animation, no transition" → the stylesheet starts none, and every animation is started by `web/src/motion/`. Rides Task 7. The `.scene` comment's "and holds still" goes the same way.
- `web/src/view/header.ts` — the doc of `createHeader` says that on any other screen "the banner is its heading alone" → its heading and the pause control. Rides Task 8.
- `crates/ka-desk-app/src/adapters/folder_dialog/scripted.rs:2` and `crates/ka-desk-app/src/adapters/help/recorded.rs:2` — "One of the two places besides the three owners that name `std::fs`" → one of three. Change-level: no task opens these files.
- `web/tests/architecture/imports.test.ts:43` — the comment says `motion/` is absent and the check holds vacuously → remove it; the loop now runs over real files. Change-level: no task opens this file.
- `web/tests/architecture/imports.test.ts:12-17` — the comment says QC-8 does not name the logger either way → QC-8 admits it for every view module, and this check still holds it to `view/shared-controls.ts`. The comment only; the assertion stays. Change-level: no task opens this file.
- Owed outside this change's reach: `docs/nfdr.md` QC-12, and its row in the checks table — the adapter list has no owner of reading macOS's reduced-motion setting, and the `std::fs` exceptions are two → add "`reduced_motion` owns reading macOS's reduced-motion setting"; the scripted reduced-motion setting also names `std::fs`, behind the feature, so the exceptions are three; the check also asserts where the reduced-motion call is named.
- Owed outside this change's reach: `docs/nfdr.md` QC-20 — its *verified by* names two test-build files that name `std::fs` → three, adding the scripted reduced-motion setting inside `reduced_motion`.
- Owed outside this change's reach: `docs/nfdr.md` QC-25 — the entry points lack macOS's reduced-motion setting, and name "the three `KA_DESK_TEST_*` variables" → add the setting (one yes or no, read by `reduced_motion`); four variables, adding `KA_DESK_TEST_REDUCED_MOTION`, which names the file standing for the setting, whose first line alone is read.
- Owed outside this change's reach: `docs/threats.md` § trust boundaries — "the three `KA_DESK_TEST_*` variables" → four, and a new boundary: macOS's reduced-motion setting → the `reduced_motion` adapter, where one yes or no crosses.
- Owed outside this change's reach: `docs/nfdr.md` § 9, what no automated layer reaches — the release reader of macOS's reduced-motion setting is missing → add it; the owner's release check that motion works covers it.

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {"finding": "readable",
         "runners": [{"platform": "linux",
                      "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml",
                                 "anchor": "runs-on: ubuntu-24.04"}}]},
  "decisions": {"override": null, "amd64": null},
  "candidates": [
    {"language": "typescript", "image": "docker.io/library/node", "tag": "24",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/typescript/environment.md",
                      "anchor": "`docker.io/library/node`"},
     "tag_source": {"file": "products/ka-desk/web/package.json",
                    "anchor": "\"node\": \"24\""}},
    {"language": "rust", "image": "docker.io/library/rust",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "`docker.io/library/rust`"}}
  ],
  "guest": null
}
```

---

### Task 1: The reduced-motion port (`crates/ka-desk-core/src/ports/native.rs`, `crates/ka-desk-core/src/ports.rs`)

**Dependencies:** None

**What to build:** the core's port for macOS's motion preference: `trait MotionSetting: Send + Sync { fn reduced(&self) -> bool; }`, `true` while macOS asks for reduced motion, with `MockMotionSetting` under `test` / the `testing` feature like the other native ports, both re-exported from `ports.rs`. Nothing takes it yet.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: the crate builds with the trait and its mock exported, with no warning.

### Task 2: The reduced-motion adapter (`crates/ka-desk-app/src/adapters.rs`, `crates/ka-desk-app/src/adapters/reduced_motion.rs`, `crates/ka-desk-app/src/adapters/reduced_motion/scripted.rs`)

**Dependencies:** Task 1

**What to build:** the `native-services` adapter that implements `MotionSetting`, in two forms:

- `reduced_motion::WorkspaceReducedMotion` — a unit struct that asks `NSWorkspace`.
- `reduced_motion::ScriptedReducedMotion::new(file: PathBuf, log: Arc<dyn Log>)` — behind `#[cfg(feature = "test-bridge")]`, declared as `mod scripted;` directly under that attribute. It answers `true` exactly while the file's first line is `on`.

No manifest line and no `unsafe`.

#### Behaviours to verify (new file `crates/ka-desk-app/tests/reduced_motion.rs`, starting `#![cfg(feature = "test-bridge")]`; architecture tests in `tests/architecture.rs`)

- `absent_empty_or_off_reads_off` — layer 2 Integration — fakes: none; the file is in the test's temporary folder, the log a recording one — no file, an empty file, `off`, and any other first line each read `false`, and an absent file writes no line.
- `on_reads_on` — layer 2 Integration — fakes: as above — a first line of exactly `on` reads `true`, whatever follows it.
- `a_change_to_the_file_is_followed_on_the_next_read` — layer 2 Integration — fakes: as above — one reader answers off, on, off as the file is rewritten (CP-486).
- `an_unreadable_file_reads_off_with_one_warn_line_in_both_sinks` — layer 2 Integration — fakes: the two recording sinks of `tests/logger.rs`, handed to a real `Logger` — a file that is there and cannot be read (a directory at the path will do) reads `false`; one `warn` line reaches both sinks, naming the adapter, what failed, why continuing is correct, and the path and error category only (CP-495).
- `the_reduced_motion_call_is_named_only_in_reduced_motion` — layer 6 Architecture — fakes: none — `accessibilityDisplayShouldReduceMotion` is named in `adapters/reduced_motion.rs` and nowhere else (CP-495, CP-499).
- Modify the `std::fs` confinement test: `adapters/reduced_motion/scripted.rs`, declared by `adapters/reduced_motion.rs`, is a third exception, held to the same "declared behind the feature" and "still names `std::fs`" clauses. Add `("adapters/reduced_motion.rs", "scripted")` to the behind-the-feature list. `env_var_is_named_only_in_main` stays unchanged.

#### Held by review

- The release reader answers what macOS says — no automated layer drives macOS's setting. Held by reading the diff: it makes the one `NSWorkspace` call, inside an autorelease pool, and writes no `warn` line because the call cannot fail.

#### Implement

Infer from failing tests.

# Hint: release reader — `objc2-app-kit`'s `NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()`, a safe call under the crate's default `NSAccessibility` feature and the `NSWorkspace` feature already named, so no manifest line and no `unsafe` (the workspace forbids it). The follow thread has no autorelease pool, so make the call inside `objc2::rc::autoreleasepool`. The call answers a `bool` and cannot fail, so there is no failure to continue past and no `warn` line.
#
# Hint: scripted reader — `folder_dialog/scripted.rs` is the pattern: read the file on every call; `NotFound` is off with no line; any other read error is off with one `Warning` (`adapter: "reduced_motion"`, `failed: "read_the_setting_file"`, `continuing_because:` that the test build's setting reads as off when its file cannot be read, context the path and the error category). On while the first line is exactly `on`.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge --test reduced_motion --test architecture` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --all-targets --features test-bridge -- -D warnings`.

Pass criteria: this task's tests pass and the four reduced-motion tests are listed as run, not filtered out.

### Task 3: Follow the setting into every view, and wire it in both builds (`crates/ka-desk-core/src/domain/desk.rs`, `crates/ka-desk-core/src/domain/desk/motion.rs`, `crates/ka-desk-core/src/domain/desk/following.rs`, `crates/ka-desk-core/src/domain/session.rs`, `crates/ka-desk-core/src/domain/screen.rs`, `crates/ka-desk-core/src/domain/view.rs`, `crates/ka-desk-core/src/domain/words.rs`, `crates/ka-desk-app/src/main.rs`)

**Dependencies:** Task 1, Task 2

**What to build:** the desk takes the motion port and every view says whether macOS asks for reduced motion.

- `DeskPorts` gains `motion: Box<dyn MotionSetting>`, its twelfth port.
- The session holds `reduced_motion`. `Desk::open` reads it before the first publish, and every follow tick reads it before the tick's first-look check, so it is followed on every screen. The read lives in the new `domain/desk/motion.rs`, which imports `super::Desk`; `desk.rs` imports nothing back from it, and `following.rs` gains one call.
- `View` gains `reduced_motion: bool`, always written. `Controls` gains `pause_motion`, `motion_paused`, `motion_reduced`. The three words join `domain/words.rs`, taken verbatim from the change folder's `change_text.md`.
- `main.rs`: the release build hands the desk `WorkspaceReducedMotion`; the test build reads `KA_DESK_TEST_REDUCED_MOTION` through `test_variable` and hands the desk `ScriptedReducedMotion` with the shared log.
- Every other place that builds `DeskPorts` hands a motion port: `domain/desk/tests.rs`'s mocks, and in `ka-desk-app` `tests/common/composed.rs`, `tests/native_fakes.rs`, `tests/responsiveness.rs`. A mock with no expectation for `reduced` fails every existing tick test, so the shared builder needs a default that a test can still replace.
- `web/tests/e2e/support/test-build.ts` starts the test build with `KA_DESK_TEST_REDUCED_MOTION` naming a file in the scratch folder that does not exist.

No command is added; the registered commands stay seven, and `tests/configuration.rs` and `tests/settings_file.rs` stay unchanged.

#### Behaviours to verify (developer adds to `domain/desk/tests.rs`, `domain/screen/tests.rs`, `domain/view/tests.rs`)

- `the_first_view_carries_the_setting_read_before_it_is_published` — layer 1 Unit — fakes: `MockMotionSetting` and the other mocks through `DeskPorts` — a desk opened with the setting on carries `reduced_motion: true` in its first view (CP-485, CP-499).
- `a_tick_that_reads_a_changed_setting_publishes_it_before_the_first_look_ends` — layer 1 Unit — fakes: as above — on the checking screen, one tick after the setting changes publishes a new revision with the new value, both turning on and turning off (CP-486).
- `a_tick_that_reads_the_same_setting_publishes_nothing` — layer 1 Unit — fakes: as above — the revision does not move.
- `every_screen_carries_the_three_motion_words_and_the_setting` — layer 1 Unit — fakes: none — each body's view has the three words and the session's value (CP-482, CP-485).
- `reduced_motion_is_always_written` — layer 1 Unit — fakes: none — the JSON holds `"reduced_motion"` when false as well as when true.

#### Implement

Infer from failing tests.

# Hint: in `Desk::open`, set the session's value from the port before the first `screen(…)`, so a launch with reduced motion on never draws a moving first view. At each tick, read the port with the lock released, compare-and-set in one `adjust`, and publish only when it changed; call this before `follow_once`'s first-look return, which stays as it is.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core`, then `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge --test native_fakes --test responsiveness --test configuration --test settings_file --test architecture`, then `cargo clippy --manifest-path products/ka-desk/Cargo.toml --workspace --all-targets -- -D warnings` and the same with `-p ka-desk-app --features test-bridge` in place of `--workspace`, then `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/first-use.spec.ts` (the test build starts with the new variable).

Pass criteria: this task's tests pass, both builds compile, and the named existing tests pass.

### Task 4: Mark the running stones and the change lines (`crates/ka-desk-core/src/domain/view/project.rs`, `crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/project_screen/changed.rs`)

**Dependencies:** None

**What to build:** the core says which stones run and which lines are change lines, so the page derives neither.

- `SceneObject` gains `running: bool`, true exactly on the stones of the change *Running now* shows as running; absent from the JSON when false. Its doc example needs the field too.
- `Line` gains `marks_change: bool`, true exactly on the lines `changed_line` gives; absent when false. `project_screen.rs` changes only where it builds a `Line`: `plain` holds the one literal, and sets it false.
- A change line's key is `changed-withdrawn` or `changed-back`, by the `JourneyChange` it is built from. `changed.rs` gains no import.

#### Behaviours to verify (developer adds to `domain/scene/tests.rs`, `domain/project_screen/tests.rs`, `domain/view/tests.rs`)

- `the_stones_of_a_running_change_are_marked_running` — layer 1 Unit — fakes: none — every stone drawn for a running change has `running` true; two steps give two marked stones (CP-473).
- `gates_and_posts_are_never_marked_running` — layer 1 Unit — fakes: none.
- `a_change_line_is_keyed_by_its_kind_and_marks_a_change` — layer 1 Unit — fakes: none — withdrawn gives `changed-withdrawn`, back gives `changed-back`, in both "stands" and "walked", each with `marks_change` true; an age-only difference keeps the key (CP-481).
- `no_other_line_marks_a_change` — layer 1 Unit — fakes: none — walks nested lines too.
- `running_and_marks_change_are_absent_when_false` — layer 1 Unit — fakes: none — the JSON holds neither key when false and holds `true` when set.
- Modify every lookup of key `"changed"` in `project_screen/tests.rs` and `desk/following/tests.rs` to the two kind keys. Each keeps asserting what it asserted; an assertion that no change line exists must refuse both keys.

#### Implement

Infer from failing tests.

# Hint: `running` and `marks_change` are skipped in the JSON when false (`skip_serializing_if`), as the view's other unset fields are. Set `running` in `scene_of` from the same `change_status` value the stones are taken from, so a stone is marked running by the status that draws it, never by its kind. Key the change line by the `JourneyChange` variant it is built from.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core` and `cargo clippy --manifest-path products/ka-desk/Cargo.toml --workspace --all-targets -- -D warnings`.

Pass criteria: this task's tests pass, and the core's crate tests and doc examples have no new failures.

### Task 5: The bridge's types (`web/src/bridge/port.ts`, `web/tests/ui/support/fixtures.ts`, `web/tests/unit/view-feed.test.ts`)

**Dependencies:** None

**What to build:** the page's types mirror the core's new JSON: `View.reduced_motion: boolean`; `Controls.pause_motion`, `Controls.motion_paused`, `Controls.motion_reduced: string`; `SceneObject.running?: boolean`; `Line.marks_change?: boolean`. In the fixtures, `viewOf` defaults `reduced_motion: true`, matching the `ui` project's emulated reduced motion, and `CONTROLS` carries the three words (plain test strings, except that the control's label is "Pause motion"). `view-feed.test.ts`'s hand-built view gains the same fields. No adapter changes.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec tsc --noEmit` and `pnpm --dir products/ka-desk/web exec vitest run tests/unit/view-feed.test.ts tests/ui/project-view.test.ts`.

Pass criteria: the types check, and those tests pass unchanged in what they assert.

### Task 6: The motion controller (`web/src/motion/index.ts`, `web/src/motion/state.ts`, `web/src/motion/effects.ts`, `web/src/motion/timings.ts`, `web/src/motion/ambient.ts`, `web/src/motion/turn.ts`, `web/src/motion/entrance.ts`, `web/src/motion/rise.ts`)

**Dependencies:** None

**What to build:** the one place every animation on the page starts. It imports nothing of the product but `web/src/logger.ts`. `index.ts` exports:

- `type MotionState = { readonly paused: boolean; readonly reduced: boolean }` — motion runs exactly while both are false.
- `type MotionPage` — the parts of the window motion listens on: its event target for `pointermove`, `keydown`, `pointerdown`, `wheel` and `focusin`, its width and height, and its `document` (for `documentElement`, `activeElement` and leave events). `main.ts` will pass `window`.
- `type Motion` — `togglePaused(): void`; `setReduced(reduced: boolean): void` (a repeat of the current value does nothing); `onState(listener: (state: MotionState) => void): void` (called at once, then on each change); `attachScene(scene: HTMLElement): void` (after every draw of the scene; the element carrying `data-motion="turn"` is the scene itself, and the recurring motions are found inside it by `data-motion` = `travel` | `drift` | `hop` | `swing`); `enter(panels: readonly HTMLElement[]): void` (a screen opened; panels in reading order); `rise(line: HTMLElement): void`.
- `createMotion(page: MotionPage): Motion` — the pause toggle starts off on every page load.

Jobs: `state.ts` decides whether motion runs; `effects.ts` holds the one `animate(` call; `timings.ts` holds the durations, distances and easings of DESIGN.md's motion table; `ambient.ts` the recurring motions; `turn.ts` the pointer turn; `entrance.ts` the panel entrance; `rise.ts` the change line's rise. `index.ts` makes the effects object and hands it to the four that animate. The pause state is never sent anywhere and never saved. A promise an animation gives that rejects on `cancel()` is handled, never left floating.

#### Behaviours to verify (new `web/tests/unit/motion-state.test.ts`; new `web/tests/ui/motion.test.ts`, on elements the test makes, with the real controller over the test page's `window`)

- `starts_with_the_control_off` — layer 1 Unit — fakes: none (CP-484).
- `runs_only_while_neither_is_on` — layer 1 Unit — fakes: none — all four combinations.
- `toggling_flips_paused_only` — layer 1 Unit — fakes: none.
- `reduced_on_keeps_motion_stopped_whatever_the_toggle_says` — layer 1 Unit — fakes: none (CP-486).
- `a_listener_hears_the_state_at_once_and_on_each_change_only` — layer 1 Unit — fakes: none — a repeated `setReduced` notifies nobody.
- `an_attached_scene_runs_each_marked_recurring_motion_without_end` — layer 4 UI — fakes: none — `travel`, `drift`, `hop` and `swing` each hold a running endless animation; two clouds have different periods within 38–60 s (CP-475–CP-477).
- `attaching_again_restarts_nothing` — layer 4 UI — fakes: none — the same `Animation` objects after a second `attachScene`; a newly added marked element starts.
- `stopping_cancels_every_animation_and_leaves_each_element_at_rest` — layer 4 UI — fakes: none — by the toggle and by `setReduced(true)`, with a drift, hop, swing, turn, entrance and rise all part way: no animation is left and each element's box equals the box it had before any started (CP-483).
- `starting_again_restarts_the_recurring_motions_and_replays_nothing` — layer 4 UI — fakes: none — no entrance and no rise (CP-486).
- `the_scene_turns_toward_the_pointer_never_past_seven_degrees_and_back_when_it_leaves` — layer 4 UI — fakes: none — each window edge; after leaving, no turn animation remains; with motion stopped a pointer move starts none (CP-478).
- `the_entrance_runs_panel_by_panel_with_the_capped_delay` — layer 4 UI — fakes: none — delay min(i × 60, 300) ms for seven panels; starts partly transparent and away from rest (CP-479).
- `a_key_a_press_a_wheel_or_a_focus_change_finishes_the_entrance_and_a_pointer_move_does_not` — layer 4 UI — fakes: none — finished panels are at rest and fully opaque, and the event is not prevented (CP-480).
- `the_panel_holding_focus_enters_at_full_opacity` — layer 4 UI — fakes: none — it still moves.
- `a_rise_moves_once_within_240_ms_and_stays_opaque` — layer 4 UI — fakes: none (CP-481).
- `no_rise_starts_while_stopped_or_inside_an_entering_panel_and_an_entrance_cancels_a_rise_inside_it` — layer 4 UI — fakes: none (CP-481, CP-487).
- `no_keyframe_holds_a_colour_and_only_the_entrance_holds_opacity` — layer 4 UI — fakes: none — over every running animation's keyframes: no colour or background colour property, and `opacity` only in the entrance, rising once. The water lines' `background-position` is movement, not colour, and is admitted by name (CP-500).

#### Held by review

- DESIGN.md's values not named by a test above (the hop's 36px and 1.1 s, the swing's 5° and 3.4 s, the water's 9 s) — read `timings.ts` against DESIGN.md § Motion.

#### Implement

Infer from failing tests.

# Hint: `effects.ts` — the one place `animate(` is called. Keep every `Animation` it starts in a set, and drop finished or cancelled ones. "Stop" is `cancel()` on every animation, never `pause()`: a cancelled animation leaves its element at the stylesheet's resting geometry, which is CP-483's resting state by construction, and a paused one would be frozen part way.
#
# Hint: `ambient.ts` — every keyframe list starts and ends at the resting pose, so cancelling at any moment lands on rest: drift `translate` 0 → up to 90px → 0, ease-in-out, each cloud its own period spread across 38–60 s and its own start phase (a negative `delay`); hop `translate` 0 → −36px → 0, 1.1 s; swing `rotate` 0 → 5° → 0 → −5° → 0, 3.4 s; water lines `background-position` by one stripe period (46px), 9 s linear. All endless. Animate `translate` and `rotate`, never `transform`, so a motion composes with the depth transform an object already has. Track attached elements in a `WeakSet`; on `attachScene`, start only elements not yet running, so a newer view restarts nothing. When motion starts again, restart every attached element still connected.
#
# Hint: `turn.ts` — the scene element alone turns. On each `pointermove` while motion runs, replace the turn animation with one from the turn now drawn (read from the computed transform) to the target, `transform: perspective(1100px) rotateX(…) rotateY(…)`, 300 ms ease-out, `fill: "forwards"`; the target is the pointer's offset from the window's centre, as a fraction of half its width or height, times 7°, clamped to 7°, signed so the scene faces the pointer. On the pointer leaving the window (`pointerleave` or `mouseleave` on `documentElement`, `mouseleave` on `document`, as QA's step sends them, and `mouseout` with no `relatedTarget`) animate back to unturned, then cancel, so the resting scene holds no animation. The scene's stylesheet gives it no transform of its own.
#
# Hint: `entrance.ts` — each panel `i`: `translate` 0 22px → 0 with `opacity` 0 → 1, 0.8 s, `cubic-bezier(0.2, 0.7, 0.2, 1)`, `delay` = min(i × 60, 300) ms, `fill: "backwards"` so a waiting panel is not drawn at rest early. `translate`, not `transform`, because the part columns already carry a turned `transform`. The panel that holds `document.activeElement` when the entrance starts enters by its rise alone, at full opacity. Finish on the first `keydown`, `pointerdown`, `wheel` or `focusin`, listened for in the capture phase on the page and never cancelled or prevented, so the key or press still does its own work: `finish()` every entrance animation. Starting an entrance cancels any rise inside its panels. QA's note: the turned-frame checks read geometry soon after the project opens, so the starting offset must leave every part inside the window and its column.
#
# Hint: `rise.ts` — `translate` 0 8px → 0, 240 ms, opacity untouched. Not started while motion is stopped, or for a line inside a panel whose entrance is running. A later view leaves the line's element in place, so a rise is never restarted.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/unit/motion-state.test.ts tests/ui/motion.test.ts tests/architecture` and `pnpm --dir products/ka-desk/web exec tsc --noEmit`.

Pass criteria: this task's tests pass; the import, cycle and `animate(` checks pass over `web/src/motion/`.

### Task 7: Draw the still clouds, water lines, lanterns and balls (`web/src/view/scene.ts`, `web/src/style.css`)

**Dependencies:** Task 5

**What to build:** the scene gains the things motion will move, all still.

- At least two clouds, each carrying `data-scene-object="cloud"`, wholly in the sky band with a hard edge, behind every part, drawn in every state of the scene including the empty one. They carry no word and no name.
- A lantern mark at each gate and a ball mark on each stone the view marks `running`: an element with `data-scene-object="mark"`, `data-scene-mark="lantern"` or `"ball"`, and `data-scene-for` the gate's or step's name, held inside its gate or stone. A mark goes when its stone stops being marked.
- The water's lines become a child element of the water.
- Whatever will move is an element *inside* the element carrying `data-scene-object`, never that element, marked `data-motion` = `travel` (water lines) | `drift` (cloud) | `hop` (ball) | `swing` (lantern). The scene element itself carries `data-motion="turn"`.
- The stylesheet keeps `animation: none` and `transition: none` on every element, and gives the scene no transform of its own.

#### Behaviours to verify (developer adds to `web/tests/ui/scene.test.ts` and `web/tests/ui/reflow-and-contrast.test.ts`)

- `every_scene_draws_at_least_one_cloud_wholly_above_the_horizon_with_no_reading_too` — layer 4 UI — fakes: mock bridge (CP-472).
- `each_gate_carries_lantern_marks_naming_it` — layer 4 UI — fakes: mock bridge.
- `a_ball_mark_stands_on_each_stone_marked_running_and_on_no_other` — layer 4 UI — fakes: mock bridge — including a newer view that unmarks a stone (CP-473).
- `two_running_stones_carry_two_balls` — layer 4 UI — fakes: mock bridge.
- `clouds_and_marks_hold_nothing_focusable_and_a_press_on_a_ball_reaches_what_is_in_front` — layer 4 UI — fakes: mock bridge (CP-490).
- `each_moving_element_sits_inside_its_scene_object_and_carries_its_motion_mark` — layer 4 UI — fakes: mock bridge — the four `data-motion` values, and `turn` on the scene.
- `the_header_and_every_part_draw_on_opaque_paper_so_no_cloud_or_turn_is_their_ground` — layer 4 UI — fakes: mock bridge — header and each part have an opaque background (CP-489). It may pass already; it is here to keep it so.
- Modify: the `objects()` helper selects stones, gates and posts by `data-scene-object`, since marks now carry `data-scene-for` too; `an_empty_scene_holds_no_stone_gate_or_post` admits the clouds beside the fixed kinds. Each keeps asserting what it asserted.

#### Implement

Infer from failing tests.

# Hint: draw the clouds after the stones, gates and posts, so each object keeps its place among the scene's children, which the stylesheet's left–right `:nth-child` alternation reads. Draw the water's lines as a child element of the water (the stylesheet's `.scene-water::before` rule moves to it), so they can be moved without moving the water. Lantern and ball marks are children of their gate and stone, each with an inner moving element.
#
# Hint: stylesheet — keep `animation: none` and `transition: none` on every element, and say in the header comment that every animation is started by `web/src/motion/`. Clouds sit wholly in the sky band, with a hard edge, behind every part.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/scene.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/reduced-motion.test.ts tests/ui/styles.test.ts tests/ui/frame.test.ts`.

Pass criteria: this task's tests pass and the named files have no new failures.

### Task 8: The pause control, and the page wired to motion (`web/src/view/pause-control.ts`, `web/src/view/header.ts`, `web/src/view/renderer.ts`, `web/src/view/panel.ts`, `web/src/view/shared-controls.ts`, `web/src/view/project-view.ts`, `web/src/view/scene.ts`, `web/src/view/setup-screens.ts`, `web/src/view/project-list.ts`, `web/src/style.css`, `web/src/main.ts`)

**Dependencies:** Task 5, Task 6, Task 7

**What to build:**

- `createRenderer(root: HTMLElement, bridge: DeskBridge, motion: Motion): Renderer`; `main.ts` passes `createMotion(window)`.
- `Surface` gains `motion: Motion` (only the type changes in `shared-controls.ts`).
- `BodyPanel` gains `panels: () => readonly HTMLElement[]`, the body's reading panels in reading order: the project view's five part sections; a setup screen's one panel; the project list's panel surfaces as drawn.
- The header carries the "Pause motion" control on every screen, as its last child and last keyboard stop, with the two lines beside it; labels come from the view. The header wraps and stays above the list layer.
- The renderer hands `view.reduced_motion` to motion before it draws anything. A screen opens when the body's screen changes, or the project view's instance or project changes; it then asks for the entrance, after focus has landed, including the focus `layer.update` moves (TL Review Notes). Opening or closing the list layer or a confirmation asks for nothing.
- A change line that appears on a later update of a part's lines is handed to `motion.rise`.
- The scene calls `motion.attachScene` after each update.
- The view starts no animation and never calls `animate(`.
- Test support: `mountRenderer` hands `createMotion(window)`; `support/dom.ts`'s surface carries a motion controller; `renderer.test.ts`'s direct `createRenderer` call gets the third argument.

#### Behaviours to verify (developer adds to `web/tests/ui/header.test.ts`, `frame.test.ts`, `motion.test.ts`; `web/tests/e2e/no-network.spec.ts`)

- `pause_motion_is_the_headers_last_control_on_every_screen_and_with_the_list_layer_open` — layer 4 UI — fakes: mock bridge; the real controller (CP-482).
- `a_press_enter_or_space_toggles_it_and_aria_pressed_follows` — layer 4 UI — fakes: as above — and its target meets DESIGN.md's *Action* minimum.
- `motion_paused_and_motion_reduced_stand_beside_it_while_each_holds_and_both_when_both_do` — layer 4 UI — fakes: as above (CP-486).
- `its_label_comes_from_the_view` — layer 4 UI — fakes: as above.
- `with_pause_and_reduced_on_over_the_list_layer_the_header_wraps_covers_no_part_or_layer_content_and_hides_no_focus_ring` — layer 4 UI — fakes: as above (CP-482).
- `nothing_runs_on_any_body_with_pause_on_or_with_reduced_motion_on` — layer 4 UI — fakes: as above — over `eachBody` with motion otherwise running (`reduced_motion: false`): no CSS animation or transition and nothing running in `document.getAnimations()` (CP-483, CP-485, CP-492 a).
- `reduced_motion_turned_on_and_off_while_running_stops_and_restarts_only_the_recurring_motions` — layer 4 UI — fakes: as above — with the words shown while on; no part or line holds an animation afterwards; with the control on, turning reduced off starts nothing (CP-486, CP-492 b).
- `the_background_keeps_moving_for_each_of_the_four_waiting_kinds_and_stops_under_pause_or_reduced` — layer 4 UI — fakes: as above — a stopped question, a gone walk, a choice only the owner makes, a waiting definition document, each as a line of the waiting part; water, clouds, ball and lanterns each run (CP-492 c).
- `controls_act_and_the_focus_ring_stays_visible_during_the_entrance_a_rise_and_the_turn` — layer 4 UI — fakes: as above — pressing "Copy path" calls the bridge at the press; the focused control's panel is fully opaque and points just inside the ring's outer edge hit the control or its ring at `elementFromPoint` (CP-488, CP-492 d).
- `opening_a_screen_runs_the_entrance_on_its_panels_in_reading_order` — layer 4 UI — fakes: as above — focus lands on the same element as with motion stopped (CP-479, CP-480).
- `a_newer_view_of_the_same_screen_and_project_runs_no_entrance_and_neither_does_the_list_layer` — layer 4 UI — fakes: as above.
- `switching_project_from_the_list_layer_runs_the_entrance_after_focus_has_moved` — layer 4 UI — fakes: as above — the entrance is still running when `draw` returns.
- `a_change_line_that_appears_in_a_newer_view_rises_once_and_an_age_change_does_not_move_it` — layer 4 UI — fakes: as above — withdrawn replaced by back rises; a line present when the screen opens takes the entrance only; with pause on it appears at once (CP-481, CP-487).
- `the_turn_moves_no_part_no_header_and_no_trail_band` — layer 4 UI — fakes: as above (CP-478).
- `pausing_mid_motion_leaves_every_element_where_reduced_motion_draws_it` — layer 4 UI — fakes: as above — during the entrance, the turn, a hop, a swing and a drift (CP-483).
- `the_words_and_controls_are_the_same_with_motion_running_and_stopped` — layer 4 UI — fakes: as above — apart from "Motion paused" / "Motion reduced by macOS" themselves (CP-487).
- In `no-network.spec.ts`: on each screen the run draws, press "Pause motion", assert it turns on, press again, assert off — layer 5 End-to-End — fakes: the scripted servers, font hosts blocked, as today (CP-496).
- Modify any assertion that a screen's banner is its heading alone, or holds no button: it now holds the heading and the pause group, and no project controls. Existing layer-4 tests keep drawing a still page through `reduced_motion: true`. A layer-5 check that reads a part's geometry right after a screen opens waits for the parts to stand at rest first; its assertion is unchanged.

#### Implement

Infer from failing tests.

# Hint: `pause-control.ts` and `header.ts` — a native `<button type="button">` whose text is `controls.pause_motion`, with `aria-pressed` from `MotionState.paused`; the two words are spans before it, present only while their state holds. The group is the header's last child: the project controls are inserted before it when the project view appears, so the control stays the last keyboard stop. The header stays above the list layer (it already is) and wraps.
#
# Hint: `renderer.ts` — in `draw`, hand `view.reduced_motion` to motion first, before anything is drawn. A screen opens when the body's screen changes or the project view's instance and project change; focus the first control as today, and only after that, and after `layer.update`, call `enter(panel.panels())`. Opening or closing the list layer or a confirmation calls nothing.
#
# Hint: `project-view.ts` — a line list knows whether it has drawn once; on a later update, a line it creates whose `marks_change` is true is handed to `surface.motion.rise`.
#
# Hint: `scene.ts` — call `motion.attachScene(element)` after each update.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui tests/architecture`, `pnpm --dir products/ka-desk/web exec tsc --noEmit`, and `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/no-network.spec.ts tests/e2e/look-and-read.spec.ts tests/e2e/project.spec.ts`. Then, from `products/ka-desk/.behave`: `uv run --locked behave features/ka_desk_sets_the_scene_moving.feature features/ka_desk_lets_the_owner_pause_motion.feature features/ka_desk_draws_the_scene_behind_the_project_view.feature features/ka_desk_stands_the_project_view_in_its_turned_frame.feature`.

Pass criteria: this task's tests pass, and the named UI, architecture, end-to-end and scenario runs have no failures.
