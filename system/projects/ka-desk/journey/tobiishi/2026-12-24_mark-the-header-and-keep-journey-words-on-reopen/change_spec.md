# Change Spec — Mark the header when the walks reading goes or comes back, and keep the journey reading's lines through the same project opened again

**Date:** 2026-12-24
**Category:** feature
**Behaviour:** changing
**Request:** the **Request** of this folder's `change_request.md`, quoted whole:

> Close the two parts of UXD UX-I8 ("every change is a movement and a word") that the last unit handed on, so no change of state on the project view is a silent redraw and no word ends before its item changes again or the owner switches project.
>
> 1. **The header's state change when `read_walk_states` goes or comes back.** Today the header and window title switch between "Walk running" and "State cannot be shown yet" with no mark when the server stops giving `read_walk_states` or gives it again, because the header is marked only from one answer to the next (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs` lines 185–188, `record_header` at line 268). That switch must carry a word with its age beside the header, as the header's answer-to-answer change already does, and with motion on a movement; with pause or macOS reduced motion on, the word and no movement (FDR R-57, R-61). The word says the state cannot be shown or is shown again; it never claims the walk itself started or stopped, because the server did not say so.
> 2. **The journey reading's lines through the same project opened again.** Today "No longer given" and "shown again" for `read_journey` end when the owner opens the same project again, because every opening makes a new open project (`products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs` line 225) and only the two newer readings' changes are carried across (`reading_changes_at_opening`, same file, lines 236–248). The journey reading's change must be kept through an opening of the same project in the same instance, with its age unchanged, exactly as `read_change_step` and `read_walk_states` already are, and must end when another project opens.
>
> What must not be weakened: the standing mark keys and their independent ages (the 2026-12-14 refine note on the station) stay as they are; nothing on the screen asks for a move or sends an answer, and the app writes no journey file; what the server does not give is never shown as empty or as a guess; the change appears within 2 seconds with no reload and no focus moved. The words are the content seat's, against `products/ka-desk/docs/CONTENT.md`.
>
> Out of this change, and still the station's own: item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules, QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule tests, the owner's panel remarks and the real-Mac sign-off.

