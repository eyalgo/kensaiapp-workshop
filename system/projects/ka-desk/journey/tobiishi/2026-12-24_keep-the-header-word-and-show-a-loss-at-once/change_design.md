# Change Design — Keep the header's word when the server is lost, and show a loss during an opening at once

**Date:** 2026-12-24
**Category:** bug
**Behaviour:** changing
**Publishes text:** no
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build runs across two parts of the core in three seams with ordering edges between them, and the header's new rule has to land together with the committed tests whose setup it changes.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` (no TypeScript file is touched)

---

## 1. Change Summary

Both parts change only the core, `crates/ka-desk-core`, and only its `domain` layer. No word is
added, and the page, the app crate and the ports do not change.

**First, the header's words at a loss (CP-612 to CP-615).** The open project already keeps its own
record of the listing in force: `ReadingChanges` holds whether the last listing named
`read_walk_states`, and `OpenProject::journey_offered` holds the same for `read_journey`. That record
is taken in the same hold that records each listing on the connection. When a loss begins,
`OpenProject::lose` now copies from that record whether the listing in force named
`read_walk_states`, into a new field, `walks_listed_at_loss`. It copies once per loss, and only when
the loss begins. While the server is lost, `project_screen` decides the header's words and the title
from that field and the held answer, where today it treats every loss as if the reading were listed
(`offers.walk_states || lost`). So a withdrawal followed by a loss keeps "State cannot be shown yet",
marked "Old". A loss with the reading still listed keeps "Walk running" or "State cannot be shown
yet", whichever the held answer gave. The words cannot move during the loss. A listing taken while
the project still counts as lost does not change a field copied at the start. The held answer cannot
change either, because a valid answer ends the loss. *Running now* and the other parts keep reading
`status(…, lost)` as today (CP-619).

**Second, a loss met by an opening (CP-616 to CP-618, CP-629).** When an opening's `read_journey`
answers lost, `desk/opening.rs` still marks the core lost on the connection as today. In the same
hold, it now hands the loss to the open project, through the same `project_on(core)` lookup the
follow tick uses, so the view the opening publishes right after shows the project lost. Before
handing it on, it tells whether the lost answer is *late*. The opening notes the core's connection
generation when it asks, and the answer is late where the core has a newer generation when the
answer lands. A late answer does not mark the open project lost. The view of an open project that is
not lost, on a core marked unreachable, is drawn from the project's own listing in force rather than
from an empty listing. So the late answer's connection mark changes nothing in the open project's
header, title or parts. Only the project list's own withdrawal line shows it, as today.

---

## 2. Blast Radius

