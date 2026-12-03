# Self-answer report — SRS.md

## Header

- **Companion:** `products/ka-desk/docs/SRS_open_issues.md`
- **Document:** `products/ka-desk/docs/SRS.md`, version 1
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:**
  - How long macOS's unified log keeps ordinary entries. Apple publishes no figure. The measurements
    reported by The Eclectic Light Company ("How long does the log keep entries?", 2026-03-12; "Can I
    browse log entries from 2 weeks ago?", 2026-10-19; "Inside the Unified Log 3: Log storage and
    attrition", 2025-09-29) find full detail for about three days, few entries older than a week, and
    no setting that extends it much. Item 2.2 rests on this.
  - What macOS does with a value logged from a variable. The `os_log(3)` manual page makes such
    values private by default, shown as "private" unless the format marks them `%{public}`. Item 2.2
    rests on this.
  - What `PATH` an app opened from its icon gets. Several reports (KDE bug 490926, Claude Code issue
    44649, flaviocopes.com "Find command-line tools from a macOS app") show it gets the bare system
    `PATH`, without the owner's shell files. Item 2.1 (f) rests on this. The NFDR's QC-43 and QC-44
    already build ka-desk around it, and QC-44 records the `/usr/bin/git` stub.
  - The shared core's journey server, at its current paths in the pinned core:
    `mcp/kensai_mcp/entrypoints/kensaiapp/server.py` and
    `mcp/kensai_mcp/domain/journey/change_step_reading.py`. The PRD's `tools/kensaiapp_journey/…`
    paths are gone. Item 1.1 and the item opened on the PRD rest on this.

## Items worked

### 1.1 — Is the approved look of 2026-11-19 still the statement of ka-desk's experience, now that the card reads `full`?

- **Bucket:** 1. Open issues — technical questions with no answer yet
- **Verdict:** raised upstream
- **Why:** The change this question calls for lands in the PRD, not the SRS. C-8 and AC-13 only
  follow the PRD's § UX Notes, and the item says so itself. So the answer is written on the PRD's
  open-issues file, which this run opened (`products/ka-desk/docs/PRD_open_issues.md` § 2.1).

  **The answer.** The approved look stays the owner's approved input and the bar the owner signs off
  against. The UXD and the design language now state the experience, written from that look. The
  PRD's reason, "Under this project's definition there is no separate experience document", is no
  longer true. The owner moved the card to `full` on 2026-12-03, and the commit says "ka-desk is
  defined by the whole chain, not the PRD and finish line alone". The setup seed now carries a UXD, a
  design language, a verbal language and a design run (its station 4).

  **Why the look stays the bar.** Core's rule on taste puts the visual call in the design language,
  and keeps a document above it to the requirement, not the preference
  (`<CORE>/doctrine/governance/where_taste_appears.md` § *The rule*). The PRD naming the owner's
  approved look as the input, with the owner's sign-off as the bar, is a requirement. It is not the
  PRD making the visual call. So the PRD keeps the look and drops only the false sentence.

  **The part that stays the owner's.** Whether the design run may depart from the approved look at
  all. The owner approved that look and gave "The design is the material" as the reason to work from
  it (the brief, § *Only the PRD and the finish line are written first*). The design run is also the
  owner's own station in the setup seed. The item on the PRD keeps the look as the bar, so any
  departure needs the owner's word. That keeps the call with the owner without leaving the whole
  question open. The PRD item's slot is left for the next round, and it is likely to come back to the
  owner there.

  **For the SRS meanwhile.** C-8 and AC-13 stay as they are until the PRD changes, because the PRD
  still names the approved look. When the PRD takes the change, `product-srs` follows it. C-8 would
  then say that the running app matches the approved look as the UXD and the design language carry
  it.

  **Failure paths.** *Absent:* the UXD and the design language do not exist yet. C-8 as written still
  names something real, so nothing below breaks while they are missing. *Stale:* if the design run's
  result departs from the look, AC-13's sign-off could fail for a look nobody meant to keep. The PRD
  item says that a departure goes through the PRD's § UX Notes first. *Refused:* if the owner
  overrides the PRD item and makes the design language the bar, C-8 and AC-13 name it on the SRS's
  next run, and nothing else in the SRS moves.

  **Close to another verdict.** I nearly answered it here as "keep C-8 as it is". That holds for the
  SRS. But it would leave the PRD's false sentence for the CDO to read when writing the UXD, and the
  question the item asks is the PRD's.

### 2.1 — Carry seven of your answers on the FDR's open-issues file into the SRS

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Each letter was checked against the owner's answer it cites, and each matches.
  - **(a)** `trail/fdr/cycle-1.md` § 2.1: confirm of R-21. A part the server does not give yet keeps
    its place, says "cannot be shown yet", and never shows the words for an empty part.
  - **(b)** `trail/fdr/cycle-1.md` § 2.4: override. No timer. A walk shows as gone "exactly when
    KensaiApp's own check finds none of its launches alive". The server must give the check, and
    until it does the part is not offered. FR-37 says the same, gated.
  - **(c)** `trail/fdr/cycle-4.md` § 2.4: override. The move is offered again once the server says no
    run for it is going, whether or not ka-desk restarted.
  - **(d)** `trail/fdr/cycle-3.md` § 3.2: option C. FR-65's "nor one set aside before" adds a bound
    that follows from "untouched", so it is not a departure.
  - **(e)** `trail/fdr/cycle-4.md` § 2.5: confirm.
  - **(f)** `trail/fdr/cycle-5.md` § 2.1 (ka-desk's own list, pointer to the public repository), and
    `trail/fdr/cycle-6.md` § 2.1 (Claude Code, git and uv) and § 2.2 (an older version is not missing).
  - **(g)** `trail/fdr/cycle-7.md` § 3.1 (no separate state), and `trail/fdr/cycle-4.md` § 1.1 (the
    address).

  The draft's reason holds. The SRS cannot cite the FDR, which derives from it, so the owner's
  answers have to become the SRS's own. Confirming here repeats nothing the owner has not already
  decided.

  **Addition 1, (f) on its failure path.** FR-20 says a tool is missing when it is "not on the
  computer", and does not say where ka-desk looks. ka-desk opens from its icon, and an app opened
  that way gets the bare system `PATH`, not the owner's shell's (see Sources). So a test of "on the
  computer" against ka-desk's own environment would call uv or Claude Code missing when the owner has
  them. And `/usr/bin/git` is a stub that only offers to install Apple's developer tools, so it would
  count git present when it is not. FR-20 should state the bar: a tool is on the computer when the
  owner's login shell finds it, however ka-desk was opened, and a stub that only offers to install it
  does not count. This adds nothing new to build. The NFDR's QC-43 and QC-44 already do it, and the
  SRS should state the requirement they meet.

  **Addition 2, the PRD.** (c) and (g) contradict the PRD's own words, and the draft offers to leave
  it so. The FDR took both answers in on 2026-11-25, after the PRD's version 5 was committed at 10:28
  that morning: (c) in its fold at 10:36, and (g) at 17:22. Nothing raised them on the PRD. The CDO is about to
  write the UXD from the PRD, and the UXD has no *changed* note to rely on. As the PRD stands, it
  would draw a "KensaiApp is missing" screen and a move that is never offered again after its run
  dies. This run raised the change on the PRD's open-issues file, § 2.2, with the journey server's
  moved paths alongside. RN-18 and RN-19 stand until the PRD takes it. Then the SRS's next run can
  drop their *changed* marks.

  **Other failure paths checked.** (c) has a race between a press and the server first seeing the
  run. The SRS's own open question already names it, and leaves it to the SDD against NFR-5. Its
  *absent* case, a server that cannot say whether a run is going, is FR-47's last sentence: no move
  is offered. (g)'s *empty* case is first use, and its *absent* case is the core-choosing screen.
  Both point to the repository.

  **Close to another verdict.** None. Every letter was the owner's call, already made.

### 2.2 — Record each move, answer and failure in the operating system's own log

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The conclusion is right, and the reason given for it does not hold. The draft keeps the
  record so that the two four-week bars, *Moves go through their owner* and *Never ahead of the
  disk*, "can be read back". The macOS log does not keep four weeks. Measured, it keeps full detail
  for about three days and little past a week, and nothing extends that much (see Sources). So
  NFR-14 cannot be the record either four-week reading rests on.

  **The real reason to keep it.** It is the record of what ka-desk asked, sent and met recently. The
  owner uses it to see why something failed, or whether a move was asked twice (NFR-5). It costs
  nothing the PRD rules out, because ka-desk keeps no file of its own. It agrees with what the
  architecture already decided: `architecture_decisions.md` D-10, and the NFDR's QC-36 and QC-37, use
  the system log for exactly these lines.

  **Addition 1, what the four weeks rest on.** AC-10's and AC-14's four-week halves rest on the
  owner's own notes, as AC-14 already provides. For AC-9, *Moves go through their owner*, there is a
  record that lasts. Each move that writes the journey commits with a `Role:` line naming its seat
  (`<CORE>/doctrine/governance/commit_format.md`), so the instance's git history shows which seat
  made each one over any span. AC-10's "by the owner reading NFR-14's record" should then read as the
  last few days, not the four weeks.

  **Addition 2, a line must be readable.** On macOS a value logged from a variable is private by
  default, and Console shows the word "private" in its place unless the format marks it public (see
  Sources). A line whose instance, project and move read that way names nothing, and the NFDR's
  QC-37 test reads a fake sink, so it would not catch it. NFR-14 should say that each field a line
  names shows in the log as written. That is safe because NFR-9 already keeps every secret out of
  every line.

  **Failure paths.** *Empty:* a session with no moves writes no move lines, which is correct.
  *Absent:* if the system log cannot be written, the screen still says what failed (NFR-13), and the
  line also goes to standard error (QC-36). *Stale:* the line is gone after a few days, which is
  addition 1. *Concurrent:* two moves asked close together write two lines, each with its own time.

  **Close to another verdict.** I weighed overriding to a log file of ka-desk's own, which would
  last the four weeks. That needs the PRD's § Data & Privacy to change ("It keeps nothing else"), and
  D-10 ruled it out on the same ground. The four-week bars have the footing above without it. If the
  owner wants ka-desk itself to keep four weeks of record, that is an override here and a change to
  the PRD through `product-prd`.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/ka-desk/docs/PRD_open_issues.md** — **opened** — companion to `PRD.md`, landed in commit `2830b615`, with a date in item 2.2 corrected in `8911b4cc`

## Launchers owed

- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs ka-desk`
- **products/ka-desk/docs/PRD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk PRD`
