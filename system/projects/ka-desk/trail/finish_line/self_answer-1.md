# Self-answer report — finish_line.md

## Header

- **Companion:** system/projects/ka-desk/finish_line_open_issues.md
- **Document:** system/projects/ka-desk/finish_line.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:**
  - The finish lines of KensaiApp's development instance, which the owner pointed at in the
    project-setup interview ("See in dev projects' cards how most project are defined as 'never
    ending'", `trail/finish_line/cycle-1.md` § 1.1). They sit in another repository, the private
    development instance, under `system/projects/<name>/finish_line.md`. Ten of its seventeen
    (the skills, definition, planning, experience, development, launchers, roles, satellites,
    scripts and tools projects) each state a bar that can be met and then say: "Once the … clears that bar, the … product settles. What comes after … lands as its own
    journey." The telemetry-viewer one puts following an outside change after its bars have passed
    under "upkeep after done, not a condition of it". The tracker17 card reads "SETTLED — finish
    line reached, signed off by the owner 2026-11-16". None of the cards' fields says a project
    never ends.
  - KensaiApp's structure doctrine, § App-level (`<CORE>/doctrine/setup/kensaiapp_structure.md`):
    the instance's upkeep register "holds the recurring work that outlives a project's finish line:
    re-checks on a cadence, and corrections due when the world changes", and it is written "the
    first time a project hands over upkeep". This instance has none yet, which is what the doctrine
    expects before any project has handed over upkeep.

## Items worked

### 2.1 — Done reaches past the PRD as it stands today

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The conclusion holds. Your answer says the journey is only the first part and the product
  is not defined up front (`trail/finish_line/cycle-1.md` § 1.1), and the PRD says this version
  "starts from the journey and leaves the rest" (PRD § Out of Scope). So meeting version 2 is a
  step, not done. The PRD's own run reached the same split: it kept a strict bar for this version and
  read your "rarely" as the bar for the bigger app (`products/ka-desk/docs/trail/prd/self_answer-1.md`
  § 2.5). The draft's reason is weaker than it looks, though. It rests on what the PRD leaves out,
  but the first of those, making new projects and instances, is something you say you do less often
  and less again (PRD § Target Users), so it could fit inside "rarely" with no new part at all. The
  reason that carries the weight is the terminal work the PRD leaves inside its own scope: a
  document's open questions are answered in a file and committed in a terminal, because ka-desk
  shows only that file's path (PRD § Core Features, *What waits on the owner*); and until the
  journey server gives what the PRD's gate lists, those moves are made in a terminal (PRD § Gates &
  External Dependencies). So the conclusion stands on that reason, and the original one did not
  hold on its own. The second addition is the stale case. "The PRD as it stands on the day of the
  check" leaves open which day, when the check runs for four weeks and the PRD may be revised in the
  middle of them. Item 2.3 already fixes the day the four weeks start, so this answer uses the same
  day, and a revision during the four weeks counts from the next four weeks on. Decided with 2.3 in
  view.

### 2.2 — "Rarely" means at most four times in four weeks

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The number holds. Today every journey move is a command typed in another window (PRD §
  Problem Statement), so the starting point is many times a day, and once a week is rare against
  that by any plain reading. The four weeks and the noting come from the PRD's own bar (PRD §
  Success Metrics, *Used instead of the panel and terminal*), so the finish line asks for no second
  method. This is the same kind of call the PRD's run made when it turned your "a couple of seconds"
  into 2 seconds (`products/ka-desk/docs/trail/prd/self_answer-1.md` § 2.4): you gave the word, and
  the number only binds this document. I was close to leaving it for you, because the number is what
  done turns on. What kept it here is that I could not name anything you know that would set it
  differently: you gave no number, and the override slot stays open to you at the fold. Two cases
  the draft does not reach, and the additions cover both. First, the unit of a time is unstated. One
  session in which you do three things could be noted as one or as three, and the bar moves by three
  on that alone. One sitting counts once, and its note lists what it was for, which keeps the reason
  a missed bar is useful. Second, the empty case: a week with no work on your active projects has no
  terminal use in it, and it would pass the bar while showing nothing. Such a week does not count
  toward the four. The last line follows from the PRD: each time you leave ka-desk for a journey you
  open the panel or a terminal, and the panel lives inside a coding-agent session, so one list of
  notes serves both bars. What the answer does not cover: the notes are yours, and nothing counts
  them for you. A time you forget to note is a time the bar does not see. Decided together with 2.3:
  the shared list still serves both bars after 2.3 takes the PRD's terminal bar out of done, because
  the PRD keeps measuring it for each release.

