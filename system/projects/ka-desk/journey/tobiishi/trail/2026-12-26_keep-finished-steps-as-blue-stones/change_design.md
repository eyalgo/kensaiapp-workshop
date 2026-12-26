# Change Design — Keep finished steps as blue stones

**Date:** 2026-12-26
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the state word beside a finished step's line in *Running now*
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build runs across the core's records, its kept-step rule, its mark ledger, its scene and its *Running now* part, then the web bridge, renderer and stylesheet, in an order the interface contracts fix.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened, with `conventions.md`, `layout.md`, `testing.md` and `errors_logging.md` read; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened, with `conventions.md`, `layout.md` and `testing.md` read

---

## 1. Change Summary

While a project is open, the core keeps a record of the steps of one named change that usable `read_change_step` answers gave, in the order each was first given, and decides from it which steps are done under CP-672 to CP-676. The record is a new value of the `project-view` part, `KeptSteps`, held on `OpenProject` beside the three readings, fed only by an answer the project takes as valid, and carried through the same project opened again. The core's scene and its *Running now* part both draw from one ordered list the record gives for the answer held now (CP-677, CP-680): a running step as today, one stone and one line per run, and a done step as one blue stone with no ball and one line `Step: {step name}` carrying the state word `done`. The view gains two fields to carry this: a line's state (`Line.state`, with its kind and its word) and a scene object's `done` flag. The mark ledger learns that a line whose state changes is updated, and keeps the mark of a done line the answer holds back (CP-685). A done stone is never given a movement. On the web, the bridge types gain the two fields, the renderer draws the state word on the done chip and toggles a done look on the stone, and the stylesheet gives both their looks from `DESIGN.md`. No module is added outside the core's `domain/project/`, no dependency is added, and nothing is written anywhere.

---

## 2. Blast Radius

Placement follows `docs/SDD.md` § 3. Every new piece of logic is `project-view`'s (it owns validated readings and renderable view records), and its unit is `crates/ka-desk-core`; the web pieces are `surface-bridge`'s and `view-renderer`'s, in `web`. The modules are those `docs/nfdr.md` § 1.2 names: the core's `domain` and `ports` layers, and the web's `src/bridge/`, `src/view/` and `src/motion/`.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` `domain::project` | Modified | `project-view`: `OpenProject` gains the field `kept_steps: KeptSteps`. `apply_change_step` hands the answer's value to the record only when the answer landed valid. A crate-visible method takes the record kept from the same project opened before. |
| `crates/ka-desk-core` `domain::project::kept_steps` | New | `project-view`: the kept-step record and the done rule (CP-672 to CP-676), and the ordered list of steps to draw for the answer held now (CP-677, CP-680), with the line and stone key suffix of each entry. |
| `crates/ka-desk-core` `domain::view` | Modified | `project-view` (renderable view records): `Line` gains `state: Option<LineState>`; new `LineState { kind: LineStateKind, text: String }` and `LineStateKind { Done }`; `SceneObject` gains `done: bool`. Re-exported from `domain::view` and `domain`. |
| `crates/ka-desk-core` `domain::change_marks` | Modified | `project-view` (marks are view records): `Answered` gains `held_back: Vec<String>`. A line whose state differs from its record is marked updated. Each group keeps the records of held-back lines it did not draw, and a line drawn again with a held record's key and words takes that record's mark (CP-685). A held-back line that is not drawn does not count as leaving. |
| `crates/ka-desk-core` `domain::scene` | Modified | `project-view`: stones come from the kept-step list, one per entry, a done entry marked `done` and not `running`. `with_moves` gives no movement to a done stone (CP-681). |
| `crates/ka-desk-core` `domain::project_screen` | Modified | `project-view`: `running.rs` draws the change's step lines from the kept-step list: a running entry as today, a done step with the `done` state and only its place line (CP-684). It lists the held-back done lines on the change-step `Answered`. |
| `crates/ka-desk-core` `domain::words` | Modified | `project-view`: the state word for a done step, a constant whose words come from `change_text.md`. |
| `crates/ka-desk-core` `domain::desk` | Modified | `desk-dispatch`: `opening.rs` `open` carries the kept steps from the same project opened before into the new `OpenProject`, beside the journey reading's change it already carries (CP-676). |
| `crates/ka-desk-core` `domain::reading_view` | Modified | `plain` fills `state: None`; `answered_group` fills `held_back` empty. No behaviour. |
| `crates/ka-desk-core` (unit frame) | Modified | `tests/architecture/core-public-items.txt` lists the new and changed public items. The unit already has its architecture test (QC-47), so none is owed. |
| `crates/ka-desk-core` `ports` | Unchanged | — |
| `crates/ka-desk-app` | Unchanged | — the view crosses to the page as JSON; no adapter, handler or test there builds a `Line` or a `SceneObject`. |
| `web` `src/bridge/` | Modified | `surface-bridge`: `port.ts` gains `LineStateKind`, `LineState`, `Line.state` and `SceneObject.done`; `index.ts` re-exports the two new types beside `Line`. |
| `web` `src/view/` | Modified | `view-renderer`: `project-view.ts` draws a line's state word in its own element, carrying the kind the view gives; `scene.ts` toggles the done look on a stone the view marks done. |
| `web` `src/style.css` | Modified | `view-renderer`: the done chip's look and the done stone's look. |
| `web` `src/motion/` | Unchanged | — a done stone carries no `moves`, so no motion is started for it. |
| `web` (unit) | Unchanged frame | The web package already has its architecture test (QC-47). Its public items do not change: `port.ts`'s new types are type declarations of an existing module, and the list holds what its architecture test reads. |

