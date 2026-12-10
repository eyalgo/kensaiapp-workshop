# Change Design — Mark every change of state on the project view live, and time it

**Date:** 2026-12-10
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the mark beside a line that is new on the project view; the mark beside a line whose words changed; the mark beside the header's state words; the line a part of the project view draws when something in it is no longer there; the line *Where the project stands* draws when the journey reading is given again
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build runs across the Rust core and the web surface, and inside the core the view record, the marks ledger and the screen wiring must land in that order.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`

---

## 1. Change Summary

The core works out every mark and keeps the memory behind them. The page draws what the view gives
and starts motion's existing rise. A new ledger in `ka-desk-core`, `ChangeMarks`, holds what the
project view last drew from each reading's answer for the project it last showed, with the marks
standing on those lines. It also holds the line each part draws for something that left (CP-504) and
the header's mark. The ledger lives in the `Session`, not in the `OpenProject`. Reopening the same
project builds a new `OpenProject`, and the marks must outlive that (CP-508). The ledger is advanced
only when a project view is published, so "the earlier view" is always the last one drawn (CP-502),
whatever another screen hid in between. `screen()` stays a pure function of the session. A new
`screen_and_marks()` also returns the ledger as it stands once that view is drawn, and
`Desk::update` stores it in the same hold of the lock that publishes the view. The view record gains
a `mark` on a line and a `state_mark` on the project view's body. Each is a key, which changes only
when a mark is replaced, plus its words with the age. The page draws each mark inside its line's own
list item and rises it through `web/src/motion/` when its key is new to that line. The return line of
*Where the project stands* is reworded by the content step (CP-511). The two existing timing tests
also require the mark (CP-517). Modules affected: `crates/ka-desk-core`, `web/src/bridge/` (types
only) and `web/src/view/`. `web/src/motion/`, `web/src/logger.ts` and every module of
`crates/ka-desk-app` are unchanged.

---

## 2. Blast Radius

Every new piece of logic is placed by `docs/SDD.md` § 3. Comparing two views and keeping marks are
"renderable view records" and "freshness", so they belong to `project-view`, which lives in
`crates/ka-desk-core`. Drawing a mark and handing it to motion is "keyed DOM updates", so it belongs
to `view-renderer` (`web/src/view/`). The rise is a "state transition" of `motion-controller`
(`web/src/motion/`), which already exists and does not change. Carrying the new fields across is
"ordered view delivery" in `surface-bridge` (`web/src/bridge/`), and only its types change.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` (`domain`) | Modified | **`project-view` part.** New `domain::change_marks` holds the ledger, compares one view's drawn-from-answer lines with the last drawn, and places the marks' words and the CP-504 line. New `domain::age` takes the age words out of `project_screen::changed` so that both use one copy. `project_screen` records which top-level lines each reading's answer drew, and whether the header's state words came from a walk-states answer. `view` gains the `Mark` record, `Line.mark` and `Body::ProjectView.state_mark`. `session` holds the ledger. `screen` gains `screen_and_marks`. `desk` stores the ledger it is given. `words` gains the change's words and rewords `STANDS_BACK`. No new import cycle (Architect Review Notes, the CP-521 review). **Required architecture test:** the core is a unit of two or more modules with no architecture test, and this change touches it, so by `testing_doctrine.md` § *The required architecture test* it owes one. NFDR RN-31 gives that test to the change that first runs where the card installs `cargo-modules`. The product's decision file outranks the doctrine default here, so this change does not add it (CP-521; Architect Review Notes). |
| `crates/ka-desk-core` (`ports`) | Unchanged | — |
| `crates/ka-desk-app/src/adapters/` | Unchanged | — (the view crosses as JSON; the new fields are optional) |
| `crates/ka-desk-app/src/entrypoints/` | Unchanged | — |
| `crates/ka-desk-app/src/main.rs` | Unchanged | — |
| `web/src/bridge/` | Modified | **`surface-bridge` part, types only.** `port.ts` declares `Mark`, `Line.mark?` and the project view body's `state_mark?`, mirroring the core by field name. `index.ts` re-exports `Mark`. No runtime module changes. |
| `web/src/view/` | Modified | **`view-renderer` part.** New `change-mark.ts` draws one mark from the view's words and says whether it newly appeared or was replaced. `project-view.ts` places a line's mark inside the line's own item, and hands each new or replaced mark to `surface.motion.rise` once the item is in the page. A part's first draw is the exception. `header.ts` does the same for the header's mark, beside the state words. **Required architecture test:** the web package has one (`tests/architecture/cycles.test.ts`, QC-47), and it keeps passing with the new module. Its public items stay none. |
| `web/src/motion/` | Unchanged | — (the existing `rise` is reused as it is) |
| `web/src/logger.ts` | Unchanged | — (it still holds no import statement, which holds QC-48; CP-520) |
| `web/src/main.ts` | Unchanged | — |

