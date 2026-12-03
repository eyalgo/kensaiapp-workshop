# Self-answer report — UXD.md

This report records how a `companion-self-answer` run answered the UXD's open-issues file in the
owner's place, with nobody present. The UXD is ka-desk's experience document, which the CDO writes
from the PRD. It gives each item's verdict and the reasoning behind it, names the item left for the
owner with the answer this run would have given, and lists the companions it opened on other documents
and the runs now owed.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`, version 1
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:**
  - The journey server's own description, the shared core's
    `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description and tool list, read
    2026-12-03. It starts and stops five of the owner's launchers: walk, change, build-idea,
    product-docs and prd-and-finish-line. Its move for dropping a change, `ask_tobiishi_drop`, takes
    a `reason`. Items 2.2 and 2.3 rest on this.
  - Apple's guide "Use apps in full screen on Mac"
    (`https://support.apple.com/guide/mac-help/use-apps-in-full-screen-mchl9c21d2be/mac`), and "Work in
    multiple spaces on Mac" (`https://support.apple.com/guide/mac-help/work-in-multiple-spaces-mh14112/mac`),
    read 2026-12-03. An app in full screen appears in a space of its own. Item 2.5 rests on this.

## Items worked

### 2.2 — Starting and stopping the walk read as your own moves, not as asking a role

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** raised upstream
- **Why:** The wording is right, and it cannot stand until the PRD moves, so the change is raised on
  the PRD. The draft's ground holds. The walk is one of the owner's own launchers, and the journey
  server starts and stops five of them. No single role owns a launcher, because it runs many steps,
  each under its own role (the server's description, above). The PRD already calls them "the owner's
  launchers" (PRD § Dependencies / Integrations). So "Ask the PM to stop the walk" would name a role
  that does not stop it. The approved look writes "Stop the walk" in the owner's voice on its running
  and waiting screens (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/`).

  Check 3 is what sends it upstream. The PRD says every move is "phrased as asking the role that owns
  it" (PRD § Core Features, *Every journey move from the screen*). The FDR's R-40 and the SRS's FR-42
  copy that as "Ask the <role> to <move>". The draft says that if overridden "the PRD's rule stays as
  written". It does not say that confirming it breaks that rule, and all three settled documents with
  it. A UXD answer that needs a settled rule to move is a change to that rule. So the answer is written
  on the PRD's companion as a carve-out for the owner's launchers
  (`products/ka-desk/docs/PRD_open_issues.md` § 2.1). Once the PRD takes it, the FDR's R-40 and the
  SRS's FR-42 are owed the same carve-out.

  Check 2 found the draft answers a smaller question than the document needs. It covers the walk
  alone, and the same holds for all five launchers. The answer in the slot widens it. It also found a
  false claim in the supporting text, which the fold should correct. UX-I1 says "Start the walk" and
  "Stop the walk" read "as the approved look shows". The approved look shows only "Stop the walk"; no
  reference screen offers a start.

  Check 4: the PRD's bar *Moves go through their owner* says the screen names the role for every move
  made. For a launcher, the one who made the move is the owner, and the UXD's "You started the walk"
  names them. Each step's role is named as the step runs (UXD UX-F2). I was close to "confirmed with
  addition", and I would have taken it only if the PRD's rule could be read as already allowing the
  owner's voice. The FDR's literal form "Ask the <role> to <move>" rules that reading out.

### 2.3 — Only stopping the walk and dropping a change ask for confirmation; every other move is one press

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right, and it is the UXD's call. It is an interaction pattern that binds only
  this document. The PRD sets the bar it must meet, that acting feels effortless (PRD § UX Notes, *What
  must feel effortless*), and is silent on which moves ask first. Asking only before a move that ends
  running work holds for the reason given. ka-desk cannot take a move back, because it never writes the
  journey (PRD § Out of Scope), so the question before the press is the only guard.

  Three additions. First, check 2 found the draft names two moves where the reason covers a class. The
  journey server can stop any of the five launchers, not only the walk (the server's description,
  above). So the rule is "a move that ends work already running asks first", which covers stopping any
  launcher and dropping a change. Second, check 4 found the drop under-specified. The server's drop
  move takes a `reason`, so the confirmation has to collect one. It holds a labelled field, offers
  "Drop the change" only once the field holds text, and keeps that text as an answer's text is kept
  (UXD UX-I6). Third, a default is a design decision, and the draft left two unstated. Focus lands on
  the choice that keeps the work, and Escape chooses it, so a stray Enter or Escape never ends a run. On
  the failure paths, a new reading that shows the move gone closes the confirmation and says why (the
  concurrent case: the walk ended by itself). A lost server withdraws it with every other move (UXD
  UX-I9).

### 2.4 — The header says "No journey yet" or "Not read yet" when none of its three states is true

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** raised upstream
- **Why:** The two words are right, and the documents that still say "Resting" are where the change
  lands, so it is raised on them. A project with no journey is not resting. The PRD has the screen say
  such a project has no journey yet, rather than show an empty one (PRD § UX Notes, *A project with no
  journey*). A project never read has no state ka-desk can know. "Resting" would claim that nothing
  waits and nothing runs, against the PRD's goal that the screen tells the truth about the disk (PRD
  § Goals). The approved look draws only the three states it shows, so the two words depart from
  nothing in it.

  Check 3: the SRS's FR-32 and AC-21 make "Resting" the word whenever nothing waits and no walk runs,
  as the draft says. The FDR's R-26 does the same, from `fdr_decisions.md` D-2, and the draft does not
  name it. That omission is an error in the item's supporting text, recorded here for the fold. Both
  are settled, and the UXD's words need them to move. So the change is written on each one's companion
  (`products/ka-desk/docs/SRS_open_issues.md` § 2.1 and `products/ka-desk/docs/fdr_open_issues.md`
  § 2.1). The slot here confirms the UXD's words and points there. The PRD needs no change: its header
  sentence lists the three words of its three reference screens, and its own no-journey state supports
  the first new word.

  Check 4 found one case neither word covers. Before the journey server gives what waits, which is on
  the PRD's gate list, "Resting" would claim that nothing waits when ka-desk cannot know. The first
  release that meets the PRD comes after that gate (PRD § Success Metrics, its opening paragraph), so
  the case reaches only builds made before it. I named it rather than invent a sixth word for it.

### 2.5 — ka-desk opens filling the screen, and "no scrolling" is read on that window

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds for the reason it gives. ka-desk keeps the list of instances and the
  project last open, and nothing else (PRD § Data & Privacy). The NFDR names every key its settings
  file holds, and no window size is among them (`products/ka-desk/docs/nfdr.md` QC-29). So ka-desk
  cannot reopen at the size it was left at, and a full window gives the size-dependent bars one size to
  be read on. This binds only the UXD, and no ground I cannot see bears on it, so it is the UXD's call.

  Two additions. "Fills the screen" has two meanings on a Mac, and one breaks the UXD's own context.
  macOS's full-screen mode puts an app in a space of its own (Apple's guide, above), while UX-U1 places
  ka-desk beside coding-agent sessions and other windows. So the window is an ordinary one sized to the
  visible area the menu bar and Dock leave, which the owner can resize at once. Second, the bars "with
  no scrolling" are read on that window on the owner's own Mac. A bar that fails there fails, and the
  window is not resized to pass it. A smaller window keeps what waits first and on screen (UXD UX-I18).
  Text enlarged to 200% reflows to one column (UXD UX-A11), so the small and enlarged cases are
  already covered.

### 2.6 — Pausing motion lasts until ka-desk closes; each launch starts with motion on

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds for the reason it gives. Remembering the pause would be a third thing kept,
  and the PRD allows two (PRD § Data & Privacy). The NFDR's settings file holds no pause
  (`products/ka-desk/docs/nfdr.md` QC-29), which matches. macOS's reduced-motion setting already gives
  the owner a lasting way to stop motion, and the PRD requires ka-desk to honour it (PRD § Core
  Features, *Motion that can be stopped*). An owner who needs motion off from the first frame of every
  launch has it there.

  Check 4 found two paths the draft does not reach, and the addition covers both. Turning the pause
  control off while macOS's setting is on must not start motion, and "Motion reduced by macOS" stays
  beside the control. Otherwise the control would claim motion is on when nothing moves. The second is
  the stale case. A change to the macOS setting while ka-desk runs takes effect at once, with no
  restart, so the screen never follows a setting the owner has already changed.

## Left for the owner

### 2.1 — On a resting project, "Nothing waits on you" keeps the first place, and the next move comes second

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** This is a departure from the approved look, and the PRD reserves that for the owner by
  name. "Neither departs from the approved look without the owner's word" (PRD § UX Notes, *The look is
  the approved look*). The approved look's resting screen drops the waiting part and puts "Next move"
  first. The UXD keeps "Nothing waits on you" first. The draft rests on the PRD's rule that an empty
  part keeps its place (PRD § Core Features, *The project view*). That rule looks like the owner's word,
  but it is not. It came from round 2 of the PRD's answers, which a stand-in gave, not the owner
  (`products/ka-desk/docs/trail/prd/cycle-2.md` § 2.1, answered through
  `products/ka-desk/docs/trail/prd/self_answer-1.md` § 2.1). The PRD cites that round as
  owner-confirmed, and that misattribution is raised on the PRD's companion
  (`products/ka-desk/docs/PRD_open_issues.md` § 2.2). The FDR's R-20, and its example row "Nothing
  waits and the server can say so", restate the same rule, so they carry no word of the owner's either.
  The stand-in's earlier answer on the PRD already said a departure is made "in the owner's answer to
  an item the CDO raises" (`products/ka-desk/docs/trail/prd/cycle-6.md` § 2.1). This is that item. A
  stand-in answering it would be the very thing the PRD reserves.
- **The answer I would have given:** confirm. Keep "Nothing waits on you" in the first place on a
  resting project, with "Nothing is running" and the next move second. Four grounds, in order of
  weight. First, the PRD's success bar puts the keyboard's first stop on what waits (PRD § UX Notes,
  *Readable for everyone who uses it*). A waiting part that is always there keeps that stop, and the
  screen's top-left, in one place across all three states. Second, the running screen in the approved
  look already keeps the empty waiting part ("Waiting on you 0", "Nothing waits on you"). So the
  resting screen is the odd one of the three, not the rule. Third, the approved look says the resting
  screen was drawn as a sample, because tracker18 had a seed picked that day
  (`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md` § *What in the reference
  screens is real and what is a sample*). Its layout is approved, but it was not drawn from a project
  that was resting. Fourth, a resting project that gains a waiting item would otherwise swap its first
  panel for a different kind of panel, which is a larger movement than the item appearing in a place
  that was already there. What would tip me to override: if the owner wants the resting screen to read
  as an invitation to act, with the next move as the most prominent thing. The PRD's bars allow that,
  because *What waits is first* applies only when something waits. If the owner overrides, the PRD's
  § UX Notes gains the exception first, as the item says.

## Skipped

None this run.

## Companions opened

- **products/ka-desk/docs/PRD_open_issues.md** — **opened** — companion to `PRD.md`, landed in commit `0a091d9b`
- **products/ka-desk/docs/SRS_open_issues.md** — **opened** — companion to `SRS.md`, landed in commit `1d2abd12`
- **products/ka-desk/docs/fdr_open_issues.md** — **opened** — companion to `fdr.md`, landed in commit `b80e72bf`

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
- **products/ka-desk/docs/PRD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk PRD`
- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk SRS`
- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk FDR`