**Transitive check.** `domain::view` and `domain::change_marks` change public shapes. Every module that builds a `Line`, a `SceneObject` or an `Answered` by struct literal is in the table above (`reading_view`, `project_screen`, `change_marks`, `scene`), and their test files are in § 5. `ka-desk-app` reads none of these shapes except through serde. No import edge is added or removed between modules, so no import cycle can form, and the `ports` → `domain` edge QC-5 forbids is untouched.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/project/kept_steps.rs` (new) | Keeps the steps of one named change the open project was given, deciding which are done. | 400; expected about 180 |
| `project-view` | `crates/ka-desk-core/src/domain/project/kept_steps/tests.rs` (new) | Tests the kept-step record's done rule, order, lifetime and drawn list. | 800 (test); expected about 500 |
| `project-view` | `crates/ka-desk-core/src/domain/project.rs` | Holds the open project's readings with their freshness. | 400; 300 at base, about 315 after |
| `project-view` | `crates/ka-desk-core/src/domain/project/tests.rs` | Tests how the open project takes its readings. | 800 (test); 545 at base, about 610 after |
| `project-view` | `crates/ka-desk-core/src/domain/view/project.rs` | Declares the project view's records. | 400; 163 at base, about 215 after |
| `project-view` | `crates/ka-desk-core/src/domain/view.rs` | Declares the view and re-exports the project view's records. | 400; 185 at base |
| `project-view` | `crates/ka-desk-core/src/domain/view/tests.rs` | Tests the view's JSON shape. | 800 (test); 635 at base, about 680 after |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks.rs` | Keeps the marks standing on the project view last drawn. | 400; 296 at base, about 330 after |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/snapshot.rs` | Declares the shapes the ledger records a drawn view in. | 400; 101 at base |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/compare.rs` | Matches a group's newly drawn lines against its record. | 400; 84 at base, about 130 after |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/place.rs` | Writes the standing marks' words onto the view being drawn. | 400; 74 at base |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/tests.rs` | Tests the ledger's marks across drawings. | 800 (test); 396 at base |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/tests/running_now.rs` | Tests the marks of *Running now*'s nested lines. | 800 (test); 197 at base, about 330 after |
| `project-view` | `crates/ka-desk-core/src/domain/scene.rs` | Builds the scene from the open project's readings. | 400; 90 at base |
| `project-view` | `crates/ka-desk-core/src/domain/scene/tests.rs` | Tests which objects the scene draws, in what order. | 800 (test); 384 at base, about 470 after |
| `project-view` | `crates/ka-desk-core/src/domain/scene/moves.rs` | Says which stone of the scene moves. | 400; 63 at base |
| `project-view` | `crates/ka-desk-core/src/domain/scene/moves/tests.rs` | Tests which stone is given a movement. | 800 (test); 168 at base |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/running.rs` | Draws *Running now* from the change-step and walk-states readings. | 400; 231 at base, about 265 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/changed.rs` | Draws the line for a reading's withdrawal or return. | 400; 75 at base |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` | Tests the lines of *Running now*. | 800 (test); 305 at base, about 400 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | Tests the header's state with the parts. | 800 (test); 507 at base |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/stands.rs` | Tests *Where the project stands*. | 800 (test); 333 at base |
| `project-view` | `crates/ka-desk-core/src/domain/reading_view.rs` | Gives the shared presentation primitives of a held reading. | 400; 100 at base |
| `project-view` | `crates/ka-desk-core/src/domain/words.rs` | Holds every word the core puts on the screen. | 400; 307 at base |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening.rs` | Opens a project on its journey answer. | 400; 295 at base, about 300 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs` | Tests what the same project opened again keeps. | 800 (test); 257 at base, about 320 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` | Tests the marks the desk publishes across readings. | 800 (test); 665 at base, edits only |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/tests/change_marks/moves.rs` | Tests the stone movements the desk publishes. | 800 (test); 224 at base, edits only |
| `crates/ka-desk-core` (unit frame) | `crates/ka-desk-core/src/domain.rs` | Declares the domain's modules with their public surface. | 400; 36 at base |
| `crates/ka-desk-core` (unit frame) | `crates/ka-desk-core/tests/architecture/core-public-items.txt` | Lists the core's public items for the architecture test. | none — a text list of no registered language |
| `surface-bridge` | `web/src/bridge/port.ts` | Declares the port and the view's types the surface reaches the core through. | 400; 216 at base, about 235 after |
| `surface-bridge` | `web/src/bridge/index.ts` | Re-exports the bridge's public types. | 400; 25 at base, 27 after |
| `view-renderer` | `web/src/view/project-view.ts` | Draws an open project's parts with their nested lines. | 400; 240 at base, about 260 after |
| `view-renderer` | `web/src/view/scene.ts` | Draws the scene from the view's scene record. | 400; 191 at base, about 193 after |
| `view-renderer` | `web/src/style.css` | Gives every element of the surface its look. | none — CSS is no registered language |
| `view-renderer` | `web/tests/ui/project-view.test.ts` | Tests how the project view draws its parts. | 800 (test); 464 at base, about 520 after |
| `view-renderer` | `web/tests/ui/scene-look.test.ts` | Tests the scene's looks against the design language. | 800 (test); 405 at base, about 470 after |
| `view-renderer` | `web/tests/ui/scene.test.ts` | Tests the scene's objects, places and movements. | 800 (test); 504 at base, about 560 after |
| `view-renderer` | `web/tests/ui/text-only.test.ts` | Tests that server-given names reach the page as text only. | 800 (test); 86 at base, about 110 after |
| `view-renderer` | `web/tests/ui/reflow-and-contrast.test.ts` | Tests reflow with text contrast. | 800 (test); 247 at base, about 275 after |
| `view-renderer` | `web/tests/ui/support/fixtures.ts` | Builds the views the layer-4 tests draw. | 800 (test); 210 at base |

No file the change touches is over its budget at the base.

---

## 3. Sub-jobs

Sub-jobs A to H sit in `crates/ka-desk-core`, one per module of its `domain` layer. Sub-jobs I to K sit in `web`.

### Sub-job A — `domain::view` (the records)
**Scope:** Add the line state and the scene object's done flag to the view, with their JSON. Fill the new field in every existing struct literal of `Line` and `SceneObject` in the crate, production and tests, with `state: None` and `done: false` (see § Architect Review Notes, the literal fill-ins).
**Exposes:**
- `pub enum LineStateKind { Done }` — serialises `snake_case`, so `"done"`. The page draws each kind its own way without reading the word.
- `pub struct LineState { pub kind: LineStateKind, pub text: String }` — the state word of a line and its kind, chosen together by the core.
- `Line.state: Option<LineState>` — `#[serde(default, skip_serializing_if = "Option::is_none")]`, so a line with no state carries no `state` key in its JSON, as every unset field of the view.
- `SceneObject.done: bool` — `#[serde(default, skip_serializing_if = "std::ops::Not::not")]`. A done stone is `done: true` and `running: false`; `done` is never true on a gate or a post.
- `domain::view` and `domain` re-export `LineState` and `LineStateKind`.
**Depends on:** none

