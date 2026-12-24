# Change Design — Mark the running step's change in the scene, and the two other readings coming and going

**Date:** 2026-12-24
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — four lines in *Running now*: one saying whether a change is in flight is no longer given by KensaiApp's journey server, one saying it is given again, and the same two for which walks are running, each followed by how long ago ka-desk first showed it
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build runs across two units and four modules (the core's domain, the bridge's types, the motion controller and the view), and the view's stone movement can only be built once the core's movement field and the motion controller's new entry exist.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`

---

## 1. Change Summary

Two kinds of change of state that today redraw silently on S-1's project view get their mark, live.
**First, the running step.** The core already marks a step's line in *Running now* when it changes
(CP-503). It now also says, on the scene's stone at that step's position, that the stone moves in
this view: a stone whose change line, step line, or a line nested under its step line carries a
mark first given in this drawing gets a movement key (`moves`) in the view that first gives it, and
in no other view. The page hands that stone and key to the motion controller, which plays one short
translate within 240 ms while motion runs, and nothing while it is stopped. **Second, the two other
readings.** The open project now keeps, for `read_change_step` and `read_walk_states` each, whether
the last listing named it and that reading's latest withdrawal or return. The state is kept through
the same project opened again and ends when another project opens. *Running now* draws one line per
reading for it, right after that reading's own lines, keyed by reading and kind, marked as a change,
so the page's existing change-line rise moves it once. Its age counts from the publish that first
showed it. The header, the marks, the journey reading's own lines and the other parts are untouched.
The desk test of pending, refused and superseded openings also asserts the mark keeps its key.
Modules affected: `crates/ka-desk-core` (domain), `web/src/bridge/` (one type), `web/src/motion/`
and `web/src/view/`.

---

## 2. Blast Radius

Every new piece of logic is owned by `project-view` (SDD § 3: "renderable view records"), except
the stone's movement on the page, owned by `motion-controller` ("state transitions"). The scene
handing a stone to motion is `view-renderer`'s "keyed DOM updates". `desk-dispatch` only calls the
project's own stamp when it publishes, as it already stores the marks a view drew.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` — `domain` (`project-view`) | Modified | **Reading changes (CP-574, CP-577):** new value `ReadingChanges` with `ReadingChange { Withdrawn, Back }`, held on `OpenProject` as `pub reading_changes`: for each of `read_change_step` and `read_walk_states`, whether the last listing named it, its latest withdrawal or return, and the moment a publish first showed that line. **Lines (CP-575, CP-576, CP-578):** `project_screen/changed.rs` draws one line per reading from it, and `running.rs` places them. **Stone movement (CP-570, CP-582):** `Marked` gains `pub first_given: Vec<String>`, the keys of the marks this drawing gave for the first time. `SceneObject` gains `pub moves: Option<String>`. A new `scene/moves.rs` fills it from the marked *Running now* part. |
| `crates/ka-desk-core` — `domain` (`desk-dispatch`) | Modified | `desk/following.rs` hands each listing taken while the project is open to `reading_changes`. `desk/opening.rs` sets the baseline to the listing in force at opening and carries the lines when the same project opens again. `desk.rs` `update()` stamps the first-shown moment after each publish whose body is the project view. |
| `crates/ka-desk-core` — `ports` | Unchanged | — `Offers` and `Reading` already carry what is needed. No port changes, so QC-14 is not triggered. |
| `crates/ka-desk-app` (adapters, entrypoints, main) | Unchanged | — It serializes `View` as given, and the new fields are additive serde fields. No transitive blast radius: no signature it calls changes. |
| `web/src/bridge/` | Modified | `port.ts`: `SceneObject` gains `readonly moves?: string`. Type only. |
| `web/src/motion/` (`motion-controller`) | Modified | New `move.ts`: one stone movement per key, started through `effects`, nothing while stopped, never cut short or replayed. `index.ts`: `Motion` gains `move(object, key)`. `timings.ts`: the movement's named duration. |
| `web/src/view/` (`view-renderer`) | Modified | `scene.ts`: after its first drawing, hands each drawn object whose record carries `moves` to `motion.move`, once that object is in the page. It starts no animation itself. |
| `web/src/logger.ts` | Unchanged | — |
| `.behave/` | Unchanged by this design | QA's red scenarios stand as committed. |