### 2.3 — The PRD's bars must also hold over the same four weeks

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** overridden
- **Why:** The draft took every PRD bar into done. It keeps all but one: *Used instead of the panel
  and terminal*. That bar asks that, for four weeks, you open "neither the panel nor a terminal to
  watch a journey or make a move" (PRD § Success Metrics), so one journey move made in a terminal
  fails it. Kept inside done, it makes done fail where your own word for done, "rarely"
  (`trail/finish_line/cycle-1.md` § 1.1), would pass. The PRD's run saw the same split and kept the
  strict bar for this version's release only, saying your "rarely" is "a softer bar for the whole
  bigger app" (`products/ka-desk/docs/trail/prd/self_answer-1.md` § 2.5). The finish line is that
  bigger app's done, so "rarely" is the bar that belongs in it. This also reaches the stale case
  the draft leaves open. The draft reads the bars "as the PRD stands on the day the four weeks
  start", and 2.1 lets the PRD widen. A new part that brings a no-terminal bar of its own would make
  done stricter each time, until "rarely" means "never", the opposite of what 2.5 needs for done to
  be reachable. So the terminal side of done is bar 1 alone, and a journey move or view made in a
  terminal is one of the times bar 1 counts. The other bars stay in done for the draft's own reason:
  you named them in the PRD's interview as how you know it works
  (`products/ka-desk/docs/trail/prd/cycle-1.md` § 1.6), and a ka-desk you use in place of the
  terminal could still bury what waits on you or run ahead of the disk. One addition: the PRD's
  design bar is a sign-off "at the first release", so for done it is your sign-off on the app as it
  stands on the day the four weeks start, parts added since included. I was close to confirming the
  draft whole, since a stricter done is not wrong in itself. What tipped it is that the stricter
  done is not the one you stated. If you want every journey move made outside the terminal before
  you call it done, keep the draft and override this.

### 2.4 — What counts as needing a terminal

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The list holds, and each of its three exclusions has a sound reason. The one command that
  starts ka-desk is in a terminal by the PRD's own design (PRD § UX Notes, *The path end to end*), so
  counting it would fail the bar every day. Building KensaiApp's shared rules and tools is building
  it, not running it. A product's own code written by hand is outside KensaiApp's runs. Committing an
  answered open-issues file counts, rightly: the PRD shows that file's path and takes no answers for
  it (PRD § Core Features, *What waits on the owner*). The draft covers the ordinary day and leaves
  three cases unnamed, each of which changes how the bar is read. The failure case: when ka-desk is
  broken, or the journey server cannot be reached and the PRD says no move is offered (PRD § UX
  Notes, *The journey server cannot be reached*), you fall back to a terminal. That counts, because
  it is a terminal you needed; leaving it out would let a ka-desk that fails often pass the bar. The
  definition work: your interview answer says this project is built by "setting FDR and ADR/NFDR with
  the CPO and CTO" (`trail/finish_line/cycle-1.md` § 1.1), which today happens in a coding-agent
  session. The draft's rule already counts it. Naming it matters, because it is the largest kind of
  terminal work that is still yours once the journey is in ka-desk, and done then needs those
  sessions to be rare too, or a later part to hold them. The reading case: the PRD makes ka-desk show
  a file's path and not the file (PRD § Out of Scope, *Not a document reader*), so opening that file
  in an editor is the path the PRD intends, not a gap. Counting it would fail the bar on a choice the
  PRD made on purpose. Checked against 2.3: a journey move made in a terminal counts here, and that is
  now the only place done counts it.

### 2.5 — "It is never finished" read as a terminus that can be reached

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The reading holds, and the place you pointed at bears it out. Your answer says "it is
  never finished. See in dev projects' cards how most project are defined as 'never ending'", and
  then says when you will know it is finished (`trail/finish_line/cycle-1.md` § 1.1). Read at the
  source (Sources, above), those projects are not defined as never ending in the sense of having no
  bar. Ten of the seventeen state a bar that can be met and then say the product "settles" and that
  what comes after "lands as its own journey"; one of them, tracker17, is marked reached and signed
  off. What never ends there is the work that comes after, not the finish line. So the draft's
  reading, a condition that can be reached in a product with no fixed list of parts, is the one your
  own example uses, and it lets both halves of your answer stand. A finish line that could never be
  reached would leave the project with no terminus, which the finish-line skill does not allow ("A
  project reaches its finish line; unlike the instance's Michi, it is a terminus"). The draft leaves
  two cases after done unstated. First, where a part you want afterwards is built: the draft says it
  is a PRD revision, but not where its work is walked. Your example answers that: on this project, as
  a journey of its own, so reaching done does not close ka-desk. Second, a re-check that fails,
  because a later change sends you back to the terminal more often. The terminus has not changed, so
  this is a correction owed under upkeep, which KensaiApp's structure doctrine defines as "re-checks
  on a cadence, and corrections due when the world changes". This instance has no upkeep register
  yet; the doctrine has it written the first time a project hands over upkeep, so its absence now is
  expected and not a gap in the finish line.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **system/projects/ka-desk/finish_line.md** — `<CORE>/launchers/skill/launcher.sh project-finish-line ka-desk`