### Sub-job B — `domain::project` and its new child `domain::project::kept_steps`
**Scope:** The kept-step record, its done rule, the ordered list it gives for the answer held now, how the open project feeds it, and how a reopening carries it.
**Exposes:**
- `pub struct KeptSteps` — `Debug, Clone, Default, PartialEq, Eq`; its fields are private. Re-exported from `domain::project` and `domain`. Nothing outside the crate may build or read one. Like `LineState` and `LineStateKind`, its `///` carries a worked example, as the Rust packet asks of every public item.
- `OpenProject.kept_steps: KeptSteps` — `OpenProject::new` starts it empty.
- `OpenProject::apply_change_step` hands the answer's value to the record when, and only when, the answer landed valid (the same case that sets `change_step.value`). A refused, unusable, lost, older-generation or other-opening answer never reaches it (CP-675).
- `pub(crate) fn OpenProject::keep_steps(&mut self, kept: Option<&KeptSteps>)` — takes the record of the same project opened before, on a project just made and before its first answer; `None` leaves it empty.
- `pub(crate) fn KeptSteps::take(&mut self, answer: &ChangeStep)` — the done rule:
  - An answer whose status is `Running` and whose `change` is `Some(name)`:
    - when `name` differs from the record's change, the record is emptied and now keeps `name` (CP-676);
    - each kept step the answer gives no entry for, not yet done, turns done when the answer gives at least one step that was not in the most recent answer that gave the kept step an entry (CP-672);
    - each step the answer gives is kept as given: it stops being done, and its most recent giving answer becomes this one, with this answer's run count for it; a step kept for the first time takes the next place, steps first given by one answer taking that answer's order (CP-673, CP-680).
  - Any other answer — a running change with no name, or a status other than `Running` — changes nothing in the record (CP-675, CP-677).
- `pub(crate) fn KeptSteps::shown<'a>(&'a self, held: &'a ChangeStep) -> Vec<ShownStep<'a>>` — the steps to draw for the answer held now, nearest first:
  - `held` running and naming the record's change: every kept step in place order, a step the held answer gives as running with one entry per run in the answer's run order, a step it does not give drawn as done when done and left out otherwise; then any step `held` gives that the record does not keep, in the answer's order, as running (that only happens to a value set without `take`, as the layer-1 tests of other modules do).
  - `held` running with no name: the held answer's steps alone, as running, grouped by step at the place each first appears in the answer, and no kept step (CP-677).
  - any other `held`: empty.
- `pub(crate) struct ShownStep<'a> { pub name: &'a str, pub done: bool, pub entries: Vec<ShownEntry<'a>> }` — a done step has exactly one entry.
- `pub(crate) struct ShownEntry<'a> { pub suffix: String, pub run: Option<&'a str> }` — `run` is `None` on a done step's entry. `suffix` is the one source of the entry's keys: the scene keys its stone `stone-{suffix}` and *Running now* keys its line `step-{suffix}`, which is the pairing `scene::moves` already reads. A named change's step at place `p` (its index in the record's order) gives `{p}` for its first run and `{p}-{r}` for its run `r` from 1; a done step gives `{p}`. A nameless change's step gives `unnamed-{p}` and `unnamed-{p}-{r}`.
- `pub(crate) fn KeptSteps::held_back(&self, held: &ChangeStep) -> Vec<String>` — the suffixes of the done steps the record keeps that `shown(held)` does not draw. Empty when `held` is running and names the record's change, and when no step is done.
**Depends on:** none