**Architecture tests (Step 2).** The change creates no unit and touches two units of two or more
modules, `crates/ka-desk-core` and `web`. Both already have their architecture test, so none is
owed. New import edges stay inside one unit and close no cycle. `scene/moves.rs` reads
`change_marks::Marked` and `view::Part`, and `change_marks` imports nothing of `scene`.
`motion/index.ts` imports `motion/move.ts`. Each unit's public-item list changes only as § 5 says.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/project/reading_changes.rs` (new) | Tells, from the listings taken while a project is open, each of the two readings' latest withdrawal or return. | Rust file 400; new, about 110 |
| `project-view` | `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs` (new) | Proves CP-574's withdrawal, return, baseline and kept-line rules. | Rust test 800; new |
| `project-view` | `crates/ka-desk-core/src/domain/project.rs` | Holds the open project's readings with their freshness. | Rust file 400; 272 at base, about 285 after |
| `project-view` | `crates/ka-desk-core/src/domain/project/tests.rs` | Proves the open project's held readings. | Rust test 800; 396 at base |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/changed.rs` | Draws the lines saying a reading stopped being offered or came back, with their age. | Rust file 400; 46 at base, about 100 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/running.rs` | Draws *Running now* from the change-step and walk-states readings. | Rust file 400; 228 at base, about 240 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs` | Proves the change lines of every reading. | Rust test 800; 141 at base, about 300 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` | Proves *Running now*'s lines. | Rust test 800; 304 at base |
| `project-view` | `crates/ka-desk-core/src/domain/words.rs` | Holds every word the core shows. | Rust file 400; 296 at base, about 305 after |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks.rs` | Keeps the marks standing on the project view last looked at. | Rust file 400; 269 at base, about 285 after |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/place.rs` | Writes the standing marks' words onto the view being drawn. | Rust file 400; 69 at base |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/tests.rs` | Proves the ledger's marking. | Rust test 800; 289 at base |
| `project-view` | `crates/ka-desk-core/src/domain/scene.rs` | Builds the scene's objects from the held readings. | Rust file 400; 85 at base, about 90 after |
| `project-view` | `crates/ka-desk-core/src/domain/scene/moves.rs` (new) | Gives a stone its movement key from the marks its step's lines first got in this drawing. | Rust file 400; new, about 70 |
| `project-view` | `crates/ka-desk-core/src/domain/scene/moves/tests.rs` (new) | Proves which stones move and which do not. | Rust test 800; new |
| `project-view` | `crates/ka-desk-core/src/domain/scene/tests.rs` | Proves the scene's objects. | Rust test 800; 384 at base |
| `project-view` | `crates/ka-desk-core/src/domain/view/project.rs` | Declares the project view's records. | Rust file 400; 140 at base, about 147 after |
| `project-view` | `crates/ka-desk-core/src/domain/view/tests.rs` | Proves the view's records serialize as the page reads them. | Rust test 800; 578 at base |
| `project-view` | `crates/ka-desk-core/src/domain/screen/project.rs` | Builds the project view's body from the session. | Rust file 400; 63 at base, about 68 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk.rs` | Holds the session lock and publishes each revisioned view. | Rust file 400; 184 at base, about 192 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/following.rs` | Runs the follow tick. | Rust file 400; 338 at base, about 340 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening.rs` | Opens the project the owner names. | Rust file 400; 238 at base, about 250 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs` | Proves what the tick does when a reading is withdrawn or comes back. | Rust test 800; 147 at base, about 330 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening/tests.rs` | Proves opening a project. | Rust test 800; 500 at base, about 600 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` | Proves the marks and movements across ticks, openings and screens. | Rust test 800; 485 at base, about 640 after |
| (unit frame, no part) | `crates/ka-desk-core/src/domain.rs` | Declares the domain modules and re-exports its public items. | Rust file 400; 33 at base |
| (unit frame, no part) | `crates/ka-desk-core/tests/architecture/core-public-items.txt` | Lists the core's public items for QC-47. | no registered language |
| `surface-bridge` | `web/src/bridge/port.ts` | Declares the port the surface reaches the core through. | TypeScript file 400; 207 at base |
| `motion-controller` | `web/src/motion/move.ts` (new) | Plays one scene object's movement once per key. | TypeScript file 400; new, about 45 |
| `motion-controller` | `web/src/motion/index.ts` | Assembles the motion controller. | TypeScript file 400; 65 at base, about 72 after |
| `motion-controller` | `web/src/motion/timings.ts` | Holds DESIGN's motion timings. | TypeScript file 400; 31 at base |
| `motion-controller` | `web/tests/ui/move.test.ts` (new) | Proves the stone movement in a real browser. | TypeScript test 800; new |
| `view-renderer` | `web/src/view/scene.ts` | Draws the scene from the view's scene record. | TypeScript file 400; 172 at base, about 182 after |
| `view-renderer` | `web/tests/ui/scene.test.ts` | Proves the scene's drawing. | TypeScript test 800; 420 at base |
| `view-renderer` | `web/tests/ui/project-view.test.ts` | Proves the project view's drawing. | TypeScript test 800; 216 at base |
| `view-renderer` | `web/tests/ui/reflow-and-contrast.test.ts` | Proves reflow and contrast. | TypeScript test 800; 125 at base |