**Language resolution:** Rust — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`. No rule below renders a language-level fact, so no packet line decides a rule.

**Review folded:** bbeb019edf12ee91

---

## Change Summary

When the journey server stops listing `read_walk_states`, the header now carries a mark beside its
state words saying that this reading is no longer given, with its age. When the reading comes back
and the header's words are drawn from its answer again, a second mark says it is given again. Each
mark rises once while motion runs and stands still with its words while motion is stopped. The
journey reading's "no longer given" and "shown again" lines now stay through the same project opened
again, with their age still counted as before, and end when the owner switches project. When
`read_walk_states`, not listed when the project opened, is later listed and its first answer
changes the header's words, the header carries the "Updated" mark it carries for any change of its
words. This replaces two exclusions in sealed rules. CP-502 says a reading becoming not offered or offered
again is not a change of state for the header, and CP-581 says the header carries no mark for
either. Both now give way to CP-592 to CP-595 for `read_walk_states`. CP-439's lines now end only
as CP-596 says.

**Sizing decision:** this is one capability. The project view now says, in words that stay, when a
reading goes and comes back, in the two places UXD UX-I8 still leaves silent or short-lived on S-1's
project view (FDR R-57, R-61; `products/ka-desk/docs/SDD.md` § 6 S-1). The header's mark and the
journey lines' lifetime are both parts of that capability, so they stay together. The waiting part, the scene and the station's other
work are other responsibilities and stay out (`<CORE>/prompts/pm_right_size.md` § Right-size to one
honest merge). The request estimates 15–25 files. That is not clearly bigger than the sealed change
it continues, so the change stays whole. Red when the change opens: none of the committed cases. The
cases this change adds start red. The committed cases it names as changing (Locked Answers, Gap 10)
change in this same change, so it ends green.

**Terms used below.** *A listing* is the journey server's answer, while it can be reached, to which
tools it offers. *Withdrawn* and *comes back*, said of `read_walk_states`, are as CP-574 defines them
for that reading. Withdrawn means a listing ka-desk takes while the project is open does not name
the reading, and the listing before did. Comes back means a later listing names it again while its
withdrawal still stands. *Drawn from a `read_walk_states` answer*, said of the header's state words,
is as CP-502 (b) uses it. It means the words "Walk running" or "State cannot be shown yet" come from
that reading's answer, and not from the reading being not offered or unreachable. *A header mark* is
the word and age that stand beside the header's state words, as CP-505's mark stands today.
*CP-439's lines* are the journey reading's lines in *Where the project stands* and *Walked so far*,
in the words CP-511 left them: "No longer given by KensaiApp's journey server · {age}" in both parts,
"Station and seed details shown again · {age}" and "Stations walked so far shown again · {age}".
*Motion runs* and *motion is stopped* are as CP-483 to CP-486 define them. Motion is stopped while the
"Pause motion" control or macOS's reduced-motion setting is on (FDR R-59, R-60; UXD UX-I16), and runs
otherwise. *The same project opened again* means the owner opens, by choosing it or by naming it in
the "Project name" field, the project of the same instance that the project view last showed. *The
owner switches project* means the project view opens on any other project, one of another name or
one of the same name in another instance (UXD UX-I8). Every `CP-<n>` this spec cites and does not
define is a rule of a sealed ka-desk change spec, filed under the project's `journey/tobiishi/trail/`.
The series is the project's, and no number is reused. The product's location is `project.md`
`Product path:`, and the paths below are relative to it.

---

## Rules

### The header says when the walks reading goes or comes back

- **CP-592:** The header carries a mark for each withdrawal of `read_walk_states` and each return
  of it:
  - **Withdrawal mark.** In the first view after a listing in which `read_walk_states` is withdrawn,
    the header carries the withdrawal mark beside its state words, whatever those words read.
  - **Return mark.** Once a listing has shown `read_walk_states` coming back, the header carries the
    return mark in the first view whose state words are drawn from a `read_walk_states` answer,
    whatever those words read. Until that view, the withdrawal mark stands.
  - **First listed after the opening.** A reading that was not listed when the project opened, with
    no withdrawal of its own standing, gives no mark of CP-592 when it is later listed and answers.
    It was never given, so it is neither no longer given nor given again (as CP-574 draws no line for
    it). The header's state is still marked when its words change. In the first view whose state
    words are drawn from that reading's answer, the header carries CP-505's mark, "Updated · just
    now", where those words differ from the words the header showed in the view before. Where they
    read the same, it carries no new mark (`docs/CONTENT.md` § *Item updates*: "An unchanged reading
    must not be described as a fresh update"). The project's first reading, after "Not read yet",
    gives no mark (the same section: "A first reading establishes a baseline") (Locked Answers,
    Gap 12).
  - **No mark for a loss.** A loss of the server is neither a withdrawal nor a return. No listing is
    taken while the server is lost, and the first listing after it answers again is compared with the
    last listing before the loss (CP-574).
  - **Whatever the words.** A withdrawal gives its mark even where the header read "State cannot be
    shown yet" before it. A return gives its mark even where the header still reads "State cannot be
    shown yet" after it (Locked Answers, Gap 1, Gap 2).
- **CP-593:** The header carries at most one mark. A withdrawal mark or a return mark replaces
  whatever header mark stands, CP-505's included, and is itself replaced by the next header mark,
  of CP-505 or of CP-592. In the view that gives the return mark, no mark of CP-505 is given, even
  where the words differ from those last drawn from an answer before the withdrawal. The next CP-505
  comparison is made against the words drawn in that view. A CP-505 mark that stood before the
  withdrawal does not come back. Each withdrawal and each return gives a mark that is new in that
  view, reading "just now" (Locked Answers, Gap 3).
- **CP-594:** A mark of CP-592 stands beside the header's state words, where CP-505's mark stands
  today. Where both are drawn, it stands with the header's "Old" mark, and neither covers the other.
  It is its words, then ` · `, then the age. The age counts from the view that first showed that
  withdrawal or return, and moves on with later views. It reads as every age on the project view
  reads: "just now" below one minute, then "{n} min ago", "{n} hr ago", "1 day ago" and
  "{n} days ago", in completed whole units and never rounded up (`docs/CONTENT.md` § *Grammar and
  mechanics*; CP-507). A change in the age words alone gives no new mark and moves nothing (UXD
  UX-I8: "A clock that counts … updates without moving"). The window title carries no mark and keeps
  exactly the words it carries today (CP-505; UXD UX-I18).
- **CP-595:** A mark of CP-592 stays, with its age moving on, until CP-593 replaces it or the owner
  switches project. These keep it, and draw it again with its age still counted from the view that
  first showed it:
  - the same project opened again;
  - the project view giving way to another screen and then coming back to the same project.

  ka-desk starts with no such mark, because none is kept between launches (CP-508). While the
  journey server is lost, the mark is not drawn, as no header mark is drawn then (CP-509), and the
  header keeps its words marked old (FDR R-102). When the server answers again, a mark still standing
  is drawn again with its age (Locked Answers, Gap 6).

### The journey reading's lines through the same project opened again

- **CP-596:** CP-439's lines stay through the same project opened again, and through the project
  view giving way to another screen and then coming back to the same project. Each is drawn again in
  the same part, in the same place, in the same words and under the same key as before. Its age is
  still counted from the same moment as before the opening, and is not restarted. A line still ends
  when the same part's next withdrawal or return replaces it, as today, and when the owner switches
  project: neither the other project's view nor a later opening of the first project shows it.
  ka-desk starts with none, because none is kept between launches. While the journey server is lost,
  CP-439's lines are not drawn, as today (`crates/ka-desk-core/src/domain/project_screen/changed.rs`
  lines 20–22). When it answers again, a line still standing is drawn again with its age.
- **CP-597:** The return lines are drawn, as today, in the first view that shows a `read_journey`
  answer given after the journey server named the reading again (CP-439). An opening reads the
  journey only while the server names `read_journey`. So the same project can be opened again while
  a withdrawal line stands only once the server has named the reading again. Then:
  - **While the opening's first reading is in flight.** In each view of the project drawn before the
    opening's answer, each part says the journey is being read, as for every opening (UXD UX-S1).
    The kept withdrawal line stands beside those words in each of its two parts, in its words, under
    its key, with its age still counted from before the opening. These are the views in which a
    withdrawal line kept through an opening is seen.
  - **At the opening's answer.** In the view that shows the opening's answer, the two return lines
    take the withdrawal line's place. Their age starts there, at "just now".

  Where a return already replaced the withdrawal line before the opening, the return lines are the
  lines kept, under CP-596 (Locked Answers, Gap 7).

### The words

- **CP-598:** The words of the withdrawal mark and of the return mark come from the change's
  `change_text.md`, written to `docs/CONTENT.md` and the writing bar. Each mark is its words, then
  ` · `, then the age, with no final period. The words obey these rules:
  - The withdrawal mark says that which walks are running, the reading the header's state is drawn
    from, is no longer given by KensaiApp's journey server.
  - The return mark says that it is given again. It holds no whole word "state", in any case,
    because the header's words beside it may still read "State cannot be shown yet" (FDR R-104).
  - Neither mark holds any of the whole words "started", "stopped", "ended", "finished", "done",
    "new", "updated" or "changed", in any case. So neither claims that a walk started or stopped,
    and neither reads as CP-505's mark ("Updated · {age}").
  - Neither names a particular walk, change, step, run, station, seed or file, that is, no name the
    journey gives one. The plain word "walks" may stand, as the first bullet needs it.
  - The words before ` · ` say that the age is when ka-desk first showed the withdrawal or return,
    never when the server stopped or started offering the reading. Either mark may first be shown on
    the first listing after a lost server, when it may be older than its age says (`docs/CONTENT.md`
    § *Grammar and mechanics*, the line on an item-update mark's age; § *Item updates*: "Recovery
    may reveal an older event for the first time: never say that event happened just now").
  - The withdrawal mark's words and the return mark's words differ.

  CP-439's words do not change. The words themselves are the content seat's (Locked Answers, Gap 4,
  Gap 5).

### Motion, focus and reading

- **CP-599:** While motion runs, each mark of CP-592 that a view first gives rises once as the
  DESIGN row for *Live state change* sets (the table under `docs/DESIGN.md` § Components, *Motion*,
  240 ms), and then stands still:
  - Only the mark moves. The header's state words stay still.
  - Its words are on screen from the first frame it is drawn, fully opaque, and stay after the rise.
  - A later view that arrives during the rise neither cuts it short nor plays it again (DESIGN
    § Components, *Motion*: "A state change finishes within its duration even if later readings
    arrive").
  - A mark drawn again moves nothing: when only its age changed, after the same project opened
    again, after the project view came back from another screen, and after the server answered again.
    The same holds for a line of CP-439 drawn again under CP-596.

  While motion is stopped, a mark of CP-592 appears at once at its resting place with its words, and
  nothing moves or fades (FDR R-61; DESIGN § Components, *Motion*, the paragraph on paused or reduced
  motion; UXD UX-A7) (Locked Answers, Gap 8).
- **CP-600:** A mark of CP-592, or a line of CP-439 kept by CP-596, appearing, being drawn again,
  being replaced or leaving does none of these: it moves no keyboard focus, clears no field, drops
  the text the owner is typing, scrolls or reloads the page (UXD UX-I11; FDR R-124). Neither is
  announced to assistive technology, because UXD UX-A9's list of what is announced holds neither. Each
  carries its meaning in words, never in colour, motion or shape alone (FDR R-62). Its words hold a
  contrast of at least 4.5 to 1 against what is behind them, measured against the lightest and the
  darkest colour behind them at any moment, as CP-489 measures (FDR R-63; UXD UX-A2).

### What stays as it is

- **CP-601:** This change alters none of the following. The committed tests named for each in
  *Verified Claims* pass with every assertion unchanged, except the tests Locked Answers Gap 10
  names. Those change only as Gap 10 says, and keep every assertion Gap 10 lists for them.
  - **Running now's lines for the two newer readings.** CP-574 to CP-580 hold as they stand: when
    each line is drawn, its words, its place, its key, its age, its lifetime and its motion.
  - **The header's answer-to-answer mark.** Outside what CP-592 and CP-593 change, a change of the header's
    state words between two views that both draw them from a `read_walk_states` answer gives a
    CP-505 mark, as today.
  - **The marks in the parts.** The standing marks keep their keys and their independent ages. A
    withdrawal or return of any reading gives no mark of CP-503 or CP-504 and ends none.
  - **What the journey reading's lines say and where.** CP-439's lines are drawn when and where they
    are today, keyed as today, in the words CP-511 left them. Only their lifetime changes, as CP-596
    says.
  - **The other readings and the header.** The header carries no mark when `read_change_step` or
    `read_journey` is withdrawn or comes back. The header's state words read as today in every case
    (FDR R-26, R-102, R-104; CP-113).
  - **The window title.** It keeps its words and carries no mark.
  - **No mark across a switch.** Switching project still starts the other project with no mark and
    no line of CP-439, CP-504 or CP-575 (CP-508, CP-577).

### What the server does not give

- **CP-611:** Nothing this change adds shows what the journey server does not give as empty or as a
  guess (FDR R-21, R-111; UXD UX-I10; the request: "what the server does not give is never shown as
  empty or as a guess"):
  - **The header.** A mark of CP-592 stands beside the header's state words and never in their
    place. In every view that draws one, the header's words read as FDR R-26, R-102 and R-104 set
    them: while `read_walk_states` is not given they read "State cannot be shown yet", or "Not read
    yet" before the project's first reading, and never "Resting" and never a state taken from the
    mark. The return mark says only that the reading is given again (CP-598), and claims nothing the
    answer does not say.
  - **The parts.** A line of CP-439 kept by CP-596 stands in its part beside what the part says, and
    never in its place. A part the server does not give still says it cannot be shown yet, and a
    part whose first reading is in flight still says the journey is being read (UXD UX-S1). No kept
    line makes a part read as empty or stands for its contents.
  - **No value the server did not give.** Neither a mark of CP-592 nor a kept line of CP-439 holds a
    value from the reading it says is no longer given. Its age counts from the view in which ka-desk
    first showed it (CP-594, CP-596), and is never drawn from a time the server did not give
    (`docs/CONTENT.md` § *Grammar and mechanics*: "A missing time must never become `just now`")
    (Locked Answers, Gap 13).

### Where the rules live

- **CP-602:** The view the core sends gives every one of these, and the page draws them as given. It
  works none of them out by comparing views itself (NFDR QC-2; ADR-0004; SDD § 3, where the
  `project-view` row owns "header priority … and renderable view records" and the `view-renderer` row
  must not own "Guessing state"):
  - which header mark stands, with its words, its age and whether it is new in this view;
  - which of CP-439's lines stand after an opening, with their words and ages.

  The rise of CP-599 is started only through `web/src/motion/` (NFDR QC-13; SDD § 3, where the
  `motion-controller` row owns "state transitions"). The view starts no animation (SDD § 3, the
  `view-renderer` row).

### Checks the records require of this change

- **CP-603:** Unit tests under `cargo test -p ka-desk-core` cover the core's rules of CP-592 to
  CP-598 and CP-601 (NFDR § 9, layer 1: "every rule of the screen — … header words … the old-reading
  state"). They include these cases:
  - **Withdrawal (CP-592).** A withdrawal gives the header the withdrawal mark, both from "Walk
    running" and from "State cannot be shown yet".
  - **Return (CP-592).** A return gives the return mark in the first view whose words come from the
    answer, both when the words differ from before the withdrawal and when they read the same. A
    reading not listed at opening and then listed gives no mark of CP-592. Its first answer gives
    CP-505's mark where the header's words change, and no new mark where they read the same. The
    project's first reading gives none.
  - **Loss (CP-592, CP-595).** A withdrawal made while the server was lost gives its mark in the first
    view after the server answers again. A standing mark is not drawn while lost, and is drawn again
    with its age after.
  - **One mark (CP-593).** A standing CP-505 mark is replaced by the withdrawal mark and does not
    come back on the return. No CP-505 mark is given in the return's view. The next difference
    between two answers gives a CP-505 mark again.
  - **Lifetime (CP-594, CP-595).** The age moves on and gives no new mark. The mark stays through the
    same project opened again, and is gone after a switch.
  - **Journey lines (CP-596, CP-597).** A return line stays through the same project opened again,
    with the same key and the age still counted from before. A withdrawal line stays through the
    project view giving way to another screen and coming back. After the server names `read_journey`
    again and the same project is opened again, a view drawn while the opening's first reading is in
    flight shows the withdrawal line in both parts, with the same key and the age still counted from
    before, beside the words saying the journey is being read. The view showing the opening's answer
    shows the two return lines in its place, at "just now". Both are gone after a switch and after a
    later opening of the first project.
  - **What the server does not give (CP-611).** With a CP-592 mark standing, the same project opened
    again draws "Not read yet" beside the mark until the journey is read, and while
    `read_walk_states` is not given the header reads "State cannot be shown yet", never "Resting". A
    kept line of CP-439 in a part the server does not give stands beside that part's words saying it
    cannot be shown yet, and the part does not read as empty.
  - **What stays (CP-601).** A withdrawal or return of `read_change_step` or `read_journey` gives no
    header mark. No withdrawal or return changes a standing part mark's key or age.
- **CP-604:** The motion tests NFDR QC-13 names in `web/tests/ui/` pass under
  `pnpm --dir web exec vitest run tests/ui`, and cover these cases:
  - **Stopped.** With the "Pause motion" control on, and again with reduced motion on, a view that
    gives the withdrawal mark or the return mark starts no animation, and the mark shows its words.
  - **Running.** With motion running, each mark rises once and stands still within 240 ms, and the
    header's state words do not move. A later view that changes only the mark's age moves nothing. A
    later view that arrives during the rise neither cuts it short nor restarts it.
  - **Drawn again.** A header mark or a line drawn again under the same key moves nothing.
  - **Controls and focus.** While a mark rises, a control acts at the press, the focused control's
    whole focus ring stays visible, and the page is not reloaded (UXD UX-I11; NFDR QC-13: "Effects
    neither delay actions nor hide focus"; FDR R-126).
- **CP-605:** The layer-6 checks pass:
  - `pnpm --dir web exec vitest run tests/architecture`, holding:
    - `animate(` and `console.` only in `web/src/motion/` and `web/src/logger.ts` (QC-13);
    - the import rules of `web/src/view/`, `web/src/motion/`, `web/src/bridge/` and
      `web/src/logger.ts` (QC-8, QC-9, QC-10, QC-48);
    - no component framework, 3D engine or WebGL context (QC-4);
    - no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` (QC-18);
    - the web package's no-cycle and public-item check (QC-47).
  - `cargo test -p ka-desk-core --test architecture` and `cargo test -p ka-desk-app --test
    architecture`, holding QC-5's one-way edge from `ports` to `domain`, QC-22's check that
    `std::env::var` is named only in `ka-desk-app`'s `src/main.rs`, and QC-47's crawk run and
    public-item list for each Rust unit.
  - `cargo clippy --workspace --all-targets -- -D warnings`, so the core still reaches no clock
    (QC-11).
- **CP-606:** No field this change adds to the view holds personal data. A mark of CP-592 is fixed
  words and an age, and a kept line of CP-439 is fixed words and an age. NFDR QC-31 is reviewed here
  and re-reviewed at `development-design`. The settings file gains no field, and no mark or line is
  kept between launches (FDR R-13; NFDR QC-29).
- **CP-607:** The reviews the NFDR names for a change of this shape are held at `development-design`:
  - QC-2, where the change touches `web/src/view/`: the surface derives no journey state, CP-602's
    split included;
  - QC-24: any crate added to a `Cargo.toml`, or package added to `web/package.json`, is named with
    its reason;
  - QC-25: any point where data enters ka-desk that the change adds is reviewed against its set.

  The change's `development-security` step runs the secrets scan over the change's diff, so that no
  secret is committed (NFDR QC-22, whose § 10 row gates that scan at `development-security` over the
  change), and screens the dependencies as QC-23 states.
- **CP-608:** The committed timing tests at both sizes NFDR QC-32 names pass with every assertion
  unchanged. They are `a_change_on_disk_shows_within_two_seconds_at_trackers_size` and
  `a_change_on_disk_shows_within_two_seconds_with_seventy_nine_trail_stations_and_twenty_eight_unpicked_seeds_on_its_disk`,
  in `web/tests/e2e/project.spec.ts`.
- **CP-609:** These all pass:
  - the project card's `Test command:`, whole, in the macOS guest, as the close runs it (NFDR QC-49);
  - each command of SDD § 6 S-1's machine bar that runs from the product's location;
  - `behave .behave`, run from the product's location (NFDR § 9, layer 7, "the FDR's rules as Behave
    scenarios"; QC-45's layer-7 row). This includes the scenarios Gap 10 names as changing and every
    scenario QA's step adds for this change.

### The code-quality measurement

- **CP-610:** No production file this change adds or alters fails the product's code-quality
  measurement, `python3 tools/code_quality.pyz --config code-quality.json --output
  artifacts/code-quality`, run from the product's location. The product's `code-quality.json` sets
  `"size_budget": "fail"`. So a production file over its language's size budget, or one whose size
  was not measured, fails the measurement (`docs/code-quality.md`, *Choose whether a file over its
  size budget fails*). Test files have no budget there, and function size, complexity and duplication
  never fail it (Locked Answers, Gap 11).

---

## Examples

| Scenario | Expected behavior |
|---|---|
| CP-592 — the header reads "Walk running"; the server stops listing `read_walk_states` | The header reads "State cannot be shown yet", with the withdrawal mark beside it ending "· just now"; the window title is "tracker18 — State cannot be shown yet", with no mark. |
| CP-592 — the header reads "State cannot be shown yet" from an answer finding no walk running; the server stops listing `read_walk_states` | The words do not change; the withdrawal mark appears beside them, ending "· just now". |
| CP-592 — the reading is withdrawn; the server lists it again and its answer reads the walk as running | The header reads "Walk running", with the return mark ending "· just now". |
| CP-592 — the reading is withdrawn; the server lists it again and its answer finds no walk running | The header still reads "State cannot be shown yet"; the return mark replaces the withdrawal mark, ending "· just now". |
| CP-592 — the project opens while `read_walk_states` is not listed, so the header reads "State cannot be shown yet"; later it is listed and its answer reads the walk as running | The header reads "Walk running" with "Updated · just now"; no mark of CP-592. |
| CP-592 — the project opens while `read_walk_states` is not listed; later it is listed and its answer finds no walk running | The header still reads "State cannot be shown yet", with no new mark. |
| CP-592 — the server is lost, then answers again with a listing that does not name `read_walk_states` | No mark while lost; in the first view after, the withdrawal mark, its words saying the age is when ka-desk first showed it, ending "· just now". |
| CP-593 — "Updated · 2 min ago" stands on the header; the reading is withdrawn, then comes back with words different from before | The withdrawal mark replaces "Updated"; then the return mark replaces the withdrawal mark; no "Updated" mark comes back and none is given in the return's view. |
| CP-593 — after the return mark, the next answer changes the words from "Walk running" to "State cannot be shown yet" | The header carries "Updated · just now". |
| CP-594 — a withdrawal mark is three minutes old | It reads "· 3 min ago" and does not move; the window title carries no mark. |
| CP-594 — the server is lost while a withdrawal mark stands at "1 min ago" | The header reads its words with "Old"; no CP-592 mark is drawn while lost. |
| CP-595 — a withdrawal mark stands at "1 min ago"; the owner names tracker18 again | The mark is drawn again, reading "· 1 min ago", and does not move. |
| CP-595 — a withdrawal mark stands; the owner opens ledger, then tracker18 again | Neither view shows it. |
| CP-595 — a withdrawal mark stands at "2 min ago"; the server is lost for three minutes, then answers with a listing that still does not name the reading | The mark is drawn again, reading "· 5 min ago". |
| CP-596 — the server stops listing `read_journey`, so "No longer given by KensaiApp's journey server · just now" stands in both parts; the owner opens the project list from the header's project and presses Escape | Both lines stay, unchanged; nothing opens, because "Open the project" is not offered while `read_journey` is not listed. |
| CP-596 — "Station and seed details shown again · 2 min ago" stands; the owner names tracker18 again | The view after the opening draws that line again in *Where the project stands*, reading "· 2 min ago", and "Stations walked so far shown again · 2 min ago" in *Walked so far*. |
| CP-596 — a return line stands; the owner opens ledger, then tracker18 again | Neither view shows CP-439's lines. |
| CP-596 — a return line stands; the server is lost | The line is not drawn while lost; once the server answers again it is drawn again with its age. |
| CP-597 — `read_journey` was withdrawn 3 minutes ago; the server lists it again, and the owner names tracker18 again before any `read_journey` answer given since is shown | While the opening's first reading is in flight, each part says the journey is being read, and the withdrawal line stands in both parts, reading "· 3 min ago"; the view showing the opening's answer draws the two return lines, ending "· just now", in its place. |
| CP-598 — the content step writes the two header marks | Two marks in `change_text.md`, each ending " · " and the age, no final period; they differ; neither holds "started", "stopped", "ended", "finished", "done", "new", "updated" or "changed"; the return mark holds no "state"; neither names a walk, change, step, run, station, seed or file; each says its age is when ka-desk first showed it. |
| CP-599 — motion runs; `read_walk_states` stops being listed | The withdrawal mark's words show in its first frame, and it rises once within 240 ms; "State cannot be shown yet" does not move. |
| CP-599 — "Pause motion" on (or macOS reduced motion on); the reading comes back | The return mark appears at once at rest; nothing moves or fades. |
| CP-599 — a return line of CP-439 stands; the owner names tracker18 again, with motion running | The line is drawn again and does not rise. |
| CP-600 — the owner has typed "a half-typed name" in the "Project name" field, focus there, when `read_walk_states` stops being listed | The text stays, focus stays, nothing scrolls, nothing is announced, and the page is not reloaded. |
| CP-601 — `read_change_step` stops being listed, then comes back | Running now draws its CP-575 lines as today; the header carries no mark for it. |
| CP-601 — `read_journey` stops being listed while the header reads "Walk running" | The header keeps "Walk running" with no new mark; CP-439's lines appear in today's words and places. |
| CP-601 — `read_walk_states` stops being listed while "Step: review" carries "Updated · just now" | "Step: review" keeps its mark with the same key; Running now draws the walks withdrawal line as today. |
| CP-611 — a withdrawal mark stands; the owner names tracker18 again | Until the journey is read, the header reads "Not read yet" with the mark beside it; then "State cannot be shown yet" with the mark; never "Resting". |
| CP-611 — "Station and seed details shown again · 2 min ago" is kept through an opening, and the server does not give the finish line | The finish line's place says it cannot be shown yet; the line stands beside it, and the part does not read as empty. |
| CP-602 — the page is handed a view whose header words differ from the last view's, with no header mark given | No mark is drawn and nothing rises. |
| CP-603 — `cargo test -p ka-desk-core` | Each case CP-603 lists is asserted and passes. |
| CP-604 — the motion tests run with pause on, with reduced motion on, and running | No animation while stopped; one rise per new header mark while running; nothing moves for a mark or line drawn again; controls act and focus stays visible. |
| CP-605 — a module of `web/src/view/` calls `animate(` to raise the header mark | The layer-6 test fails. |
| CP-606 — the design adds a field for the header mark's kind | It holds no personal data. |
| CP-607 — the design adds no package and no entry point | Its review says so against QC-24 and QC-25, and its QC-2 review states that the core decides which header mark stands; the security step runs the secrets scan over the change's diff. |
| CP-608 — the timing tests at 14 and 79 trail stations | Both pass unchanged. |
| CP-609 — the close | The card's `Test command:` exits 0 in the macOS guest, and `behave .behave` passes, the changed scenarios included. |
| CP-610 — a production file the change alters ends over its size budget | The measurement exits nonzero and lists it. |

---

## Verified Claims

No rule renders a language-level fact, so this spec has no rendering rows. Every row below was run
or read in the product worktree at the base commit, 5d4d6a19.

| Claim | Verified by | What came back |
|---|---|---|
| Today the header is marked only from one answer to the next (CP-592, CP-593) | Read `crates/ka-desk-core/src/domain/change_marks.rs` lines 185–188 and 268–279 | `state_from_answer.and_then(… record_header …)`; `record_header` gives a stamp only when the words differ from the last recorded, and keeps the earlier stamp when they are equal — 5d4d6a19 |
| Today the header's words are drawn from an answer only while `read_walk_states` is offered and answered, and read "State cannot be shown yet" when it is not offered (the terms CP-592 uses) | Read `crates/ka-desk-core/src/domain/project_screen.rs` lines 39 and 62, `domain/reading_view.rs` lines 21–36 | `state_from_answer: matches!(walks, Status::Value(_))`; not offered while connected is `Status::CannotBeShown` — 5d4d6a19 |
| Today a `read_walk_states` withdrawal gives the header no mark, and a return brings the earlier mark back (what CP-592 and CP-593 change) | `cargo test -p ka-desk-core --lib -- a_walk_states_withdrawal_gives_the_header_no_mark_and_keeps_every_standing_mark a_withdrawal_or_return_gives_no_mark_and_ends_none_and_the_header_mark_keeps_its_key`; `uv run --locked behave … -n "Withdrawing and restoring the walk reading" -n "A reading of the walks that stops being offered"`, from `.behave/`, test build | 2 passed; both scenarios passed (in the run of 6 below) — 5d4d6a19 |
| Today every opening makes a new open project with no journey change, and only the two newer readings' changes are carried across (what CP-596 changes) | Read `crates/ka-desk-core/src/domain/desk/opening.rs` lines 225–227 and 237–248, `domain/project.rs` line 142 | `OpenProject::new(…)`, then `reading_changes_at_opening`; `journey_change: None` — 5d4d6a19 |
| An opening reads the journey only while the server names `read_journey`. A re-listing marks the reading as returning, and its first answer gives the return (CP-597) | Read `crates/ka-desk-core/src/domain/desk/opening.rs` lines 146–154, `domain/project.rs` lines 164–188; `cargo test -p ka-desk-core --lib -- following::tests::lost_and_withdrawn`, among them `a_later_tick_that_lists_read_journey_again_reads_it_in_the_same_tick_and_marks_the_project_back` | `offers_read_journey(&core)` gates the opening; `(false, true)` sets `journey_returning`; a valid answer then sets `JourneyChange::Back`; 7 passed — 5d4d6a19 |
| The page raises a header mark only when its key is new, never on the controls' first drawing (CP-599, CP-602) | Read `web/src/view/header.ts` lines 43–50, 81, 89 and 98, `web/src/view/change-mark.ts`; `pnpm exec vitest run tests/ui/change-marks.test.ts`, from `web/` | `if (isNewlyMarked && !isFirstDrawing) motion.rise(…)`; 30 passed — 5d4d6a19 |
| CP-601, Running now's lines for the two newer readings | `cargo test -p ka-desk-core --lib -- project_screen::tests::running_now`, `-- desk::opening::tests`, `-- following::tests::withdrawal`; the Behave scenario "A withdrawal line keeps its age as it moves on and through the same project opened again, gives way to the return line, and goes on a project switch" | 17, 17 and 7 passed; the scenario passed — 5d4d6a19 |
| CP-601, the header's answer-to-answer mark and the window title | `cargo test -p ka-desk-core --lib -- walks_going_from_running_to_none_mark_the_header`; the Behave scenario "When the header's state words change, the header carries the mark and the window's title keeps its words" | 1 passed; the scenario passed — 5d4d6a19 |
| CP-601, the marks in the parts keep their keys and independent ages | `cargo test -p ka-desk-core --lib -- domain::change_marks::tests` and `-- desk::tests::change_marks` | 47 passed and 23 passed — 5d4d6a19 |
| CP-601, what CP-439's lines say and where, and none drawn while lost (CP-596) | `cargo test -p ka-desk-core --lib -- project_screen::tests::change_lines`, among them `a_change_line_is_keyed_by_its_kind_and_marks_a_change` and `no_change_line_shows_while_the_server_is_lost`; read `crates/ka-desk-core/src/domain/words.rs` lines 253–254 and 265–266, `domain/project_screen/changed.rs` lines 20–22 | 22 passed; the four words as quoted; `if project.lost_since.is_some() { return None; }` — 5d4d6a19 |
| CP-601, the header carries no mark when `read_journey` or `read_change_step` goes or comes back | `cargo test -p ka-desk-core --lib -- the_header_the_title_and_running_now_read_the_same_whether_or_not_the_journey_is_offered`; read `crates/ka-desk-core/src/domain/project_screen.rs` lines 39–62 | 1 passed; the header's words and `state_from_answer` are worked out from the walk-states reading alone. No committed test asserts the header after a `read_change_step` withdrawal, so CP-603's *What stays* case adds one — 5d4d6a19 |
| CP-595 and CP-601, header and part marks are not drawn while lost and come back with their age, and a switch starts with none | The Behave scenarios "Server loss hides marks and recovery restores a standing mark at its first-shown age" and "Switching to another project and back shows no mark on either"; `cargo test -p ka-desk-core --lib -- domain::change_marks::tests`, among them `while_lost_nothing_is_marked_and_the_ledger_does_not_move` and `back_from_lost_with_the_same_answers_each_standing_mark_is_drawn_again_with_its_age` | Both scenarios passed; 47 passed — 5d4d6a19 |
| The six Behave scenarios above | `uv run --locked behave` over the three feature files with `-n` for the six titles, from `.behave/`, test build | 6 scenarios passed, 118 steps — 5d4d6a19 |
| CP-608, the timing tests | `pnpm exec playwright test tests/e2e/project.spec.ts -g "two_seconds"`, from `web/`, test build, Chromium | 2 passed — 5d4d6a19 |
| CP-605 and CP-609's core layers | `cargo test -p ka-desk-core` | 437, 9 and 22 passed — 5d4d6a19 |
| A Behave step finds a mark by its shape, a word, then ` · `, then an age, so the new header marks are seen by the steps Gap 10 names (Gap 10) | Read `.behave/features/change_marks.py` lines 23–33 | `MARK = re.compile(rf"[^\W\d_]+ · {AGE}(?![\w.])")` — 5d4d6a19 |
| CP-610, the size budget fails the measurement | Read `code-quality.json` line 70 | `"size_budget": "fail"` — 5d4d6a19 |
| CP-606, the QC-31 review at `development-specs` | Read `docs/nfdr.md` QC-31 (lines 427–430) and the fields CP-592 and CP-596 describe | A mark's fixed words and an age, and a kept line's fixed words and an age; none is about a person |

---

## Out of Scope

- **Waiting items, their marks, movement and announcement.** This includes a waiting kind the server
  starts giving (UXD UX-I8, UX-A9). That is the record gap the sealed `ka-desk · tobiishi ·
  2026-12-10_mark-every-change-of-state-live` already parked, and the product shows no waiting item
  in this build.
- **A mark on the window title.** The request asks for the word "beside the header". CP-505 keeps
  the title's words, and CP-594 keeps that.
- **A header mark for `read_change_step` or `read_journey` going or coming back.** The header's words
  are not drawn from either (CP-113; FDR R-26), and the request names `read_walk_states` alone.
- **Movement of the header's state words themselves.** The movement is the mark's rise, as CP-512 has
  it for CP-505's mark.
- **The station's other work.** This covers each item the request names: item 8's narrow and 200%
  reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules,
  QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule tests,
  the owner's panel remarks and the real-Mac sign-off. This change adds no adapter and no failure the
  core meets, so QC-36 asks no new line of it.
- **Move controls, answer fields, project lists worked out from folders, state judged from a
  folder's files, and any journey file written.** This change adds none.

---

## Locked Answers (the divergence record — self-review 2026-12-24)

- **Gap 1 — A mark for every withdrawal and return, whatever the words (b).** The request speaks of
  the header "switch[ing]" between "Walk running" and "State cannot be shown yet". In this build the
  header reads "State cannot be shown yet" both while the reading is withdrawn and when an answer
  finds no walk running, because no waiting kind is given (FDR R-104). A mark given only when the
  words differ would leave two cases wrong:
  - a withdrawal with no walk running would go unmarked in the header;
  - after a return with no walk running, the withdrawal mark would stay beside words drawn from the
    answer again, saying the reading is not given while it is.

  So CP-592 follows the reading, not the words. The pick is reversible.
- **Gap 2 — The return mark waits for words drawn from the answer (b).** The request's word says the
  state "is shown again". That is true only once the header's words come from the reading's answer;
  a listing alone shows nothing. So CP-592 gives the return mark in that view and keeps the
  withdrawal mark until then. *Running now*'s return line keeps its own moment, the listing (CP-575),
  because its words say only that the reading is given again (CP-578).
- **Gap 3 — One header mark, and no earlier mark restored (b).** The header carries one mark today
  (CP-505). UXD UX-I8 keeps a word "until that item changes again", and a reading going or coming
  back is now a change to the header. So the newer mark replaces the older one. Bringing an earlier
  "Updated" mark back on the return would mark an old change as the latest one. Giving "Updated" in
  the return's view as well would put two words on one change. This reverses the restore that the
  scenario "Withdrawing and restoring the walk reading hides and restores an existing header mark"
  asserts today (Gap 10).
- **Gap 4 — The marks name the walks reading, and the return mark never says "state" (c).** The
  request says the word "says the state cannot be shown or is shown again". The withdrawal mark
  stands beside "State cannot be shown yet", so naming the reading that is no longer given says, with
  those words, why the state cannot be shown. The return mark can stand beside the same words when no
  walk runs (Gap 1). There, a word saying the state is shown again would contradict them. So CP-598
  has both marks say only what the reading did. That is the request's own fence ("never claims the
  walk itself started or stopped"), applied to the state as well. The banned words make that fence
  testable. The words themselves stay the content seat's.
- **Gap 5 — Each mark says its age is when ka-desk first showed it (b).** `docs/CONTENT.md` § *Grammar
  and mechanics* asks for that qualification "wherever a bare age would imply when the event
  happened". Either mark may first be shown after a lost server, older than its age says. So CP-598
  asks it of both marks, as CP-578 asks it of *Running now*'s lines.
- **Gap 6 — While lost, the header mark follows the header's rule (b).** The request asks for the
  word "as the header's answer-to-answer change already does". That mark is not drawn while the server
  is lost and comes back after (CP-509). *Running now*'s lines stay drawn while lost (CP-577), but
  they are lines in a part, not the header's mark. CP-595 keeps one rule for every mark on the header.
- **Gap 7 — A kept withdrawal line is seen while the opening reads, and gives way at its answer
  (b).** CP-596 keeps CP-439's withdrawal line through an opening. An opening only happens while the
  server names `read_journey`, so the opening's answer is the first answer after the reading came
  back, the moment CP-439 draws the return. Before that answer, no answer of the reading is shown, so
  the withdrawal line still holds, as the header's withdrawal mark stands until its return view
  (Gap 2). So the views drawn while the opening reads show it with its age kept, which is where the
  request's "kept … with its age unchanged" is seen. Leaving it standing at the answer would say the
  reading is not given beside parts that show it.
- **Gap 8 — A mark or line drawn again does not move (b).** UXD UX-I8 pairs the movement with the
  change of state, not with drawing it again. CP-570 already holds a stone still on the same project
  opened again. So CP-599 lets only a mark a view first gives rise, and keeps still everything CP-595
  and CP-596 draw again.
- **Gap 9 — Checks the records require that the request does not name (e).** Each binds what this
  change adds, and a check a record requires folds in whatever the request leaves out:
  - NFDR § 9's layer-1 rule tests (CP-603);
  - QC-13's motion tests, its clause on actions and focus during effects included (CP-604);
  - the layer-6 checks, QC-4, QC-5, QC-8 to QC-11, QC-18, QC-47 and QC-48 (CP-605);
  - QC-31 (CP-606);
  - QC-22's secrets scan over the change's diff (CP-607) and its layer-6 check (CP-605);
  - the reviews of QC-2, QC-23, QC-24 and QC-25 (CP-607);
  - QC-32's timing tests (CP-608);
  - QC-49, S-1's machine bar and layer 7 (CP-609).

  This change adds a header mark with new published words, a movement and a longer lifetime for
  existing lines.
- **Gap 10 — Committed tests that change (f).** The request asks for a mark beside the header when
  `read_walk_states` goes or comes back. These committed tests assert there is none, or that the
  earlier mark comes back. A Behave step finds a mark by its shape, and CP-598 gives the new marks that
  shape (`.behave/features/change_marks.py` lines 23–33).
  - `.behave/features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature`, the
    scenario "Withdrawing and restoring the walk reading hides and restores an existing header mark"
    (lines 13–29), with the feature's description above it. These change: its title, the step at
    line 27, which now allows the header's withdrawal mark, and the step at line 29, which now finds
    the return mark, ending "· just now", in place of the "Updated" mark. It keeps asserting the header's
    words at every step, *Running now*'s walks withdrawal line after "Which walks are running can't be
    shown yet.", and that no line of the project view carries a mark but that line.
  - `.behave/features/ka_desk_marks_each_change_of_state_where_it_happened.feature`, the scenario "A
    reading of the walks that stops being offered marks nothing in the header, and Running now draws
    its withdrawal line alone" (lines 126–139). Its title changes, and its step at line 139 now allows
    the header's withdrawal mark, ending "· just now". It keeps asserting that the header reads
    "State cannot be shown yet", the walks withdrawal line in its place, and that no other line of the
    project view carries a mark.
  - `a_walk_states_withdrawal_gives_the_header_no_mark_and_keeps_every_standing_mark`
    (`crates/ka-desk-core/src/domain/desk/following/tests/withdrawal.rs` line 285). Its assertion that
    the header has no mark changes to the withdrawal mark. It keeps asserting the state words "State
    cannot be shown yet", the title "tracker18 — State cannot be shown yet" and every standing mark.
  - `a_withdrawal_or_return_gives_no_mark_and_ends_none_and_the_header_mark_keeps_its_key`
    (`crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` line 605). Its assertion that the
    header mark is unchanged changes to the withdrawal mark, then the return mark. It keeps asserting
    the step's mark key, its words "Updated · {age}" at each age, and that *Running now*'s walks lines
    carry no mark of their own.
  - `header_words_not_from_an_answer_draw_no_header_mark`
    (`crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs` line 32) may change. It
    changes where the design tells the header's mark of a withdrawal through the header words alone,
    and then it keeps asserting the answer-to-answer mark it starts from. Whether it changes is the
    design's.

  No other committed test asserts the header without a mark through a walks withdrawal or return.
  None asserts that CP-439's lines end on the same project opened again. The tests that reopen
  check only *Running now*.
- **Gap 12 — The header's words changing when the walks reading is first listed (b).** A reading not
  listed when the project opened has no withdrawal to return from, so neither of CP-592's marks is
  true of it. But when its first answer changes the header's words, from "State cannot be shown yet"
  to "Walk running", that is a change of the header's state. The request ("no change of state on the
  project view is a silent redraw") and FDR R-57 rule out leaving it unmarked. `docs/CONTENT.md`
  § *Terminology* gives "updated" to "an observed difference in an item already shown, including the
  header's state", so the header carries CP-505's existing mark and no new words are needed. Where
  the words read the same, the state did not change, and § *Item updates* says an unchanged reading is
  not an update. The project's first reading stays a baseline (the same section). The pick is
  additive and reversible. This spec's review fold read no committed test, so whether one asserts
  that the header carries no mark in this case is not established here. Where one does, it changes
  to assert the "Updated" mark, and keeps asserting the header's words and that *Running now* draws
  no line for the reading (CP-574). The design names it, on Gap 10's terms.
- **Gap 13 — What the server does not give, for what this change adds (b).** The request lists this
  clause among what must not be weakened, and FDR R-21 and R-111 place it on every part. The change
  adds a header mark and keeps lines past an opening, and both can stand beside a word saying the
  server does not give something: the mark beside "Not read yet" after the same project opened
  again, a kept line beside "cannot be shown yet" or "being read". CP-611 says each stands beside
  those words, never in their place, and carries no value the server did not give.
- **Gap 11 — The size budget (b).** The request does not name the product's code-quality
  measurement. `docs/code-quality.md` says a production file over its size budget fails it, and the
  product's setting is `"fail"`. This change adds code to the core's ledger and opening, so CP-610
  states that none of the files it adds or alters fails. It binds only those files.

---

## Review fold

1. What the server does not give is never shown as empty or as a guess — fixed: CP-611 added; CP-603's *What the server does not give* case; the CP-611 Examples rows; Locked Answers, Gap 13
2. The secrets scan over the change's diff — fixed: CP-607 names QC-22's secrets scan at `development-security`; CP-605 names QC-22's layer-6 check; the CP-607 Examples row; Locked Answers, Gap 9
3. A header change left with no mark and no movement — fixed: CP-592's *First listed after the opening*; CP-601's answer-to-answer bullet; CP-603's *Return* case; the Change Summary; the two CP-592 Examples rows; Locked Answers, Gap 12
4. A kept withdrawal line has no view in which it can be seen — fixed: CP-597 names the views drawn while the opening's first reading is in flight; CP-603's *Journey lines* case; the CP-597 Examples row; Locked Answers, Gap 7