### Sub-job C — `domain::change_marks`
**Scope:** The ledger marks a line whose state changed, and keeps the mark of a held-back line. Fill `held_back: Vec::new()` in every existing struct literal of `Answered`, including `reading_view::answered_group` and the doc tests (see § Architect Review Notes, the literal fill-ins).
**Exposes:**
- `Answered.held_back: Vec<String>` — the keys of lines this answer holds back from this drawing; empty for every answer but the change step's.
- The record of a drawn line keeps its state kind beside its words.
- A line paired with its record (by words, then by key, as today) keeps the record's mark when both its words and its state are the record's, and is marked updated when either differs.
- A record whose key the answer lists in `held_back`, and which this drawing does not draw, is kept in its group as it stood, wherever in the drawn tree it last stood, and its not being drawn is no line leaving.
- A drawn line that finds no record among its siblings, and the lines under a line newly drawn, take the mark of a kept held-back record with the same key and words, at that mark's first-shown age, and are not marked new for coming back. A held-back record is dropped once an answer no longer lists its key, or once it is drawn again.
- No mark taken back from a held-back record is among `first_given`.
**Depends on:** Sub-job A (`LineStateKind`, `Line.state`)

### Sub-job D — `domain::scene`
**Scope:** Stones from the kept-step list; no movement for a done stone.
**Exposes:** `scene_of` draws, nearest first, one stone per entry of `project.kept_steps.shown(change)` for the change-step status's value, keyed `stone-{suffix}`: `running: true` for a running entry, `done: true` for a done one; then the gates and posts as today. `with_moves` sets `moves` only on a stone that is not done.
**Depends on:** Sub-job A (`SceneObject.done`), Sub-job B (`shown`, `ShownStep`, `ShownEntry`)

### Sub-job E — `domain::project_screen`
**Scope:** *Running now*'s step lines from the kept-step list, with the `done` state; the held-back keys on the change-step group.
**Exposes:** For a running change the change line's nested lines are, in the list's order, one line per entry keyed `step-{suffix}` with the words `Step: {step name}`:
- a running entry carries `Identified as {run name}` under it where its step has more than one entry, then the place line, as today;
- a done entry carries `state: Some(LineState { kind: Done, text: <the done word> })` and only the place line under it.

The change-step `Answered` lists `step-{suffix}` for each suffix `kept_steps.held_back(change)` gives, whenever the change-step reading's value is drawn.
**Depends on:** Sub-job A, Sub-job B, Sub-job C (`Answered.held_back`), Sub-job F (the word)

### Sub-job F — `domain::words`
**Scope:** The state word of a done step.
**Exposes:** one `pub const` holding the word, with the words `change_text.md` gives (CP-684 fixes them as `done`).
**Depends on:** none in code; its words come from `change_text.md`.

### Sub-job G — `domain::desk`
**Scope:** The same project opened again keeps its kept steps; the desk-level tests the spec's Gap 11 names.
**Exposes:** nothing new; `opening::open` hands `same_project(...)`'s `kept_steps` to `OpenProject::keep_steps`, as it hands the journey reading's change today. Another project, or no project, hands `None`.
**Depends on:** Sub-job B (`keep_steps`). Its Gap 11 test edits go green only once Sub-jobs C, D and E have landed.

### Sub-job H — `crates/ka-desk-core` unit frame
**Scope:** The public-items list.
**Exposes:** `core-public-items.txt` gains `LineState`, `LineStateKind` and `KeptSteps`, and its lines for `Line`, `SceneObject`, `Answered`, `OpenProject`, the `domain.rs` re-exports, the `domain/view.rs` re-export and the `domain/project.rs` re-export are rewritten to the new shapes.
**Depends on:** Sub-jobs A, B and C

### Sub-job I — `web/src/bridge`
**Scope:** The view's types.
**Exposes:** `export type LineStateKind = "done";` `export type LineState = { readonly kind: LineStateKind; readonly text: string };` `Line.state?: LineState`; `SceneObject.done?: boolean`. Each with its TSDoc contract, as the neighbouring types carry. `index.ts` re-exports `LineState` and `LineStateKind` as types, beside `Line`.
**Depends on:** Sub-job A (the JSON shape it mirrors)

### Sub-job J — `web/src/style.css`
**Scope:** The two looks.
**Exposes:** a rule for a line's state element of kind `done`, drawn on `DESIGN.md`'s `{components.chip-done}`: `{colors.primary}` words on a `{colors.white}` ground, the chip's pill radius, padding and typography, with the ink outline every chip here carries, and capped at its row's width so a long word wraps inside it; and a rule for a done stone: one flat fill of `{colors.primary}`, with no ink ring, keeping a stone's shape, size, shadow and stacking.
**Depends on:** none

### Sub-job K — `web/src/view`
**Scope:** Draw the state word and the done stone.
**Exposes:** `project-view.ts` `createLine` draws a line's `state`, when present, as its own element inside the line, beside the line's own words and before its mark, its words set as text from `state.text` and its kind given to the stylesheet as a data attribute from `state.kind`; a line whose `state` goes takes the element off the page. `scene.ts` toggles the done look's class on a stone whose record says `done`, as it toggles the running look today; a done stone carries no mark, so no ball.
**Depends on:** Sub-job I (the types), Sub-job J (the looks its layer-4 tests measure)

**Build sequence:**
```
Parallel start: Sub-job A, Sub-job B, Sub-job F, Sub-job J
After A: Sub-job C, Sub-job I
After A + B: Sub-job D
After B: Sub-job G (its reopening change and test)
After A + B + C + F: Sub-job E
After A + B + C: Sub-job H
After I + J: Sub-job K
After C + D + E: Sub-job G's Gap 11 test edits
```