No file the change touches is over its budget at the base. `web/tests/ui/motion.test.ts` (769 lines)
is close to its 800, so the new motion tests go in `web/tests/ui/move.test.ts`, the file that
mirrors `src/motion/move.ts`, and `motion.test.ts` is not touched.

---

## 3. Sub-jobs

Sub-job A sits inside one module and is cut into two seams below it, A1 and A2. They are
independent files changed for independent reasons, and neither uses the other. One edge holds
inside A2: `scene/moves.rs` reads `Marked.first_given`, so A2's ledger field lands before its scene
logic. Both are in the same sub-job and the same task stream, so this is stated rather than cut
further.

### Sub-job A1 — `crates/ka-desk-core` domain: the two readings' lines
**Scope:** `ReadingChanges` and its tests. `OpenProject.reading_changes`. The listing hand-off in
`following.rs`, the baseline and carry in `opening.rs`, and the first-shown stamp in `desk.rs`. The
line in `changed.rs`, its placement in `running.rs`, four word templates in `words.rs`, and the
desk-level tests.
**Exposes (to the page, through the view):** in *Running now*'s `lines`, at most one extra `Line`
per reading:
- placed right after the lines that reading's status draws (CP-575, items 3 and 5), before
  "Nothing is running.", which is drawn exactly as today;
- keyed `changed-change-step-withdrawn`, `changed-change-step-back`,
  `changed-walk-states-withdrawn` or `changed-walk-states-back`, so a return is a new key and an
  age change keeps the key;
- with `text` set to the template's words, then ` · `, then the age;
- with `marks_change: true`, and no `path`, no `old`, no `mark` and no nested lines.

Inside the crate: `pub struct ReadingChanges` (private fields, `Default`, `Clone`, `Debug`,
`PartialEq`, `Eq`), `pub enum ReadingChange { Withdrawn, Back }`, both re-exported from `domain.rs`.
Its crate-visible operations:
- the baseline at opening, from the offers in force with an optional kept value from the same
  project;
- taking one listing's `Offers`;
- stamping the first-shown moment;
- reading one reading's line as its kind and its first-shown moment.

`ReadingChanges::default()` names no reading as listed before, so nothing is drawn for a project
opened by any other path than `opening.rs`.
**Depends on:** none

### Sub-job A2 — `crates/ka-desk-core` domain: the stone's movement
**Scope:** `Marked.first_given`, filled in `ChangeMarks::mark`. `SceneObject.moves`. The new
`scene/moves.rs`, wired in `screen/project.rs` before the marked parts move into the body. Their
tests.
**Exposes (to the page, through the view):** `SceneObject.moves: Option<String>`, serialized as
`moves` and absent when `None`, as every optional field of the view is. It is present only on a
`stone`, only in the view in which a mark on that stone's lines is first given, and its value is
that mark's key. The stone's lines are the *Running now* top-level line keyed `change`, its nested
line keyed `step-{i}` for the stone keyed `stone-{i}`, and every line nested under that step line.
A stone whose lines carry only standing marks has none. While the server is lost, `first_given` is
empty, so no stone has one.
**Depends on:** none

### Sub-job B — `web/src/bridge/`
**Scope:** `SceneObject` gains `readonly moves?: string`, with a TSDoc contract that it is present
only in the view that first gives the stone its movement, its value the movement's key.
**Exposes:** the type `view-renderer` reads.
**Depends on:** Sub-job A2's JSON contract (the field's name and meaning). It needs no code from it.

