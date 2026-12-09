# Change Design — The open project view says only what the journey server gives

**Date:** 2026-12-09
**Category:** bug
**Behaviour:** changing
**Publishes text:** yes — in *Where the project stands*, the line saying the open stations and the seed being worked can't be shown yet, and the words beside the part saying it changed and how long ago, on the withdrawal and on the return; in *Walked so far*, the line saying the number of stations walked can't be shown yet, and the same changed words for that part; how long ago a change happened (under a minute, then whole minutes, hours or days); in *Running now*, the line under a step that shares its name with another step, and, only where the change text settles the word "chain", the line saying a running step's place can't be shown yet
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build is ordered across four seams of the core (the published words, the open project's state, the follow tick and the screen) and a composed test in the app crate, with ordering edges and one atomic-landing edge between them.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened

Paths below are relative to the product's folder, `products/ka-desk`, which `system/projects/ka-desk/project.md` `Product path:` names. Every `CP-n` is a rule of this change's `change_spec.md`. Every string is the change text's: this design names each string's constant and its placeholders, never its words.

---

## 1. Change Summary

Every rule of this change sits in the `project-view` part, in `crates/ka-desk-core` (ADR-0004). The open project (`domain/project.rs`) learns whether `read_journey` is offered. It holds whether the reading was listed the last time its server was asked while connected, and whether it has been listed again with no answer taken since. It also holds the last of the two changes CP-439 marks, the withdrawal or the return, each with the moment it happened, and the latest moment it was given, so a change's age can be told. The follow tick (`domain/desk/following.rs`) hands the project what its server lists each time it asks, in the same hold of the session lock that records the connection. The screen (`domain/project_screen/`) draws *Where the project stands* and *What was walked* through the same reading status *Running now* already uses: while connected and not offered, or offered again and not yet answered, both parts say they cannot be shown yet. While the server is lost, both keep the held reading marked old, as at the base. Beside each of the two parts, a line gives the last CP-439 change with how long ago it happened. The line under a step that shares its name takes new words from the change text. `domain/words.rs` gains the new strings. No port, adapter, command, view field or web file changes: the new lines are ordinary `Line` records in the two parts, which the page already draws by key, and the page already hands focus to the line that takes a removed line's place (CP-115). The app crate gains one layer-2 test that composes the core with a scripted server whose listed tools change (CP-119).

---

## 2. Blast Radius

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` (`domain`) | Modified | **`project-view`** owns every new piece of logic (SDD § 3: "Validated readings, freshness, header priority, waiting order and renderable view records"). (1) **The journey offer's state on the open project**: whether `read_journey` is offered, whether an offer that came back still awaits its first answer, the last withdrawal or return with its moment, and the latest moment seen (CP-110 to CP-112, CP-114, CP-439). (2) **Handing the offer to the open project** in the follow tick, in the same session hold as the connection record (CP-110, CP-112, CP-113). (3) **The two parts' reading status**: *Where the project stands* and *What was walked* drawn through the reading status *Running now* already uses, so a reading not offered shows nothing it held (CP-110, CP-111, CP-112, CP-114). (4) **The change line beside each part, with its relative age** (CP-439; `docs/CONTENT.md` § Grammar and mechanics). (5) **The published words**: the new strings and the step's run line's new words (CP-116, CP-117). `pub` surface: `JourneyChange` is added, four `pub` fields and one `pub` method join `OpenProject` (§ 3, Sub-job B). |
| `crates/ka-desk-core` (`ports`) | Unchanged | — |
| `crates/ka-desk-app/src/adapters/` | Unchanged | — (the journey adapter already re-lists the tools on each `offers` call; QC-14's gate is not triggered) |
| `crates/ka-desk-app/src/entrypoints/`, `src/main.rs` | Unchanged | — |
| `crates/ka-desk-app/tests/` | Modified (tests only) | A new layer-2 composed test for CP-119. No production file of the binary crate changes. |
| `web/src/view/`, `web/src/bridge/`, `web/src/motion/` | Unchanged | — (no `web/src/view/` change, so QC-2's review gate is not triggered) |

**Transitive blast radius:** none. `ka-desk-core`'s exported function `project_screen(&OpenProject, Offers) -> ProjectScreen` keeps its signature, and the view's records (`View`, `Body`, `Part`, `Line`) keep their fields. The only `pub` additions are on `OpenProject`, which `ka-desk-app` reaches only through `Desk`, and adding public fields to a struct that `ka-desk-app` never builds by literal breaks no importer (checked: `OpenProject` is built only by `OpenProject::new`, in `domain/desk/opening.rs` line 224 and in core tests). NFDR § 1.2's import graph is unchanged: every edge added is inside `ka-desk-core`'s `domain`.

**The required architecture test.** The change touches `crates/ka-desk-core`, a unit of more than two modules. That unit has no test that checks its modules for an import cycle or holds the list of its public items: `crates/ka-desk-app/tests/architecture.rs` checks QC-5's forbidden edges over its manifest only, and nothing in the product runs `cargo modules`. So the change owes the required architecture test for `ka-desk-core` (`<CORE>/doctrine/engineering/testing_doctrine.md` § *The required architecture test*), and this design cannot carry it. It is handed on as a packet departure in `deferred_decisions.md` (see Architect Review Notes, *The required architecture test is handed on*). `ka-desk-app`'s binary crate has no production line changed, and `web` is not touched, so neither owes one.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/project.rs` | Holds the open project's three readings with their freshness and the journey offer's state. | within budget once landed (188 lines at the base, about 260 after) |
| `project-view` | `crates/ka-desk-core/src/domain/desk/following.rs` | Runs one follow tick over the open project's server. | within budget once landed (327 at the base, about 345 after) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` | Builds the project view's header, title and five parts from the open project's held readings. | within budget once landed (176 at the base, about 230 after, with the reading status moved in from `running.rs`) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/stands.rs` | Draws *Where the project stands* from the journey reading's status. | within budget once landed (131 at the base, about 150 after) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/running.rs` | Draws *Running now* from the change-step and walk-state readings. | within budget once landed (235 at the base, about 210 after, the reading status moved out) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/changed.rs` (new) | Words the last withdrawal or return of the journey reading beside a part, with its relative age. | within budget once landed (about 90) |
| `project-view` | `crates/ka-desk-core/src/domain/words.rs` | Holds every string ka-desk publishes, verbatim from the change text. | within budget once landed (266 at the base, about 290 after) |
| `project-view` | `crates/ka-desk-core/src/domain.rs` | Declares the domain's modules and re-exports its public items. | within budget once landed (one name added to a re-export) |

---

## 3. Sub-jobs

Only one module of NFDR § 1.2 changes, `crates/ka-desk-core`'s `domain`. It holds four independent seams, in separate files changed for separate reasons, with ordering edges between them, so the work is cut below module granularity (Step 3's single-module case): the published words (A), the open project's journey offer (B), the follow tick that feeds it (C) and the screen that draws from it (D). The layer-2 composed test (E) sits in the app crate's tests and needs C and D in place.

