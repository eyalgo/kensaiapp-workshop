# Change Spec — Keep the header's word when the server is lost, and show a loss during an opening at once

**Date:** 2026-12-24
**Category:** bug
**Behaviour:** changing
**Request:** the **Request** of this folder's `change_request.md`, quoted whole:

> Fix the two older behaviours the last unit's second code-integrity review proved, both about how the open project is shown once its journey server is lost (station Reached when item 6: "a lost server leaving readings marked old"). Neither adds a word: both use words the screen already has.
>
> 1. **The header and the window title keep "State cannot be shown yet" when the server is lost after `read_walk_states` was withdrawn.** Today: a walk was running, the server stopped offering `read_walk_states` (the header correctly turned to "State cannot be shown yet"), and then the server is lost. The header and the title go back to "Walk running", marked "Old". The cause is in `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs` lines 44–45: while lost, `walks_shown` is `offers.walk_states || lost`, so a loss alone draws the held walk-states answer again, though it was not on screen just before the loss. It must instead keep the words the header and the title showed when the server was lost, marked "Old": "State cannot be shown yet" when `read_walk_states` was not offered at that moment, and the held answer's words ("Walk running" or "State cannot be shown yet") when it was. This is UXD UX-I17 ("If the server then stops, the header keeps that word marked old", `products/ka-desk/docs/UXD.md` line 456), FDR R-102, UX-I18 for the title, and the owner's ruling of 2026-12-24 that the header keeps "State cannot be shown yet", marked old. When the server answers again the header follows the readings as it does today. The ruling covers the header and the title only: *Running now* keeps its sealed rule (CP-114 of `2026-12-09_keep-the-project-view-truthful`, CP-91) and is not changed, even where it then reads differently from the header in the same view.
> 2. **A server lost during the reading that opens a project shows the open project as lost at once.** Today, when the server of the project already open is lost while an opening's `read_journey` is in flight, the open project shows no "Old" and no lost line until the next tick, about half a second later. The cause is `lose` in `products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs` lines 258–262: it records the loss on the connection only, and not on the open project (`OpenProject::lose`, `products/ka-desk/crates/ka-desk-core/src/domain/project.rs` lines 276–283, which the follow loop calls at `desk/following.rs` line 114). When the lost core is the open project's core, the open project must be marked lost in the same step, so the view drawn right after it shows every held reading marked old and the lost line, exactly as a loss found by the follow loop does (CP-91). A loss of another instance's core leaves the open project as it is. Losing the server during an opening still opens nothing and keeps the opening's own refusal and retry behaviour as it is.
>
> Proof: core unit tests over fake ports for both, each red on `main`: (1) running walk held, `read_walk_states` withdrawn, then lost: header and title read "State cannot be shown yet" with "Old"; and the same with `read_walk_states` still offered at the loss: "Walk running" with "Old"; (2) an open project, an opening of a project on the same core whose read is lost: right after that step, with no tick, the open project's view carries "Old" and the lost line; with the opening on another instance's core, it does not. A Behave scenario through the test build for (1), since it is what the owner sees.
>
> What must not be weakened: the standing mark keys and their independent ages; the header's withdraw/return mark the last unit added; nothing on the screen asks for a move or sends an answer, and the app writes no journey file; what the server does not give is never shown as empty or as a guess; a reading's change appears within 2 seconds with no reload and no focus moved; the header and title never read "Resting" or "Not read yet" here.
>
> Out of this change, and still the station's own: item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules, QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule tests, the owner's panel remarks and the real-Mac sign-off.
>
> Station: `ka-desk · shukuba · 2026-12-08_look-and-read` (its refine note after the tenth unit, and Reached when items 5 and 6). FDR fit: in-scope (R-50, R-102; UXD UX-I17, UX-I18, which S-1 traces).

