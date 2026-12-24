# Change Design — Mark the header when the walks reading goes or comes back, and keep the journey reading's lines through the same project opened again

**Date:** 2026-12-24
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — two marks beside the header's state words: one saying that which walks are running is no longer given by KensaiApp's journey server, and one saying it is given again, each followed by how long ago ka-desk first showed it
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build runs across two units and two modules (the core's domain and the web view), with four independent seams, and the core's header mark has to land together with the two committed tests that assert there is none.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`

---

## 1. Change Summary

Two changes of state on S-1's project view get a word that lasts. **First, the header.** The core's
mark ledger now has three kinds of header mark, not one: CP-505's "Updated", the withdrawal mark and
the return mark. It is told when `read_walk_states` is withdrawn or comes back by the open project's
own record of that reading's changes, `ReadingChanges`. That record already drives *Running now*'s
walks lines. Each change in it now carries a number, so the ledger can tell a new change from one it
has already marked. A withdrawal gives the withdrawal mark in the first view after it, whatever the
header's words read. A return gives the return mark in the first view whose words come from the
reading's answer. Until then the withdrawal mark stands. Either mark replaces whatever header mark
stands, and CP-505's next mark replaces it in turn. The ledger also now knows whether the header's
words before an answer were drawn while the reading was not given, or while it was still unread. So
the first answer of a reading that was not listed when the project opened gives "Updated" when it
changes the words, and the project's first reading still gives nothing. The ledger already lives
through the same project opened again and ends on a switch, so the mark does too. The page's header
remembers the last mark key it drew through views that give none. So a standing mark drawn again
after a lost server does not rise again. **Second, the journey reading's lines.** An opening of the
same project in the same instance now carries the outgoing project's `journey_change` into the new
one. A standing return is kept as it is, with its moment. A standing withdrawal is kept as the
reading coming back, so the opening's own answer, the first answer since the server named the
reading again, turns it into the return at "just now". This uses the project's existing return rule.
Another project starts with none, as today. The page's part lines no longer rise again for a change
line whose key stood before the server was lost. Modules affected: `crates/ka-desk-core` (domain) and
`web/src/view/`.

---

## 2. Blast Radius

Every new piece of logic in the core is owned by `project-view` (SDD § 3: "Validated readings,
freshness, header priority … and renderable view records"). Which header mark stands is header
priority. The kept journey change is a reading's freshness. `desk-dispatch` only calls the project's
own carry when an opening lands, as it already carries `reading_changes`. On the page, whether an
element rises when it is drawn again is `view-renderer`'s "keyed DOM updates", and the rise itself is
still started only through `motion-controller` (`motion.rise`, unchanged).

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` — `domain` (`project-view`) | Modified | **The walks reading's change, numbered (CP-592, CP-593):** `ReadingChanges` numbers each withdrawal or return it takes, per reading. A new `pub struct LatestChange { pub change: ReadingChange, pub number: u64 }` is one reading's latest change with its number, read through a new crate-visible `ReadingChanges::latest(Reading)`. **The header's marks (CP-592 to CP-595):** a new `change_marks/header.rs` holds the header record and its rule: the last words drawn from an answer, the walks change last taken, the last words drawn while the reading was not given, and the standing mark with its kind (`Updated`, `WalksWithdrawn`, `WalksBack`). `Drawing` drops `state_from_answer: Option<&str>` for `state: HeaderWords<'a>`, a new `pub enum HeaderWords<'a> { Unread, NotGiven(&'a str), FromAnswer(&'a str) }`, and gains `walks_change: Option<LatestChange>`. `ChangeMarks::mark` hands both to the header record. `ProjectScreen` gains `pub state_unread: bool`. `screen/project.rs` builds `HeaderWords` and `walks_change` from it. `words.rs` gains the two mark templates. **The journey change kept (CP-596, CP-597):** `OpenProject` gains a crate-visible method that takes the same project's `journey_change` from before an opening (project.rs). |
| `crates/ka-desk-core` — `domain` (`desk-dispatch`) | Modified | `desk/opening.rs` `open()` reads the outgoing project's `journey_change` when its instance and name equal the opening's, as `reading_changes_at_opening` does, and hands it to the new project before `apply_journey`. |
| `crates/ka-desk-core` — `ports` | Unchanged | — `Reading`, `Moment` and `Offers` already carry what is needed. No port changes, so QC-14 is not triggered. |
| `crates/ka-desk-app` (adapters, entrypoints, main) | Unchanged | — It serializes `View` as given, and the view's shape does not change. No signature it calls changes, so there is no transitive blast radius. |
| `web/src/bridge/` | Unchanged | — `Mark` and `state_mark` already carry the header mark's key and words. |
| `web/src/motion/` | Unchanged | — The header mark rises through the existing `motion.rise` (DESIGN *Live state change*, 240 ms), as CP-505's mark does. |
| `web/src/view/` (`view-renderer`) | Modified | `header.ts`: the header remembers the key of the last mark it drew through a view that gives no mark, so a key drawn again does not rise. `project-view.ts`: a part's line list remembers the keys it drew in the last view that was not lost. A `marks_change` line arriving with one of those keys is drawn again, not risen. |
| `web/src/logger.ts` | Unchanged | — |
| `.behave/` | Unchanged by this design | QA's red scenarios and its two Gap 10 edits stand as committed. |

**No transitive blast radius beyond the table.** `Drawing` and `ProjectScreen` are built in one
place each, `screen/project.rs` and `project_screen.rs`, and read by nothing outside the core's
domain. `ReadingChanges::latest` is crate-visible. The view's records do not change, so
`ka-desk-app` and `web/src/bridge/` are untouched.

**Architecture tests (Step 2).** The change creates no unit. It touches two units of two or more
modules, `crates/ka-desk-core` and `web`, and both already have their architecture test, so none is
owed. The new import edges stay inside one unit and close no cycle. `change_marks` gains an edge to
`project` (`LatestChange`, `ReadingChange`), and `project` imports nothing of `change_marks`: it
imports only `crate::ports`. `change_marks/header.rs` is a child of `change_marks` and imports its
siblings `snapshot` and `place`. The web view gains no import. Each unit's public-item list changes
only as § 5 says.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/change_marks.rs` | Keeps the marks standing on the project view last looked at. | Rust file 400; 295 at base, about 305 after (the header record moves out, `HeaderWords` comes in) |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/header.rs` (new) | Decides which mark stands beside the header's state words. | Rust file 400; new, about 120 |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/header/tests.rs` (new) | Proves the header's mark rule on the header record alone. | Rust test 800; new |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/tests.rs` | Holds the ledger tests' drawing builder and the ledger's own cases. | Rust test 800; 347 at base, about 365 after |
| `project-view` | `crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs` | Proves the header's mark through the ledger, and when a mark is drawn, kept or ended. | Rust test 800; 403 at base, about 490 after |
| `project-view` | `crates/ka-desk-core/src/domain/project/reading_changes.rs` | Tells, from the listings taken while a project is open, each of the two readings' latest withdrawal or return. | Rust file 400; 118 at base, about 150 after |
| `project-view` | `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs` | Proves the two readings' changes. | Rust test 800; 189 at base, about 230 after |
| `project-view` | `crates/ka-desk-core/src/domain/project.rs` | Holds the open project's readings with their freshness. | Rust file 400; 278 at base, about 300 after |
| `project-view` | `crates/ka-desk-core/src/domain/project/tests.rs` | Proves the open project's held readings. | Rust test 800; 409 at base, about 460 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` | Builds the project view's header, title and parts from the open project. | Rust file 400; 179 at base, about 185 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | Proves the header's state words and the parts' unavailable words. | Rust test 800; 372 at base, about 390 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs` | Proves the change lines of every reading. | Rust test 800; 415 at base, about 450 after |
| `project-view` | `crates/ka-desk-core/src/domain/screen/project.rs` | Builds the project view's body from the session. | Rust file 400; 68 at base, about 80 after |
| `project-view` | `crates/ka-desk-core/src/domain/words.rs` | Holds every word the core shows. | Rust file 400; 303 at base, about 310 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening.rs` | Opens the project the owner names. | Rust file 400; 258 at base, about 270 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening/tests.rs` | Proves opening a project. | Rust test 800; 638 at base, one line more (`mod kept_changes;`) |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs` (new) | Proves what an opening of the same project keeps of the journey reading's change. | Rust test 800; new |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs` | Proves what the tick does when a reading is withdrawn or comes back. | Rust test 800; 380 at base, about 390 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` | Proves the marks and movements across ticks, openings and screens. | Rust test 800; 644 at base, about 660 after (one line `mod header;`, and the Gap 10 edit) |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/tests/change_marks/header.rs` (new) | Proves the header's marks across ticks, openings, screens and a lost server. | Rust test 800; new |
| (unit frame, no part) | `crates/ka-desk-core/src/domain.rs` | Declares the domain modules and re-exports its public items. | Rust file 400; 35 at base |
| (unit frame, no part) | `crates/ka-desk-core/tests/architecture/core-public-items.txt` | Lists the core's public items for QC-47. | no registered language |
| `view-renderer` | `web/src/view/header.ts` | Draws the page's banner. | TypeScript file 400; 101 at base, about 105 after |
| `view-renderer` | `web/src/view/project-view.ts` | Draws an open project's scene, parts and lines. | TypeScript file 400; 212 at base, about 230 after |
| `view-renderer` | `web/tests/ui/change-marks.test.ts` | Proves where change marks sit and when they move. | TypeScript test 800; 598 at base, about 700 after |
| `view-renderer` | `web/tests/ui/project-view.test.ts` | Proves the project view's drawing. | TypeScript test 800; 382 at base, about 440 after |

No file the change touches is over its budget at the base. `desk/opening/tests.rs` (638 lines) and
`desk/tests/change_marks.rs` (644 lines) are close to their 800. So the new desk-level cases go in two
new child files, `desk/opening/tests/kept_changes.rs` and `desk/tests/change_marks/header.rs`, the
second beside the existing `desk/tests/change_marks/moves.rs`. Each parent gains only its `mod` line
and, for `change_marks.rs`, the Gap 10 edit. `web/tests/ui/motion.test.ts` (769 lines) is not touched.
The header mark's motion cases go in `change-marks.test.ts`, which already holds CP-505's.

---

## 3. Sub-jobs

Two modules are affected, and each is cut into two seams below it. The four seams are independent
files changed for independent reasons, and none uses another, so all four start at once.

### Sub-job A1 — `crates/ka-desk-core` domain: the header's withdrawal and return marks
**Scope:** the numbering in `ReadingChanges` with `LatestChange` and `latest`. The new
`change_marks/header.rs` and its tests. `Drawing`'s `state` and `walks_change`, and the ledger's use
of them. `ProjectScreen.state_unread`. The wiring in `screen/project.rs`. The two templates in
`words.rs`. The public-item list. The two Gap 10 core tests, and the desk-level and ledger-level
tests of § 5.
**Exposes (to the page, through the view, which does not change shape):** `Body::ProjectView`'s
existing `state_mark: Option<Mark>`. It now holds one of three marks, each its words, then ` · `,
then the age, keyed `mark-{n}`, a new key each time one is given:
- CP-505's "Updated · {age}", drawn only while the state words come from an answer, as today;
- the withdrawal mark, from `words::` withdrawal template, drawn in every view that is not lost,
  whatever the words read;
- the return mark, from `words::` return template, drawn in every view that is not lost.

None is given while the server is lost (`state_mark: None`). A key is given once and never again,
because the ledger's `issued` only grows. So a key the page has not drawn before is a mark new in
this view, and a key it has drawn is the same mark drawn again (CP-602).

**Exposes (inside the crate):**
- `pub struct LatestChange { pub change: ReadingChange, pub number: u64 }`, with `Debug`, `Clone`,
  `Copy`, `PartialEq` and `Eq`. Its number is the count of changes `ReadingChanges` has taken for
  that reading, so two changes of one reading never share it. It is re-exported through `project.rs`
  and `domain.rs`.
- `ReadingChanges::latest(&self, reading: Reading) -> Option<LatestChange>`, crate-visible. It gives
  `None` for `Reading::Journey`, and `None` for a reading that never changed.
- `pub enum HeaderWords<'a> { Unread, NotGiven(&'a str), FromAnswer(&'a str) }`, re-exported from
  `domain.rs`. `Unread`: the walk-states reading is offered and has not answered yet. `NotGiven`:
  the words are drawn while the reading is not given, so not offered while connected, or unusable
  with nothing held. `FromAnswer`: the words are drawn from its answer, as CP-502 (b) uses the term.
- `Drawing { …, state: HeaderWords<'a>, walks_change: Option<LatestChange> }`, in place of
  `state_from_answer`.
- `ProjectScreen { …, state_unread: bool }`. It is true exactly when the walk-states status is
  `Status::Unread`. `state_from_answer` is kept as it is.

**Depends on:** none

### Sub-job A2 — `crates/ka-desk-core` domain: the journey reading's change kept through the same project opened again
**Scope:** the new crate-visible method on `OpenProject`, its call in `desk/opening.rs` `open()`, and
their tests.
**Exposes (to the page, through the view, unchanged in shape):** after an opening of the same
project in the same instance, CP-439's lines in *Where the project stands* and *Walked so far* are
drawn as before the opening:
- the same words, under the same key (`changed-withdrawn` or `changed-back`);
- the same place;
- the age counted from the same moment.

The one exception is a standing withdrawal. In the view that shows the opening's answer it is
replaced by the two return lines, keyed `changed-back`, at "just now". Opening another project, or
the same name in another instance, carries nothing, as today.

**Exposes (inside the crate):** `OpenProject::keep_journey_change(&mut self, kept: Option<&JourneyChange>)`,
or a name of the same meaning, crate-visible. Called on a project just made by `OpenProject::new`,
before its first `apply_journey`:
- a kept `Back(moment)` stands as `journey_change`, with that moment;
- a kept `Withdrawn(moment)` stands as `journey_change`, and `journey_returning` is set, so the
  project's next usable `read_journey` answer turns it into `Back(now)` by the existing rule in
  `apply_journey`;
- `None` changes nothing.

**Depends on:** none

### Sub-job B1 — `web/src/view/`: the header's mark drawn again
**Scope:** `header.ts` only.
**Exposes:** nothing new. The header's mark rises when the view gives a key different from the last
key the header's controls drew, and the controls are not being drawn for the first time. "Last key
drawn" now survives views that give no mark, such as those while the server is lost. Everything else
in `drawStateMark` stays as it is: the element leaves the page when no mark is given and comes back
after the state words. `change-mark.ts` is not changed, so line marks behave exactly as today.
**Depends on:** none

### Sub-job B2 — `web/src/view/`: CP-439's lines drawn again after a lost server
**Scope:** `project-view.ts` only.
**Exposes:** nothing new. A part's line list keeps the set of keys it drew in its last update for a
view that was not lost (`body.lost` absent). A line with `marks_change: true` arriving in an update
rises only when its key is not in that set. On an update for a lost view, the set stays as it was. In
any sequence of views that are not lost, the set is the keys drawn just before, so the rule is
today's rule unchanged there.
**Depends on:** none

**Build sequence:**
```
Parallel start: Sub-job A1, Sub-job A2, Sub-job B1, Sub-job B2
```
**Atomic-landing edge:** A1 + the two Gap 10 core tests
(`a_walk_states_withdrawal_gives_the_header_no_mark_and_keeps_every_standing_mark`,
`a_withdrawal_or_return_gives_no_mark_and_ends_none_and_the_header_mark_keeps_its_key`) — there is no
green point between them: each test asserts the header mark that A1's withdrawal mark replaces.
QA's committed red Behave scenarios stay red until A1, A2, B1 and B2 have all landed.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A1 — numbering (`reading_changes.rs`) | Each `Track` counts the changes it has taken, and the `Latest` it makes carries that count. The count lives on the track, not on `Latest`, so `baseline`'s clone of a kept value keeps counting from where it was. |
| A1 — the header record (`change_marks/header.rs`) | One method takes a drawing's `HeaderWords` and `walks_change` with the drawing's `Stamper`, and returns the mark to draw, as its kind and stamp. Order inside it: (1) a walks change is *fresh* when it is `Some` and differs from the one last taken. (2) A fresh withdrawal stamps the withdrawal mark and is taken. (3) A fresh return stamps the return mark only on `FromAnswer(w)`. It is then taken, and `w` becomes the words last drawn from an answer. On any other words it is left untaken, so the next drawing tries again, and the standing mark is left as it is. (4) With no fresh change, `FromAnswer(w)` runs CP-505's comparison. Against the last words drawn from an answer when there are some. With none yet, against the last `NotGiven` words, marking only when those exist and differ (Gap 12). Then `w` is recorded. (5) The last `NotGiven` words are set on `NotGiven`, cleared on `FromAnswer` and left alone on `Unread`, so an unread view between them does not hide the change. (6) What is drawn: an `Updated` mark only on `FromAnswer`, as today; a walks mark on any words. The ledger keeps `None` for "no header record yet" or makes the record `Default`; either way `for_project` resets it on a switch. |
| A1 — the ledger (`change_marks.rs`) | `mark` keeps its early return while lost, so the header record does not move and no header mark is drawn (CP-595). The header's stamps come from the same `Stamper` over `after.issued`, so `first_given` holds the header's new key without a change. Pick the template by the mark's kind and build the `Mark` through `place::mark`, as today. |
| A1 — `ProjectScreen.state_unread` and wiring (`project_screen.rs`, `screen/project.rs`) | `state_unread` reads the `walks` status `project_screen` already works out. `screen/project.rs` maps `state_from_answer` → `FromAnswer(state)`, else `state_unread` → `Unread`, else `NotGiven(state)`. It reads `walks_change` from `project.reading_changes.latest(Reading::WalkStates)`. |
| A1 — words (`words.rs`) | Two templates, taken verbatim from `change_text.md`, each ending ` · {age}` (`words::AGE`). |
| A2 — `keep_journey_change` (`project.rs`) | It sets `journey_returning` rather than writing `Back(now)` itself, so the return is given by the one rule that gives it today, in the same view that shows the answer. |
| A2 — carry (`opening.rs` `open`) | Read the kept change from `session.project` when its instance and name equal `at`'s, before `session.project` is replaced, beside `reading_changes_at_opening`. Call the method before `project.apply_journey`. |
| B1 — `header.ts` | When the view gives no mark, take the mark's element off the page without handing `undefined` to the `ChangeMark`, so the key it remembers survives. |
| B2 — `project-view.ts` | Thread whether the view is lost from `draw` through the part's `update` into its line list's `update`, nested lists included. Compare an arriving line's key against the remembered set rather than against `kept`. |

---

## 5. Test Additions

**What this change stops proving.** Two committed assertions are retired, each replaced by a
stronger one in the same test, as Locked Answers Gap 10 says:
- `a_walk_states_withdrawal_gives_the_header_no_mark_and_keeps_every_standing_mark`
  (`desk/following/tests/withdrawal.rs` line 303): `state_mark` is `None` → it is now the withdrawal
  mark, ending "· just now". The test's name changes to say so. It keeps asserting the state words,
  the title and every standing mark.
- `a_withdrawal_or_return_gives_no_mark_and_ends_none_and_the_header_mark_keeps_its_key`
  (`desk/tests/change_marks.rs` line 626): the header mark equals the one before → at 100 s it is the
  withdrawal mark at "just now" with a new key. At 200 s it is the return mark at "just now", with a
  key different from both the withdrawal mark's and the "Updated" mark's. The test's name changes to
  say so. It keeps asserting the step's key, its "Updated · {age}" words at each age, and that
  *Running now*'s walks lines carry no mark.

The clause they proved, that a withdrawal gives the header no mark and a return restores the earlier
one, is gone (CP-592, CP-593). `header_words_not_from_an_answer_draw_no_header_mark`
(`change_marks/tests/header_and_ends.rs` line 32) does not change. This design tells a withdrawal by
the reading's change, not by the header's words. So that test still proves a true clause: an
"Updated" mark is not drawn beside words that are not from an answer, and comes back with them when
no withdrawal happened. No committed test asserts that a reading first listed after the opening gives
no header mark (Gap 12): a search of the core's tests and the Behave features found none.

**Compile-level edits, not assertion changes:**
- the three `Drawing` literals in `change_marks.rs`'s doc tests and the `Shot` builder in
  `change_marks/tests.rs` take `state` and `walks_change`. The builder maps its `state(words)` to
  `FromAnswer` and its default to `Unread`, so every existing ledger test draws what it drew. It
  gains a builder step for `NotGiven` words and one for a walks change.

**The public-item list** `crates/ka-desk-core/tests/architecture/core-public-items.txt` changes in
these places:
- `domain.rs`'s `pub use change_marks::…` line gains `HeaderWords`;
- `domain.rs`'s `pub use project::…` line and `project.rs`'s `pub use reading_changes::…` line gain
  `LatestChange`;
- the `Drawing` line: `state: HeaderWords<'a>` in place of `state_from_answer`, plus `walks_change`;
- the `ChangeMarks` line, wherever its fields change;
- the `ProjectScreen` line gains `pub state_unread: bool`;
- the new `HeaderWords` and `LatestChange` items join the list.

The web package still exposes no public item.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A1 | `crates/ka-desk-core/src/domain/change_marks/header/tests.rs` (new) | 1 — Unit | none — the header record and a `Stamper` over a local counter | **Withdrawal (CP-592):** from `FromAnswer("Walk running")`, a withdrawal with `NotGiven("State cannot be shown yet")` → the withdrawal kind, new stamp (Example CP-592 row 1). The same from `FromAnswer("State cannot be shown yet")` (row 2). **Return:** a return while still `NotGiven` → the withdrawal mark stands, same stamp, return untaken. Then `FromAnswer("Walk running")` → the return kind, new stamp (row 3). Return to the same words as before the withdrawal → the return kind (row 4, Gap 1). **First listed:** `NotGiven(CANNOT)` views, then `FromAnswer(RUNNING)` with no walks change → `Updated` (row 5). Same with an `Unread` view between them → still `Updated`. `FromAnswer(CANNOT)` instead → nothing (row 6). **Project's first reading:** `Unread` views, then `FromAnswer(RUNNING)` → nothing. **One mark (CP-593):** `Updated` standing, then withdrawal → withdrawal replaces it. Then a return with words different from the last drawn from an answer → the return kind and no `Updated` (Example CP-593 row 1). Then `FromAnswer` with other words → `Updated` (Example CP-593 row 2). **Each change new:** withdrawal, return, withdrawal again → three different stamps. A withdrawal and a return taken between two drawings, the drawing seeing only the return with `FromAnswer` → the return kind. **Drawn:** an `Updated` mark is drawn on `FromAnswer` only, a walks mark on `Unread`, `NotGiven` and `FromAnswer` alike. A walks change already taken, seen again → no new stamp (CP-594). |
| A1 | same file | 1 — Unit | none | **CP-598's word tests** on the two templates. Each ends ` · {age}` with no final period. The two differ. Neither holds any of the whole words "started", "stopped", "ended", "finished", "done", "new", "updated" or "changed", in any case. The return template holds no whole word "state", in any case. Neither holds "change", "step", "run", "station", "seed" or "file" as a whole word. The same shape as the existing CP-578 word tests in `project_screen/tests/change_lines.rs`. |
| A1 | `crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs` | 1 — Unit | none | Through `ChangeMarks::mark` with the `Shot` builder: a withdrawal mark's key is in `first_given` in the drawing that gives it and in no later drawing. At 190 s after it was given it reads "· 3 min ago" with the same key (Example CP-594 row 1). A lost drawing draws no header mark and leaves the ledger as it was (row 2). The first drawing after, with the same walks change, draws the mark again with the same key and its age moved on (Example CP-595 row 3). A withdrawal first seen in the first drawing after a lost one gives its mark at "just now" (Example CP-592 row 7). Another project or instance draws no header mark, and switching back draws none (Example CP-595 row 2). `header_words_not_from_an_answer_draw_no_header_mark` passes unchanged. |
| A1 | `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs` | 1 — Unit | none — a pure value | `latest` numbers each change of one reading in order: withdrawal 1, return 2, withdrawal 3. The two readings count apart. A listing that repeats the last one takes no number. `baseline` with a kept value keeps its numbers, and the next change counts on from them. `latest(Reading::Journey)` is `None`. Every existing assertion stays. |
| A1 | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | 1 — Unit | none | `state_unread` is true for an opened project whose walk-states reading is offered and unread. It is false when that reading is answered, not offered, or unusable with nothing held. The existing `state_from_answer` assertions stay. |
| A1 | `crates/ka-desk-core/src/domain/desk/tests/change_marks/header.rs` (new) | 1 — Unit | the scripted `MockJourneyServer` and `MockClock` through `DeskPorts`, as `desk/tests/change_marks.rs` uses | **Through the tick:** "Walk running", then `read_walk_states` not listed → "State cannot be shown yet" with the withdrawal mark at "just now"; the title "tracker18 — State cannot be shown yet" (Example CP-592 row 1). Then listed, answering no walk running → the return mark at "just now", a new key (row 4). Opened with walk-states not listed, then listed answering a running walk → "Walk running" with "Updated · just now" (row 5). The same answering none → no header mark (row 6). **Loss:** lost, the listing without walk-states while lost, then answers → no header mark while lost, then the withdrawal mark at "just now" (row 7). A withdrawal mark at "1 min ago", then lost → `state_mark` `None`, "Old" shown (Example CP-594 row 2). At "2 min ago", lost three minutes, then a listing still without the reading → the same key, "· 5 min ago" (Example CP-595 row 3). **Lifetime:** a withdrawal mark at "1 min ago", the same project named again → the same key, "· 1 min ago" in the view after the opening (Example CP-595 row 1). The header there reads "State cannot be shown yet" with the mark, never "Resting" (Example CP-611 row 1, reading set aside: no "Not read yet"). The owner opens ledger, then tracker18 → neither view has a header mark (Example CP-595 row 2). Back from a screen that hides the project view → the same key and age. **What stays (CP-601):** `read_change_step` withdrawn, then listed again → the header mark unchanged at each step (Example CP-601 row 1). `read_journey` withdrawn while "Walk running" → no new header mark (Example CP-601 row 2). |
| A1 | `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` | 1 — Unit | as today | The Gap 10 edit named above. `mod header;` is declared. Every other test stays as it is. Example CP-601 row 3 ("Step: review" keeps its key through a walks withdrawal) is this test's existing assertion. |
| A1 | `crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs` | 1 — Unit | as today | The Gap 10 edit named above. |
| A2 | `crates/ka-desk-core/src/domain/project/tests.rs` | 1 — Unit | none | `keep_journey_change` with a kept `Back(m)` → `journey_change` is `Back(m)` and stays so through a valid `apply_journey`. With a kept `Withdrawn(m)` → `Withdrawn(m)` until the first usable `apply_journey`, which turns it into `Back(now)`. A `Lost` answer leaves `Withdrawn(m)`. With `None` → `journey_change` stays `None` through a valid answer, as today. |
| A2 | `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs` (new) | 1 — Unit | the `MockJourneyServer` and `MockClock` of `desk/opening/tests.rs`, through `DeskPorts` | **Return kept:** `read_journey` withdrawn, back, and 2 min later the same project named again → the view after the opening draws "Station and seed details shown again · 2 min ago" in *Where the project stands* and "Stations walked so far shown again · 2 min ago" in *Walked so far*, keyed `changed-back`, in the same places as before (Example CP-596 row 2). **Withdrawal kept, then returned (CP-597):** `read_journey` withdrawn at 10 s, listed again at 190 s with the tick's own journey read held in flight (the read marked in flight, as `begin_reading` checks), so no answer since has landed. The same project is named again. The view published as the opening begins, the in-flight view, draws the withdrawal line in both parts, keyed `changed-withdrawn`, "· 3 min ago". The view after the opening's answer draws the two return lines, keyed `changed-back`, "· just now" (Example CP-597). **Ends on a switch:** a return line standing, ledger opened, then tracker18 again → neither view draws a CP-439 line (Example CP-596 row 3). The same name in another instance draws none. **Kept beside what the server does not give (CP-611):** after the opening, the kept return line stands in *Where the project stands* beside "The finish line can't be shown yet.", and the part keeps its other lines (Example CP-611 row 2). |
| A2 | `crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs` | 1 — Unit | none | A return line on a project whose `journey_change` was kept and whose `seen_at` is 120 s after its moment reads "· 2 min ago", keyed `changed-back`, with `marks_change`. The existing `no_change_line_shows_while_the_server_is_lost` covers "not drawn while lost" (Example CP-596 row 4, first half), and the A2 desk row above covers "drawn again after". Every existing assertion stays. |
| A2 | `crates/ka-desk-core/src/domain/desk/tests/change_marks/header.rs` | 1 — Unit | as the A1 row | A withdrawal line of CP-439 standing, the body becomes a screen that hides the project view, then the project view again → the line is drawn with the same key and its age moved on (CP-596, "giving way to another screen"). |
| B1 | `web/tests/ui/change-marks.test.ts` | 4 — UI | none — real `createRenderer`, real `createMotion(window)` and the mock bridge, as the file's helpers use today | **Drawn again:** a header mark `mark-3`, then a view with no `state_mark` (the server lost), then `mark-3` again with an older age → its words show and it has no animation (Example CP-595 row 3, CP-604 *Drawn again*). `mark-4` after that rises once. The same project named again, `mark-3` again in a view with a new `open_serial` → no animation (Example CP-595 row 1). **Running:** a withdrawal-style mark in place of "Updated" rises once, 240 ms, `translate` from `0px 8px`, and the state words do not move. A view that changes only its age starts nothing. A view 120 ms into the rise neither restarts nor cuts it (Examples CP-599 row 1, CP-604 *Running*). **Stopped:** with pause on, and again with reduced motion on, a return-style mark shows its words and nothing runs (Example CP-599 row 2, CP-604 *Stopped*). **Controls and focus:** while the header mark rises, "Pause motion" acts at the press, the focused control's whole focus ring stays visible, and the page is not reloaded (CP-604 *Controls and focus*). With "a half-typed name" in the "Project name" field and focus there, a new header mark keeps the text and the focus, scrolls nothing, is not in a live region and reloads nothing (Example CP-600). **CP-602:** a view whose state words differ from the last, with no `state_mark` → no `.header-mark` and nothing runs (Example CP-602). Every existing test stays as it is. |
| B2 | `web/tests/ui/project-view.test.ts` | 4 — UI | the mock bridge, as today | A CP-439 return line keyed `changed-back` standing, then a view with `lost` set and no CP-439 line, then a view without `lost` drawing the same key again → the line shows with its words and has no animation (CP-599 last bullet, CP-604 *Drawn again*). A `changed-withdrawn` line standing, then lost, then a view drawing `changed-back` → the return line rises once (a new key is not "drawn again"). A return line standing, then a view with a new `open_serial` drawing it again → no animation (Example CP-599 row 3). The existing `a_return_replacing_a_withdrawal_rises_again` and `an_age_only_change_moves_nothing` pass as they stand. |
| — | `web/tests/ui/reflow-and-contrast.test.ts` | 4 — UI | as today | Unchanged. `text_contrast_is_at_least_4_5_to_1_…` already measures the header mark on its opaque paper, and the new marks use the same element and style (CP-600). Covered by that row. |
| — | `web/tests/e2e/project.spec.ts` | 5 — End-to-End | as today | Unchanged: both QC-32 timing tests pass as they stand (Example CP-608). |
| — | `web/tests/architecture/*.test.ts`, `crates/ka-desk-core/tests/architecture.rs`, `crates/ka-desk-app/tests/architecture.rs` | 6 — Architecture | as today | Unchanged apart from the public-item list above. `animate(` stays only in `web/src/motion/` (Example CP-605). |
| — | `.behave/features/*` | 7 — Specification | the scripted journey server | QA's committed red scenarios turn green, and the scenarios Gap 10 names pass as QA changed them (CP-609). |

**Examples with no row of their own.**
- Example CP-596 row 1: opening the project list from the header and pressing Escape sends the core
  no command, and "Open the project" is not offered while `read_journey` is not listed (CP-61,
  `core_that_can_read`). So the lines stay unchanged by construction. QA's scenarios cover the page's
  side.
- Example CP-598 is the content step's, and the A1 word tests check its output.
- Example CP-603 is every core row above. Example CP-604 is the B1 and B2 rows.
- Examples CP-606 and CP-607 are the Architect Review Notes reviews.
- Example CP-609 is the close.
- Example CP-610 is the code-quality step, held by the budgets in § 2.

**Rule-implied edges.**
- A return listed while the walks read is in flight or lost: the view stays `Unread` or `NotGiven`,
  so the withdrawal mark stands until the first `FromAnswer` view. Covered by the header-record
  "return while still `NotGiven`" case.
- A second withdrawal after a return gives a new mark, even where the ledger saw no view between
  them. Covered by the "each change new" cases.
- A reading first listed after the opening, with an unread view before its first answer, still
  gives "Updated". Covered by the "first listed" case with an `Unread` view between.
- A return mark standing, the same project opened again, then a first answer whose words differ from
  those last drawn from an answer: CP-505's "Updated" replaces it (CP-593). Covered by the "one mark"
  case, and on the desk by the existing
  `a_newer_running_answer_after_reopening_compares_with_the_last_drawn_answer`.
- No listing is taken while the server is lost, so no withdrawal or return arises while lost.
  Covered by the loss rows.

---

## Testing the change from outside the code

- The header carries a withdrawal mark when the server stops listing `read_walk_states`, and a return
  mark when it lists it again and the header's words come from its answer, whatever the words read.
  A reading first listed after the opening gives "Updated" only where its first answer changes the
  words. This is reached through the browser way in (NFDR § 9, `Behave way in: browser`): QA's
  `ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature` has the scripted
  journey server drop or restore `read_walk_states` from its listing and change its answer. It reads
  the header's mark by its shape, words then ` · ` then an age, and checks it against the banned
  words.
- The header mark replaces CP-505's mark and is replaced by it, with no earlier mark brought back.
  This is reached through the browser way in: QA's changed
  `ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature` and
  `ka_desk_marks_each_change_of_state_where_it_happened.feature`.
- The header mark's age moves on without moving it. It stays through the same project opened again
  and a lost server, goes on a switch, rises once while motion runs and stands still while motion is
  stopped. It also keeps typed text and focus. All of this is reached through the browser way in:
  the same feature, watching the header in every frame, pressing "Pause motion", or opening with
  reduced motion.
- The journey reading's lines stay through the same project opened again with their age, through a
  lost server, and go on a switch. This is reached through the browser way in: QA's
  `ka_desk_keeps_the_journey_readings_lines_through_the_same_project_opened_again.feature`. CP-597's
  in-flight view is left to the A2 desk case, as QA's record says (note 3).

---

## Records this change makes false

None — read `docs/adr/` (0001–0010 and its README), `docs/nfdr.md` §§ 1.1–1.4, 2 (QC-24, QC-25), 4
(QC-31) and 9 (the `Behave way in` line), `docs/fdr.md` R-26, R-57 and R-61, and `docs/SDD.md` § 3
(parts, units, seams, and the reading and switching paragraphs). The module set and the import graph
of § 1.2 name folders, and every new file sits in a folder they already govern. `project-view`
already owns header priority and freshness, and `view-renderer` keyed DOM updates. FDR R-26's "Not
read yet" is not built today and is not made false by this change. It is not this change's to build:
see the second *reading set aside* entry in `deferred_decisions.md`.

---

## Architect Review Notes

- **(b) A withdrawal and a return are told from the reading's own change record, not from the
  header's words.** CP-592 follows the reading (Locked Answers Gap 1). The ledger is handed the
  walk-states reading's latest change from `ReadingChanges`, which already applies CP-574's rules:
  the first listing after a loss is compared with the last one before it, and the baseline is taken
  at opening. So the header and *Running now* can never disagree on whether the reading went or came
  back. Each change carries a number so that CP-593's "each withdrawal and each return gives a mark
  that is new" holds by construction, even for a withdrawal, a return and a withdrawal seen in fewer
  views than changes.
- **(b) A return is taken only in a view whose words come from the answer.** CP-592's return mark
  waits on that view (Gap 2). The ledger leaves a return untaken until then, so the withdrawal mark
  stands meanwhile and the return mark is stamped in the right view. The return mark's age then
  counts from that view, not from the listing (CP-594).
- **(b) Gap 12's baseline in this build.** The header never reads "Not read yet", so the ledger tells
  "the project's first reading" from "a reading first listed after the opening" by the source of the
  words before the answer. Unread words give no mark when the first answer comes. Words drawn while
  the reading was not given give "Updated" when the answer changes them. An unread view in between
  does not hide that change.
- **(b) CP-505's mark is still drawn only beside words from an answer, and CP-592's marks beside any
  words.** That keeps today's CP-505 behaviour exactly where no withdrawal happens, so
  `header_words_not_from_an_answer_draw_no_header_mark` stays unchanged. Gap 10's last bullet leaves
  that call to the design. A withdrawal replaces the CP-505 mark in the record, so it can never come
  back after a return (CP-593).
- **(b) "Whether it is new in this view" is the mark's key (CP-602).** The core gives a key once and
  never again, because `issued` only grows. So the view says a mark is new by giving a key not given
  before. The page's header remembers the last key it drew through views that give none. That
  memory is DOM lifetime, the same kind the line marks and the stone's movement already hold. It is
  not a comparison of the views' journey state. It is what lets a mark drawn again after a lost server
  stand still (CP-599). No view field is added, so `publish_if_changed` and every committed JSON
  assertion stay as they are.
- **(b) A CP-439 line drawn again after a lost server does not rise.** CP-599 asks it, and CP-596
  draws the line again after the server answers. The core drops the line while lost, as CP-596 says,
  so only the page can tell "drawn again" from "arriving". It does so from the keys it drew in the
  last view that was not lost. In any run of views that are not lost, that is today's rule exactly.
  A genuinely new withdrawal or return after a loss has the other kind's key, so it still rises.
- **(b) A kept withdrawal becomes the return through the project's existing rule.** An opening only
  happens while the server names `read_journey`, so a withdrawal kept through it is a reading that
  came back. Marking the new project as returning lets `apply_journey` give `Back(now)` in the view
  that shows the opening's answer, as CP-597 and CP-439 require, and keeps one place where a return
  is given.
- **(a) Reading set aside — CP-597's "each part says the journey is being read".** The build says it
  in no opening today. The design keeps today's in-flight views and stands the kept withdrawal line
  beside whatever each part says. Readings not taken: adding "being read" words to every part during
  an opening would add behaviour that neither the request nor any committed test states, and that
  defines scope. Logged in `deferred_decisions.md`.
- **(a) Reading set aside — CP-611's and CP-603's "Not read yet".** The header's words stay as today,
  as CP-601 and `the_state_never_reads_resting` require. The mark stands beside "State cannot be
  shown yet" where the spec says "Not read yet". Reading not taken: making the header read "Not read
  yet" would break that committed test and CP-601. Logged in `deferred_decisions.md`.
- **(d) Sub-jobs cut below module granularity.** The core's domain and the web view are one module
  each in NFDR § 1.2. Each holds two seams changed for separate reasons, with no edge between them:
  the header mark against the journey lines' lifetime, and the header's redraw against the line
  list's redraw. They are cut so each can land and go green alone. The one edge stated is the
  atomic landing of A1 with its two Gap 10 tests.
- **(d) The header record moves into its own file.** `change_marks.rs` would carry the new rule near
  its 400 budget, and the rule has one job of its own. So `change_marks/header.rs` holds it, tested
  directly in `change_marks/header/tests.rs`. The existing header tests call `ChangeMarks::mark`,
  which does not move, so they stay where they are.
- **(e) No part-placement exception.** Every new piece is placed by SDD § 3, as § 2 says.
  `desk-dispatch`'s new call in `open()` hands the project-view's own carry what it needs, as it
  already does for `reading_changes`. No import the parts table forbids is needed.
- **Prior review gate swept.** `docs/nfdr.md` and `docs/adr/` were searched for clauses naming
  `development-design`. QC-2, QC-14, QC-15, QC-24, QC-25, QC-31 and QC-42 name it. Each is reviewed
  below or found not triggered.
- **QC-2 review (`web/src/view/` touched): pass.** The core decides which header mark stands, with
  its words, its age and its key. It also decides which CP-439 lines stand after an opening, with
  their words and ages (CP-602). `header.ts` and `project-view.ts` sort, filter and derive nothing.
  They decide only whether to replay an element's arrival movement for a key they have already
  drawn, and the rise is still started only through `motion.rise` (QC-13, CP-605).
- **QC-31 review: pass.** No field is added to the view, and none to the settings file. The fields
  added inside the core, `HeaderWords`, `LatestChange`, `Drawing.walks_change`,
  `ProjectScreen.state_unread` and the header record, are fixed words, a reading's change kind, a
  count and a flag. None is about a person. A mark of CP-592 and a kept line of CP-439 are fixed
  words and an age. Nothing is kept between launches (CP-606; FDR R-13; QC-29).
- **QC-24 review: pass.** No crate is added to a `Cargo.toml` and no package to `web/package.json`.
- **QC-25 review: pass.** No point where data enters ka-desk is added. The listing and the readings
  are the journey server's standard output, already in the set.
- **QC-14, QC-15, QC-42: not triggered.** No change touches the `journey_server`, `settings_file` or
  `instance_core` adapters, or their ports.
- **QC-22 and QC-23** stay with the change's `development-security` step: the secrets scan over the
  change's diff, and the dependency screen (CP-607).