Every new piece of logic is placed by SDD § 3. Two pieces are `project-view`'s ("Validated readings,
freshness, header priority … and renderable view records"): what the header reads at a loss, and the
listing the view draws from. The third piece is `desk-dispatch`'s: an opening's loss handed to the
open project on the same core, with the lateness check that gates it. That part owns "handing each
named command and each tick to the part whose rule it is". The check compares connection
generations, the same tag CP-78 already compares in `opening.rs`. The rule it serves is `project-view`'s
freshness, and the open project's own `lose` applies it.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` — `domain` (`project-view`) | Modified | **The listing in force, read back (CP-612, CP-629).** `ReadingChanges` gains a crate-visible read of the listing it holds, the two readings' `listed_before` with the journey flag given to it. `OpenProject` gains a crate-visible `listing() -> Offers`: `journey_offered` with that read. **The header at a loss (CP-612 to CP-615).** `OpenProject` gains `pub walks_listed_at_loss: bool` (default `false`). `lose` sets it from `listing().walk_states` only when the loss begins, while `lost_since` is still `None`, and leaves it alone on every later `lose` of the same loss. `project_screen` takes the header's walk-states listing from that field while lost and from `offers.walk_states` while connected. The header's walk-states status, the words, the title, `state_from_answer` and `state_unread` all derive from that one listing. **The view while the core is marked unreachable (CP-629).** `screen/project.rs` `offers_of` draws from the open project's `listing()` where the core is `Unreachable` and the project is not lost. Otherwise it is unchanged: a connected core's listing, and an empty listing for `NotYet` or for a project that is lost. |
| `crates/ka-desk-core` — `domain` (`desk-dispatch`) | Modified | **An opening's loss reaches the open project (CP-616 to CP-618, CP-629).** `project_on` moves from `desk/following.rs` into `desk.rs`, unchanged, so both children use one lookup. `following.rs` loses its copy and changes nothing else. `desk/opening.rs`: `ask_and_apply` notes the core's connection generation in the hold that starts the reading. On `Answer::Lost`, `land` passes it and the moment to the opening's `lose`. That `lose` records the loss on the connection as today. Then, in the same hold, unless the core's generation is now newer than the one noted, it calls `OpenProject::lose(now)` on `project_on(core)`. Nothing else of the opening changes. It still opens nothing, keeps the typed name, withdraws "Open the project" through the connection mark, logs the line `Connections::lose` returns, and retries at the next tick (CP-618). |
| `crates/ka-desk-core` — `ports` | Unchanged | — `Offers`, `Generation`, `Moment` and `Answer` already carry everything. No port changes, so QC-14 is not triggered. |
| `crates/ka-desk-core` — unit frame | Modified | `tests/architecture/core-public-items.txt`: the `OpenProject` struct line gains `pub walks_listed_at_loss: bool`. The new reads are crate-visible and add no line. |
| `crates/ka-desk-app` (adapters, entrypoints, main) | Unchanged | — It names no `OpenProject` field and calls no signature this change alters. `View` does not change shape. |
| `web/src/` (bridge, view, motion, logger) | Unchanged | — The page already draws `state`, `old`, `lost` and the title as given (CP-620). CP-630's focus rules are today's and are held by committed page tests. |
| `.behave/` | Unchanged by this design | QA's red scenarios and their steps stand as committed. |

**No transitive blast radius.** No `pub` signature changes. The one public change is a new field on
`OpenProject`, and the app crate builds no `OpenProject` and reads none of its fields.
`project_screen(project, offers)` keeps its signature. `OpenProject::lose(now)` keeps its signature,
so its callers do not change: the follow tick, `apply`'s lost arm and the tests. Nothing outside the
core's domain calls the moved `project_on`, which stays private.