Transitive blast radius: `ka-desk-app` imports `ka-desk-core`'s `View`, `Body` and `Line`. Its only
uses outside the core read them with `..` patterns (`tests/journey_withdrawal.rs`,
`tests/journey_recovery.rs`), and it builds none, so it is unaffected. Within the core, two struct
literals of `Line` gain `mark: None`: `project_screen::plain` and `view/tests.rs` lines 128 and 351.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/change_marks.rs` (new) | Keeps the marks standing on the project view the owner last looked at. | Rust, 400 lines (planned ≈ 150) |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/snapshot.rs` (new) | Declares the shapes the ledger records a drawn view in. | Rust, 400 (≈ 70) |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/compare.rs` (new) | Matches one reading's newly drawn lines against the lines it drew last. | Rust, 400 (≈ 150) |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/place.rs` (new) | Writes the standing marks' words onto the view being drawn. | Rust, 400 (≈ 120) |
| `project-view` | `crates/ka-desk-core/src/domain/age.rs` (new) | Tells an elapsed time in the product's age words. | Rust, 400 (≈ 40) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` (241 at base) | Builds the project view's header, title and parts from the open project's held readings. | Rust, 400 (≈ 270) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/running.rs` (206) | Builds *Running now* from the change-step and walk-states readings. | Rust, 400 (≈ 220) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/stands.rs` (139) | Builds *Where the project stands* from the journey reading. | Rust, 400 (≈ 145) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/changed.rs` (70) | Builds the CP-439 line for the journey reading's withdrawal or return. | Rust, 400 (≈ 42) |
| `project-view` | `crates/ka-desk-core/src/domain/view.rs` (175) | Declares the view the page draws. | Rust, 400 (≈ 180) |
| `project-view` | `crates/ka-desk-core/src/domain/view/project.rs` (123) | Declares the project view's records. | Rust, 400 (≈ 140) |
| `project-view` | `crates/ka-desk-core/src/domain/screen.rs` (224) | Builds the view from the session in CP-2's order. | Rust, 400 (≈ 240) |
| `project-view` | `crates/ka-desk-core/src/domain/screen/project.rs` (113) | Builds the project view's body from the open project. | Rust, 400 (≈ 130) |
| `project-view` | `crates/ka-desk-core/src/domain/words.rs` (289) | Holds every word ka-desk shows. | Rust, 400 (≈ 296) |
| `project-view` | `crates/ka-desk-core/src/domain.rs` (40) | Declares the domain's modules with their public items. | Rust, 400 (≈ 43) |
| `instance-session` | `crates/ka-desk-core/src/domain/session.rs` (332) | Holds what the session knows. | Rust, 400 (≈ 337) |
| — (the core's session service; SDD § 3 names no part for it) | `crates/ka-desk-core/src/domain/desk.rs` (185) | Publishes the session's view behind one lock. | Rust, 400 (≈ 190) |
| `surface-bridge` | `web/src/bridge/port.ts` (196) | Declares the page's one way to the core and the shapes it carries. | TypeScript, 400 (≈ 210) |
| `surface-bridge` | `web/src/bridge/index.ts` (24) | Re-exports the bridge's types. | TypeScript, 400 (≈ 25) |
| `view-renderer` | `web/src/view/change-mark.ts` (new) | Draws one change mark in the words and key the view gives. | TypeScript, 400 (≈ 45) |
| `view-renderer` | `web/src/view/project-view.ts` (171) | Draws an open project's parts and lines as the view gives them. | TypeScript, 400 (≈ 200) |
| `view-renderer` | `web/src/view/header.ts` (84) | Draws the page's banner. | TypeScript, 400 (≈ 100) |
| `view-renderer` | `web/src/style.css` | Styles the page. | no budget (CSS is not a registered language) |

`desk.rs` sits in `ka-desk-core`, the core's unit. SDD § 3 gives the session service no part of its
own, so its row names it by what it does. No file the change touches is over
its budget at the base. The two test files the change would push past 800 lines are not touched, and
the new tests go into new files (§ 5): `web/tests/ui/motion.test.ts` is 725 lines and
`crates/ka-desk-core/src/domain/screen/tests.rs` is 747.

---

## 3. Sub-jobs

The core is one module in NFDR § 1.2. It holds three seams with a real ordering edge between them, so
it is cut below module granularity. A1 is the view record and the age words. A2 is the ledger, which
writes `Mark`s into `Line`s and uses the age words, so it needs A1. A3 is the wiring that makes
`project_screen`, `session`, `screen` and `desk` use the ledger, so it needs A2. Building A3 first
would leave the screen calling a ledger that does not exist.

### Sub-job A1 — `crates/ka-desk-core`: the view record and the age words
**Scope:** `view/project.rs`, `view.rs`, `domain.rs`, `project_screen.rs` (`plain` only), `project_screen/changed.rs`, new `age.rs`, `view/tests.rs`.
**Exposes:**
- `pub struct Mark { pub key: String, pub text: String }`, in `view/project.rs`, deriving what `Line` derives, re-exported from `view` and from the crate root. `key` is unique within one launch, and changes when the mark is replaced but not when only its age moves on. `text` is the whole mark: its word, ` · ` and the age.
- `Line.mark: Option<Mark>`, absent from the JSON when `None`, as `old` is. `plain()` sets it to `None`.
- `Body::ProjectView.state_mark: Option<Mark>`, absent from the JSON when `None`.
- JSON: a line carries `"mark": {"key": "…", "text": "…"}`, and the project view body carries `"state_mark": {…}`.
- `pub(crate) fn age_words(elapsed: Duration) -> String` in `domain::age`. It moves out of `project_screen::changed` with its constants and its behaviour unchanged, and `changed_line` calls it there.
**Depends on:** none

### Sub-job A2 — `crates/ka-desk-core`: the marks ledger, `domain::change_marks`
**Scope:** new `change_marks.rs`, `change_marks/snapshot.rs`, `change_marks/compare.rs`, `change_marks/place.rs`, `words.rs` (the new constants), and `change_marks/tests.rs` with its child files.
**Exposes:**
- `pub enum Source { ChangeStep, WalkStates, Running, Journey }`. It names whose answer a group of lines was drawn from. `Running` is the "Nothing is running." line, which draws on both readings of *Running now*.
- `pub struct Answered { pub part: PartKey, pub source: Source, pub keys: Vec<String> }`. It is the top-level line keys one source's answer drew in one part, in drawn order. It is present only while that answer is drawn, which includes held answers drawn old while the server is lost. Its `keys` may be empty, for an answer drawn with no line.
- `pub struct ChangeMarks`, which derives `Debug`, `Clone`, `Default`, `PartialEq` and `Eq`. Its fields are private. It holds the project it last showed (instance folder and name). For each part and source, it holds the lines last drawn from that answer, as a tree of keys and words, with the mark standing on each line: its kind (new line or changed words), its key and the moment it was first shown. For each part it holds the CP-504 line, with its source, key and moment. It also holds the header's state words last drawn from a walk-states answer, the header's mark, and the next key number.
- `pub fn mark(&self, drawing: Drawing<'_>) -> Marked`, a pure method with no clock. `Drawing` is a plain struct with `instance: &Path`, `project: &str`, `now: Option<&Moment>` (the open project's `seen_at`), `lost: bool`, `parts: Vec<Part>` (unmarked), `answered: Vec<Answered>` and `state_from_answer: Option<&str>` (the header's state words, set only while they come from a walk-states answer). `Marked` holds `parts: Vec<Part>` (marked, with any CP-504 lines inserted), `state_mark: Option<Mark>` and `after: ChangeMarks`.
- The contract `mark` keeps. It holds by construction: Architect Review Notes (b) state each locked reading.
  1. A `project` or `instance` other than the ledger's starts from an empty ledger for that project. That is a switch (CP-508).
  2. While `lost`, nothing is marked, no CP-504 line is inserted, and `after` equals `self` (CP-509).
  3. For each `Answered` group, a group the ledger has never drawn is recorded with no mark (the first answer, CP-502). A drawn group is compared with the ledger's record by § 4's matching rule. An unchanged line keeps its standing mark. A line whose words changed gets a new mark of the changed kind. A line new to its siblings gets a new mark of the new kind, and its nested lines get none. A nested line whose words change under an unchanged or changed parent gets its own mark. An earlier line with no match left, and the part's CP-504 line is replaced by a new one with that group as its source. A group absent from `answered` keeps its record and its marks untouched, and none of them is drawn (CP-506).
  4. The header compares `state_from_answer` with the ledger's last header words in the same way. A difference makes a new header mark. With `None`, the header's record and mark stay, and no mark is drawn.
  5. Every drawn mark's text is its kind's words filled with `age_words(now − first shown)`. A CP-504 line is a `Line` keyed `changed-gone-<n>`, with `marks_change: true` and its words filled with the same age. It sits in *Running now* at the end of the part. In *Where the project stands* and *Walked so far* it sits right after the part's last line drawn from the journey answer, and so before CP-439's line (CP-504's places).
- Words, from the content step's `change_text.md`, in `words.rs`: `MARK_NEW` and `MARK_CHANGED` (a line's mark, `{age}` filled), `STATE_MARK` (the header's mark), `PART_GONE` (the CP-504 line, the same for all three parts). The constant names are the design's. The words are the content step's.
**Depends on:** Sub-job A1 (needs `Mark`, `Line.mark` and `age_words`)

### Sub-job A3 — `crates/ka-desk-core`: the ledger wired into the screen and the desk
**Scope:** `project_screen.rs`, `project_screen/running.rs`, `project_screen/stands.rs`, `session.rs`, `screen.rs`, `screen/project.rs`, `desk.rs`, `words.rs` (`STANDS_BACK` reworded), and the desk-level tests.
**Exposes:**
- `ProjectScreen` gains `pub answered: Vec<Answered>` and `pub state_from_answer: bool`. The part builders fill them. *Running now* gets a `ChangeStep` group while the change-step status is `Value`, a `WalkStates` group while the walk-states status is `Value`, and a `Running` group while both are `Value`. *Where the project stands* and *Walked so far* each get a `Journey` group while `journey_status` is `Value`. `state_from_answer` is true while the walk-states status is `Value`, held answers while lost included. `project_screen(project, offers)` keeps its signature and still returns the unmarked screen, so every existing `project_screen` test keeps its assertions.
- `Session` gains `pub marks: ChangeMarks`, which starts as `ChangeMarks::default()` and is never kept in the setting (CP-522).
- `pub fn screen_and_marks(session: &Session, revision: Revision) -> (View, ChangeMarks)` in `screen.rs`. When the body is the project view, it passes the unmarked screen through `session.marks.mark(…)` and returns `Marked.after`. For every other body it returns `session.marks` unchanged, so a screen that hides the project view never advances the ledger (CP-502, CP-508). `screen(session, revision)` keeps its signature and returns the first half.
- `Desk::update` builds the view with `screen_and_marks`, and stores the ledger in `state.session.marks` in the same hold of the lock in which it stores the view. `publish_if_changed` keeps comparing `screen(…)` with the last view.
- `STANDS_BACK` takes the content step's words (CP-511). Its key, its place and its `· {age}` ending stay.
**Depends on:** Sub-job A2 (needs `ChangeMarks`, `Answered`, `Source`, `Drawing` and `Marked`)

### Sub-job B — `web/src/bridge/`: the view's new fields
**Scope:** `port.ts`, `index.ts`.
**Exposes:** `export type Mark = { key: string; text: string }`. It adds `mark?: Mark` on `Line` and `state_mark?: Mark` on the project view body, re-exported as a type from `index.ts`.
**Depends on:** Sub-job A1 (needs the JSON shape of `Mark`, `mark` and `state_mark`)

### Sub-job C — `web/src/view/`: drawing a mark and starting its rise
**Scope:** new `change-mark.ts`, `project-view.ts`, `header.ts`, `style.css`, and the web tests of § 5.
**Exposes:**
- `createChangeMark(doc: Document, className: string)` returns `{ element: HTMLElement; update(mark: Mark | undefined): boolean }`. `update` sets the element's text to `mark.text`, as text and never as markup. It returns true only when the key is new to this element: it showed no mark before, or it showed another key. It returns false for the same key with a newer age, and for no mark. The caller removes the element when `mark` is absent.
- `project-view.ts` puts a line's mark element inside the line's own `li`, right after the line's words and before its old mark, its "Copy path" and its nested list. That keeps it outside the nested `ul` and outside every button, where QA's step reads a line's own words. After the list is arranged, each mark whose `update` returned true is handed to `surface.motion.rise(element)`. The part's first draw is the exception: a mark drawn then arrives with the panel, as a change line does (CP-512).
- `header.ts` puts the header's mark element after the state words and before the old mark, and rises it the same way once the project controls already drew.
- `style.css` gives `.line-mark` and `.header-mark` `display: inline-block`, so that `translate` moves them, and a colour that holds 4.5 to 1 on the panel and on the banner (CP-515).
**Depends on:** Sub-job B (needs `Mark` and the two optional fields)

**Build sequence:**
```
Parallel start: Sub-job A1
After A1: Sub-job A2, Sub-job B  [parallel]
After A2: Sub-job A3
After B: Sub-job C
```
The suite is green between every pair of sub-jobs. The new fields are optional on both sides, so a
core that never sets them and a page that never draws them each still pass. No atomic-landing edge
applies. The Behave scenarios QA committed turn green only once A3 and C have both landed.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A1 — `Mark`, `Line.mark`, `state_mark`, `age_words` moved | None |
| A2 — `compare.rs`, matching one group's lines | Pair siblings in two passes. First pair lines whose words are identical, one to one in drawn order, preferring an earlier line with the same key. Then pair what remains by key: such a pair is a line whose words changed. A new line left unpaired is new. An earlier line left unpaired has left. Recurse into the nested lines of every pair. Lines under an unpaired new line get no mark. Compare words only, never `old`, `path` or `marks_change`. The first pass is what keeps an unchanged station unmarked when the server inserts another before it, since keys like `open-{index}` shift. |
| A2 — `change_marks.rs`, the ledger's step | The ledger is a value. `mark` builds the next ledger from `self` and never mutates it, so drawing the same session twice yields the same view. A new mark's moment is `now`, the open project's `seen_at`. A mark's key is `mark-<n>` from the ledger's own counter, and the counter only grows. |
| A2 — `place.rs`, writing marks and the CP-504 line | Walk the drawn lines and the ledger's record of them side by side: the record was just built from those lines, so the two trees have the same shape. |
| A3 — `project_screen` groups, `session.marks`, `screen_and_marks`, `Desk::update` | `screen_and_marks` is the one function that both draws and advances. `screen` is its first half, so `publish_if_changed`'s equality check stays true for an unchanged session: the stored ledger already records what that view drew. Keep `change_marks` free of every import of `project_screen`, `screen`, `session` and `desk`, and keep its children free of imports from `change_marks.rs` itself. Their shared shapes live in `snapshot.rs`. That keeps the core's cycles at RN-31's three. |
| A3 — `STANDS_BACK` reworded | None |
| B — bridge types | None |
| C — `change-mark.ts`, `project-view.ts`, `header.ts`, `style.css` | Collect the marks to rise while a list updates, and rise them after `arrange`, as the change lines are risen today, so that motion can tell whether the element sits in a panel still entering. Hand the part's "has drawn" state down to its nested lists. Otherwise a mark on a line nested under a newly nested list would never rise. Today's per-list flag only covers top-level change lines. `translate` does not move an inline box, so the mark is an inline block. |

---

## 5. Test Additions

Every Example of `change_spec.md` maps to a row below. Rows name the CP rule and the example each covers.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A1 | `crates/ka-desk-core/src/domain/age/tests.rs` (new) | 1 — Unit | none | `age_words` gives "just now" at 0 s and 59 s, "1 min ago" at 60 s, "59 min ago" at 3599 s, "1 hr ago" at 3600 s, "23 hr ago" at 86 399 s, "1 day ago" at 86 400 s and 172 799 s, and "2 days ago" at 172 800 s: whole units, never rounded up (CP-507). The CP-439 age tests in `project_screen/tests/walked_and_change_ages.rs` stay as they are: they still prove the change line's age through the screen. |
| A1 | `crates/ka-desk-core/src/domain/view/tests.rs` | 1 — Unit | none | A line with no mark, and a project view with no `state_mark`, serialize exactly as today. A line with a mark serializes `"mark": {"key", "text"}`, and a body with one serializes `"state_mark"` (CP-522: a key and fixed words with an age, nothing else). The two `Line` literals gain `mark: None`. |
| A2 | `crates/ka-desk-core/src/domain/change_marks/tests.rs` (new; children `tests/running_now.rs`, `tests/stands_and_walked.rs`, `tests/header_and_ends.rs`, each within 800 lines) | 1 — Unit | none (the ledger, `Part`s built by `project_screen` from `OpenProject` fixtures, and `Moment`s built by hand) | CP-518's list, one test each. The first answer marks nothing (Example 2). A new change in flight marks its line and not its nested "Step: plan" (Example 3, CP-503). A new step under the same change marks the step, not the change line (Example 4). A station that opens is marked, and the station already open is not, inserted before or after it (Example 5; Review Notes (b), matching). A ticked seed station and the seed's count each carry their own mark, and the seed line carries none (Example 6). The open station leaving marks "No station is open." and inserts one CP-504 line, after the answer lines and before the finish line, which names no station (Example 7, CP-504, CP-506). "No station is open." giving way to a station marks the station and inserts one CP-504 line (Review Notes (b)). The trail count changing marks "80 stations" (Example 8). Walks going from running to none mark the header (Example 9, CP-505), and the walk line leaving draws *Running now*'s CP-504 line at the part's end. `read_walk_states` no longer offered draws no header mark and nothing in *Running now* (Example 10, CP-502, CP-506). `read_journey` withdrawn and returned with the same answer marks no station or seed line (Example 11). The age moves on, and a newer view that changes only the age keeps the mark's key and moves nothing new (Example 13, CP-507). "Step: review" changed to "Step: close" gives a new key at "just now", and the old mark is gone with no CP-504 line (Example 14, CP-508). A switch to another project starts empty, and so does a switch back (Example 15). The same project and instance keep every mark with its first moment, and the next answer is compared with the last drawn (Examples 16, 17). While lost, nothing is marked and `after == self` (Example 18, CP-509). Back from lost with a changed step marks it at "just now" (Example 19). A part draws at most one CP-504 line, and a later removal replaces it (CP-504, CP-508). A mark standing on a reading that becomes not drawn is not drawn, and it comes back with its first moment when the answer is drawn again unchanged (CP-506, CP-508). No mark or CP-504 line names a station, seed, step, change, walk or file: every mark's words are one of the four templates filled with an age alone (CP-506, CP-522). |
| A3 | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | 1 — Unit | none | `answered` names each group in each part while its status is `Value`, and none while it is `CannotBeShown`, `Unread` or `Unreachable`. `state_from_answer` is false while walk states are not offered or unread. Lost with held answers still names the groups (CP-509's input). |
| A3 | `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs` | 1 — Unit | none | Unchanged. `no_other_part_has_a_change_line` keeps proving that CP-439's lines stay in *Where the project stands* and *Walked so far*, because `project_screen` stays unmarked. The CP-504 line *Running now* now draws is proved in the `change_marks` tests above (spec Gap 9). `stands_back` words: the return line holds "station" or "stations" and "seed" or "seeds" as whole words, holds no word beginning "open" or "pick" in any case, and ends " · {age}" (CP-511, Examples 11 and 12). |
| A3 | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` (new, declared from `desk/tests.rs`) | 1 — Unit | the desk's mocked ports, as `desk/tests.rs` hands them: a scripted `JourneyServer` and a stepped `Clock` | Through `Desk`: a publish stores the ledger, and a tick that changes nothing publishes nothing (`publish_if_changed`). The project opened again by name keeps "Step: review"'s mark with its age (Example 16). The missing-tools screen replacing the body advances nothing, and coming back with the step changed marks "Step: close" at "just now" (Example 17). A new `Desk` over the same setting starts with no mark (CP-508, CP-522). |
| A3 | `crates/ka-desk-core/src/domain/screen/tests.rs` | — | — | Not touched (747 lines). `screen` keeps its signature and behaviour for a session with an empty ledger. |
| C | `web/tests/ui/change-marks.test.ts` (new) | 4 — UI | the renderer handed fixture views (`tests/ui/support/fixtures.ts`), and the motion controller with reduced motion set from the view | Each mark sits in its line's own `li`, after the words, outside the nested list and every button, and the header's sits beside the state words (CP-503, CP-505). The page draws no mark the view does not give, even when a line's words differ from the last view's (Example 25, CP-516). With motion running, a newly given mark rises once (8 px, 240 ms), and the line's words do not move (Example 20, CP-512). A newer view that changes only the age keeps the node and starts nothing (Example 13, CP-519). A replaced key rises again. A mark on the part's first draw does not rise. With "Pause motion" on, and separately with reduced motion on, a new mark shows with its words and `document.getAnimations()` holds none running (Example 21, CP-513, CP-519). A mark appearing moves no focus, and a focused line that gains a mark keeps focus (Example 22, CP-514). No mark sits inside a live region (CP-514). |
| C | `web/tests/ui/support/screens.ts` | 4 — UI (support) | none | The project view body every body-wide test draws carries one marked line, one CP-504 line and a `state_mark`. That way `reflow-and-contrast.test.ts`'s contrast test measures the marks at 4.5 to 1 against what is behind them, and its reflow test covers them (Example 24, CP-515). |
| C | `web/tests/ui/project-view.test.ts` | 4 — UI | the renderer handed fixture views | Focus on a line's "Copy path", when that line leaves and a CP-504 line is drawn, goes to the line that takes its place, never to the CP-504 line by position or to the page (Example 23, CP-514). |
| C | `web/tests/e2e/project.spec.ts` | 5 — End-to-end | the test build with the scripted journey server, at the fixture's two sizes (`support/project-mac.ts`) | Both timing tests also require that, within the same 2 seconds, the `li` holding "Change in flight: 2026-12-09_second" has a `.line-mark` reading "… · just now". Everything they assert today stays (Example 26, CP-517). |
| C | `web/tests/architecture/*` | 6 — Architecture | none | Unchanged, and passing: `animate(` stays in `web/src/motion/`, the view's imports stay as QC-8 states, there is no cycle, and the public items stay none (Example 29; CP-520). |

Edges a rule implies and no Example shows: duplicate step names under one change are matched one to
one in order (covered by the matching test in `running_now.rs`). A change state file line replaced
by a running change line is one line left and one new. An answer drawn with no line, followed by one
with lines, marks the new lines. An unusable answer with a held value marks nothing (each covered in
`change_marks/tests/running_now.rs`). Example 1 (the words) is the content step's, and is checked by
the `stands_back` row above and by `words.rs` holding each template with ` · {age}` and no final
period. Example 27 (the core's unit tests) is the `change_marks`, `age`, `project_screen` and desk rows.
Example 28 (the motion tests) is the `change-marks.test.ts` row. Example 30 (the logger importing a
view module) is held at review by reading `web/src/logger.ts`'s import statements, and this design
leaves that file untouched (CP-520). Example 31 (a module added to the core) is the CP-521 review in
the Architect Review Notes. Example 32 (the new fields) is the `view/tests.rs` row. Example 33
(QC-24, QC-25, QC-2) is the Architect Review Notes. Example 34 (`behave .behave` at the close) runs
QA's committed scenarios unchanged (CP-524). Example 35 (the size budget) is the file table of § 2.

No assertion is retired. `no_other_part_has_a_change_line` and `no_other_line_marks_a_change` keep
testing `project_screen`, which stays unmarked.

---

## Testing the change from outside the code

The way in is `browser`, from NFDR § 9's `Behave way in` line. QA's scenarios, committed as this
change's red, reach each behaviour through the page the test build draws:

- A mark beside a line that is new or changed, inside that line — reached through the browser way in: `ka_desk_marks_each_change_of_state_where_it_happened.feature` changes the scripted answer and reads the mark's shape in the line's own words.
- A CP-504 line for something that left a part — reached through the browser way in: the open station leaves the scripted answer, and the scenario reads one more marked line that names no station, before the finish line.
- The header's mark, with the window title unchanged — reached through the browser way in: the walks go from running to none, and the scenario reads the banner and the window title.
- The reworded return line — reached through the browser way in: `read_journey` is withdrawn and listed again, and the scenario reads the one marked line's words.
- Marks kept, ended and not drawn: same project, switch, relaunch, lost and back — reached through the browser way in, by the scenarios of the same feature.
- The mark's rise while motion runs, and its stillness while paused, reduced or ageing — reached through the browser way in: `ka_desk_moves_a_change_mark_only_while_motion_runs.feature` watches the mark's element frame by frame.
- Within 2 seconds at both sizes, with typing, focus and scroll kept — reached through the browser way in: the scenario outline at 14 and at 79 trail stations, and `web/tests/e2e/project.spec.ts` at layer 5.

---

## Records this change makes false

None. Read `docs/adr/` (ADR-0001 to ADR-0010 and the index), `docs/nfdr.md` (§ 1.1 to § 1.4, § 2's
QC-23 to QC-25, § 4's QC-29 to QC-31, § 5's QC-32, § 9's way in, RN-31 and RN-33), `docs/fdr.md`
(R-57, R-61 as the spec quotes them) and `docs/SDD.md` § 3 (the parts, the units and the seams).
Nothing in them goes false. `project-view` already owns "freshness … and renderable view records".
The `view-renderer` ↔ `motion-controller` seam already carries "stable item keys, semantic
transitions". The module set of § 1.2 is unchanged, because `change_marks` and `age` sit inside
`ka-desk-core`'s `domain`. RN-31's "three cycles in all" stays true.

---

## Architect Review Notes

- **NFDR gates delegated to this stage — QC-2 (the change touches `web/src/view/`):** holds. Which lines changed, which left, the header's change, every mark's words and every age come in the view the core sends. The page compares only a mark's key with the key its own element last showed, to decide whether to start the rise. That is a decision about its own DOM's lifetime, which the `view-renderer` row owns as "keyed DOM updates", and it derives no journey state. CP-516's split holds by construction: `change_marks` is in the core, and no web module compares two views.
- **QC-24:** holds. The change adds no crate to any `Cargo.toml` and no package to `web/package.json`.
- **QC-25:** holds. The change adds no point where data or control enters ka-desk. The view gains fields that the core sends out. The page sends nothing new.
- **QC-31 (a field added to the view):** holds. `Mark` carries a key made from the ledger's own counter and fixed words with an age. The CP-504 line is fixed words with an age. The ledger keeps in memory the words of lines the view already draws, which QC-31 already allows ("Only what the view draws is held", `project.rs`'s own header). Nothing is added to the settings file, and no mark outlives the launch (CP-522).
- **QC-14, QC-15, QC-42:** not triggered. No adapter or port is touched.
- **CP-521, no new import cycle in either Rust unit (held here until the core's QC-47 test exists):** holds. The new edges are: `age` → `words`; `project_screen::changed` → `age`; `change_marks` → `view`, `words`, `age`, `ports`, and its own children; its children → `change_marks::snapshot`, `view`, `words` and `age`; `project_screen`, `running` and `stands` → `change_marks`; `session` → `change_marks`; `screen::project` → `change_marks`. No module these reach imports `project_screen`, `screen`, `session` or `desk`, and no child of `change_marks` imports `change_marks.rs`. So no new cycle forms, and RN-31's three (`project_screen` with `running`, `stands` and `changed`) stay as they are. `ka-desk-app` is not touched. Breaking RN-31's three stays with the change that adds the core's test, as RN-31 says, even though this change touches `changed.rs`.
- **(d) A sub-job cut below module granularity:** `ka-desk-core` is cut into A1, A2 and A3. One module holds three seams with an ordering edge, the view record → the ledger → the wiring (§ 3's preamble). The Step 3 rule allows a cut below a module, and this note records it.
- **(b) Where the ledger lives:** in the `Session`, advanced only by `Desk::update` when the published body is the project view. The spec says "the earlier view is the last one that drew that reading's answer". Keeping it in `OpenProject` would lose every mark when the same project is opened again, because `desk::opening::open` builds a new `OpenProject` each time (CP-508). Comparing at the moment an answer lands would mark changes the owner never saw drawn while another screen was the body, and would age them from that landing, not from "the view that first showed the change" (CP-507). The ledger is a value, and `screen` stays pure, so `publish_if_changed` keeps working unchanged.
- **(b) How two views' lines are matched — the reading the spec left to the design (CP-503):** lines are paired by identical words first, then by key, as § 4 states. A pair by key is a changed line, marked "changed". An unpaired new line is marked "new". An unpaired earlier line left, and it draws the part's CP-504 line. Two readings were not taken. Pairing by key alone would mark an unchanged station "changed" whenever the server inserts a station before it, because the keys are positions (`open-{index}`, `station-{index}`, `step-{index}`). Pairing by words alone would turn every changed line into "one left, one new" and draw a CP-504 line for, say, a ticked seed station, saying that something left when nothing did. The chosen reading meets QA's scenarios: "Step: review" → "Step: close" is one changed line, and the scenario only needs "Step: review" gone.
- **(b) A placeholder line that gives way is a line that left:** "No station is open." and "Nothing is running." are drawn-from-answer lines by the spec's own list. So when a station opens in place of "No station is open.", the station is marked new, and *Where the project stands* draws a CP-504 line, because the earlier line is no longer there. This is CP-504 read literally, and it mirrors the spec's Example 7 the other way round. A special pairing of a placeholder with the list it stands for would add a rule the spec does not state.
- **(b) Words for "new" and "changed":** the core gives the two kinds separate templates, `MARK_NEW` and `MARK_CHANGED`, because the matching tells them apart and CP-503 names both. The content step may give them the same word.
- **(b) The CP-504 line's place when CP-439's line is also drawn:** the CP-504 line comes first, right after the answer's lines, and CP-439's line follows it. CP-504 says only "in the place the part's change line takes today". This order keeps "what the answer showed → what left it → whether the reading is given" in reading order.
- **(b) A mark drawn again after a loss or a withdrawal rises again:** a mark rises when its element shows a key it did not show the moment before. After the server is lost and back, or a reading is withdrawn and back, the mark reappears and rises once more. CP-439's change lines behave the same way today, because the page removes and recreates them. A mark on a part's first draw (the same project opened from another screen) does not rise. It arrives with the panel's entrance (CP-512's last sentence).
- **(b) Where the timing tests' sizes are set (spec Gap 6):** they stay in the fixture's answers (`web/tests/e2e/support/project-mac.ts`), as today. The scripted server gains no size setting. Both tests already run at both sizes. This change only adds the mark to what they require.
- **(b) `motion.rise` is reused as it is:** the mark and the CP-504 line rise through the existing `rise`, whose TSDoc reads "A change line appeared". `web/src/motion/index.ts` and `rise.ts` are not touched, because the request hands the layout fix of `index.ts` to a later change. The doc wording is read as covering any change mark. A wording-only touch there would bring the file into this change's diff and with it that packet departure.