### Sub-job C — `web/src/motion/`
**Scope:** `move.ts`, `createMove(effects, runs)`, wired into `createMotion`. `Motion` gains
`readonly move: (object: HTMLElement, key: string) => void`.
**Exposes:** `motion.move(object, key)`. It starts one movement on `object` for a key not seen on
that object before, while motion runs and no earlier movement of that object is under way. A key
met while motion is stopped, or while an earlier movement runs, counts as seen and is never played
later. A stop cancels a movement under way through `effects.cancelAll`, which leaves the object
where the stylesheet draws it.
**Depends on:** none

### Sub-job D — `web/src/view/`
**Scope:** `scene.ts` keeps whether it has drawn once. On every later `update`, once `arrange` has
put the objects in the page, it calls `motion.move(element, object.moves)` for each drawn object
whose record carries `moves`.
**Exposes:** nothing new.
**Depends on:** Sub-job B (`SceneObject.moves`) and Sub-job C (`Motion.move`).

**Build sequence:**
```
Parallel start: Sub-job A1, Sub-job A2, Sub-job B, Sub-job C
After B + C: Sub-job D
```
No atomic-landing edge: the page ignores `moves` until D lands, and A1's lines rise through the
page's existing change-line path with no web change. Each sub-job leaves the suite green on its own,
except that the Behave scenarios QA committed red stay red until A1, A2 and D have all landed.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A1 — `ReadingChanges` | Per reading, two fields: `listed_before: bool`, and the latest line as kind plus an optional first-shown `Moment`. Taking a listing goes `listed_before && !named` → `Withdrawn`, unshown. `!listed_before && named` while the line is `Withdrawn` → `Back`, unshown. Then `listed_before = named`. Any replacement clears the first-shown moment. The baseline keeps the kept value's lines, first-shown moments included, and takes `listed_before` from the offers in force. |
| A1 — listing hand-off (`following.rs`) | Beside the existing `project.see_offers(offers.journey, now)` in `ask_offers`, in the same hold. An unreachable core takes no listing, so the first listing after a loss compares with the last one before it, by construction (CP-574). |
| A1 — baseline and carry (`opening.rs` `open`) | Offers in force: `session.connections.state(&at.core)`, `Connected { offers }`, else `Offers::default()`. Kept: the current `session.project` only when its instance and name equal `at`'s. Read both before `session.project` is replaced. |
| A1 — first-shown stamp (`desk.rs` `update`) | After `screen_and_marks`, when the view's body is `ProjectView`, stamp each unshown line with the open project's `seen_at`. The view just built drew that line at age zero, so the stamp and the view agree. A later `publish_if_changed` comparison builds the same words. |
| A1 — the line (`changed.rs`) | Age = `seen_at` minus the first-shown moment, saturating, zero while unshown, through the existing `age_words`. Unlike CP-439's lines it is drawn while the server is lost: `lose()` advances `seen_at` each tick, so the age moves on (CP-577). Generalize `elapsed_since` to take a `Moment`, not a `JourneyChange`, rather than adding a second copy. |
| A1 — placement (`running.rs`) | Work out `nothing` exactly as today, from the reading line, the change lines and the walk lines alone. Then push in CP-575's order. Neither new line goes into any `Answered` group, so the ledger neither marks nor compares it. |
| A1 — words (`words.rs`) | Four templates, taken verbatim from `change_text.md`, each ending ` · {age}` (`words::AGE`). |
| A2 — `Marked.first_given` | Note `issued` once `for_project` has run. The keys of the stamps numbered above it are the first-given ones. Build each key through one function shared with `place::mark`, so the `mark-{n}` format has one owner. Empty on the lost early return. |
| A2 — `scene/moves.rs` | Pure function over the scene and the marked *Running now* part. It matches `stone-{i}` to `step-{i}` by position, because both are enumerated from the same `change.steps`. A stone's lines are taken in the order the change line, its step line, then the step line's nested lines at any depth. The first mark key among them that is in `first_given` is the stone's `moves`. Wire it in `screen/project.rs` before `marked.parts` moves into the body. |
| A2 — `SceneObject.moves` | `#[serde(default, skip_serializing_if = "Option::is_none")]`, as the view's other optional fields, so every committed JSON assertion stays unchanged. |
| B — `SceneObject.moves?` | None |
| C — `move.ts` | Keyframes move `translate` only and start and end at rest, the same pattern the stone's ball and the change-line rise use. That leaves the stone's place, depth and colour untouched, and the ball, a child, moves with it while its inner shape keeps hopping. Duration: a named constant in `timings.ts` equal to DESIGN's *Live state change* row, 240 ms. CP-571 leaves the form and distance to the design call (Architect Review Notes). Track the last key per element, a `WeakMap`, and whether that element's movement is under way. |
| D — `scene.ts` | None |