### Sub-job A — `domain/words.rs`: the published words
**Scope:** Adds the constants below, each holding the change text's string verbatim, and replaces the words of `STEP_RUN` with the change text's, keeping its `{run name}` placeholder. `STEP_PLACE` takes new words only where the change text gives them (CP-117). No other constant's words change.
**Exposes:**
- Placeholders: `AGE` = `"{age}"`, the relative age a change line carries, and `AGE_COUNT` = `"{age count}"`, the whole number in an age.
- `STANDS_CANNOT_BE_SHOWN`: *Where the project stands*' line saying the open stations and the seed being worked cannot be shown yet, naming both (CP-110).
- `WALKED_COUNT_CANNOT_BE_SHOWN`: *Walked so far*'s line saying the number of stations walked cannot be shown yet (CP-111).
- `STANDS_WITHDRAWN` and `WALKED_WITHDRAWN`: each part's words saying it changed and when, on the withdrawal, each holding `{age}` (CP-439).
- `STANDS_BACK`: *Where the project stands*' words on the return, naming the open stations and the seed as shown again, holding `{age}`. `WALKED_BACK`: *Walked so far*'s words on the return, naming the number of stations walked as shown again, holding `{age}`. Neither repeats that anything could not be shown (CP-439).
- `AGE_JUST_NOW` (below one minute), `AGE_MINUTES`, `AGE_HOURS` and `AGE_DAYS` (each holding `{age count}`), and `AGE_ONE_DAY` (`docs/CONTENT.md` § Grammar and mechanics, line 80).
- `STEP_RUN`: the change text's words, holding `{run name}` and no form of "run" outside it (CP-116).
**Depends on:** none (the change text, written before the build, supplies every string).