**Language resolution:** Rust — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`. No rule below renders a language-level fact, so no packet line decides a rule.

**Review folded:** 8a937617094f62de

---

## Change Summary

While the journey server of the open project is lost, the header and the window title now keep
the state words the header read just before the loss, marked "Old". After `read_walk_states` was
withdrawn, they therefore keep "State cannot be shown yet", where today they go back to "Walk
running". *Running now* and the other parts are not changed: they keep every held reading while
lost, marked old, as CP-91 says. When the server of the open project is lost during the reading of
an opening on the same core, the open project now counts as lost in that same step. The view drawn
right after it shows the lost line and every held reading marked "Old". Today that waits for the
next tick of the follow loop. The opening itself behaves as today. No word is added.

**Sizing decision:** this is one capability. It covers how the open project is shown once its
journey server is lost: S-1's Reached-when item 6, FDR R-50 and R-102, UXD UX-I17 and UX-I18, and
CP-91. Both parts close obligations of that capability that the product does not meet yet. One is
the header's words at a loss, the other is when a loss starts to show. So they stay together
(`<CORE>/prompts/pm_right_size.md` § Right-size to one honest merge). The request's size line is
the PM's record, and nothing here reads it as a reason to split. Red when the change opens: none
of the committed cases. The cases this change adds start red. The committed tests it names as
possibly changing (Locked Answers, Gap 5) change only in their setup, in this same change, so it
ends green.

**Terms used below.** *The server is lost*, and *lost*, are as CP-91 defines them. The server of
the open project is lost when its process exits or closes its output, when it answers with an
error the transport cannot recover from, or when a reading gets no answer within the design's
deadline. *A loss* is the time from the moment the open project first counts as lost until the
first usable answer that ends it, as today. *The listing in force* at a moment is the journey
server's last answer, while it could be reached, to which tools it offers, as CP-574 uses
"listing". No listing is taken while the server is lost. *An opening* is the reading of
`read_journey` that opens a project the owner names or chooses, the same project included (CP-69;
UXD UX-F5). *The open project's core* is the KensaiApp core ka-desk found for the open project's
instance. Every `CP-<n>` this spec cites and does not define is a rule of a sealed ka-desk change
spec, filed under the project's `journey/tobiishi/trail/`. The series is the project's, and no
number is reused. The product's location is `project.md` `Product path:`, and the paths below are
relative to it.

---

## Rules

### The header and the title keep the words they showed when the server was lost

- **CP-612:** Throughout a loss, the header's state words are the words it read just before the
  loss began, whichever they were, with "Old" beside them (FDR R-102; SRS FR-32 and AC-21; UXD
  UX-S2 and UX-I17: "If the server then stops, the header keeps that word marked old, as for every
  word"; the owner's ruling of 2026-12-24). A loss never turns the header's words into other words.
  Today the header reads one of two words while the server can be reached (*Verified Claims*), so
  at a loss it reads:
  - **"Walk running"** where, just before the loss, the listing in force named `read_walk_states`
    and its held answer read at least one walk as running;
  - **"State cannot be shown yet"** where, just before the loss, the listing in force did not name
    `read_walk_states`, because it was withdrawn or was never listed since the project opened; it
    was named and had not answered; or its held answer read no walk as running.

  An answer of `read_walk_states` held from before a withdrawal is never drawn again in the header
  by the loss alone (Locked Answers, Gap 1).
- **CP-613:** Throughout a loss, the window's title names the project and the words of CP-612 with
  the old mark, in today's two forms: "{project name} — Walk running · Old" and "{project name} —
  State cannot be shown yet · Old" (UXD UX-I18: "Its state takes the header's words in every case
  UX-I17 names"; CP-90).
- **CP-614:** The words of CP-612 and CP-613 stay the same for the whole loss. Nothing ka-desk is
  given during the loss changes them: no listing is taken, and an answer that cannot be used does
  not end the loss. When the server answers again, the header and the title follow the readings
  and the listing as today. A later loss starts again from the words the header reads just before
  that loss.
- **CP-615:** Throughout a loss the header and the title never read "Resting" or "Not read yet"
  (FDR R-102: "It must not fall back to "Not read yet""; FDR R-104; the request). Their words come
  only from the listing and the answers ka-desk held when the loss began. They never come from a reading the
  listing in force did not name then (FDR R-21, R-111).

### A loss found during an opening shows at once

- **CP-616:** When an opening's `read_journey` meets the server lost, and a project is open whose
  core is the core that opening reads, the open project counts as lost in that same step. This
  covers an opening of the same project and an opening of another project. The first view drawn
  after the step shows everything CP-91 lists for a loss, with no tick of the follow loop between:
  - the lost line under the header, naming the open project's instance and when the screen was
    last read;
  - every held reading marked "Old" with the time it was read, and every part that never had a
    reading saying the journey server cannot be reached;
  - the header and the title as CP-612 and CP-613 say.

  The lost line's appearance is announced to assistive technology as it is for any loss (UXD
  UX-A9; CP-91). That loss ends the same way a loss found by the follow loop ends: at the first
  usable answer, with "Reading again" shown (Locked Answers, Gap 3).
- **CP-617:** The open project counts as lost by CP-616 wherever its core is the core the opening
  reads, including where the opening names a project of another instance that reads the same core.
  An opening whose reading is lost on any other core leaves the open project as it is: that loss
  gives it no "Old" mark, no lost line and no change of header or title words (NFDR QC-33: it keeps
  the last reading "of each instance on that core" and "Instances on another core are not touched")
  (Locked Answers, Gap 2).
- **CP-629:** An opening's lost answer is *late* where, after that opening's `read_journey` was
  asked and before its answer was applied, ka-desk took a usable answer from the same core: a
  listing of its tools, or a reading that answered. A late lost answer does not make the open
  project count as lost: CP-616 does not apply to it. The open project keeps the view it has, with
  no "Old" mark, no lost line and no change of header or title words drawn because of that answer,
  and its next reading decides what it shows, as today (FDR R-123: "A late server reply must never
  replace a different project's display"; SDD § 3: "late responses cannot repaint a different
  project"). The opening itself still behaves as CP-618 says (Locked Answers, Gap 7).
- **CP-630:** No view drawn under CP-612 to CP-617 or CP-629 moves keyboard focus, clears a field or
  scrolls the screen (UXD UX-I11: "A new reading never moves keyboard focus, never clears an answer
  field, and never scrolls the screen"; the request: "no focus moved"). This covers the view
  CP-616 draws in the step that ends an opening, while the project list may be open with focus in
  the "Project name" field. The one movement is today's: where "Open the project" holds focus when
  it is withdrawn, focus goes to the "Project name" field of its row, and never to the page
  (UX-I11's exception; UX-I22) (Locked Answers, Gap 8).
- **CP-618:** The opening itself behaves as today when its reading meets the server lost:
  - it opens nothing;
  - the "Project name" field keeps the typed name;
  - "Open the project" is withdrawn with today's words, "ka-desk can't reach KensaiApp's journey
    server, the program it reads this instance's journeys from. You can open a project once it
    answers.";
  - the failure is logged as today, with the same lines and no new one (NFDR QC-36);
  - ka-desk tries the server again as it does today.

### What stays as it is

- **CP-619:** This change alters none of the following. The committed tests named for each in
  *Verified Claims* pass with every assertion unchanged. The tests Locked Answers Gap 5 names may
  change only in their setup, as Gap 5 says.
  - **Every part while lost.** *Running now*, *Where the project stands* and *What was walked* keep
    their held readings while lost, marked "Old" with the time read (CP-91; CP-114 for the two
    journey parts). This holds even where *Running now* then reads a walk as running beside a
    header reading "State cannot be shown yet", as the owner's ruling allows.
  - **The header's marks.** No header mark is drawn while lost (CP-509, CP-595). A mark still
    standing is drawn again with its age when the server answers again. A withdrawal of
    `read_walk_states` made while the server was lost is marked once it answers again (CP-592).
    The standing marks keep their keys and their independent ages.
  - **The header while the server can be reached.** Its words read as FDR R-26 and R-104 set them,
    as today.
  - **The scene.** It draws as today.
  - **No move, no answer, no journey file.** Nothing on the screen asks for a move or sends an
    answer, and ka-desk writes no file inside a journey folder (FDR R-49; SDD § 6 S-1).

### Where the rules live

- **CP-620:** The view the core sends gives the header's words, its "Old" mark, the window's title
  and the lost line, and the page draws them as given. The page works none of CP-612 to CP-617 or
  CP-629 out for itself (NFDR QC-2; ADR-0004).

### Checks the records require of this change

- **CP-621:** Unit tests under `cargo test -p ka-desk-core` cover CP-612 to CP-618 and CP-629 over
  the core's fake ports. They are NFDR § 9, layer 1, "every rule of the screen — … header words … the
  old-reading state", and QC-33's layer-1 "domain's tests of the old-reading state"; ADR-0004 says
  "The FDR's rules are tested in the core". They include these cases, and each of the first four is
  red at the base:
  - **Withdrawn, then lost (CP-612, CP-613).** A walk is held as running, `read_walk_states` is
    withdrawn, then the server is lost. The header reads "State cannot be shown yet" with "Old",
    and the title reads "tracker18 — State cannot be shown yet · Old".
  - **Lost during an opening, same core (CP-616).** A project is open, and an opening of a project
    on the same core has its `read_journey` lost. In the view drawn right after that step, with no
    tick, the open project carries the "Old" mark and the lost line.
  - **Same core, another instance (CP-617).** The same holds where the opening names a project of
    another instance that reads the same core.
  - **Lost during an opening of the same project (CP-616).** The open project, opened again by
    name, has its opening's `read_journey` lost. The view right after carries "Old" and the lost
    line, and the open project stays open.
  - **Still listed at the loss (CP-612).** With `read_walk_states` still listed at the loss and a
    walk held as running, the header reads "Walk running" with "Old", and the title reads
    "tracker18 — Walk running · Old".
  - **Listed with no answer, or no walk running (CP-612).** Each gives "State cannot be shown yet"
    with "Old".
  - **The whole loss, and after it (CP-614).** The words stay through more than one tick of the
    loss. When the server answers again, the header follows the readings as today. A second loss
    after a withdrawal made while connected gives "State cannot be shown yet" with "Old".
  - **Another core (CP-617).** An opening lost on another core leaves the open project with no "Old"
    and no lost line.
  - **The opening (CP-618).** It opens nothing, withdraws "Open the project" with today's words and
    logs its failure as today.
  - **A late lost answer (CP-629).** A project is open, an opening of a project on the same core is
    asked, and before its lost answer is applied the core answers a listing or a reading. Right
    after the lost answer is applied, the open project carries no "Old" mark and no lost line.
- **CP-622:** A Behave scenario through the test build covers CP-612 and CP-613 as the owner sees
  them. A walk is read as running and `read_walk_states` is withdrawn, so the header reads "State
  cannot be shown yet". Then the scripted journey server's process exits and cannot be started
  again. The header then reads "State cannot be shown yet", marked "old" in words. The window's
  title reads exactly "tracker18 — State cannot be shown yet · Old". The screen nowhere shows
  "Walk running" in the header or the title, "Resting" or "Not read yet". The request asks for
  this, and it is NFDR § 9, layer 7, "the FDR's rules as Behave scenarios", reached as `Behave way
  in:` browser and run by QC-45's layer-7 row.
- **CP-623:** The layer-6 checks pass:
  - `cargo test -p ka-desk-core --test architecture` and `cargo test -p ka-desk-app --test
    architecture`, holding QC-5's one-way edge from `ports` to `domain`, and QC-47's crawk run and
    public-item list for each Rust unit;
  - `pnpm --dir web exec vitest run tests/architecture`, holding QC-4, QC-8 to QC-10, QC-18, QC-47
    and QC-48;
  - `cargo clippy --workspace --all-targets -- -D warnings`, so the core still reaches no clock
    (QC-11).
- **CP-624:** No field this change adds holds personal data. What the open project keeps for
  CP-612 is the header's fixed words or what decides them. NFDR QC-31 is reviewed here and
  re-reviewed at `development-design`. The settings file gains no field, and nothing this change
  adds is kept between launches (FDR R-13; NFDR QC-29).
- **CP-625:** The reviews the NFDR names for a change of this shape are held at
  `development-design`:
  - QC-2, where the change touches `web/src/view/`: the surface derives no journey state, CP-620
    included;
  - QC-24: any crate added to a `Cargo.toml`, or package added to `web/package.json`, is named with
    its reason;
  - QC-25: any point where data enters ka-desk that the change adds is reviewed against its set.

  The change's `development-security` step runs the secrets scan over the change's diff (NFDR
  QC-22, whose § 10 row gates that scan at `development-security`) and screens the dependencies as
  QC-23 states.
- **CP-626:** The committed timing tests at both sizes that NFDR QC-32 names pass with every
  assertion unchanged. They are `a_change_on_disk_shows_within_two_seconds_at_trackers_size` and
  `a_change_on_disk_shows_within_two_seconds_with_seventy_nine_trail_stations_and_twenty_eight_unpicked_seeds_on_its_disk`,
  in `web/tests/e2e/project.spec.ts`.
- **CP-627:** These all pass:
  - the project card's `Test command:`, whole, in the macOS guest, as the close runs it (NFDR QC-49);
    this includes `cargo test -p ka-desk-app`, the layer-2 adapter tests QC-33 names;
  - each command of SDD § 6 S-1's machine bar that runs from the product's location;
  - `behave .behave`, run from the product's location (NFDR § 9, layer 7; QC-45's layer-7 row),
    including CP-622's scenario and every scenario QA's step adds for this change.

### The code-quality measurement

- **CP-628:** No production file this change adds or alters fails the product's code-quality
  measurement, `python3 tools/code_quality.pyz --config code-quality.json --output
  artifacts/code-quality`, run from the product's location. The product's `code-quality.json` sets
  `"size_budget": "fail"`. So a production file over its language's size budget, or one whose size
  was not measured, fails the measurement (`docs/code-quality.md`, *Choose whether a file over its
  size budget fails*). Test files have no budget there (Locked Answers, Gap 4).

---

## Examples

| Scenario | Expected behavior |
|---|---|
| CP-612, CP-613 — a walk runs; the server stops listing `read_walk_states`, so the header reads "State cannot be shown yet"; then the server's process exits | The header reads "State cannot be shown yet" with "Old"; the title is "tracker18 — State cannot be shown yet · Old"; the lost line shows. |
| CP-612, CP-613 — a walk runs and `read_walk_states` is still listed; the server's process exits | The header reads "Walk running" with "Old"; the title is "tracker18 — Walk running · Old". |
| CP-612 — `read_walk_states` is listed and has not answered yet; the server is lost | The header reads "State cannot be shown yet" with "Old". |
| CP-612 — the held answer reads no walk as running; the server is lost | The header reads "State cannot be shown yet" with "Old". |
| CP-612 — the project opened while `read_walk_states` was not listed; the server is lost | The header reads "State cannot be shown yet" with "Old". |
| CP-614 — the header reads "State cannot be shown yet" with "Old" after a withdrawal and a loss; three ticks pass with the server still lost | The words and the title stay the same. |
| CP-614 — the server answers again, with `read_walk_states` listed and its answer reading the walk as running | "Reading again" shows; the header reads "Walk running" with no "Old", as today. |
| CP-614 — after recovery the server lists `read_walk_states` and the walk runs; it is withdrawn again, then the server is lost again | The header reads "State cannot be shown yet" with "Old". |
| CP-615 — any loss | The header and the title read neither "Resting" nor "Not read yet". |
| CP-616 — tracker18 of "host" is open; the owner names ledger of "host"; its `read_journey` meets the server's process exited | Right after, with no tick, tracker18's view shows the lost line naming "host" and "Old" on every held reading; ledger does not open. |
| CP-616 — tracker18 is open; the owner names tracker18 again; the opening's `read_journey` is lost | Right after, the view shows the lost line and "Old"; tracker18 stays open. |
| CP-616 — after CP-616's loss, the next tick's reading answers | "Reading again" shows, and the "Old" marks and the lost line go. |
| CP-617 — tracker18 of "host" is open; the owner names a project of satellite "sat", whose core is host's core; the reading is lost | tracker18 shows the lost line and "Old" right after. |
| CP-617 — tracker18 of "host" is open; the owner names a project of "other", whose core is another; that reading is lost | tracker18 shows no "Old" and no lost line; its header keeps its words. |
| CP-629 — tracker18 of "host" is open; the owner names ledger of "host"; while its `read_journey` is in flight, the next tick's listing from host's core answers; then the opening's answer comes back lost | tracker18 shows no "Old" and no lost line because of that answer; its header keeps its words; ledger does not open. |
| CP-630 — the project list is open with focus in the "Project name" field; an opening on the open project's core meets the server lost | The view CP-616 draws leaves focus in the field, keeps the typed name and scrolls nothing. |
| CP-630 — focus is on "Open the project" when the loss withdraws it | Focus goes to the "Project name" field of its row, as today, and never to the page. |
| CP-618 — an opening's reading is lost | Nothing opens; the "Project name" field keeps the name; "Open the project" is withdrawn with today's words; the failure is logged as today. |
| CP-619 — a walk runs; `read_walk_states` is withdrawn; the server is lost | *Running now* shows the held walk marked "Old" while the header reads "State cannot be shown yet" with "Old". |
| CP-619 — a withdrawal mark stands on the header; the server is lost | No header mark is drawn while lost; the header reads "State cannot be shown yet" with "Old"; after the server answers again the mark is drawn again with its age. |
| CP-620 — the page is handed a view whose header reads "State cannot be shown yet" with "Old" | It draws those words and that mark as given. |
| CP-621 — `cargo test -p ka-desk-core` | Each case CP-621 lists is asserted and passes. |
| CP-622 — `behave .behave` | The scenario passes through the test build. |
| CP-623 — a new module of the core imports an adapter | The layer-6 test fails. |
| CP-624 — the design keeps the header's words at the loss on the open project | The field holds no personal data and is not saved. |
| CP-625 — the design adds no package and no entry point | Its review says so against QC-24 and QC-25; the security step runs the secrets scan over the diff. |
| CP-626 — the timing tests at both sizes | Both pass unchanged. |
| CP-627 — the close | The card's `Test command:` exits 0 in the macOS guest, and `behave .behave` passes. |
| CP-628 — a production file the change alters ends over its size budget | The measurement exits nonzero and lists it. |

---

## Verified Claims

No rule renders a language-level fact, so this spec has no rendering rows. Every row below was run
or read in the product worktree at the base commit, 4cba1aad.

| Claim | Verified by | What came back |
|---|---|---|
| Today a loss draws the held walk-states answer in the header whether or not `read_walk_states` was listed just before (what CP-612 changes) | Read `crates/ka-desk-core/src/domain/project_screen.rs` lines 43–46 | `let walks_shown = offers.walk_states \|\| lost;` then `let running = walks_shown && walk_is_running(project);` — 4cba1aad |
| A withdrawal keeps the held walk-states answer, and while lost a held value is drawn (why the loss redraws it) | Read `crates/ka-desk-core/src/domain/project.rs` lines 164–180 (`see_offers`, which touches only the journey's flags) and `domain/reading_view.rs` lines 21–36 | Nothing clears `walk_states` on a withdrawal; `status` returns the held value whenever `lost` — 4cba1aad |
| Today an opening's lost reading marks only the connection, and the open project is marked lost only by the follow loop (what CP-616 changes) | Read `crates/ka-desk-core/src/domain/desk/opening.rs` lines 197–200 and 258–262, `domain/desk/following.rs` lines 105–116, `domain/project.rs` lines 276–283 | `Answer::Lost` → `end_opening`, then `session.connections.lose(…)` alone; `project.lose(now)` is called from `ask_offers` on `Offered::Unreachable` — 4cba1aad |
| The open project is found by its instance's core, so two instances on one core share a loss (CP-617) | Read `crates/ka-desk-core/src/domain/desk/following.rs` lines 237–247 | `listed.entry.folder == project.instance && listed.found_core.as_deref() == Some(core)` — 4cba1aad |
| CP-612's "Walk running" case, CP-619's parts while lost, CP-618's opening, CP-617's other core and CP-614's recovery, as today | `cargo test -p ka-desk-core --lib -- a_lost_server_keeps_the_state_it_last_read_marked_old a_lost_server_with_held_answers_still_names_its_groups a_lost_server_marks_the_header_and_the_title_old_with_no_walks_reading_held a_lost_opening_answer_opens_nothing_and_shows_the_unreachable_line an_offers_answer_from_another_core_leaves_the_open_project_untouched a_server_that_cannot_be_asked_marks_the_open_project_lost_and_the_next_answer_recovers_it while_lost_nothing_is_marked_and_the_ledger_does_not_move a_lost_server_names_the_instance_and_the_last_read_time` | 8 passed — 4cba1aad |
| CP-619, the header's marks through a loss, and CP-612's case of a project opened again with no walks answer; CP-614's recovery | `uv run --locked behave` from `.behave/`, test build, the scenarios "A walks reading withdrawn while the server was lost is marked in the header once the server answers again", "The withdrawal mark's age moves on without moving it, and the mark stays through the same project opened again and a lost server, and goes on a project switch" and "A lost server leaves every part marked old, the window usable, and the reading comes back on its own" | 3 scenarios passed, 75 steps — 4cba1aad |
| The lost line is drawn in a live region, so its appearance is announced (CP-616) | Read `web/src/view/project-view.ts` lines 186 and 202 | "the lost line and "Reading again" inside a live region"; `createStatusMessage(doc, "lost")` — 4cba1aad |
| The words CP-613, CP-616 and CP-618 quote | Read `crates/ka-desk-core/src/domain/words.rs` lines 183, 293–307 | The four title forms, "Walk running", "State cannot be shown yet", "Old", the lost line and the withdrawn line as quoted — 4cba1aad |
| CP-619, the header while the server can be reached, and the scene, as today | `cargo test -p ka-desk-core --lib -- project_screen::tests::state_and_parts` and `-- domain::scene::tests` | 25 passed and 16 passed — 4cba1aad |
| CP-626, the timing tests | `pnpm exec playwright test tests/e2e/project.spec.ts -g "two_seconds"`, from `web/`, test build, Chromium | 2 passed — 4cba1aad |
| CP-628, the size budget fails the measurement | Read `code-quality.json` line 70 | `"size_budget": "fail"` — 4cba1aad |
| CP-612, the header reads only two state words today, so no other word can stand before a loss | Read `crates/ka-desk-core/src/domain/project_screen.rs` lines 77–83 and `domain/words.rs` lines 293–294; searched `crates/ka-desk-core/src/` for "No journey yet" and "waiting on you" | `state_words` returns "Walk running" or "State cannot be shown yet" and nothing else; neither of the other two is in the core's source — 4cba1aad |
| CP-629, an opening's lost answer can land after a usable answer from the same core | Read `crates/ka-desk-core/src/domain/desk/opening.rs` lines 3 and 94–99, `domain/connections.rs` lines 85–100 and `ports/readings.rs` lines 80–86 | The opening reads "with the session lock released"; `lose` marks the core unreachable whatever it held before; a lost answer carries no generation — 4cba1aad |
| CP-630, a newer view moves no focus, and a withdrawn control that held focus hands it to its field, as today | `pnpm exec vitest run tests/ui/project-field.test.ts tests/ui/project-view.test.ts -t "a_newer_view_never_clears_the_text_or_moves_focus\|when_the_control_with_focus_is_withdrawn_focus_goes_to_the_field_and_never_to_the_page\|a_newer_view_moves_no_focus_and_a_focused_line_that_goes_hands_focus_to_its_replacement\|a_withdrawal_line_appearing_keeps_the_typed_text"`, from `web/` | 4 passed — c74c6e31, whose product tree is 4cba1aad's |
| CP-624, the QC-31 review at `development-specs` | Read `docs/nfdr.md` QC-31 (lines 427–430) and the field CP-612 implies | The header's fixed words, or the listing and walk case that decide them; none is about a person |

---

## Out of Scope

- **Making *Running now* agree with the header while lost.** The owner's ruling covers the header
  and the title only, and *Running now* keeps CP-91 (CP-619).
- **New words.** The request adds none, and every word this change shows is on the screen today.
- **The header words the product does not show today.** FDR R-26 names "No journey yet" and "<n>
  waiting on you", and the header reads neither today (`crates/ka-desk-core/src/domain/project_screen.rs`
  lines 77–83). This change builds neither. CP-612 keeps whatever words the header read, so it
  binds them at a loss once a later change builds them.
- **A header mark, a movement or an announcement for the header's words at a loss.** No header mark
  is drawn while lost (CP-509), and the loss itself is announced as today.
- **The scene.** Nothing in the request touches it.
- **The station's other work.** This covers each item the request names: item 8's narrow and 200%
  reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise
  rules, QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule
  tests, the owner's panel remarks and the real-Mac sign-off. This change adds no adapter and no
  failure the core meets, so QC-36 asks no new line of it (CP-618).
- **Move controls, answer fields, project lists worked out from folders, and any journey file
  written.** This change adds none.

---

## Locked Answers (the divergence record — self-review 2026-12-24)

- **Gap 1 — "The words at that moment" are the words the header read just before the loss (b).**
  The request names two cases: `read_walk_states` not offered at the loss, and offered. It gives
  "the held answer's words" for the second. CP-612 adds the case of a reading that is listed and
  has not answered. There the header read "State cannot be shown yet" just before the loss, so the
  loss keeps those words. It also states each case as the words the header showed, which is the
  request's own rule ("keep the words the header and the title showed when the server was lost").
- **Gap 2 — Part 2 is keyed to the core (b).** The request says "When the lost core is the open
  project's core" and "A loss of another instance's core leaves the open project as it is". An
  instance can read the same core as the open project's instance, as satellites of one host do.
  NFDR QC-33 marks old the reading "of each instance on that core" and leaves untouched only
  "Instances on another core". So CP-617 reads "another instance's core" as a core other than the
  open project's. A loss of the open project's own core counts whichever instance the opening
  names.
- **Gap 3 — The loss shown at once is the whole of CP-91's loss (b).** The request asks for the view
  "exactly as a loss found by the follow loop does (CP-91)". So CP-616 includes the lost line's
  announcement and the end of the loss at the first usable answer, with "Reading again". That end
  can now show where the server answers again at the next tick, where today no loss showed at all.
  The pick follows the request's words and is reversible.
- **Gap 4 — Checks the records require that the request does not name (e).** Each binds what this
  change alters, and a check a record requires folds in whatever the request leaves out:
  - NFDR § 9's layer-1 rule tests and QC-33's layer-1 tests, beyond the request's cases (CP-621);
  - the layer-6 checks, QC-4, QC-5, QC-8 to QC-11, QC-18, QC-47 and QC-48 (CP-623);
  - QC-31 (CP-624);
  - the reviews of QC-2, QC-24 and QC-25, and QC-22's and QC-23's screening at
    `development-security` (CP-625);
  - QC-32's timing tests (CP-626);
  - QC-49, S-1's machine bar and layer 7 (CP-627).

  The product's code-quality measurement is not an NFDR check. `docs/code-quality.md` makes a
  production file over its size budget fail it, and the product's setting is `"fail"`. So CP-628
  states it for the files this change adds or alters (b).
- **Gap 5 — Committed tests whose setup may change (f).** Three committed unit tests make a project
  lost without saying what the listing was at the loss. Two set `lost_since` directly; one calls
  `OpenProject::lose`. Where the design keeps the header's words, or what decides them, at the
  start of the loss, these tests change only in their setup, to give the listing the loss started
  from. Each keeps every assertion it makes today:
  - `a_lost_server_keeps_the_state_it_last_read_marked_old`
    (`crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` line 209): with
    `read_walk_states` listed at the loss, it keeps asserting "Walk running" with "Old";
  - `a_lost_server_with_held_answers_still_names_its_groups`
    (`crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` line 422): with
    `read_walk_states` listed at the loss, it keeps asserting the answered groups and that the
    state words come from an answer;
  - `a_lost_server_marks_the_header_and_the_title_old_with_no_walks_reading_held` (the same file,
    line 122): it keeps asserting "State cannot be shown yet" with "Old", and the title, for each
    listing it tries.

  The other callers of `OpenProject::lose` in the tests change in the same way where the design
  changes its signature. No other committed test or scenario asserts the header going back to
  "Walk running" after a withdrawal and a loss. The Behave scenarios that read "Walk running",
  marked "old", after a loss all lose the server with `read_walk_states` still listed, so they keep
  passing unchanged. Whether any of these tests changes is the design's.
- **Gap 6 — *Running now*'s rule while lost is CP-91 (b).** The request cites "CP-114 of
  `2026-12-09_keep-the-project-view-truthful`, CP-91" for *Running now*. CP-114 covers *Where the
  project stands* and *What was walked*, and CP-91 covers every part. So CP-619 cites CP-91 for
  *Running now* and CP-114 for the two journey parts. What the request keeps is the same.
- **Gap 7 — A late lost answer marks nothing (b).** The request asks that the open project be
  marked lost when the lost core is its core, and is silent on an opening whose lost answer comes
  back after that core has already answered again. CP-616 makes an opening's answer change the
  open project's view, which can be a different project's, so FDR R-123 and SDD § 3 bind it: a late
  reply never replaces a different project's display. CP-629 picks the safe reading. A loss the
  core has since recovered from is not shown, and the open project's own next reading still shows
  any loss that stands. The pick is reversible.
- **Gap 8 — The view drawn at an opening's loss moves no focus (b).** The request lists "no focus
  moved" among what must not be weakened, and UX-I11 binds every new reading. CP-616 draws a view
  at a moment the base drew none, so CP-630 states the rule for it, with UX-I11's one exception as
  today.

## Review fold

1. A reading's change, and the new loss shown during an opening, move no focus — fixed: CP-630 added; Examples, Verified Claims, Locked Answers Gap 8
2. A loss that arrives after a later usable answer on the same core — fixed: CP-629 added; CP-620 and CP-621 widened to it; Examples, Verified Claims, Locked Answers Gap 7
3. The loss rewrites header words other than the walk-states words to "State cannot be shown yet" — fixed: CP-612 keeps whichever words the header read, CP-615 bars only "Resting" and "Not read yet"; Verified Claims, Out of Scope