---

## 5. Test Additions

No assertion is retired: every existing assertion stays. Struct-literal sites of `SceneObject` and
`Marked` in tests and doc tests gain the new field (`moves: None`, `first_given: Vec::new()`). That
is a compile-level edit, not an assertion change (CP-581). The public-item list
`crates/ka-desk-core/tests/architecture/core-public-items.txt` changes in five places:
- the `domain.rs` `pub use project::…` line gains `ReadingChange, ReadingChanges`;
- the `Marked` line gains `pub first_given: Vec<String>`;
- the `SceneObject` line gains its `moves` field;
- the `OpenProject` line gains `pub reading_changes: ReadingChanges`;
- the new `ReadingChange` and `ReadingChanges` items join the list.

The web package still exposes no public item.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A1 | `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs` (new) | 1 — Unit | none — a pure value | For each reading: listed then unlisted → `Withdrawn`. Then listed → `Back`. Then unlisted → `Withdrawn` again, so each replaces the other (CP-574, CP-575). Not listed at baseline, then listed → no line. Kept `Withdrawn` with a baseline not listing it, then listed → `Back`. A listing that only repeats the last one changes nothing. The two readings move apart from each other, and `Offers.journey` moves neither. A replacement clears the first-shown moment, and a stamp sets only an unshown one. |
| A1 | `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs` | 1 — Unit | none | Both readings withdrawn → *Running now* reads the change-step "can't be shown yet" line, its withdrawal line, the walks' "can't be shown yet" line, its withdrawal line (Example CP-575). A change-step return with "nothing pending" and no running walk → return line, then "Nothing is running." last (Example CP-575, CP-584 *Order*). Each line has its key, `marks_change`, and no path, old or mark. Age: a line first shown at 10 s, seen at 190 s → ends "· 3 min ago" (Example CP-576). While lost, a standing line is still drawn and its age moves on (CP-577). The *Running now* return line appears while "Reading the journey" stands (Locked Answers Gap 5). No line in any other part (CP-581 *The other parts*). |
| A1 | same file | 1 — Unit | none | CP-578's word tests on the four templates: each ends ` · {age}` with no final period. The two withdrawal lines differ, and so do the two returns. None holds any of the whole words "new", "updated", "changed", "started", "ended", "finished", "done", in any case. A return holds none of "show", "shows", "shown". This is the same shape as the existing `the_return_line_names_stations_and_a_seed_and_claims_none_open_or_picked`. |
| A1 | `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` | 1 — Unit | none | Unchanged. Its 19 tests pass as they stand, because they set no listing change (Gap 10). |
| A1 | `crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs` | 1 — Unit | `MockJourneyServer`, `MockClock` through `DeskPorts` | Opened with all three listed, then a listing without `read_walk_states` → the walk-states withdrawal line ending "· just now" after "Which walks are running can't be shown yet." (Example CP-574 row 1). The header reads "State cannot be shown yet" with no mark, the window title is "tracker18 — State cannot be shown yet", and every standing mark keeps its key and age (Example CP-581 row 1, CP-584 *What stays*). Lost, then answers again without `read_change_step` → no line while lost, then the change-step withdrawal line on the first listing after (Example CP-574 row 3). A standing line at 2 min, lost for 3 min, then a listing still without the reading → still drawn while lost, reads "· 5 min ago", still there after (Example CP-577 row 3). `read_journey` withdrawn and back → no *Running now* line (Example CP-581 row 2). |
| A1 | `crates/ka-desk-core/src/domain/desk/opening/tests.rs` | 1 — Unit | `MockJourneyServer`, `MockClock` through `DeskPorts` | Opened while `read_change_step` is not listed, then listed → no line (Example CP-574 row 2). Withdrawn, the same project named again, then listed → the return line replaces the kept withdrawal line (Example CP-574 row 4). A standing line, the same project named again → drawn again with its age counted from when it was first shown (Example CP-577 row 1). A standing line, another project opened, then the first again → neither view shows it (Example CP-577 row 2). |
| A1 | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` | 1 — Unit | `MockJourneyServer`, `MockClock` through `DeskPorts` | A withdrawal taken while the body is a screen that hides the project view reads "· just now" in the first project view after. Its age counts from that publish (CP-576, Architect Review Notes). A withdrawal or return gives no mark and ends none, and the header state mark keeps its key (CP-581). |
| A1 | `crates/ka-desk-core/src/domain/project/tests.rs` | 1 — Unit | none | `OpenProject::new` starts with `ReadingChanges::default()`, drawing no line for any listing that names a reading (ka-desk starts with none, CP-577). |
| A2 | `crates/ka-desk-core/src/domain/change_marks/tests.rs` | 1 — Unit | none | `first_given` holds the keys of the marks a drawing gives, and only those. A redraw of standing marks gives none. The first drawing for a project gives none. A lost drawing gives none. |
| A2 | `crates/ka-desk-core/src/domain/scene/moves/tests.rs` (new) | 1 — Unit | none | Position 0's step changes → `stone-0` moves, keyed by the step line's new mark (Example CP-570 row 1). A step added → only `stone-1` moves (row 2). The change replaced → every stone moves (row 3). A run name nested under a step changes → that stone moves. A walk's step line marked → no stone moves (row 4, CP-584). Standing marks only → none (row 5). Gates and posts never carry `moves`. A stone whose step line is not drawn carries none. |
| A2 | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` | 1 — Unit | `MockJourneyServer`, `MockClock` through `DeskPorts` | A step changes → the published view's stone has `moves`, and the next view has none, so the movement is new in one view only (CP-582). A mark ages to 2 min → no `moves` (row 5). The same project named again → marks drawn again, no `moves` (row 6). First opening since start → no mark, no `moves` (row 7). Lost while "plan" runs, answers again with "review" → `moves` in the first view after (row 8). Lost, then answers with the same steps → none (row 9). Back from another screen with no new mark → none (CP-570). |
| A2 | same file, `pending_refused_and_superseded_openings_keep_the_published_opening_serial` | 1 — Unit | as today | CP-583: also assert that the mark on "Step: review" has the same key after the three openings as before them. Every existing assertion stays (Example CP-583). |
| A2 | `crates/ka-desk-core/src/domain/view/tests.rs` | 1 — Unit | none | A `SceneObject` with `moves` serializes it, and one without has no `moves` key. |
| C | `web/tests/ui/move.test.ts` (new) | 4 — UI | none — real `createMotion(window)` and real DOM | **Running:** one animation on the object, `translate`-only keyframes from rest to rest, done and still within 240 ms. No keyframe holds a colour or an opacity. The ball's hop on its inner shape keeps running, and no other scene object gets an animation from it (Examples CP-571 row 1, CP-585). The same key again → nothing. Another key while the first runs → neither restarts nor cancels it (Example CP-571 row 2). **Stopped:** with pause, then with reduced motion → no animation, and resuming later plays nothing for that key (Example CP-572 row 1). Pause 120 ms into a movement → no running animation, the object at its stylesheet place, and unpausing plays nothing (Example CP-572 row 2). |
| C + D | same file, wired through the renderer (`tests/ui/support/renderer.ts`) | 4 — UI | the mock bridge, as the motion tests' page-wired cases use | **Controls and focus:** while a stone moves and a CP-575 line rises, a part's control acts at the press, the focused control's whole focus ring stays visible, and the page is not reloaded (CP-585, CP-580). A view whose step line's words differ but which gives no stone `moves` starts no movement (Example CP-582). |
| D | `web/tests/ui/scene.test.ts` | 4 — UI | a recording `Motion` with `move` a `vi.fn<Motion['move']>()`, the object checked with `satisfies Motion` | A newer scene with a stone carrying `moves` hands that stone's element and key to `move` once, after the element is in the page. The first drawing hands nothing. A gate or post never. A stone that leaves is removed at once with no movement (Examples CP-573 rows 1–2). The existing in-place, box and order assertions stay. |
| A1 (page) | `web/tests/ui/project-view.test.ts` | 4 — UI | the mock bridge as today | A CP-575 line appearing in a newer view rises once, with its words in the first frame and fully opaque. A return replacing the withdrawal rises again (Example CP-579 row 1). An age-only change moves nothing (Example CP-576). A view 100 ms into the rise that marks "Step: review" neither restarts nor stops it (Example CP-579 row 3). With pause on, a return line appears at rest with no animation (Example CP-579 row 2). With "a half-typed name" in the "Project name" field and focus there, a withdrawal line appearing keeps the text and the focus, scrolls nothing, is not announced and reloads nothing (Example CP-580). |
| A1 (page) | `web/tests/ui/reflow-and-contrast.test.ts` | 4 — UI | as today | The fixture view gains a CP-575 line, so `text_contrast_is_at_least_4_5_to_1_…` measures it (CP-580). Its ground stays the part's opaque paper, so CP-489's lightest and darkest scene colours never reach it, as the existing opaque-paper test holds. |
| — | `web/tests/e2e/project.spec.ts` | 5 — End-to-End | as today | Unchanged: both QC-32 timing tests pass as they stand (Example CP-589). |
| — | `web/tests/architecture/*.test.ts`, `crates/ka-desk-core/tests/architecture.rs` | 6 — Architecture | as today | Unchanged apart from the public-item list above. `animate(` stays only in `web/src/motion/` (Example CP-586). |
| — | `.behave/features/*` | 7 — Specification | the scripted journey server | QA's committed red scenarios turn green, and the two Gap 10 scenarios pass as QA changed them (CP-590). |

