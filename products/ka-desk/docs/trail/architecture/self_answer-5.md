# Self-answer report — adr/ and nfdr.md

## Header

- **Companion:** products/ka-desk/docs/architecture_open_issues.md
- **Document:** products/ka-desk/docs/adr/ and products/ka-desk/docs/nfdr.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-09
- **Sources re-read:** None. The answer rests only on documents in this repository: the NFDR, the
  ADRs, `architecture_decisions.md`, the SRS at version 7 with its RN-28, the SDD § 6 S-1 and S-2, the
  FDR R-67 and R-92, and the SRS's answered companion, `trail/srs/cycle-6.md`, with its report
  `trail/srs/self_answer-8.md`.

## Items worked

### 3.1 — QC-35's no-network check can pass only by making a move, so it cannot pass on the read-only `look-and-read` slice, which offers no move

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** QC-35's check should change as the item's first way proposes. The obligation stays as it
  is, and only how it is checked changes. The addition is the wording: it follows the SRS's new AC-25
  ("each move the screen offers") and does not list the first slices' controls. It also covers a font
  host that never answers, and it adds the trace and a review note.

  *Seat.* The edit lands in QC-35, its § 10 row and a review note of this NFDR, which is the Principal
  Architect's. It changes how one of the NFDR's own constraints is checked. It commits nothing to a
  person, and I can name no ground I cannot see. The product call under it, that the first slice offers
  no move, is the owner's re-cut of 2026-12-08, already folded into SDD § 6. So it is mine to answer in
  the owner's seat. It does not widen the NFDR, because it asks QC-35 to ask less of a build with no
  move. It also cites what happened: the `development-specs` run for `add-an-instance-on-first-use`
  halted on it.

  *The upstream moved, and that settles the direction.* Since the item was raised, the SRS went to
  version 7 (commit `663ebb34`). AC-25 now reads "every part of the screen works in fallback
  typefaces, and each move the screen offers can be made", and SRS RN-28 says that on a build with no
  move, the check is every part drawn and working. QC-35 realizes AC-25 and NFR-17 in substance, though
  its trace names only FDR R-67. If QC-35 kept the move, the NFDR would ask for more than its source
  and block the slice the SDD puts first. FDR R-67 ("fully usable, showing fallback typefaces") and
  SDD S-1 ("offline, fallback typefaces draw every part"; "No move control and no answer field is
  shown") name no move either. The item's "Where it shows" quotes AC-25's old wording. That quote is now
  stale, but the item's point still stands, and the SRS change makes it stronger.

  *The item's proposal.* Its first way holds. Two parts of its form I did not take:
  - It lists the first slices' controls: adding and removing an instance, choosing a core,
    "Check again", copying a path, and the project view. Each later slice would then have to edit the
    list. "Every screen the delivered workflows have" and "each control it offers" say the same thing,
    and later slices join without an edit.
  - It says the move joins "once a move workflow is delivered". "Each move the screen offers" says the
    same thing without naming a slice, and it agrees word for word with AC-25. QC-45 already ties
    applicability to the delivered SDD workflows, so nothing new is needed there.

  *Against the settled record.* AC-2 still makes a move and sends an answer while the network is
  watched, and NFR-6's single destination is unchanged. Both are release checks on traffic, and
  QC-30 and QC-19 realize them, so QC-35 is not the only place a move meets the network. QC-45's
  required browser check stays `look-and-read.spec.ts`. QC-35's row runs the whole Playwright suite,
  so the no-network run can live in that file or beside it, and nothing in QC-45 moves. No ADR states
  how the no-network case is checked. ADR-0004 line 21 states only that the page reaches no network
  but the two typefaces, which does not change. So no record is superseded. QC-41's earlier answer
  (`self_answer-4.md`) does not bear on this item.

  *Failure paths.*
  - **Empty.** On a build with no move, the check still has content: every screen drawn in a fallback
    typeface, and every control it offers working. It does not pass with nothing asserted.
  - **Absent.** QC-35's own words say that the font stylesheet's failure blocks nothing. A blocked
    host that refuses at once is one kind of failure. A host that never answers is another: a
    captive or half-down network does that, and the item does not reach it. So the run blocks the
    hosts both ways. This adds nothing new to the obligation, because it is the existing words
    checked fully.
  - **Stale.** A move the server does not offer yet (FDR R-92, SDD RC-2) is not on the screen, so it
    is not in the check, and the check does not ask for it. When `pick-and-see` offers one, "each move
    the screen offers" includes it. The change that delivers it adds it to the run, under QC-35's gate
    at `development-implementation`.
  - **Refused.** If the server refuses a move made offline, the move still counts as "made" here. The
    screen showing the refusal is the move working, not the network failing. This reads it the way the
    SRS answer did.
  - **Concurrent.** Nothing here turns on two actors.

  *A defect found while reading, carried in the same answer.* NFDR version 6's `Version:` line reads
  "ADR-0010 supersedes ADR-0010 … the entries that traced to ADR-0010 now trace to ADR-0010". It means
  ADR-0003 in the first and third places, and RN-22 has it right. The fold of this item writes a new
  `Version:` line in its place, so the wrong text goes then. I named it in the answer rather than
  raising a second item, because the cycle this item already costs removes it.

  *What would have tipped it.* I would have chosen the item's second way, some other check for a
  build with no move, had the SRS kept "a move can be made". QC-35 could not then have dropped the move
  without diverging from its source, and the change would have been the CTO's. The SRS moved first, so
  the first way follows it.

  No field of the project's card is owed anything by this answer.

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot was skipped.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