**Atomic-landing edges:**
- Sub-job A + the `state: None` / `done: false` fill-ins in `reading_view`, `project_screen`, `change_marks`, `scene` and their tests — no green point between them: the crate does not compile while a struct literal lacks a declared field.
- Sub-job C's `Answered.held_back` + its fill-ins in `reading_view::answered_group`, the doc tests and `project_screen/tests/state_and_parts.rs` — no green point between them, for the same reason.
- Sub-job D + Sub-job E — no green point between them on the desk-level tests: `scene::moves` pairs a stone `stone-{suffix}` with the line `step-{suffix}`, so stones keyed by the kept-step list beside step lines keyed by the old position, or the reverse, give the desk's published movements to the wrong stone.
- Sub-job H + whichever of A, B and C lands last — no green point between them: the architecture test fails whenever the list and the public items differ.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `domain::view` records | None |
| B — `KeptSteps::take` | One entry per kept step, in a list whose index is the step's place: the step's name, whether it is done, the set of step names the most recent answer giving it gave, and that answer's run count for it. Read the answer's step names once into a set; turn done first (against each kept step's own stored set), then record the given steps in the answer's order, so a step given by this answer never turns done by it. |
| B — `KeptSteps::shown` / `held_back` | Walk the kept list in place order and look each step up in the held answer's entries; a step's running entries are the held entries with its name, in the order the answer gives them. Build every suffix in one function so the scene's and *Running now*'s keys cannot drift apart. |
| B — feeding and reopening | `apply_change_step` already learns the landing from `apply`; take the value from the slot only on the valid landing. `keep_steps` mirrors `keep_journey_change`. |
| C — state in the record | The record of a line carries its state's kind; the paired-line check that decides "keep the mark" compares words and that kind. Pairing itself stays on words, then key, so a line turning done pairs with itself and is marked updated. |
| C — held-back records | The held-back store sits on the group beside its drawn lines. Collect it before comparing: every record in the group's earlier tree and earlier store whose key the answer holds back. After comparing, keep those the new tree does not draw. In the comparison, an unpaired earlier line whose key is held back does not set "left"; an unpaired new line, and each line under a newly drawn one, looks its key and words up in the store before it is marked new. Keep the store's records out of the drawn lines' order, so `place::write_marks` still zips each drawn line with its own record. |
| D — `domain::scene` | None |
| D — `scene::moves` | None |
| E — `domain::project_screen` | None |
| F — `domain::words` | None |
| G — `domain::desk` reopening | None |
| H — public-items list | The list is the architecture test's own print of the public items; regenerate the changed lines the way that test reads them rather than writing them by hand. |
| I — `web/src/bridge` types | None |
| J — `web/src/style.css` | The header's state chip (`.header-state`, `.header-mark`) is the house form of a chip; the done chip takes that base with `{colors.primary}` words. The running stone's rule is the model for the done stone's, without its ink ring. |
| K — `web/src/view` | Set the word through `textContent` and the kind through `dataset`, so a step name or a word holding markup stays text (QC-18). The element is kept per line and taken off the page when `state` goes, as `old` is today. |

---

## 5. Test Additions

The rows below map every Example of `change_spec.md` to a test, then every rule-implied edge. Layer 7 (Behave) is QA's red, committed before this design (`qa_record.md`), and is listed once at the end.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `crates/ka-desk-core/src/domain/project/kept_steps/tests.rs` | 1 — Unit | none — `KeptSteps` takes `ChangeStep` values | New: `{plan}` then `{review}` — `plan` done at place 0, `review` running at place 1 (Example 1; CP-672, CP-680). |
| B | same | 1 — Unit | none | New: `{plan, build}` then `{review, build}` — order `plan` (done), `build` (running), `review` (running) (Example 2; CP-680). |
| B | same | 1 — Unit | none | New: `{plan, review}` then `{plan}` — `review` not done, not shown; then `{}` — `plan` not done, not shown (Examples 3, 4; CP-673 *No step takes its place*). |
| B | same | 1 — Unit | none | New: `{plan}`, `{review}`, `{}` — `plan` stays done, `review` not shown (Example 5; CP-672 *once done, stays done*). |
| B | same | 1 — Unit | none | New: `{plan}`, `{plan, review}`, `{plan, close}` — `review` done at place 1, `close` at place 2 (Example 6). |
| B | same | 1 — Unit | none | New: `{plan, review}`, `{plan}`, `{close}` — `plan` and `review` both done, order `plan`, `review`, `close` (Example 7; "a later answer" is any later answer). |
| B | same | 1 — Unit | none | New: `{plan, review}`, `{plan}`, `{plan, review}` — `review` running again at place 1 (Example 8; CP-673, CP-680). |
| B | same | 1 — Unit | none | New: `plan` done, then `{plan, close}` — `plan` running again at place 0 (Example 9; CP-673 *Given again*). |
| B | same | 1 — Unit | none | New: `{plan run-1, plan run-2}` then `{plan run-1, review}` — `plan` running with one entry (Example 10; CP-673 *Parallel runs*). |
| B | same | 1 — Unit | none | New: `{plan run-1, plan run-2}` then `{review}` — `plan` done with exactly one entry, `run: None` (Example 11; CP-678, CP-684). |
| B | same | 1 — Unit | none | New: first answer `{design}` — one shown step, nothing else kept (Example 12; CP-674). |
| B | same | 1 — Unit | none | New: `{close}` then an `Ended` answer — `shown` empty, `close` never done (Example 13; CP-674, CP-677). |
| B | same | 1 — Unit | none | New: each status other than `Running` (`NoStateFile`, `Unreadable`, `NotAChangeWalk`, `Ended`, `NothingPending`) leaves the record unchanged, and `shown` for it is empty (rule edge, CP-677). |
| B | same | 1 — Unit | none | New: a running change with no name, after `plan` was seen — record unchanged, `plan` not done, `shown` gives only the nameless answer's own steps with `unnamed-` suffixes (Example 16; CP-675, CP-677). |
| B | same | 1 — Unit | none | New: `plan` done for `x`, a nameless answer, then `x` with `{review}` — `plan` shown done again at place 0 (Example 17; CP-677). |
| B | same | 1 — Unit | none | New: `a` with a done `plan`, then `b` running with `{plan, build}` — the record keeps only `b`'s two steps, both running, none done (Example 18; CP-676). |
| B | same | 1 — Unit | none | New: `held_back` lists the done steps' suffixes for a nameless held answer and for an `Ended` one, and is empty for a held answer naming the record's change (rule edge, CP-677 with CP-685). |
| B | same | 1 — Unit | none | New: suffixes — a named step at place `p` gives `p`, its further runs `p-1`, `p-2`, a done step `p`; a nameless step `unnamed-p` (contract of `ShownEntry`). |
| B | same | 1 — Unit | none | New: interleaved runs `{plan r1, build, plan r2}` — `plan`'s two entries stand together at its place, then `build` (CP-680, the runs of one step stand together). |
| B | same | 1 — Unit | none | New: a held value the record never took (set without `take`) draws its steps as running in the answer's order (the fallback `shown` states). |
| B | `crates/ka-desk-core/src/domain/project/tests.rs` | 1 — Unit | none — `OpenProject` takes `Answer` values | New: a valid change-step answer reaches the record; a refused one, an unusable one, a lost one, one from an older generation and one for another opening do not (CP-675). |
| B | same | 1 — Unit | none | New: while lost, an answer the project does not take turns nothing done, and the first valid answer after the server answers again counts (Examples 14, 15; CP-689). |
| B | same | 1 — Unit | none | New: `keep_steps(Some(..))` carries the record; `keep_steps(None)` leaves it empty (CP-676). |
| G | `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs` | 1 — Unit | `mockall`'s checked mocks of the desk's ports, through `DeskPorts`, as the file's other tests | New: `plan` done, the same project opened again from the header — the new `OpenProject` keeps the record (Example 19; CP-676). New: another project opened, then this one again — the record is empty (Example 20; CP-676). |
| A | `crates/ka-desk-core/src/domain/view/tests.rs` | 1 — Unit | none | New: a line with a `done` state serialises `"state": {"kind": "done", "text": "done"}` and a line without one carries no `state` key; a done stone serialises `"done": true` and a stone that is not done carries no `done` key. Modify: the existing `SceneObject` and `Line` literals gain the new fields, their assertions unchanged. |
| D | `crates/ka-desk-core/src/domain/scene/tests.rs` | 1 — Unit | none | New: an open project fed `{plan}` then `{review}` draws `stone-0` done and not running, then `stone-1` running (Example 1; CP-678, CP-679). New: the done stone is drawn while lost (Example 14; CP-689). New: no kept stone for a nameless held answer, for an `Ended` one, and for a reading not offered (CP-677). Modify: `two_steps_of_one_name_are_two_stones_with_their_own_keys` expects `["stone-0", "stone-0-1"]` in place of `["stone-0", "stone-1"]` — it still proves the two stones have keys of their own. |
| D | `crates/ka-desk-core/src/domain/scene/moves/tests.rs` | 1 — Unit | none | New: a done stone whose line carries a first-given mark, and whose change line carries one, gets no movement, while a running stone beside it does (CP-681). |
| E | `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` | 1 — Unit | none | New: `{plan}` then `{review}` — the change line's nested lines are `step-0` `Step: plan` with the `done` state and only the place line under it, then `step-1` `Step: review` with no state (Example 1; CP-684). New: `{plan run-1, plan run-2}` then `{review}` — one `Step: plan` line, done, no `Identified as` line (Example 11). New: the place line stands under every step line, done or running (Example 28; CP-690). New: the change-step `Answered` lists `step-0` as held back for a nameless held answer after `plan` was done, and lists nothing for a held answer naming the kept change (CP-685). New: a done line's words hold the done word exactly and nothing that says passed, approved, succeeded, merged or when it ended (CP-684). |
| C | `crates/ka-desk-core/src/domain/change_marks/tests/running_now.rs` | 1 — Unit | none — the ledger is a value | New: a nested line whose words stay and whose state turns done is marked `Updated · just now`; turning running again is marked `Updated` too (Examples 1, 9; CP-685). New: a nested line not in the view before, coming back done, is marked `New` (Example 7). New: a held-back done line not drawn leaves no removal line and keeps its record; drawn again with the same words and state it carries the mark it carried before, at its first-shown age, and nothing for coming back, with no key among `first_given` (Example 17; CP-685 bullet 4; the reused age QA left to layer 1). New: a held-back line whose parent leaves — the walk ended — still draws the removal line, and the line drawn again under a newly drawn parent takes its kept mark (CP-673 with CP-685). New: a held-back record whose key a later answer no longer lists is dropped, and the line drawn after that is marked `New` (CP-676: the kept steps went). New: a nested `run` line leaving when its step turns done draws the removal line (Example 11, see § Architect Review Notes). |
| C | `crates/ka-desk-core/src/domain/change_marks/tests.rs` | 1 — Unit | none | Modify: the `Answered` literals gain `held_back: Vec::new()`, assertions unchanged. |
| C | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | 1 — Unit | none | Modify: the `Answered` literal gains `held_back: Vec::new()`, assertions unchanged. |
| A | `crates/ka-desk-core/src/domain/project_screen/tests/stands.rs` | 1 — Unit | none | Modify: the `Line` literals gain `state: None`, assertions unchanged. |
| G | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` | 1 — Unit | `mockall`'s checked mocks through `DeskPorts` | Modify, per the spec's Gap 11: in `a_published_change_is_marked_and_a_tick_that_changes_nothing_publishes_nothing`, `the_same_project_opened_again_by_name_keeps_the_mark_with_its_age`, `another_screen_advances_nothing_and_the_next_project_view_marks_the_change_at_just_now`, `pending_refused_and_superseded_openings_keep_the_published_opening_serial`, `published_marks_keep_both_lifetimes_across_independent_readings`, `same_project_reopening_keeps_both_stamps_through_the_journey_only_view`, `a_newer_running_answer_after_reopening_compares_with_the_last_drawn_answer` and `a_withdrawal_or_return_gives_the_header_its_mark_and_the_return_mark_replaces_the_updated_one`, the newly given step's mark word changes from `Updated` to `New`, at the same age and key; each keeps every other assertion. Where one of them looks the newly given step's line up by its old position, it looks it up at the step's new key (`step-1` where `plan` gave way to `review`). |
| G | `crates/ka-desk-core/src/domain/desk/tests/change_marks/moves.rs` | 1 — Unit | `mockall`'s checked mocks through `DeskPorts` | Modify, per Gap 11: `a_mark_that_ages_to_two_minutes_gives_no_moves` and `lost_with_a_standing_mark_and_answering_with_the_same_steps_draws_it_again_and_moves_nothing` change `Updated` to `New`; `a_step_change_gives_the_published_stone_moves_and_the_next_view_has_none` and `lost_while_plan_runs_and_answering_with_review_gives_moves_in_the_first_view_after` expect the scene's movements `[None, Some(key)]` in place of `[Some(key)]`, and keep asserting the movement is given once, in the view named. |
| H | `crates/ka-desk-core/tests/architecture.rs` (unchanged) with `core-public-items.txt` | 6 — Architecture | none | Modify the list only: the test checks every forbidden edge of `docs/nfdr.md` § 1.2 it checks today, no import cycle among the core's modules, and the core's public items against the list, which now names `LineState`, `LineStateKind`, `KeptSteps` and the new fields (CP-697). |
| K | `web/tests/ui/project-view.test.ts` | 4 — UI | none — the view drawn is a fixture | New: a line with a `done` state draws the word in its own element inside the line, outside its nested list, carrying the kind `done`, beside the line's words and before its mark; a newer view without `state` takes the element off; the page draws the step lines in the order the view gives (Examples 1, 29; CP-684, CP-691). New: a step turning done while focus is in the "Project name" field keeps the field's text and focus and announces nothing (Example 25; CP-686). |
| J, K | `web/tests/ui/reflow-and-contrast.test.ts` | 4 — UI | none | New: the done word stands on a chip with an outline and a rounded edge, `{colors.primary}` on `{colors.white}`, holding at least 4.5 to 1 (Example 27; CP-687). |
| K | `web/tests/ui/text-only.test.ts` | 4 — UI | none | New: a done step named `<img src=x onerror=alert(1)>` shows those characters and adds no element (Example 24; CP-694). |
| J, K | `web/tests/ui/scene-look.test.ts` | 4 — UI | none | New: a stone the view marks done is filled `{colors.primary}` with no ball, and differs from a running stone and from an ink stone (CP-678). New: the done stone holds at least 3 to 1 against the water behind it (Example 26; CP-682). New: with pause on, and with reduced motion emulated, a done stone runs no animation (Examples 22, 23; CP-688). |
| K | `web/tests/ui/scene.test.ts` | 4 — UI | `Motion` — the recording motion the file's tests already hand `createScene` | New: a view whose stones are done, running, running in that order draws them at their positions in that order (Example 2; CP-680, CP-691). New: a done stone, which the view gives no `moves`, is never handed to motion (CP-681, CP-693). |
| K | `web/tests/ui/support/fixtures.ts` | 4 — UI | none | Modify: a fixture line with a `done` state and a fixture done stone, for the rows above. |
| QA | `.behave/features/ka_desk_keeps_finished_steps_as_blue_stones.feature` and the five changed clauses in the features `qa_record.md` names | 7 — Specification | the scripted journey server | Already committed by QA (red). The change makes them pass, with every other committed scenario (CP-698, CP-699). |

**Coverage, by Example of `change_spec.md`:** 1 — B, D, E, C, K, Behave · 2 — B, K, Behave · 3, 4 — B, Behave · 5 — B, Behave · 6 — B · 7 — B, C, Behave · 8 — B · 9 — B, C, Behave · 10, 11 — B, E, C, Behave · 12 — B · 13 — B · 14, 15 — B (project), D, Behave · 16 — B, Behave · 17 — B, C, Behave · 18 — B, Behave · 19 — G, Behave · 20 — G, Behave · 21 — no code test: the kept steps live in memory only, so a launch starts with none, as every row of B starts from `KeptSteps::default()` · 22, 23 — scene-look, Behave (reduced motion) · 24 — text-only, Behave · 25 — project-view, Behave · 26 — scene-look, Behave · 27 — reflow-and-contrast, Behave · 28 — E, Behave · 29 — project-view, scene.

**Rule-implied edges:** CP-675's refused, unusable, older-generation and other-opening answers — covered by the B row in `project/tests.rs`. CP-677's not-offered, unreadable-state-file and not-a-change-walk cases — covered by the B row on statuses other than `Running` and the D row on a reading not offered. CP-692 — clippy over the core, unchanged, with no new call to a clock or the machine. CP-693 — the existing layer-6 check that `animate(` appears only in `web/src/motion/`, unchanged, and the K row in `scene.test.ts`. CP-695 — the QC-31 review in § Architect Review Notes. CP-696 — the done stone and its line are built from the answer in the view that takes it, so they share that view's 2-second timing, already measured by QC-32's layer-5 test; Behave's first scenario checks it within 2 seconds.

**What this change stops proving.** The eight `change_marks.rs` tests and two `moves.rs` tests Gap 11 names stop asserting `Updated` on the newly given step and the single movement `[Some(key)]`; the clause they proved — a step that gives way is marked and its stone moves once — is re-proved by the same tests asserting `New` on the newly given step and `[None, Some(key)]`, and by the C row on a line turning done. `two_steps_of_one_name_are_two_stones_with_their_own_keys` stops asserting the key `stone-1`; the clause, unique keys for two stones of one step, is still asserted with the new key. No other assertion is retired.

---

## Testing the change from outside the code

- A step the walk goes past stays as one blue stone at its place, and its line says `done` on the done chip — reached through the browser way in (`docs/nfdr.md` § 9, `**Behave way in:** browser`): a scenario has the scripted journey server read the change as running with one set of steps, then with another, and reads *Running now*'s lines and the scene's stones from the test build's page.
- A done step staying done, a step leaving with nothing in its place, a step turning done later, a step given again, parallel runs, a nameless change, another change, the same project opened again, another project, a lost server, reduced motion, no announcement, and a name shown as text — reached through the same browser way in, each by the scenario QA committed for it (`qa_record.md`).

---

## Records this change makes false

None — read `docs/adr/` (0001 to 0010 and the index), `docs/nfdr.md`, `docs/fdr.md` and `docs/SDD.md` § 3; nothing in them goes false. The kept steps are a transient in-memory record of the readings the `project-view` part already owns ("Validated readings … and renderable view records"), and § 3 *What is held* keeps transient everything it does not name as persisted. `fdr.md` R-105 and `UXD.md` UX-F2 step 3's whole chain stay unmet as they were, handed on by the spec.

---

## Architect Review Notes

- **QC-2 review, at `development-design` (this change touches `web/src/view/`):** holds. The core decides which steps are done, the order of the stones and lines, the word `done` and the chip's kind, and puts each in the view. `project-view.ts` draws `state.text` with `state.kind` as given, and `scene.ts` toggles a look from the `done` flag the core sets, both in the order given. Neither sorts, filters nor derives anything.
- **QC-31 review, at `development-design` (this change adds to the view):** holds. The view gains, on a line, a state of kind `done` with its word, and, on a scene object, a `done` flag. Both say only whether a server-named step is done. No personal data is held, and nothing is added to the settings file.
- **QC-24 (a dependency is added deliberately):** no crate and no package is added.
- **QC-14, QC-15, QC-25, QC-42:** not triggered — no adapter, port, settings store or entry point is touched.
- **(b) Answers other than a named running change feed nothing:** an answer whose status is not `Running` neither adds a step, nor turns one done, nor empties the record, whatever its `change` field holds. Reason: CP-672 and CP-676 speak only of answers that give steps of a running change or name a different change as running; reading steps or a name out of an ended or unreadable state would claim what the reading does not show. This keeps `close` from turning done on an `Ended` answer (CP-674).
- **(b) Kept steps realized by construction, not by the held answer's order:** the drawn order is the record's place order (CP-680), held in the record's own list, never the answer's order or the stored order of `change.steps`. The same list feeds the scene and *Running now*, so the parts say what the scene shows (UX-A12) by construction.
- **(b) The key scheme:** a step's stone and line keys come from its place in the record (`stone-{p}`, `step-{p}`, `-{r}` for further runs), not from its position in the drawn list, so a key stays the step's while the kept steps last. A nameless change's keys take an `unnamed-` prefix, so a nameless answer's own lines never share a key with a done line it holds back. This changes the key of a step's second run (`stone-0-1` where it was `stone-1`), which one scene test pins (§ 5).
- **(b) How CP-685's fourth bullet is realized:** the ledger keeps the record of a done line the answer holds back, so the line drawn again takes its earlier mark at its first-shown age and no mark for coming back. Only done lines are held back. A running kept step that CP-677 hides is a line that left, and comes back `New`, by CP-685's second bullet. Where the change reading is not drawn at all (not offered, not yet read, unreachable, cannot be shown) the ledger already records nothing for it, so the done lines come back with their marks by today's rule.
- **(b) A run line leaving when its step turns done:** when a step with several runs turns done, its `Identified as` lines and its further run lines leave, and *Running now* ends with the removal line, as it does today when one of several runs leaves. Reason: those runs are information no longer given, which is what that line says (`CONTENT.md` § Item updates), and the spec's Example 11 asks only for one done line with no run line.
- **(b) The state word is a field of the line, not part of its words:** `Line.state` carries the word and its kind, as the header carries `state` with `state_kind`. Reason: the page must draw the word on its chip without reading words, and the step line's words stay `Step: {step name}`, so the ledger pairs a line turning done with itself and marks it updated.
- **(d) Literal fill-ins inside sub-jobs A and C:** sub-jobs A and C each also fill the new field in every existing struct literal across the crate, in modules that are not their own. Reason: no green point exists between declaring a field and filling every literal, and each fill-in states the field's empty value with no behaviour of its own. Both are stated as atomic-landing edges in § 3.
- **(e) Nothing placed outside the parts table:** every new piece of logic is `project-view`'s, and the one `desk-dispatch` change (carrying the record through a reopening) is the opening rule `desk-dispatch` already holds.