**Examples with no row of their own.**
- Example CP-578 row 1 is the content step's, and the word tests above check its output.
- Example CP-584 is every core row above.
- Example CP-585 is the C and C+D rows.
- Example CP-587 and CP-588 are the Architect Review Notes reviews.
- Example CP-590 is the close.
- Example CP-591 is the code-quality step, held by the budgets in § 2.

**Rule-implied edges.**
- An empty listing on a core with no open project touches nothing: `project_on` returns none, so
  the edge is covered by construction, and by the `following` tests that list with no project.
- A reading withdrawn and back while the server is lost cannot arise, because no listing is taken
  while lost. Covered by the CP-574 lost row.
- A stone whose step leaves goes at once: covered by the `scene.test.ts` row.

---

## Testing the change from outside the code

- The stone of a step that changes moves once, within 240 ms, while motion runs. Nothing else in
  the scene takes part, and a redraw of a standing mark moves nothing — reached through the browser
  way in (NFDR § 9, `Behave way in: browser`): QA's
  `ka_desk_moves_the_stone_of_a_step_that_changes.feature` has the scripted journey server change
  the change-step answer. It watches each stone's box, colours and opacity in every frame through
  the scene's `data-scene`, `data-scene-object` and `data-scene-for` contract.
- A stone stays still while motion is stopped, and a leaving stone goes at once — reached through
  the browser way in: QA's
  `ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature`
  presses "Pause motion", or opens with reduced motion, before the change.
