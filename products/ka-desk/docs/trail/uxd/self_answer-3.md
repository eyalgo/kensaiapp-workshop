# Self-answer report — UXD.md

This report records how a `companion-self-answer` run answered the UXD's open-issues file in the
owner's place, with nobody present. The UXD is ka-desk's experience document, which the CDO writes
from the PRD. One item on the file was still open, and this run left it for the owner, with the answer
it would have given. Three items were already answered by an earlier run and wait for the UXD's next
fold.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`, version 2
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:** None. The one answer this run reached rests only on documents in this
  repository: the PRD, the UXD and the approved look's `material/README.md`, each read again on
  2026-12-03.

## Items worked

None this run.

## Left for the owner

### 2.1 — On a resting project, "Nothing waits on you" keeps the first place, and the next move comes second

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** Either answer to this item departs from something that only the owner may change. The PRD
  keeps every departure from the approved look for the owner by name: "Neither departs from the
  approved look without the owner's word" (PRD § UX Notes, *The look is the approved look*). The
  approved look's resting screen drops the waiting part and puts "Next move" first. The UXD keeps
  "Nothing waits on you" first, so confirming the draft is that departure. Overriding it instead
  breaks the PRD's rule that an empty part keeps its place, which then needs an exception the PRD
  does not hold.

  Nothing has changed since the last two runs left this item (`trail/uxd/self_answer-1.md` and
  `trail/uxd/self_answer-2.md`, § 2.1). No commit has touched ka-desk since the last one. The PRD is
  still version 6. Its rule that an empty part keeps its place still cites round 2 as the owner's
  (PRD § Core Features, *The project view*). A stand-in gave that round's answers, not the owner, and
  the correction is answered on the PRD's companion but not yet folded (`PRD_open_issues.md` § 2.2).
  So neither side of this item rests on the owner's word yet. A stand-in confirming it would make the
  very call the PRD keeps for the owner.

  None of the three answers already on the file depends on this one. 2.7's words go in the header,
  2.8's starts and stops sit in the second part, and 2.9 is about a confirmation's focus. Each holds
  whichever way the owner answers 2.1.
- **The answer I would have given:** confirm. Keep "Nothing waits on you" first on a resting project,
  with "Nothing is running" and the next move second. Four reasons, strongest first. First, the PRD
  puts the keyboard's first stop on what waits (PRD § UX Notes, *Readable for everyone who uses it*).
  A waiting part that is always there keeps that stop, and the screen's top left, in one place in
  every state (UX-I14). Second, the approved look's running screen already keeps the empty waiting
  part with "Nothing waits on you", and the PRD names that state from it (PRD § UX Notes, *A walk runs
  and nothing waits*). So the resting screen is the one that differs from the other two. Third, the
  approved look's resting screen as a whole is a sample: tracker18 had a seed picked that day
  (`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md` § *What in the reference
  screens is real and what is a sample*). Its layout was approved, but it was not drawn from a project
  that was resting. Fourth, if a resting project then gets a waiting item, the first panel would
  change to a different kind of panel. That is a bigger change on screen than an item appearing in a
  place that was already there.

  What would make me override: the owner wanting the resting screen to read as an invitation to act,
  with the next move as the most prominent thing. The PRD allows that, because its bar *What waits is
  first* applies only when something waits. If the owner overrides, the exception goes into the PRD's
  § UX Notes first, as the item says.

## Skipped

- **2.7 — The header does not read "Resting" while the journey server does not give what waits** —
  its slot was already filled by an earlier run (`trail/uxd/self_answer-2.md` § 2.7), and it waits for
  the UXD's next fold.
- **2.8 — The words for starting and stopping the four launchers other than the walk** — its slot was
  already filled by an earlier run (`trail/uxd/self_answer-2.md` § 2.8), and it waits for the UXD's
  next fold.
- **2.9 — When a confirmation closes because its move went away, focus moves to the line that says
  why** — its slot was already filled by an earlier run (`trail/uxd/self_answer-2.md` § 2.9), and it
  waits for the UXD's next fold.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