### Sub-job B — `domain/project.rs`: the journey offer on the open project
**Scope:** The open project learns whether `read_journey` is offered, whether an offer that came back still awaits its first answer, the last CP-439 change, and the latest moment it was given.
**Exposes:**
- `pub enum JourneyChange { Withdrawn(Moment), Back(Moment) }`, each holding the moment the change happened. It is re-exported from `domain` beside `OpenProject`.
- On `OpenProject`, four `pub` fields, each set by `OpenProject::new` as given: `journey_offered: bool` (`true`, because a project opens only on `read_journey`'s answer), `journey_returning: bool` (`false`), `journey_change: Option<JourneyChange>` (`None`) and `seen_at: Option<Moment>` (`None`).
- `pub fn see_offers(&mut self, journey: bool, now: &Moment)`: takes whether the project's server lists `read_journey`, asked while connected. It is called only then. It changes the state as follows, and in every case records `now` as seen.

  | Held before | `journey` | After |
  |---|---|---|
  | offered, not returning | `true` | unchanged |
  | offered, not returning | `false` | not offered; `journey_change = Withdrawn(now)` |
  | offered, returning | `true` | unchanged |
  | offered, returning | `false` | not offered, not returning; `journey_change` unchanged, because the parts never showed the reading in between |
  | not offered | `true` | offered, returning; `journey_change` unchanged |
  | not offered | `false` | unchanged |

- `apply_journey`, existing signature unchanged: when the journey slot takes the answer (a valid answer, or a refused or unusable one from the current server process, the two cases in which `Held::take` changes the slot), and `journey_returning` is set, it clears `journey_returning` and sets `journey_change = Back(now)`.
- Every `OpenProject` method that takes a `now` (`apply_journey`, `apply_change_step`, `apply_walk_states`, `lose`, `end_reading_again`, `see_offers`) records it in `seen_at`, keeping the later of the held moment and `now` by `since_start`.
- `lose` leaves `journey_offered`, `journey_returning` and `journey_change` as they are: a server lost and found again is not a CP-439 change.
**Depends on:** none.

### Sub-job C — `domain/desk/following.rs`: handing the offer to the open project
**Scope:** `ask_offers` takes `now` from the clock port when the core cannot be asked, as today, and also when a project is open. Inside the same `adjust` hold that calls `connections.record`, when the core's server is connected and the open project is on that core, it calls `see_offers(offers.journey, &now)` on the project. This is the same core match `lose_project_on` makes. No other step of the tick changes. `read_open_project` already skips a reading not offered, so no `read_journey` call is sent while it is not listed (CP-119).
**Exposes:** no new item. The open project's journey offer is current after every tick's `ask_offers`.
**Depends on:** Sub-job B (`OpenProject::see_offers`).

### Sub-job D — `domain/project_screen.rs`, `project_screen/stands.rs`, `project_screen/running.rs`, `project_screen/changed.rs` (new): drawing the two parts
**Scope:**
- The reading status `Status` and its `status(held, offered, lost)` move from `running.rs` into `project_screen.rs` as `pub(super)`, unchanged in behaviour. `running.rs` uses them from there.
- The journey reading's status is `status(&project.journey, offers.journey && !project.journey_returning, project.lost_since.is_some())`. An offer that came back reads as not offered until its first answer lands, so a reading held from before the withdrawal is never drawn as current.
- `stands_part(project: &OpenProject, offers: Offers) -> Part` (it was `stands_part(&Held<Journey>)`). It draws the lines in this order:
  - On `Value`: the open-station lines and the seed line, as today, with today's old marks.
  - On `CannotBeShown`: one line, key `journey-unavailable`, `STANDS_CANNOT_BE_SHOWN`, with no old mark and no path.
  - On `Unread` or `Unreachable`: nothing, as today.
  - Then the change line, when there is one.
  - Then the finish line, as today.
- `walked_part(project: &OpenProject, offers: Offers) -> Part` (it was `walked_part(&OpenProject)`). It draws in this order:
  - On `Value`: the count line, as today.
  - On `CannotBeShown`: one line, key `count-unavailable`, `WALKED_COUNT_CANNOT_BE_SHOWN`, with no old mark.
  - On `Unread` or `Unreachable`: nothing.
  - Then the change line, when there is one.
  - Then the seeds and changes lines, as today.
- `changed.rs`: `pub(super) fn changed_line(project: &OpenProject, part: PartKey) -> Option<Line>`. It gives `None` while the server is lost, and `None` when `journey_change` is `None`. Otherwise it gives one line, key `changed`, with no path and no old mark. Its text is the part's `*_WITHDRAWN` or `*_BACK` constant, with `{age}` filled by the age of the change. The age is `seen_at` minus the change's moment, by `since_start`, saturating at zero, and it reads the change's own moment when nothing was seen after it. It is worded as `AGE_JUST_NOW` below 60 seconds, then `AGE_MINUTES` in completed minutes below one hour, then `AGE_HOURS` in completed hours below 24 hours, then `AGE_ONE_DAY` for one completed day and `AGE_DAYS` for more. A count is never rounded up.
- `project_screen` passes `offers` to both parts. Its signature does not change.
**Exposes:** no new item outside `project_screen`. `project_screen(&OpenProject, Offers) -> ProjectScreen` keeps its signature.
**Depends on:** Sub-job A (the new constants), Sub-job B (`journey_returning`, `journey_change`, `seen_at`, `JourneyChange`).

### Sub-job E — `crates/ka-desk-app/tests/journey_withdrawal.rs` (new): the composed test
**Scope:** One layer-2 test file over `tests/common/composed.rs`, whose server script keeps an `McpHandle` the test uses to change the listed tools (CP-119).
**Exposes:** nothing.
**Depends on:** Sub-job C, Sub-job D.

**Build sequence:**
```
Parallel start: Sub-job A, Sub-job B
After B: Sub-job C
After A + B: Sub-job D
After C + D: Sub-job E
```
The order between C and D is free: neither uses the other.

**Atomic-landing edge:** Sub-job A's new `STEP_RUN` words + Sub-job D's update of `domain::project_screen::tests::two_steps_named_audit_each_show_their_run` — no green point between them: that test asserts the literal words `"Run: run-a"` and `"Run: run-b"` (`project_screen/tests.rs` lines 432–433), so it fails from the moment the constant's words change until it asserts the run name and the absence of "run" instead.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `words.rs` | None |
| B — `project.rs`: the journey offer | `apply` returns what the slot did (`Landed`) so that `apply_journey` can end a return on the two outcomes that changed the slot. The offer's states are the transition table of § 3, Sub-job B, on two booleans plus the held `JourneyChange`. |
| C — `following.rs`: handing the offer on | Take `now` before the loop, once per `ask_offers`, when the core is unreachable or a project is open. Hand the offer on inside the same `adjust` closure as `connections.record`, so that no publish from another thread can see a connection's offers and the project's offer apart. |
| D — the two parts and the change line | The age is a floor division of the elapsed `Duration`'s whole seconds by 60, 3 600 and 86 400, chosen by the first threshold the elapsed time is below. The change line's key is the same `changed` in both of its states, so the page keeps its node while the words move from the withdrawal to the return. The `*-unavailable` lines take the place of the first line the withdrawal removes, at the same index, which is where the page hands a removed line's focus (CP-115). |
| E — the composed test | `compose`'s `script_for` closure builds a `ScriptedMcp`, pushes its `handle()` into a shared vector, then returns `.script()`, as `journey_server.rs`'s `a_reading_absent_and_then_listed_is_used_only_once_listed` does. `set_tools` on that handle, followed by `follow_once`, drives the withdrawal and the return. |

---

## 5. Test Additions

Layer names are those of `<CORE>/doctrine/engineering/testing_doctrine.md`. No layer-1 test touches a real resource: the domain's values are built directly, and the desk's ports are the existing `mockall` mocks handed in through `DeskPorts`.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `crates/ka-desk-core/src/domain/project/tests.rs` | 1 — Unit | none | New: `see_offers` follows every row of the transition table in § 3, Sub-job B. A return is ended by a valid answer (`Back` at its moment), and by an unusable answer from the current process. It is not ended by `Answer::NotOffered`, `Answer::Lost` or an answer from an older process. `lose` leaves the offer's state and `journey_change` as they were. `seen_at` keeps the latest moment across every method that takes one. |
| C | `crates/ka-desk-core/src/domain/desk/following/tests.rs` | 1 — Unit | the `Mocks` harness: `MockJourneyServer` (its `offers` listing `read_journey` or not, tick by tick) and `MockClock` (`counting_clock`), handed in through `DeskPorts` | New: a tick whose `offers` drops `read_journey` sends no `read_journey` call and leaves the project marked `Withdrawn` at that tick's moment. A later tick that lists it again reads it in the same tick and leaves the project marked `Back` (CP-112's 2-second bar, which the 500 ms tick meets). A tick that finds the server unreachable, then one that finds it listing `read_journey`, marks no change. The project stays open throughout (CP-113). Modify only where a test's `MockClock` has no `now` expectation for a tick with a project open: it gains one, and no assertion changes. |
| D | `crates/ka-desk-core/src/domain/project_screen/tests.rs` | 1 — Unit | none | New, each over a held journey with the open station "Look", a picked seed and 79 trail entries. (1) **Offered**: the parts read as today, with no `changed` line. (2) **Withdrawn while connected** (CP-110, CP-111): *Where the project stands* holds exactly the `journey-unavailable` line, the `changed` line and the finish line. No open station, reached-when, seed, seed station, count, path, `NO_STATION_OPEN` or `NO_SEED_PICKED` line, and no line carries an old mark. *What was walked* holds `count-unavailable`, `changed`, seeds and changes, with no "79 stations", no `WALKED_*STATION*` text and no old mark. (3) **Offered again, unanswered**: the same lines as (2). (4) **Offered again, answered** (CP-112): the reading's lines are drawn, and `changed` holds `STANDS_BACK` and `WALKED_BACK`. (5) **Lost after a withdrawal** (CP-114): both parts show the held reading with `Old · read at` marks and no `changed` line. (6) **Unusable answer while offered** (CP-114): previous value kept, marked old. (7) **Ages** (CP-439): `changed` reads `AGE_JUST_NOW` at 0 s and at 59 s, one minute at 60 s, 59 minutes at 3 599 s, one hour at 3 600 s, 23 hours at 86 399 s, `AGE_ONE_DAY` at 86 400 s and two days at 172 800 s. (8) **Focus place** (CP-115): in (2), `journey-unavailable` stands at index 0 of *Where the project stands*, the index of the first open station's line in (1). (9) **The header, title and *Running now*** read the same in (1) and (2) (CP-113). Modify `two_steps_named_audit_each_show_their_run` (CP-116; spec Gap 5): each `audit` step's `run` line holds its run name exactly as given and, outside it, no form of "run" in any letter case. The `place` line follows it, and the lone `merge` step has no `run` line. Add a case whose run name is `run-1`, shown as given. |
| D | `crates/ka-desk-core/src/domain/screen/tests.rs` | 1 — Unit | none | New (CP-440's (1) and (3)): in each of the states (1), (2), (4) and (5) above, built as a whole `Session`, the serialized view's body holds no key naming a move, an answer or a control that sends one. The instance's row keeps its "Project name" field, with `offered` false in (2) and true in (1) and (4). No row or line names a project other than the open one. |
| D | `crates/ka-desk-core/src/domain/project_screen/tests.rs` (existing tests) | 1 — Unit | none | Kept unchanged, and still passing: `while_lost_every_line_drawn_from_a_held_reading_carries_its_old_mark`, `a_lost_server_keeps_the_state_it_last_read_marked_old`, `a_reading_no_longer_offered_shows_nothing_it_held_and_says_it_cannot_be_shown_yet` and `walked_shows_seventy_nine_stations_with_the_two_lines` (Verified Claims). |
| E | `crates/ka-desk-app/tests/journey_withdrawal.rs` (new) | 2 — Integration | the scripted MCP server through the recording launcher, and the native mocks of `tests/common/composed.rs` | New (CP-119): open "tracker18" with the three readings listed. `set_tools` without `read_journey`, then `follow_once`: no further `read_journey` call is recorded on the handle. *Where the project stands* holds `journey-unavailable` and *What was walked* holds `count-unavailable`, and neither part has a line from the earlier answer. `set_tools` with `read_journey` again, then `follow_once`: a `read_journey` call is recorded, both parts draw its answer, and the desk was never reopened. |

**Every Example of `change_spec.md` maps to a row:**
- Rows 1 and 2 → D (2).
- Row 3 → D (4), C, E.
- Row 4 → D (9), C.
- Row 5 → D (5).
- Row 6 → the existing `a_lost_server_keeps_the_state_it_last_read_marked_old`.
- Row 7 → D (6).
- Row 8 → D (8), and the web suite's existing `a_newer_view_moves_no_focus_and_a_focused_line_that_goes_hands_focus_to_its_replacement`.
- Rows 9 and 10 → D (2), (4), (7).
- Row 11 → B (`lose` leaves the change alone) and C (the unreachable-then-listed tick).
- Row 12 → the `screen/tests.rs` row.
- Rows 13 and 14 → the modified `two_steps_named_audit_each_show_their_run`.
- Rows 15 and 16 → the words are the change text's. Every new test asserts through the `words` constants, so the line shows whatever the change text gives.
- Rows 17 to 23 → the card's command and the later steps (CP-118 to CP-124).

**Rule-implied edges:**
- A withdrawal then a second withdrawal before any answer keeps the first moment → B's table rows 4 and 6.
- A withdrawal before the first answer of a return → B's table row 4.
- A return answered unusable, with a held value → B, and D (6) for the marks.
- The age's lower bound, a change whose moment is later than `seen_at` → covered by D (7) at 0 s, with the saturation stated in § 3.
- Switching project drops the change line → covered by `OpenProject::new` setting `journey_change` to `None`, asserted in B.

**What this change stops proving:** the literal `"Run: run-a"` and `"Run: run-b"` assertions in `two_steps_named_audit_each_show_their_run` retire. Their clause, that each same-named step shows its own run name, is re-proved by the modified assertions. No other assertion retires.

---

## Testing the change from outside the code

The way in is `browser`, from `docs/nfdr.md` § 9's `Behave way in` line, with `Behave:` `behave`.

- The two parts while `read_journey` is withdrawn, and on its return — reached through the browser: QA's scenarios in `.behave/features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature` drive a scripted server that stops listing `read_journey`, then lists it again, and read *Where the project stands* and *Walked so far* on the page.
- The changed words with "just now" beside each part — reached through the browser: the same feature, at line 70, reads the words in each part after the withdrawal and after the return.
- Focus handed on when a "Copy path" goes — reached through the browser: the same feature, at line 83, puts focus on the open station's "Copy path" before the withdrawal and reads where focus lands.
- The step's run line — reached through the browser: `.behave/features/ka_desk_tells_same_named_steps_apart_without_the_word_run.feature` reads the run names and the line's own words.
- What stays as it is, through a withdrawal, a loss, a failed answer and a lost-and-found server — reached through the browser: `.behave/features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature`.

---

## Records this change makes false

None — read `docs/adr/` (ADR-0001 to ADR-0010 and the index), `docs/nfdr.md` (§ 1.1 to § 1.4, § 4 QC-31, § 9, § 10), `docs/fdr.md` (searched for R-21, R-68, R-124), `docs/SDD.md` § 3 (the parts, the units, the seams, *Reading, switching and recovery*) and § 6 S-1; nothing in them goes false. The change brings the product to what SDD § 3 ("Missing coverage remains visible … Preserve other supported parts") and NFDR QC-39 already say.

---

## Architect Review Notes

- **A return is shown only once it is answered (b):** CP-112 says both parts show what the reading gives once it is offered again, and that CP-110's and CP-111's lines "then go". It does not say what the parts show between the offer and its first answer. The held value then is the reading from before the withdrawal. Drawing it unmarked would show an old reading as current, which the station's guardrail forbids. So an offer that came back reads as not offered until its first answer lands, and the two lines stay until then. The tick reads the journey in the same tick it sees the offer, before it publishes, so the 2-second bar holds. Realized by construction through the `journey_returning` flag, not by the tick's order alone.
- **The return's mark is set when the answer lands (b):** CP-439 marks the change "when it is offered again" and asks the words to say when the part changed. The part changes when its reading shows, so `Back` takes the moment the first answer is taken. That moment is within one tick of the offer. A refused or unusable answer from the current process also ends the return, because CP-114 keeps "the previous value, marked old" for a failed answer with no exception. The part then shows the held value with its old mark, which is true, and the return's words name what is shown again.
- **A second withdrawal before any answer keeps the first mark (b):** The parts never showed the reading between the two withdrawals. So nothing changed on screen, and the first withdrawal's moment stays the true one (UX-I8: a mark stays "until that item changes again").
- **While the server is lost, no change line is drawn (b):** CP-114 and CP-91 decide what the parts show while lost, and CP-439 says a lost-and-found server is not one of its changes. While lost, the parts show the old reading, which is not the state either mark describes. So the line is held and not drawn. When the server is found, the line comes back with its true age, or is replaced if the offer changed while the server was lost. A loss neither makes nor clears a mark.
- **The change line sits after the part's journey lines, and the `*-unavailable` lines take their first index (b):** CP-439 says "beside the part", and Example 9 says "beside the line of CP-110". The order realizes both, and it puts the replacement line at the index the page hands focus to (CP-115; `web/src/view/project-view.ts`, `createLineList`), so no web change is needed.
- **The age is worded in the core, from the latest moment the project was given (b):** CP-439 asks the time to update "as a clock". The core reads no clock of its own (QC-11, QC-12), and the view is rebuilt from the session alone. So the open project keeps the latest moment it was given (`seen_at`), and the tick refreshes it each time it asks for offers while a project is open. `publish_if_changed` then publishes only when the words change, for example at the minute. The rule is `docs/CONTENT.md` line 80, completed whole units, never rounded up.
- **The reading status is shared, not copied (d):** `Status` and `status` move from `running.rs` into `project_screen.rs`, so all three readings follow one rule (CP-73, CP-91). One consequence beyond the spec: a `read_journey` answer that fails its check, with no value held before it, would now draw the `journey-unavailable` line where the base drew nothing. It cannot happen while a project is open, because a project opens only on a valid `read_journey` answer (`domain/desk/opening.rs` `open`). It is logged because it is reachable by construction.
- **The required architecture test is handed on (d):** `testing_doctrine.md` § *The required architecture test* owes one for `crates/ka-desk-core`, which this change touches and which has none: no cycle check and no public-items list. The Rust packet fixes its cycle command as `cargo modules … --acyclic`, "installed at the version the product pins for it" (`languages/rust/testing.md` § *The cycle rule (layer 6)*). The product pins no `cargo-modules`, the card's `Dependencies command:` installs only the web packages, and the tool is not installed where this change was designed. Adding the test here would make the card's command fail in every gate environment, and CP-124 requires that command to pass as it does before the change. It also needs a toolchain decision, a tool and its pin, that is not this bug fix's. So it is a packet departure entry in `deferred_decisions.md`, for the route. QC-5's forbidden edges stay checked by `crates/ka-desk-app/tests/architecture.rs`.
- **Review gates swept at this stage (Pre-flight):**
  - ADR-0004 / CP-123: passes. Every rule of what a part shows while `read_journey` is not offered is in `ka-desk-core`, and the page is not touched.
  - NFDR QC-2: not triggered, because no file under `web/src/view/` changes.
  - NFDR QC-31: passes. The view gains no field. The new lines are `Line` records holding the product's own words and a relative age. The open project gains two booleans, an optional change with its moment, and an optional moment, none of them personal data, and each held only because the view draws from it.
  - NFDR QC-14: not triggered, because neither the `journey_server` adapter nor the `JourneyServer` port changes.
  - NFDR QC-15 and QC-42: not triggered, because no settings or core-discovery adapter changes.
  - NFDR QC-24: not triggered, because no crate or package is added.
  - NFDR QC-25: not triggered, because no entry point is added.