**Architecture tests (Step 2).** The change creates no unit. It touches one unit of two or more
modules, `crates/ka-desk-core`, which already has its architecture test
(`cargo test -p ka-desk-core --test architecture`), so none is owed. One import edge is new:
`desk.rs` → `domain::project` (`OpenProject`), for the moved `project_on`. `project` imports only
`crate::ports` and its own child, so this edge closes no cycle. `desk/opening.rs` and
`desk/following.rs` already import `project` and `session`. `ports` gains no import of `domain` (QC-5).

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/project/reading_changes.rs` | Tells, from the listings taken while a project is open, each newer reading's latest withdrawal or return. | Rust file 400; 151 at base, about 165 after |
| `project-view` | `crates/ka-desk-core/src/domain/project/reading_changes/tests.rs` | Proves the two readings' changes and the listing they hold. | Rust test 800; 274 at base, about 300 after |
| `project-view` | `crates/ka-desk-core/src/domain/project.rs` | Holds the open project's readings with their freshness. | Rust file 400; 287 at base, about 305 after |
| `project-view` | `crates/ka-desk-core/src/domain/project/tests.rs` | Proves the open project's held readings. | Rust test 800; 463 at base, about 530 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` | Builds the project view's header, title and parts from the open project. | Rust file 400; 181 at base, about 190 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests.rs` | Holds the project-screen tests' fixtures. | Rust test 800; 287 at base, one line more (`mod header_at_a_loss;`) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/header_at_a_loss.rs` (new) | Proves the header's words and the title through a loss. | Rust test 800; new, about 220 |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | Proves the header's state words and the parts' unavailable words. | Rust test 800; 466 at base, a few lines more (setup only) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` | Proves *Running now*'s lines. | Rust test 800; 304 at base, one line more (setup only) |
| `project-view` | `crates/ka-desk-core/src/domain/screen/project.rs` | Builds the project view's body from the session. | Rust file 400; 80 at base, about 90 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk.rs` | Holds the session behind one lock with the ports it works through. | Rust file 400; 211 at base, about 228 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/following.rs` | Runs one follow tick over the open project's server. | Rust file 400; 339 at base, about 325 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening.rs` | Opens the project the owner names. | Rust file 400; 265 at base, about 285 after |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening/tests.rs` | Proves opening a project. | Rust test 800; 640 at base, one line more (`mod lost_opening;`) |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/opening/tests/lost_opening.rs` (new) | Proves what an opening's lost reading does to the project already open. | Rust test 800; new, about 330 |
| `desk-dispatch` | `crates/ka-desk-core/src/domain/desk/following/tests/lost_and_withdrawn.rs` | Proves the tick through a lost server with a reading withdrawn. | Rust test 800; 221 at base, about 300 after |
| (unit frame, no part) | `crates/ka-desk-core/tests/architecture/core-public-items.txt` | Lists the core's public items for QC-47. | no registered language |

No file the change touches is over its budget at the base. `desk/opening/tests.rs` (640 lines) is
close to its 800, so the opening's new cases go in the new child `desk/opening/tests/lost_opening.rs`,
beside `kept_changes.rs`. The parent gains only its `mod` line. Likewise, the new header cases go in
the new child `project_screen/tests/header_at_a_loss.rs`, rather than in `state_and_parts.rs`
(466 lines). `opening.rs`'s `land` is at its 50-line function ceiling at the base (lines 158–207):
§ 4 says how it takes the noted generation without growing.

---

## 3. Sub-jobs

One module is affected, `crates/ka-desk-core`'s `domain`. It holds three seams in separate files,
changed for separate reasons, with real ordering edges between them, so the work is cut below the
module (Architect Review Notes, the sub-module cut). B draws from A's `OpenProject::listing()`. C's
cases assert the header that A decides and the view that B keeps.

### Sub-job A — `domain`, `project-view`: the header's words at a loss
**Scope:** the listing read on `ReadingChanges`. `OpenProject::listing()`, `walks_listed_at_loss`
and its capture in `lose`. `project_screen`'s header listing. The public-item line. The new
`header_at_a_loss.rs` with its `mod` line. The `project/tests.rs` and `reading_changes/tests.rs`
cases. The setup-only edits to the committed tests of Locked Answers Gap 5.
**Exposes:**
- `ReadingChanges`: a crate-visible read giving the listing it holds as an `Offers`, from a journey
  flag the caller gives, with `change_step` and `walk_states` as the last listing named them (the
  baseline listing until a tick's listing is taken).
- `OpenProject::listing(&self) -> Offers`, crate-visible: `journey` is `journey_offered`, and the
  other two come from that read.
- `OpenProject.walks_listed_at_loss: bool`, `pub` like its siblings. It is `false` on a new project.
  `lose(now)` sets it to `listing().walk_states` when `lost_since` is `None` on entry, and does not
  touch it otherwise. It is read only while `lost_since` is `Some`.
- `project_screen(project, offers)`: same signature. While `project.lost_since` is `Some`, the
  header's words, the title and `state_from_answer` read the walk-states reading as listed exactly
  when `walks_listed_at_loss` is `true`. `state_unread` is never `true` while lost. While connected,
  every output is as today.
**Depends on:** none

### Sub-job B — `domain`, `project-view`: the open project's view on a core marked unreachable
**Scope:** `screen/project.rs` `offers_of`.
**Exposes:** the project view's listing. A core that is `Connected` gives its offers, as today. A
core that is `Unreachable`, with an open project whose `lost_since` is `None`, gives
`project.listing()`. A core that is `NotYet`, or `Unreachable` with the project lost, gives
`Offers::default()`, as today.
**Depends on:** Sub-job A (needs `OpenProject::listing()`)

### Sub-job C — `domain`, `desk-dispatch`: an opening's loss reaches the open project
**Scope:** `project_on` moved into `desk.rs`. `following.rs` without its copy. `opening.rs`'s noted
generation, its late check and the hand-off to `OpenProject::lose`. The new `lost_opening.rs` with
its `mod` line. The tick-level cases in `following/tests/lost_and_withdrawn.rs`.
**Exposes:** nothing new to other code. The desk behaves as follows, and the tests observe it through
the published view.
- An opening's `Answer::Lost` with an open project on the same core (`project_on(at.core)`) marks
  that project lost in the hold that applies the answer. The view `ask_and_apply` publishes right
  after carries `lost`, every held reading's old mark, and the header and title as A decides.
- It is not marked where the core's connection generation when the answer lands is newer than the
  one noted when the opening asked. A core with no connection when the opening asked counts as older
  than any.
- An open project on another core is untouched.
- The opening's own handling is today's in every case: the connection mark, the log line and the
  retry.
**Depends on:** Sub-job A (its tests assert CP-612's words through the opening's loss), Sub-job B
(its late cases assert the open project's view unchanged)

**Build sequence:**
```
Parallel start: Sub-job A
After A: Sub-job B
After A + B: Sub-job C
```

**Atomic-landing edge:** `project_screen.rs`'s header listing + the setup of
`a_lost_server_keeps_the_state_it_last_read_marked_old` and
`a_lost_server_with_held_answers_still_names_its_groups` — no green point between them. Those
fixtures set `lost_since` directly and never set `walks_listed_at_loss`. Once the header reads that
field while lost, their "Walk running" and `state_from_answer` assertions fail until their setup
names the reading as listed at the loss.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `ReadingChanges` listing read and `OpenProject::listing()` | None |
| A — `walks_listed_at_loss` captured in `lose` | Capture before `lost_since` is filled, keyed on whether it was `None` on entry, the same "first moment only" shape `get_or_insert_with` already gives `lost_since`. A second `lose` in the same loss changes neither. |
| A — `project_screen`'s header listing | One header walk-states listing, the field while lost or `offers.walk_states` while connected, feeds one header status: `status(&walk_states, true, lost)` where listed, `CannotBeShown` where not. `running`, the words, the title, `state_from_answer` and `state_unread` all read that status, so they cannot disagree. `old` and the parts' own `status(…, offers.walk_states, lost)` calls stay as they are. |
| B — `offers_of` | `offers_of` needs the open project beside the listed instance. Its `match` gains the `Unreachable`-and-not-lost arm. |
| C — `project_on` moved | None |
| C — the generation noted at the ask | Read `connections.generation(core)` in the `adjust` hold that already calls `start_reading` in `ask_and_apply`. Lateness is the comparison CP-78's `is_from_an_older_process` makes, applied to the noted generation in place of the answer's own: `Option<Generation>` ordering already puts `None` below any `Some`. `land` is at its 50-line ceiling. Carry the noted generation with the token in one value, or by another route that adds no line to `land`. Keep the lost arm one call, to the opening's `lose`. |
| C — the hand-off in the opening's `lose` | Keep today's `connections.lose(…)` call and its returned failure first. Then, in the same hold, hand `now` to `project_on(session, &at.core)`'s `lose` unless late, as `ask_offers` does under one hold, so no publish sees the connection mark without the project's. |

---

## 5. Test Additions

Every new test is layer 1, run by `cargo test -p ka-desk-core`. A project-level test uses no fake
because it touches nothing real. A desk-level test hands the desk the crate's existing mock ports
(`Mocks`), through `DeskPorts`.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `domain/project/reading_changes/tests.rs` | 1 — Unit | none | New: the baseline's offers are the listing read back. A taken listing replaces it, and a withdrawal reads back as not listed. The journey flag is the one given. |
| A | `domain/project/tests.rs` | 1 — Unit | none | New: `listing()` reads `journey_offered` with the two readings' listing. `lose` copies `walk_states` listed (true) and withdrawn (false) when the loss begins. A listing taken during the loss, followed by a second `lose`, leaves the field as copied (CP-614). After a valid answer ends the loss, a withdrawal and a new `lose` copy again (CP-614, "a later loss starts again"). |
| A | `domain/project_screen/tests/header_at_a_loss.rs` (new) | 1 — Unit | none | New, each with `Offers::default()` as a lost project's offers. **Withdrawn, then lost** (CP-612, CP-613): a running walk held, `listed_at_loss` false; state "State cannot be shown yet", old "Old", title "tracker18 — State cannot be shown yet · Old". **Still listed** (CP-612, CP-613): running walk, listed; "Walk running", "Old", "tracker18 — Walk running · Old". **Listed with no answer**, and **listed with no walk running** (CP-612): "State cannot be shown yet" with "Old". **Opened while not listed, then lost** (CP-612): through `ReadingChanges::baseline` without `walk_states`, then `lose`; "State cannot be shown yet" with "Old". **The words stay** (CP-614): the same lost project under `everything_offered()`, `without_walk_states()` and `Offers::default()` gives the same words and title. **Never "Resting" or "Not read yet"** (CP-615): over every case above, neither in state or title. **Where the words come from**: not listed at the loss gives `state_from_answer` false and `state_unread` false. **Running now still holds the walk** (CP-619): withdrawn then lost, *Running now* still shows the held walk marked old beside the header's "State cannot be shown yet". |
| A | `domain/project_screen/tests/running_now.rs` | 1 — Unit | none | Modify setup only: `a_lost_server_keeps_the_state_it_last_read_marked_old` sets `walks_listed_at_loss = true` beside its `lost_since`. Every assertion stays (Locked Answers Gap 5). |
| A | `domain/project_screen/tests/state_and_parts.rs` | 1 — Unit | none | Modify setup only: `a_lost_server_with_held_answers_still_names_its_groups` sets `walks_listed_at_loss = true`. Every assertion stays. `a_lost_server_marks_the_header_and_the_title_old_with_no_walks_reading_held` needs no change: it holds no walks answer, so either listing gives its words. Any other committed test that the suite shows failing on this sub-job changes only its setup the same way, naming the reading as listed at the loss, and keeps every assertion (CP-619). |
| B | covered by C's `lost_opening.rs` late cases | 1 — Unit | `Mocks` | The late cases assert, through the published view, that a core marked unreachable leaves the open, not-lost project's header, title, `old`, `lost` and parts as they were. That assertion is B's `offers_of` arm. |
| C | `domain/desk/opening/tests/lost_opening.rs` (new) | 1 — Unit | `Mocks`: a journey server whose `read_journey` answers lost for the opening; the clock; the log expecting today's `JourneyServerLost` line; settings | New. **Same core, another project** (CP-616): tracker18 of "/a" open with a walk read running, then the owner names ledger of "/a", whose read is lost. The view right after, with no tick, carries `lost`, "Old" and "tracker18 — Walk running · Old". ledger does not open, and tracker18 stays. **Withdrawn, then an opening's loss** (CP-616 with CP-612): the same, after a tick that withdrew `read_walk_states`; the title is "tracker18 — State cannot be shown yet · Old". **Same core, another instance** (CP-617): an instance "/sat" sharing "/a"'s core; the opening of a "/sat" project is lost, and tracker18 of "/a" shows `lost` and "Old". **Same project** (CP-616): tracker18 opened again by name, lost; `lost` and "Old", and the project stays open with its serial. **Another core** (CP-617): an opening on another core is lost; tracker18 has no `old`, no `lost`, and the same state and title. **The opening as today** (CP-618): in each case nothing opens, the field keeps the typed name, the field is withdrawn with `WITHDRAWN_UNREACHABLE`, and the log gets today's one line. **Recovery** (CP-614, CP-616's end): after an opening's loss, a tick whose listing and reading answer shows "Reading again", and `old` and `lost` go. **Late, a listing** (CP-629): the opening asks at generation 1. Before its lost answer lands, the core is recorded `Connected` at generation 2. Set this up at the `land` seam: the test module, a child of `opening.rs`, calls its private `land` on a session it builds, with the noted generation. Right after, the open project is not lost. Its state, title, `old` and parts are those before the answer. The field is withdrawn as today. **Late, a reading**: the same, with a reading of generation 2 having answered after the listing. **Not late**: a listing at the same generation, taken after the ask and before the lost answer, still marks the project lost (Architect Review Notes, the late answer). |
| C | `domain/desk/following/tests/lost_and_withdrawn.rs` | 1 — Unit | `Mocks`: a journey server scripted tick by tick; the clock | New, at tick level: a walk read running, a tick's listing withdraws `read_walk_states`, then a tick's listing is unreachable. The view reads "State cannot be shown yet" with "Old", and the title matches. Three more lost ticks leave it unchanged. A tick that answers again with `read_walk_states` listed and the walk running gives "Walk running" with no "Old" (CP-614). A withdrawal while connected, then a second loss, gives "State cannot be shown yet" with "Old" (CP-614). |
| unit frame | `tests/architecture/core-public-items.txt` with `tests/architecture.rs` | 6 — Architecture | none | Modify: the `OpenProject` line gains the new field. The existing test checks QC-5's one-way `ports` → `domain` edge, the crawk cycle run over the crate (QC-47), and the public-item list. No new architecture test is owed. |

**What the change stops proving.** No assertion is retired. The two Gap 5 tests keep every
assertion, and only their setup changes. No committed test asserts that a withdrawal followed by a
loss draws "Walk running" (spec, Locked Answers Gap 5).

**Examples → rows.** CP-612's and CP-613's five Examples map to `header_at_a_loss.rs`. The
withdrawn-then-exited case is also in `lost_and_withdrawn.rs` and in QA's scenario at :19.
CP-614's three map to `lost_and_withdrawn.rs` and `project/tests.rs`, and to QA's scenarios at :19
and :39. CP-615 maps to `header_at_a_loss.rs`. CP-616's three map to `lost_opening.rs`, and to QA's
scenario at :20. CP-617's two, CP-618 and CP-629 map to `lost_opening.rs`, and CP-618 also to QA's
kept scenario at :34. CP-619's two map to `header_at_a_loss.rs` (*Running now*). The header marks
are covered by the committed scenario "A walks reading withdrawn while the server was lost …" and by
`change_marks` returning no mark while lost (unchanged). CP-620's case is covered by the committed
page tests that draw the header as given: no web file changes. CP-630's two are covered by the
committed page tests the spec's Verified Claims ran (`a_newer_view_never_clears_the_text_or_moves_focus`,
`when_the_control_with_focus_is_withdrawn_focus_goes_to_the_field_and_never_to_the_page`,
`a_withdrawal_line_appearing_keeps_the_typed_text`), together with `lost_opening.rs`'s check that the
field keeps the typed name. CP-621 to CP-628 are checks: CP-621 is this table, CP-622 is QA's
scenario at :19, CP-623 is the layer-6 row, and CP-624 and CP-625 are the Architect Review Notes.
CP-626 to CP-628 are run by the close and pass unchanged, because no file they measure goes over
budget (§ 2).

**Rule-implied edges.** An opening lost with no project open marks nothing. The committed
`a_lost_opening_answer_opens_nothing_and_shows_the_unreachable_line` covers it, unchanged. An
opening's answer from an older process is dropped before the lost arm (CP-78). The committed
older-process opening test covers it, unchanged. A loss of a project already lost leaves
`walks_listed_at_loss` as copied: `project/tests.rs`, the second `lose`. A core marked unreachable
while the open project is lost still draws an empty listing, and every part reads `status(…, lost)`:
`header_at_a_loss.rs`'s CP-614 case, under `Offers::default()`.

---

## Testing the change from outside the code

- The header and the title keep "State cannot be shown yet", marked old, through a loss after
  `read_walk_states` was withdrawn (CP-612, CP-613, CP-615). This is reached through the browser way
  in (`docs/nfdr.md` § 9, `Behave way in: browser`). QA's committed scenario at
  `ka_desk_keeps_the_headers_words_through_a_lost_server.feature:19` withdraws the reading, ends the
  scripted server's process, and reads the header and the exact title.
- A later loss takes the header's words again (CP-614). It is reached through the browser way in.
  The scenario at `ka_desk_keeps_the_headers_words_through_a_lost_server.feature:39` loses the server
  twice around a withdrawal.
- A loss met by an opening on the open project's core shows at once (CP-616). It is reached through
  the browser way in. The scenario at `ka_desk_shows_a_loss_met_by_an_opening_at_once.feature:20`
  lets an opening's reading run past the deadline and watches the title for "· Old". With the
  opening's loss handed on in the same hold, the title reads "tracker18 — Walk running · Old" in the
  view published right after. The adapter answers one request per core at a time
  (`crates/ka-desk-app/src/adapters/journey_server.rs`, the slot lock held across each request), so
  no newer generation can be recorded before that answer lands, and the late check does not hold it
  back.
- The opening itself behaves as today (CP-618). This is the kept scenario at
  `ka_desk_shows_a_loss_met_by_an_opening_at_once.feature:34`.

---

## Records this change makes false

None — read `docs/adr/` (README and ADR-0001 to ADR-0010), `docs/nfdr.md` § 1 (QC-1 to QC-16,
QC-42, QC-47, QC-48), § 2 (QC-22 to QC-25), § 4 (QC-29 to QC-31), § 6 (QC-33), § 9 and § 10,
`docs/fdr.md` (R-50, R-102, R-104, R-123, and the Examples row "A walk runs, then the journey server
stops"), and `docs/SDD.md` § 3 (the parts, the seams, *What is held*, *Reading, switching and
recovery*). Nothing in them goes false. The change brings the product into line with R-102, QC-33
and SDD § 3's "late responses cannot repaint a different project". It adds no module, edge or part.

---

## Architect Review Notes

- **(b) Where the header's state at a loss lives.** The design copies one flag,
  `walks_listed_at_loss`, from the project's own listing record when a loss begins. This realizes
  CP-614 by construction. The follow tick records a reconnected core's listing before its first
  valid reading ends the project's loss, so a listing *is* taken while the project still counts as
  lost (`following.rs` `ask_offers`, then `read_open_project`). A copy made at the start cannot be
  moved by that listing. The held walk-states answer cannot change during a loss either: a valid
  answer always ends it (`project.rs` `apply` → `recover`), and an unusable one keeps the value. The
  source is `ReadingChanges`, because it is taken in the same hold as every listing the connection
  records (`ask_offers`), and from the connection's listing when a project opens
  (`reading_changes_at_opening`). Readings not taken: (i) reading `ReadingChanges` live while lost.
  The reconnect window above would then move the words, against CP-614. (ii) Storing the header's
  words on the project. That would put header wording in `OpenProject`, and the flag is "what decides
  them", as CP-624 allows.
- **(b) The flag's default is `false`, not listed.** A project for which no loss was copied draws no
  held walk-states answer in the header while lost. That is the conservative side of CP-615 ("never
  from a reading the listing in force did not name then"). Production sets `lost_since` only through
  `lose`, which always copies. The cost is the two setup edits Locked Answers Gap 5 allows, and the
  atomic-landing edge in § 3.
- **(b) `state_from_answer` and `state_unread` follow the header's own listing while lost.** While
  lost, with the reading not listed at the loss, `state_from_answer` is `false`, where today it is
  `true` whenever an answer is held. Neither value reaches the screen while lost:
  `ChangeMarks::mark` returns before the header record on a lost drawing. The design states it so the
  field keeps meaning what its comment says ("whether the state words come from a walk-states
  answer").
- **(b) CP-629's late answer is told by the core's connection generation.** Spec lines carried in
  part: CP-629 calls an opening's lost answer late wherever a usable answer, a listing or a reading,
  came from the same core after the ask. The design counts only an answer from a newer server process
  than the one the opening asked. In this tree, the adapter holds the core's slot lock across each
  request (`crates/ka-desk-app/src/adapters/journey_server.rs`, `read` and `offers`). So a
  same-process answer taken after the ask always went over the wire before the opening's request,
  and the opening's loss is newer than it. Holding such a loss back would leave the open project
  unmarked, though its server is gone. The next tick then starts a new server and never marks it
  lost. That is the part-2 behaviour the request asks to end ("When the lost core is the open
  project's core, the open project must be marked lost in the same step"). Gap 7 scopes the spec's
  own exception to "an opening whose lost answer comes back after that core has already answered
  again", which a newer generation is. The generation tag is SDD § 3's own mechanism ("Tag requests
  with connection and project generations; late responses cannot repaint a different project"), and
  CP-78's in `opening.rs`. Reading not taken: the letter of CP-629, with a count of every usable
  answer after the ask. It would also leave QA's CP-616 scenario failing whenever a follow-tick
  request held the slot at the moment of the ask. One *reading set aside* entry is in
  `deferred_decisions.md`.
- **(b) The late answer leaves the open project's view as it was.** CP-629 asks that the open project
  keep its view. CP-618 asks that the opening still behave as today, which marks the core
  unreachable: that mark is what withdraws "Open the project" with today's words, and what returns the
  log line. Today the view of a core marked unreachable draws from an empty listing. The header would
  then turn "Walk running" into "State cannot be shown yet" (QA record, review note 3, what the base
  did). So `offers_of` draws a not-lost project on a core marked unreachable from the project's own
  listing in force. After this change that state arises only from a late answer, and it lasts until
  the next tick lists the core again or marks the project lost. A core re-chosen for the open
  project's instance, unreachable before its first tick, also draws the held listing for that one
  tick, and the tick then marks the project lost. Reading not taken: leaving the connection
  connected on a late answer. That would drop CP-618's withdrawal and its log line.
- **(d) The sub-module cut.** One module is affected, and it is cut into three seams (§ 3). They are
  separate files changed for separate reasons, and B uses A's `listing()`. C's cases observe A's
  words and B's kept view, so the build order has real edges.
- **(e) Placement the parts table settles only by its `Owns` words.** `project_on`, the lookup of the
  open project on a core, moves into `desk.rs` as `desk-dispatch`'s: it hands a loss to the part
  whose rule it is, for both children. The rule of whether an answer is late is `project-view`'s
  freshness. Its comparison sits in `opening.rs` beside CP-78's existing generation check, because
  only the opening holds the generation it asked at.
- **Review gates delegated to this stage (Pre-flight sweep).** QC-2: not triggered, because no file
  under `web/src/view/` changes. The page still derives nothing, and CP-620 holds as the core sends
  the words. QC-14: not triggered, because no adapter or port changes. QC-15: not triggered. QC-42:
  not triggered. QC-24: no crate is added to a `Cargo.toml`, and no package to `web/package.json`.
  QC-25: no point where data enters ka-desk is added, because the change reads only what the journey
  server already gives. QC-31 (CP-624), re-reviewed: the one field added is
  `OpenProject.walks_listed_at_loss`, a yes-or-no about a tool listing, which is not about a person.
  It is held in memory only, and nothing is added to the settings file or to the view (QC-29, FDR
  R-13). QC-22 and QC-23 are the security step's (CP-625).