- *Running now* says when `read_change_step` or `read_walk_states` stops being offered or is offered
  again — reached through the browser way in: QA's
  `ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature` has the
  scripted server drop or restore a tool from its listing. It reads the line's words, place, age,
  rise and lifetime through reopening, switching and a lost server.
- The header carries no mark when the walks reading comes and goes — reached through the browser
  way in: the two scenarios Gap 10 names, as QA changed them.

---

## Records this change makes false

None — read `docs/adr/` (0001–0010 and its README), `docs/nfdr.md` §§ 1.1–1.4, 4 (QC-24, QC-25,
QC-31) and 9, `docs/fdr.md` R-57 to R-61, and `docs/SDD.md` § 3 (parts, units, seams). The module
set and the import graph of § 1.2 name folders, and every new file sits in a folder they already
govern. `project-view` already owns renderable view records. `motion-controller` already owns
state transitions, and the `view-renderer ↔ motion-controller` seam already carries "stable item
keys, semantic transitions". Nothing in them goes false.

---

## Architect Review Notes

- **(b) A stone moves exactly when a mark is first given on its lines.** The core locks CP-570's
  governing sentence by construction: a stone moves in the view that first gives a mark to its
  change line, its step line, or a line nested under that step line. In the one case the bullet
  list could read wider, steps reordered so that a position's step changes with no mark (the ledger
  pairs by words), no stone moves. The spec ties the movement to the mark (Locked Answers Gap 1:
  "the scene then shows only what the parts say"), and moving there would show a change the parts
  do not mark.
