# Change Design — Set the scene moving, and let the owner stop it

**Date:** 2026-12-10
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the header's "Pause motion" control on every screen, and the two lines that stand beside it, one while motion is paused and one while macOS asks for reduced motion
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build crosses three units and seven modules in a fixed order (the core's port and view record, the native adapter and the composition root, the bridge's types, the motion module, the view, the page's composition root), with two atomic-landing edges.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`

Paths below are relative to the product's folder, `project.md` `Product path:` (`products/ka-desk`).

---

## 1. Change Summary

macOS's reduced-motion setting is read by a new `native-services` adapter in `ka-desk-app`, behind a
new core port, once when the desk opens and again on every follow tick, on every screen. The core
holds it in the session and sends it in every view, with the three words of the pause control. The
core also marks, in the view, the scene's stones whose step *Running now* shows as running, and each
change line, so the page decides nothing a journey rule decides. On the page, a new
`web/src/motion/` holds the pause toggle and the setting, and is the one place every animation
starts: the scene's recurring motions (water lines, clouds, running ball, lanterns), its turn toward
the pointer, a screen's panel entrance and a change line's rise. When motion stops, motion cancels
every animation it started, so each element returns to the resting geometry the stylesheet draws,
and nothing is frozen part way. The view draws the clouds, the water's lines, the lanterns and the
balls as still elements, marks the elements motion moves, draws the "Pause motion" control at the
header's end, and tells motion when a screen opens and when a change line appears. The pause state is
never sent to the core and never saved. No crate and no package is added.

---

## 2. Blast Radius

The parts table is `docs/SDD.md` § 3. Each new piece of logic is placed below by its owning part.
The modules are those of `docs/nfdr.md` § 1.2.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` (`domain`, `ports`) | Modified | **Core ↔ `native-services` seam:** a new port, `MotionSetting`, with one method that answers whether macOS asks for reduced motion now; `DeskPorts` gains it as its twelfth port. **No part owns the preference in the core** (kind (e), § Architect Review Notes): the session holds it as `reduced_motion`, read by `Desk::open` before the first publish and at the head of every follow tick, before the tick's first-look check, so it is followed on every screen; a tick that reads a changed value publishes. **`project-view` (renderable view records):** `View` gains `reduced_motion: bool`, always present; `Controls` gains the three words of the pause control; `SceneObject` gains `running: bool`, true exactly on the stones of the change *Running now* shows as running, absent from the JSON when false; `Line` gains `marks_change: bool`, true exactly on the change lines of CP-439, absent when false; each change line is keyed by its kind, `changed-withdrawn` or `changed-back`, so replacing one with the other is a new item. The three words join `domain/words.rs`. |
| `crates/ka-desk-core` (unit) | Modified | Its required architecture test is owed by the doctrine and **handed on again** as a packet departure in `deferred_decisions.md` (§ Architect Review Notes). The change adds no import cycle: `domain/desk/motion.rs` imports `super::Desk` as every other child of `desk` does, and `desk.rs` imports nothing back from it; `changed.rs` gains no import. |
| `crates/ka-desk-app/src/adapters/` | Modified | **`native-services` (reduced motion):** a new adapter, `reduced_motion`, implementing `MotionSetting`: the release reader asks `NSWorkspace` whether the display should reduce motion; the test build's scripted reader, behind `#[cfg(feature = "test-bridge")]`, answers from the file `KA_DESK_TEST_REDUCED_MOTION` names (on while its first line reads `on`; off while it reads anything else, is empty or is absent; a file that is there and cannot be read reads as off, with one `warn` line). It joins QC-12's list as the one owner of reading macOS's reduced-motion setting. |
| `crates/ka-desk-app/src/main.rs` | Modified | **`app-entry`:** the release build hands the desk the `NSWorkspace` reader; the test build reads `KA_DESK_TEST_REDUCED_MOTION` through `test_variable` and hands the desk the scripted reader with the shared log. |
| `crates/ka-desk-app/src/entrypoints/` | Unchanged | No command is added: the pause state stays on the page, and the registered commands stay seven (CP-494). |
| `crates/ka-desk-app` library (unit) | Modified | It has an architecture test (`tests/architecture.rs`), so none is owed; the change extends it (§ 5). |
| `web/src/bridge/` | Modified | **`surface-bridge`:** `port.ts`'s `View`, `Controls`, `SceneObject` and `Line` types gain the four fields above. No adapter changes. |
| `web/src/motion/` | New | **`motion-controller`:** the pause toggle and the setting; the effective state the view reads; every animation the page runs, started through one `animate(` call site: the recurring scene motions, the turn toward the pointer, the panel entrance with its first-input finish, and the change line's rise; and the cancel of all of them when motion stops. Imports nothing of the product but `web/src/logger.ts` (QC-9). |
| `web/src/view/` (with `web/src/style.css`) | Modified | **`view-renderer`:** draws the "Pause motion" control and the words beside it in the header, last; hands each view's `reduced_motion` to motion before it draws; asks motion for the entrance when a screen opens and for the rise when a change line appears; draws the clouds, the water's lines, a lantern pair at each gate and a ball on each stone marked running, as still elements, and marks the elements motion moves. It starts no animation (SDD § 3, the `view-renderer` row). The stylesheet keeps `animation: none` and `transition: none` on every element. |
| `web/src/main.ts` | Modified | The page's composition root makes the motion controller over `window` and hands it to the renderer. |
| `web/src/logger.ts` | Unchanged | — |
| The web package (unit) | Modified | It has its required architecture test (`web/tests/architecture/cycles.test.ts`, with `imports.test.ts` and `surface-reach.test.ts`), so none is owed. The new modules form no cycle: `motion/index.ts` imports its siblings and none of them imports it. |

**Transitive:** the core's public `View`, `Controls`, `SceneObject`, `Line` and `DeskPorts` change.
Their importers are `ka-desk-app` (the composition root builds `DeskPorts`; the adapters and
entrypoints use no changed field) and, across the JSON seam, `web/src/bridge/port.ts`. All are in
the table above.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| Core ↔ `native-services` port | `crates/ka-desk-core/src/ports/native.rs` | Declares the native-service ports the core is handed. | 400 lines (66 at base) |
| Core ↔ `native-services` port | `crates/ka-desk-core/src/ports.rs` | Re-exports the core's ports. | 400 lines (27 at base) |
| the desk (no part, kind (e)) | `crates/ka-desk-core/src/domain/desk.rs` | Holds the session behind one lock with the ports it works through. | 400 lines (180 at base) |
| the desk (no part, kind (e)) | `crates/ka-desk-core/src/domain/desk/motion.rs` (new) | Follows macOS's reduced-motion setting into the session on each tick. | 400 lines |
| the desk (no part, kind (e)) | `crates/ka-desk-core/src/domain/desk/following.rs` | Runs one follow tick over the open project. | 400 lines (337 at base) |
| `instance-session` | `crates/ka-desk-core/src/domain/session.rs` | Holds what the running session knows. | 400 lines (329 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/screen.rs` | Builds the view of every screen from the session. | 400 lines (220 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/view.rs` | Declares the view the page draws. | 400 lines (170 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/view/project.rs` | Declares the project view's records. | 400 lines (116 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/scene.rs` | Builds the scene record from the held readings. | 400 lines (76 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/changed.rs` | Gives a part its change line. | 400 lines (66 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` (only where it builds a `Line`) | Builds the project view's parts. | 400 lines (240 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/words.rs` | Holds every word the core shows. | 400 lines (284 at base) |
| `native-services` | `crates/ka-desk-app/src/adapters.rs` | Declares the adapter modules. | 400 lines (16 at base) |
| `native-services` | `crates/ka-desk-app/src/adapters/reduced_motion.rs` (new) | Reads macOS's reduced-motion setting through `NSWorkspace`. | 400 lines |
| `native-services` | `crates/ka-desk-app/src/adapters/reduced_motion/scripted.rs` (new) | Answers the reduced-motion setting from the test build's file. | 400 lines |
| `app-entry` | `crates/ka-desk-app/src/main.rs` | Composes the adapters into the desk for each build. | 400 lines (210 at base) |
| `surface-bridge` | `web/src/bridge/port.ts` | Declares the view's types and the bridge port. | 400 lines (183 at base) |
| `motion-controller` | `web/src/motion/index.ts` (new) | Assembles the motion controller behind one handle. | 400 lines |
| `motion-controller` | `web/src/motion/state.ts` (new) | Decides whether motion runs from the pause toggle with macOS's setting. | 400 lines |
| `motion-controller` | `web/src/motion/effects.ts` (new) | Starts every animation the page runs through one `animate(` call. | 400 lines |
| `motion-controller` | `web/src/motion/timings.ts` (new) | Holds the motion table's durations, distances with easings. | 400 lines |
| `motion-controller` | `web/src/motion/ambient.ts` (new) | Keeps the scene's recurring motions running on its marked elements. | 400 lines |
| `motion-controller` | `web/src/motion/turn.ts` (new) | Turns the scene toward the pointer. | 400 lines |
| `motion-controller` | `web/src/motion/entrance.ts` (new) | Runs a screen's panel entrance until it ends or the first input finishes it. | 400 lines |
| `motion-controller` | `web/src/motion/rise.ts` (new) | Rises a change line once into its resting place. | 400 lines |
| `view-renderer` | `web/src/view/pause-control.ts` (new) | Draws the "Pause motion" control with the words beside it. | 400 lines |
| `view-renderer` | `web/src/view/header.ts` | Draws the page's banner. | 400 lines (72 at base) |
| `view-renderer` | `web/src/view/renderer.ts` | Draws each view into the page. | 400 lines (128 at base) |
| `view-renderer` | `web/src/view/panel.ts` | Declares what a drawn body offers the renderer. | 400 lines (10 at base) |
| `view-renderer` | `web/src/view/shared-controls.ts` (the `Surface` type only) | Draws the controls every screen shares. | 400 lines (139 at base) |
| `view-renderer` | `web/src/view/project-view.ts` | Draws an open project's parts. | 400 lines (163 at base) |
| `view-renderer` | `web/src/view/scene.ts` | Draws the still scene from the view's scene record. | 400 lines (60 at base) |
| `view-renderer` | `web/src/view/setup-screens.ts` | Draws the setup screens' panel. | 400 lines (218 at base) |
| `view-renderer` | `web/src/view/project-list.ts` | Draws the project list. | 400 lines (99 at base) |
| `view-renderer` | `web/src/style.css` | Gives every element its resting look. | none — CSS is no registered language |
| page composition root | `web/src/main.ts` | Wires the bridge, the motion controller with the renderer. | 400 lines (50 at base) |

No touched file is over its budget at the base, and none needs a split. `following.rs` gains one
call, not the read itself, which is `desk/motion.rs`'s.

---

## 3. Sub-jobs

### Sub-job A — `crates/ka-desk-core`
**Scope:** the `MotionSetting` port, `DeskPorts.motion`, the session's `reduced_motion`, its read at
open and at each tick, the view's four new fields, the change lines' keys, and the three words.
**Exposes:**
- `ka_desk_core::MotionSetting` — `trait MotionSetting: Send + Sync { fn reduced(&self) -> bool; }`,
  `true` while macOS asks for reduced motion; `MockMotionSetting` under `test` / the `testing`
  feature, as the other native ports.
- `DeskPorts { …, motion: Box<dyn MotionSetting> }`.
- The view's JSON: `"reduced_motion": <bool>` on every view; `controls` gains
  `"pause_motion"`, `"motion_paused"`, `"motion_reduced"` (strings); a scene object may carry
  `"running": true`; a line may carry `"marks_change": true`; a change line's `"key"` is
  `"changed-withdrawn"` or `"changed-back"`.
**Depends on:** none

### Sub-job B — `crates/ka-desk-app/src/adapters/`
**Scope:** the `reduced_motion` adapter, release and scripted.
**Exposes:** `ka_desk_app::adapters::reduced_motion::WorkspaceReducedMotion` (unit struct,
`MotionSetting`); `ka_desk_app::adapters::reduced_motion::ScriptedReducedMotion::new(file: PathBuf,
log: Arc<dyn Log>)`, behind `test-bridge`.
**Depends on:** Sub-job A (`MotionSetting`, `Log`, `Warning`).

### Sub-job C — `crates/ka-desk-app/src/main.rs`
**Scope:** wires `motion` in both builds; the test build reads `KA_DESK_TEST_REDUCED_MOTION`.
**Exposes:** the test build's start contract gains that variable (`.behave/features/ka_desk.py`
item 2 already states it).
**Depends on:** Sub-job A (`DeskPorts.motion`), Sub-job B (the two readers).

### Sub-job D — `web/src/bridge/`
**Scope:** the four fields in `port.ts`.
**Exposes:** `View.reduced_motion: boolean`; `Controls.pause_motion`, `Controls.motion_paused`,
`Controls.motion_reduced: string`; `SceneObject.running?: boolean`; `Line.marks_change?: boolean`.
**Depends on:** none in code (the types mirror Sub-job A's JSON as stated here).

### Sub-job E — `web/src/motion/`
**Scope:** the motion controller.
**Exposes** (from `web/src/motion/index.ts`):
- `type MotionState = { readonly paused: boolean; readonly reduced: boolean }` — motion runs exactly
  while both are false.
- `type MotionPage` — the parts of the window motion listens on: its event target for
  `pointermove`, `keydown`, `pointerdown`, `wheel` and `focusin`, its width and height, and its
  `document` (for `documentElement`, `activeElement` and leave events). `main.ts` passes `window`.
- `type Motion = {`
  `togglePaused(): void;` — the control's press.
  `setReduced(reduced: boolean): void;` — the view's `reduced_motion`, every draw; a repeat of the
  current value does nothing.
  `onState(listener: (state: MotionState) => void): void;` — the listener is called at once with the
  current state, then on each change.
  `attachScene(scene: HTMLElement): void;` — after every draw of the scene; the element carrying
  `data-motion="turn"` is the scene itself, and the recurring motions are found inside it by
  `data-motion` = `travel` | `drift` | `hop` | `swing`.
  `enter(panels: readonly HTMLElement[]): void;` — a screen opened; the panels in reading order.
  `rise(line: HTMLElement): void;` — a change line appeared in a newer view of the same screen.
  `}`
- `createMotion(page: MotionPage): Motion`. The pause toggle starts off on every page load.
**Depends on:** none (imports only `web/src/logger.ts`, if it logs).

### Sub-job F — `web/src/view/` (with `web/src/style.css`)
**Scope:** the pause control, the header's order, the renderer's calls into motion, the still clouds,
water lines, lanterns and balls with their motion marks, `BodyPanel.panels()`, and the styles.
**Exposes:** `createRenderer(root: HTMLElement, bridge: DeskBridge, motion: Motion): Renderer`
(was two parameters); `Surface` gains `motion: Motion`; `BodyPanel` gains
`panels: () => readonly HTMLElement[]` — the body's reading panels in reading order (the project
view's five part sections; a setup screen's one panel; the project list's panel surfaces as drawn).
The page contract QA reads: a cloud is an element inside the scene carrying
`data-scene-object="cloud"`; a lantern or a ball is an element carrying `data-scene-object="mark"`,
`data-scene-mark="lantern"` or `"ball"`, and `data-scene-for` with the gate's or the step's name, held
inside its gate or stone; whatever moves is an element inside the element carrying
`data-scene-object`, never that element.
**Depends on:** Sub-job D (the types), Sub-job E (`Motion`, `MotionState`).

### Sub-job G — `web/src/main.ts`
**Scope:** `createMotion(window)`, handed to `createRenderer`.
**Exposes:** nothing.
**Depends on:** Sub-job E, Sub-job F.

**Build sequence:**
```
Parallel start: A, D, E
After A: B
After A + B: C
After D + E: F
After F: G
```

**Atomic-landing edges:**
- `A (DeskPorts.motion) + C` — no green point between them: the new field leaves the composition
  root's `DeskPorts` literals incomplete, so `ka-desk-app` does not build until C wires it, and C
  needs B's readers.
- `F (createRenderer's third parameter) + G` — no green point between them: the page's composition
  root calls the renderer, so until G hands the controller in, the test build's page fails at its
  first draw and every layer-5 and layer-7 run fails with it.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `MotionSetting`, `DeskPorts.motion` | None |
| A — read at open, at each tick | In `Desk::open`, set the session's value from the port before the first `screen(…)`, so a launch with reduced motion on never draws a moving first view. At each tick, read the port with the lock released, compare-and-set in one `adjust`, and publish only when it changed; call this before `follow_once`'s first-look return, which stays as it is. |
| A — view fields, change-line keys, words | `running` and `marks_change` are skipped in the JSON when false (`skip_serializing_if`), as the view's other unset fields are; `reduced_motion` is always written. Set `running` in `scene_of` from the same `change_status` value the stones are taken from, so a stone is marked running by the status that draws it, never by its kind. Key the change line by the `JourneyChange` variant it is built from. |
| B — `WorkspaceReducedMotion` | `objc2-app-kit`'s `NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()`, a safe call under the crate's default `NSAccessibility` feature and the `NSWorkspace` feature already named, so no manifest line and no `unsafe` (the workspace forbids it). The follow thread has no autorelease pool, so make the call inside `objc2::rc::autoreleasepool`. The call answers a `bool` and cannot fail, so there is no failure to continue past and no `warn` line. |
| B — `ScriptedReducedMotion` | `folder_dialog/scripted.rs` is the pattern: read the file on every call; `NotFound` is off with no line; any other read error is off with one `Warning` (`adapter: "reduced_motion"`, `failed: "read_the_setting_file"`, `continuing_because:` that the test build's setting reads as off when its file cannot be read, context the path and the error category). On while the first line is exactly `on`. |
| C — wiring | None |
| D — types | None |
| E — `state.ts` | None |
| E — `effects.ts` | The one place `animate(` is called. Keep every `Animation` it starts in a set, and drop finished or cancelled ones. "Stop" is `cancel()` on every animation, never `pause()`: a cancelled animation leaves its element at the stylesheet's resting geometry, which is CP-483's resting state by construction, and a paused one would be frozen part way. |
| E — `ambient.ts` | Every keyframe list starts and ends at the resting pose, so cancelling at any moment lands on rest: drift `translate` 0 → up to 90px → 0, ease-in-out, each cloud its own period spread across 38–60 s and its own start phase (a negative `delay`); hop `translate` 0 → −36px → 0, 1.1 s; swing `rotate` 0 → 5° → 0 → −5° → 0, 3.4 s; water lines `background-position` by one stripe period (46px), 9 s linear. All endless. Animate `translate` and `rotate`, never `transform`, so a motion composes with the depth transform an object already has. Track attached elements in a `WeakSet`; on `attachScene`, start only elements not yet running, so a newer view restarts nothing. When motion starts again, restart every attached element still connected. |
| E — `turn.ts` | The scene element alone turns. On each `pointermove` while motion runs, replace the turn animation with one from the turn now drawn (read from the computed transform) to the target, `transform: perspective(1100px) rotateX(…) rotateY(…)`, 300 ms ease-out, `fill: "forwards"`; the target is the pointer's offset from the window's centre, as a fraction of half its width or height, times 7°, clamped to 7°, signed so the scene faces the pointer. On the pointer leaving the window (`pointerleave` or `mouseleave` on `documentElement`, `mouseleave` on `document`, as QA's step sends them, and `mouseout` with no `relatedTarget`) animate back to unturned, then cancel, so the resting scene holds no animation. The scene's stylesheet gives it no transform of its own. |
| E — `entrance.ts` | Each panel `i`: `translate` 0 22px → 0 with `opacity` 0 → 1, 0.8 s, `cubic-bezier(0.2, 0.7, 0.2, 1)`, `delay` = min(i × 60, 300) ms, `fill: "backwards"` so a waiting panel is not drawn at rest early. `translate`, not `transform`, because the part columns already carry a turned `transform`. The panel that holds `document.activeElement` when the entrance starts enters by its rise alone, at full opacity (§ Architect Review Notes). Finish on the first `keydown`, `pointerdown`, `wheel` or `focusin`, listened for in the capture phase on the page and never cancelled or prevented, so the key or press still does its own work: `finish()` every entrance animation. Starting an entrance cancels any rise inside its panels. QA's note: the turned-frame checks read geometry soon after the project opens, so the starting offset must leave every part inside the window and its column. |
| E — `rise.ts` | `translate` 0 8px → 0, 240 ms, opacity untouched. Not started while motion is stopped, or for a line inside a panel whose entrance is running. A later view leaves the line's element in place, so a rise is never restarted. |
| F — `pause-control.ts`, `header.ts` | A native `<button type="button">` whose text is `controls.pause_motion`, with `aria-pressed` from `MotionState.paused`; the two words are spans before it, present only while their state holds. The group is the header's last child: the project controls are inserted before it when the project view appears, so the control stays the last keyboard stop. The header stays above the list layer (it already is) and wraps. |
| F — `renderer.ts` | In `draw`, hand `view.reduced_motion` to motion first, before anything is drawn. A screen opens when the body's screen changes or the project view's instance and project change; then focus the first control as today, and only after that call `enter(panel.panels())`. Opening or closing the list layer or a confirmation calls nothing. |
| F — `project-view.ts` | A line list knows whether it has drawn once; on a later update, a line it creates whose `marks_change` is true is handed to `surface.motion.rise`. |
| F — `scene.ts` | Draw the clouds after the stones, gates and posts, so each object keeps its place among the scene's children, which the stylesheet's left–right `:nth-child` alternation reads. Draw the water's lines as a child element of the water (the stylesheet's `.scene-water::before` rule moves to it), so they can be moved without moving the water. Lantern and ball marks are children of their gate and stone, each with an inner moving element. Call `motion.attachScene(element)` after each update. |
| F — `style.css` | Keep `animation: none` and `transition: none` on every element, and say in the header comment that every animation is started by `web/src/motion/`. Clouds sit wholly in the sky band, with a hard edge, behind every part. |
| G — `main.ts` | None |

---

## 5. Test Additions

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `crates/ka-desk-core/src/domain/desk/tests.rs` (and its port builder) | 1 — Unit | `MockMotionSetting` through `DeskPorts`, with the other mocks as today | New: `the_first_view_carries_the_setting_read_before_it_is_published` (CP-485, CP-499); `a_tick_that_reads_a_changed_setting_publishes_it_before_the_first_look_ends` (CP-486, on the checking screen); `a_tick_that_reads_the_same_setting_publishes_nothing`. Modify every `DeskPorts` builder to hand a motion port. |
| A | `crates/ka-desk-core/src/domain/screen/tests.rs` | 1 — Unit | none | New: `every_screen_carries_the_three_motion_words_and_the_setting` (CP-482, CP-485). |
| A | `crates/ka-desk-core/src/domain/scene/tests.rs` | 1 — Unit | none | New: `the_stones_of_a_running_change_are_marked_running`; `gates_and_posts_are_never_marked_running` (CP-473; covers the second Example by construction: a stone not marked running draws no ball, row F-scene). |
| A | `crates/ka-desk-core/src/domain/project_screen/tests.rs`, `desk/following/tests.rs` | 1 — Unit | none | New: `a_change_line_is_keyed_by_its_kind_and_marks_a_change`; `no_other_line_marks_a_change` (CP-481). Modify the lookups of key `"changed"` to the two new keys; each keeps asserting what it asserted. |
| A | `crates/ka-desk-core/src/domain/view/tests.rs` | 1 — Unit | none | New: `reduced_motion_is_always_written`; `running_and_marks_change_are_absent_when_false` (the JSON seam Sub-job D mirrors). |
| B | `crates/ka-desk-app/tests/reduced_motion.rs` (new) | 2 — Integration | the scripted reader's file in the test's temporary folder; the two fake log sinks of `tests/logger.rs` | `absent_empty_or_off_reads_off`; `on_reads_on`; `a_change_to_the_file_is_followed_on_the_next_read` (CP-486); `an_unreadable_file_reads_off_with_one_warn_line_in_both_sinks` (CP-495, the Example "meets a failed read once": the adapter, the failure, why continuing is correct, the path and category only). |
| B | `crates/ka-desk-app/tests/architecture.rs` | 6 — Architecture | none: it reads the source tree | Modify: `std::fs`'s test-build exceptions gain `adapters/reduced_motion/scripted.rs`, declared behind the feature; the behind-the-feature list gains `("adapters/reduced_motion.rs", "scripted")`. New: `the_reduced_motion_call_is_named_only_in_reduced_motion` — `accessibilityDisplayShouldReduceMotion` in `adapters/reduced_motion.rs` alone (QC-12, CP-495, CP-499). `env_var_is_named_only_in_main` holds unchanged for the new variable (QC-25). |
| C | `crates/ka-desk-app/tests/common/composed.rs`, `tests/native_fakes.rs`, `tests/responsiveness.rs` | 2 — Integration | a fixed motion port | Modify: hand `DeskPorts` its motion port. `tests/configuration.rs`'s command-list test stays as it is and still passes with seven commands (CP-494). `tests/settings_file.rs` stays as it is (CP-484). |
| C | `web/tests/e2e/support/test-build.ts` | 5 — End-to-End | — | Modify: start the test build with `KA_DESK_TEST_REDUCED_MOTION` naming a file in the scratch folder that does not exist (setting off). A layer-5 check that reads a part's geometry right after a screen opens waits for the parts to stand at rest first; its assertion is unchanged. |
| D | — | — | — | Covered by Sub-job A's view tests and Sub-job F's UI tests, which draw views of the new shape. |
| E | `web/tests/unit/motion-state.test.ts` (new) | 1 — Unit | none | `starts_with_the_control_off` (CP-484); `runs_only_while_neither_is_on`; `toggling_flips_paused_only`; `reduced_on_keeps_motion_stopped_whatever_the_toggle_says` (CP-486); `a_listener_hears_the_state_at_once_and_on_each_change_only` (NFDR § 9, layer 1, `web/src/motion/`'s state). |
| E, F | `web/tests/ui/motion.test.ts` (new) | 4 — UI | a mock bridge (`fakeBridge`); the real motion controller over the test page's `window` | QC-13's motion tests, with views carrying `reduced_motion: false` so motion runs: **(a)** on each body (`eachBody`), press "Pause motion": no element has a CSS animation or transition and `document.getAnimations()` holds none running; separately, each body drawn with `reduced_motion: true`: the same (CP-483, CP-485, CP-492 a). **(b)** a project view with motion running, then redrawn with `reduced_motion: true`: none running and "Motion reduced by macOS" shown; redrawn `false`: the recurring motions run again, no part section and no line holds an animation (no entrance or rise replayed); with the control on, redrawn `false`: none runs (CP-486, CP-492 b; Examples 16–18). **(c)** for each of FDR R-27's four waiting kinds, a project view whose waiting part holds a line for an item of that kind: water lines, clouds, ball and lanterns each hold a running animation with motion running, and none runs with pause on or with reduced on (CP-492 c). **(d)** during the entrance, during a rise and during the turn: pressing "Copy path" calls the bridge at the press, and the focused control's ring is wholly visible — its panel fully opaque, the points just inside the ring's outer edge hit the control or its ring at `elementFromPoint` (CP-480, CP-488, CP-492 d; Example 20). |
| E, F | `web/tests/ui/motion.test.ts` (new) | 4 — UI | as above | Entrance: a screen's opening runs it on its panels in reading order, each delay min(i × 60, 300) ms; Tab, a pointer press and a wheel each finish it at once with every panel at rest and fully opaque; a pointer that only moves does not; a newer view of the same screen and project runs none; the project view coming to show another project runs it; opening and closing the list layer runs none; the panel holding focus enters at full opacity; focus is where it is with motion stopped (CP-479, CP-480; Examples 5–8). Rise: a change line that appears in a newer view rises once, ends within 240 ms with a later view drawn during it, and is never transparent; an age-only change does not move; withdrawn → back rises; a change line present when a screen opens takes the entrance, not the rise; with pause on it appears at once and nothing moves (CP-481, CP-487; Examples 9, 14). Turn: moving the pointer to each edge turns the scene, never past 7°, while every part, the header and the trail band keep their boxes; leaving the window returns it to unturned; with pause on, moving the pointer turns nothing (CP-478; Example 4). Pause mid-motion: pressing at any moment of the entrance, the turn, a hop, a swing and a drift leaves every element at the box it has when drawn with `reduced_motion: true` (CP-483; Examples 11, 12). Words: the body's text and its controls in order are the same with motion running and stopped (CP-487; Example 19). Flashes: no running animation's keyframes hold a colour or background property, and only the entrance holds `opacity`, rising once (CP-500; Example 22). |
| F | `web/tests/ui/header.test.ts` | 4 — UI | a mock bridge; the real motion controller | New: `pause_motion_is_the_headers_last_control_on_every_screen_and_with_the_list_layer_open` (CP-482; Example 10); `a_press_enter_or_space_toggles_it_and_aria_pressed_follows`; `motion_paused_and_motion_reduced_stand_beside_it_while_each_holds_and_both_when_both_do` (CP-486; Example 17); `its_label_comes_from_the_view`. Modify any assertion that a screen's banner is its heading alone: the heading and the pause group, and no project controls. |
| F | `web/tests/ui/frame.test.ts` | 4 — UI | a mock bridge; the real motion controller | New: `with_pause_and_reduced_on_over_the_list_layer_the_header_wraps_covers_no_part_or_layer_content_and_hides_no_focus_ring` (CP-482; Example 13). |
| F | `web/tests/ui/scene.test.ts` | 4 — UI | a mock bridge; the real motion controller | New: `every_scene_draws_at_least_one_cloud_wholly_above_the_horizon_with_no_reading_too` (CP-472; Example 3); `each_gate_carries_lantern_marks_naming_it`; `a_ball_mark_stands_on_each_stone_marked_running_and_on_no_other`; `two_running_stones_carry_two_balls` (CP-473; Examples 1, 2); `clouds_and_marks_hold_nothing_focusable_and_a_press_on_a_ball_reaches_what_is_in_front` (CP-490; Example 23). Modify: the `objects()` helper selects stones, gates and posts by `data-scene-object` (marks now carry `data-scene-for`); `an_empty_scene_holds_no_stone_gate_or_post` admits the clouds beside the fixed kinds. Each keeps asserting what it asserted. |
| F | `web/tests/ui/reflow-and-contrast.test.ts` | 4 — UI | as today | New: `the_header_and_every_part_draw_on_opaque_paper_so_no_cloud_or_turn_is_their_ground` — covers CP-489's measure by construction (Example 21): the scene is never the ground of a line, a control's outline or the focus ring, so its lightest and darkest colours over every motion do not reach them. |
| F | `web/tests/ui/support/renderer.ts`, `support/fixtures.ts` | 4 — UI | — | Modify: `mountRenderer` hands `createMotion(window)` to `createRenderer`; `viewOf` defaults `reduced_motion: true`, matching the `ui` project's emulated reduced motion, and carries the three control words. `reduced-motion.test.ts` keeps its assertion over views that say reduced motion is on. |
| F | `web/tests/e2e/no-network.spec.ts` | 5 — End-to-End | the scripted servers and fonts blocked, as today | New: on each screen the run draws, press "Pause motion" and assert it turns on, then off (CP-496; Example 30). |
| G | — | — | — | Covered by every layer-5 and layer-7 run, which start the page through `main.ts`. |
| — | `web/tests/architecture/` (`imports`, `surface-reach`, `cycles`) | 6 — Architecture | none | No change: QC-9's loop now runs over real files, and `animate(` and `console.` stay inside `motion/` and `logger.ts` (CP-491, CP-493; Examples 24, 26). |

**Retired assertions.** None is dropped. The core's lookups of `"changed"` move to the two kind keys and
keep their clauses. `scene.test.ts`'s closed set gains clouds, as QA's Behave steps did (Gap 11).
`architecture.rs`'s two `std::fs` exceptions become three, and its "fails when an exception stops naming
`std::fs`" clause covers the third. `reduced-motion.test.ts` keeps proving that nothing runs with reduced
motion on; what turns it on is now the view's `reduced_motion`, not the emulated media query, and
`motion.test.ts` (a) proves the same with motion otherwise running.

**Examples not mapped to a row above:** Example 15 (the pause is not kept) — `motion-state.test.ts`
`starts_with_the_control_off`, `settings_file.rs` unchanged, and QA's Behave scenario; Example 25 —
`motion.test.ts` itself; Example 27 — `configuration.rs` unchanged; Example 28 — `architecture.rs`'s new
test; Examples 31 and 32 — the reviews in § Architect Review Notes; Example 33 — the close's
`behave .behave` run (CP-501).

---

## Testing the change from outside the code

- Motion, the pause control and the live reduced-motion setting — reached through the browser way in
  (`docs/nfdr.md` § 9, `Behave way in: browser`): a scenario starts the test build with
  `KA_DESK_TEST_REDUCED_MOTION` naming a file that stands for macOS's setting, writes `on` or `off` to
  it while ka-desk runs, and reads the page in Chromium: clouds as `data-scene-object="cloud"`,
  lanterns and balls as marks with `data-scene-mark` and `data-scene-for`, moving only inside the
  element that carries `data-scene-object`; the turn from the sky's and horizon's faces; the parts
  frame by frame; and the banner's button named "Pause motion" with `aria-pressed` and the words
  beside it. QA's committed scenarios already read exactly this contract.

---

## Records this change makes false

- `docs/nfdr.md` QC-12 — the list of `ka-desk-app`'s adapters has no owner of reading macOS's
  reduced-motion setting, and the `std::fs` exceptions are "the test build's scripted folder chooser and
  recorded help service" → add "`reduced_motion` owns reading macOS's reduced-motion setting"; the
  test build's scripted reduced-motion setting also names `std::fs`, inside `reduced_motion`, behind
  the feature; the check also asserts where the reduced-motion call is named. The same for QC-12's row
  in the checks table ("`std::fs`'s two test-build exceptions" → three).
- `docs/nfdr.md` QC-20 — its *verified by* names two test-build files that name `std::fs` → three,
  adding the scripted reduced-motion setting inside `reduced_motion`.
- `docs/nfdr.md` QC-25 — the set of entry points lacks macOS's reduced-motion setting (one yes or no,
  read by `reduced_motion`), and names "the three `KA_DESK_TEST_*` variables" → four, adding
  `KA_DESK_TEST_REDUCED_MOTION`, naming the file that stands for the setting, whose first line alone is
  read.
- `docs/threats.md` § trust boundaries — "the three `KA_DESK_TEST_*` variables" → four; and a new
  boundary: macOS's reduced-motion setting → the `reduced_motion` adapter, where one yes or no crosses.
- `docs/nfdr.md` § 9, the bullet on what no automated layer reaches — the release reader of macOS's
  reduced-motion setting joins it: no test drives macOS's setting, so the owner's release check that
  motion works covers it, as it covers the help handoff.

---

## Architect Review Notes

**Reviews held at this stage.**
- **QC-2 (the change touches `web/src/view/`) — passes.** The view draws what the view gives, in the
  order given: the ball from the core's `running` mark, the rise from the core's `marks_change` mark
  and keys, the lanterns from the object's kind (a gate is an open station by `SceneKind`), and the
  clouds and water lines as fixed parts of the sky and water that stand for nothing. Motion is handed
  elements, marks and one yes or no, and never the view record (QC-9). Nothing is sorted, filtered or
  derived from journey state.
- **QC-24 — passes; no crate or package is added.** `objc2-app-kit` is already a dependency with
  `NSWorkspace`, and the reduced-motion call sits under its default `NSAccessibility` feature.
  `web/package.json` gains nothing.
- **QC-25 — a new entry point, accepted.** In a release build: macOS's reduced-motion setting, one
  `bool` from `NSWorkspace`; it carries no text, so it cannot carry markup, a secret or a path. In the
  test build: `KA_DESK_TEST_REDUCED_MOTION`, read in `src/main.rs` only (the existing layer-6 check holds
  it), naming a file whose first line is compared with `on` and never kept, shown or logged; its warn
  line logs the path and an error category only. Both join QC-25's set (§ Records this change makes
  false).
- **QC-31 — passes.** The view gains a yes or no, three fixed phrases, a mark on stones and a mark on
  lines; none is about a person. The pause state is held only on the page; the settings file gains
  nothing.
- **QC-14, QC-15, QC-42** — not triggered: neither the journey server adapter, the settings store nor
  the instance-core adapter is touched.

**Decisions beyond the spec.**
- **The pause state stays on the page (b):** QC-13 gives `web/src/motion/` the pause control's state,
  and SDD § 3 keeps pause state out of `local-settings`. Sending it to the core would add a handler,
  a capability and a core field for no reader. QC-26's "set motion paused" stays allowed and unused;
  the registered commands stay seven.
- **How the setting reaches the page (b, CP-499):** in every view, as `reduced_motion`, from the
  session. The desk reads it before its first publish, so a launch with reduced motion on draws no
  moving first frame, and at the head of every 500 ms tick, before the first-look check, so it is
  followed on the checking, missing-tools, first-use and core screens too. The page reads no
  `prefers-reduced-motion` of its own: one reader, in `native-services`, as CP-499 states.
- **No core part owns the preference (e):** the Core ↔ `native-services` seam names the motion
  preference, and no core part's *Owns* names it. It lives in the desk, beside the window-title
  handoff, as a session field written by the tick.
- **The ball and the change lines are marked by the core (b, check 5):** CP-473's "a step *Running
  now* shows as running" and CP-481's "a change line" are stated contracts. Today every stone is a
  running step and only CP-439's lines are change lines, so the page could draw them by kind or by key
  and be right by coincidence; the core marks them, so the page is right by construction when the core
  later draws a stone that is not running or a new kind of change line. One ball per running stone
  (CP-473 leaves it open): each locates its own running work.
- **The change lines are keyed by kind (b):** so a withdrawal replaced by a return is a new item the
  renderer creates, and so rises, while an age change keeps its item and does not move (CP-481).
- **Stop is cancel (b, check 5):** CP-483's "never frozen part way" is met by cancelling every
  animation and by keyframes that start and end at rest, never by pausing.
- **First input includes `focusin` (b):** CP-480 names key presses, pointer presses and scrolls. Focus
  that moves with no input during an entrance (a newer view handing focus to the line that replaced
  the focused one) would land in a transparent panel, so it finishes the entrance too. A pointer that
  only moves still does not.
- **A rise inside an entering panel is not started (b):** CP-481 gives a change line present at a
  screen's opening the entrance, not the rise.
- **Reading taken on the focused panel's entrance (a — reading rule, Step 7):** CP-479 has every
  reading panel enter, CP-480 places focus before the entrance (in a part, on the project view), and
  CP-488 asks the focused control's ring to be wholly visible "at every moment of every effect", with
  "the ring itself" not moving or animating. A panel that fades in hides its ring at the start. Reading
  taken: the panel holding focus enters by its 22px rise alone, at full opacity; its ring stays wholly
  visible and covered by nothing, and has no motion of its own, moving only with its control (DESIGN.md
  *Focus*: "The ring is immediate, does not animate"). Reading not taken: that panel does not enter —
  it drops CP-479 for that panel and fails QA's committed scenario "each part entered partly
  transparent or away from its resting place". Logged in `deferred_decisions.md` as a reading set
  aside.
- **Lanterns and clouds:** at least one lantern at each gate and at least two clouds with different
  periods across DESIGN.md's 38–60 s; their number, shapes and places beyond that are the drawing's
  (CP-472).
- **The water lines become an element (b):** the stylesheet's `::before` cannot be moved through
  `element.animate` without the `pseudoElement` option, which this design does not rely on in the
  system web view; a child element of the water carries the same rule.
- **The test build's unreadable setting file reads as off, with a warn line (b):** the deferred
  direction "what ka-desk does when it cannot tell" does not arise in a release build, because
  `NSWorkspace` answers a `bool` and cannot fail; the scripted reader is a stand-in, and follows the
  scripted chooser's rule (absent or unreadable is the ordinary answer, with a line when unreadable).
- **The UI fixtures default to reduced motion on (b):** the `ui` project emulates reduced motion, so
  its fixture views say the same, as QA's test build keeps its file and the emulated media query in
  step; every existing layer-4 test keeps drawing a still page, and the motion tests ask for
  `reduced_motion: false`.
- **The core's required architecture test is handed on again (d):** `testing_doctrine.md` § *The
  required architecture test* owes one for `crates/ka-desk-core`, which this change touches and which
  has none. NFDR RN-31 says "the card owes that line before a change can add the test and pass its
  gates", and the card's `Setup command:` and `Dependencies command:` still do not install
  `cargo-modules`; the request rules the test and RN-31's three cycles out for that reason. This is the
  third unit to hand it on; a packet-departure entry in `deferred_decisions.md` gives it to the route.
- **Sub-job F holds `web/src/style.css` (d):** the stylesheet is the renderer's resting look and no
  module of the import graph, so it rides with the view.