- **(b) Movement is given once, with a key.** The core gives `moves` only in the view that first
  gives the mark, keyed by that mark's key. That realizes CP-582's "whether a stone's movement is
  new in this view" in the view itself. The motion controller still remembers the last key per
  element. That remembering is effect lifecycle, which SDD § 3 gives `motion-controller`, not a
  comparison of views. So the same view drawn twice, or a later view arriving mid-movement, can
  never replay or cut the movement (CP-571).
- **(b) A second movement during the first is taken as played.** The spec is silent on a new key
  reaching a stone while its movement runs. The conservative reading keeps CP-571's "neither cuts it
  short": the running movement finishes, and the new key counts as seen. The follow tick is 500 ms
  against a 240 ms movement, so this is the edge alone.
- **(b) The scene's first drawing hands no movement.** A mark already on the first drawn view
  arrives with the scene, as a part's marks arrive with the part (`createPart` today). That keeps a
  newly built scene from replaying a movement CP-570 says is not given there.
- **(b) CP-576's "from the view that first showed" is stamped at publish, not at the listing.** A
  listing can be taken while the body is a screen that hides an open project's view (the
  missing-tools screen after "Check again", or the looking-for-core screen). CP-439's lines count
  from the listing. So that the age never claims an earlier first showing, `desk.rs` stamps each
  unshown line with `seen_at` when it publishes a project view. Before that the line reads
  "just now". When the project view is the body this equals the listing's tick, as CP-439's does.
- **(b) The baseline and the carry live with the opening.** CP-574's "the listing in force when the
  project opened" is the core's connection state at the moment `open` runs. CP-577's keep-through-
  reopening is realized by carrying `reading_changes` from the outgoing `OpenProject` when instance
  and name match. Opening another project starts from `default()`, which ends every line, as
  CP-577's switch requires.
- **(b) The lines stay outside the mark ledger.** They are not in any `Answered` group, so the
  ledger never marks, compares or ends them, and CP-581's marks stay exactly as they are. They rise
  through the page's existing `marks_change` path, keyed by reading and kind, as CP-439's lines are.
  So no web change is needed for them. Unlike CP-439's lines, they are drawn while the server is
  lost, because CP-577 asks it.
- **(d) Sub-jobs cut below module granularity.** The core domain is one module of NFDR § 1.2. Its
  two seams, A1 and A2, are cut apart because they are independent: neither uses the other, and they
  share no file but `domain.rs` and the public-item list. A2's one inner edge, ledger field before
  scene logic, is stated in § 3 rather than cut further.
- **(e) No part-placement exception.** Every new piece is placed by SDD § 3 as § 2 says.
  `desk-dispatch`'s new line in `update()` calls `project-view`'s own stamp, as it already stores
  the marks a view drew. No import the parts table forbids is needed.
- **Where taste appears: the stone's form and distance.** CP-571 and Locked Answers Gap 2 leave the
  movement's form and distance to the design call. This design fixes only the requirement:
  - `translate` only, starting and ending at rest;
  - within the 240 ms of DESIGN's *Live state change* row;
  - no colour or opacity;
  - the ball riding along and still hopping.

  The one DESIGN row for a live state change gives 8px, and the build may take it from there
  (`<CORE>/doctrine/governance/where_taste_appears.md`).
- **Gap 10's `no_other_part_has_a_change_line`.** Its shape stays as it is: it withdraws only
  `read_journey`, and that draws no CP-575 line.
- **QC-2 review (`web/src/view/` touched): pass.** The page derives no journey state. The core
  decides which stone moves, and when that is new, through `SceneObject.moves`. It also decides
  which CP-575 lines stand, with their words and ages. `scene.ts` passes the given key to motion
  without sorting, filtering or comparing views, and starts no animation (CP-582, CP-588).
- **QC-31 review (fields added to the view): pass.** `SceneObject.moves` holds a mark key of the
  form `mark-{n}`. A CP-575 line is fixed words and an age. `Marked.first_given` and
  `ReadingChanges` are in-memory core state, never published as such. None is about a person. The
  settings file gains no field, and nothing is kept between launches (CP-587; FDR R-13; QC-29).
- **QC-24 review: pass.** No crate is added to a `Cargo.toml` and no package to `web/package.json`.
- **QC-25 review: pass.** No point where data enters ka-desk is added. The listing is the journey
  server's standard output, already in the set.
- **QC-14, QC-15, QC-42: not triggered.** No change touches the `journey_server`, `settings_file` or
  `instance_core` adapters, or their ports.
- **QC-23** stays with the change's `development-security` step, as CP-588 says.
