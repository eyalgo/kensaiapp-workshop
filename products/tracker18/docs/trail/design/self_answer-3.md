# Self-answer report — DESIGN.md

## Header

- **Companion:** products/tracker18/docs/DESIGN_open_issues.md
- **Document:** products/tracker18/docs/DESIGN.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - CSS View Transitions Module Level 2, editor's draft (`https://drafts.csswg.org/css-view-transitions-2/`),
    re-read 2026-11-17. § 12.5.1.2 skips any running view transition on the old document before it
    sets up the outbound one, and notes that "any running transition would be skipped when the
    document is ready to unload". § 12.5.1.5 captures the old state from the elements as they are
    drawn on the document, each at its "current visual position", before the transition's own
    pseudo-elements exist. § 2.1 rests on both.
  - Chrome for Developers, cross-document view transitions
    (`https://developer.chrome.com/docs/web-platform/view-transitions/cross-document`), re-read
    2026-11-17. The old snapshot is taken after `pageswap` fires, "right before the old snapshots get
    taken". Chrome and Edge support these transitions from 126, Safari from 18.2, and Firefox does not.
    That matches what SDD § 4 MO-5 states.

## Items worked

### 2.1 — A second press on a travelling slab starts the next travel from the slab's landing place, not "from where it is"

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** I confirm the re-cut. The sentence in `DESIGN.md` § Motion that says a travelling slab
  "turns from where it is" describes a move the product never draws, and the item's replacement
  describes the move it does draw. I add two things the draft leaves out.

  **The seat is this document's.** The edit lands in `DESIGN.md` § Motion. It commits no person,
  money or outside party. Whether a slab may change course mid-air is a call about how the product
  moves, and that is the CDO's to make in this document. I looked for a reserved taste call by the
  owner and found none I could name. The UXD, which sets the experience, asks only that "the slab
  heads for where that second move leads" (UX-F4, UX-I11). The mid-air redirect appears only in this
  document and in the design system's `LaneMove/README.md`. The instance's own statement, that its
  products move "as far as Claude design takes them", pushes toward more motion. It does not reserve
  this particular call, and § 9 TO-2 of the SDD already weighs its cost.

  **The draft holds, for the reason it gives.** I checked the mechanism at the source and did not
  rely on the SDD's account of it. The draft says a second press is a new navigation that skips the
  running transition and captures the live landing page, where the slab already stands in its new
  lane. The CSS View Transitions Level 2 draft says exactly this. Leaving a document skips any
  running transition (§ 12.5.1.2), and the old state is captured from the elements as drawn, each at
  its "current visual position" (§ 12.5.1.5). The transition's own animated layer does not exist yet
  at that point, so the mid-air position the operator was looking at is not in the capture. So under
  the SDD's travel, every browser that draws it starts the second travel from the landing lane. The
  draft is also right that the design system's README asks for two things that cannot both hold in a
  server-rendered app: "a second press mid-flight redirects the slab from where it is" and "do this
  with a cross-document view transition". Keeping the first means the SDD's § 2 fourth row, a
  script that carries the slab's position across the page load in browser storage. The SDD declines
  it in § 9 TO-2, because tracker17's RT-7 forbids that state. That reason holds, and a mid-flight
  press can only happen in the 520 ms (`dur-slow`) of one travel, so the visible loss is small.

  **Addition 1: the sentence covers any press, and says what is seen.** The draft re-cuts the
  sentence for a press on the travelling slab. The rule it replaces opens with "A press during any
  move", and a press on another slab, or on any control, during a travel also leaves the page. The
  spec skips the running travel in that case too. So the re-cut says that the running travel ends at
  the press and that the next travel starts from the lane the slab landed in. It also says what the
  operator sees: a slab pressed mid-flight is seen back at its landing lane as the new travel
  begins. With the one script present, the travel ends at the press itself (SDD § 4 MO-3). Without
  the script, the travel ends when the page is left. In both cases the next travel starts from the
  landing lane, and the sentence holds either way. The rest of the bullet is unchanged: the press acts
  on the saved state, and an entrance ends at the operator's first input.

  **Addition 2: the departure gets its review note.** The Traceability table's first row says that
  "RN-2 to RN-22 state every departure and its reason" from the design system. This re-cut departs
  from `LaneMove/README.md` on the mid-air redirect, so the fold adds a review note with the reason
  above. Without it, the Traceability claim would be false once the sentence changes.

  **The failure paths.** *Refused:* a second move the rules refuse, or one that fails to save, does
  not travel (UXD UX-F4), so the slab stays in its landing lane, and the re-cut says nothing that
  contradicts this. *Concurrent:* several presses in quick succession each leave the page, so each
  skips the travel before it, and the last saved state is the one drawn. A move into a lane the
  status filter hides is an exit, not a travel (UX-F4), and it starts from the landing lane too.
  *Absent:* Firefox draws no cross-document transition today, so there is no travel and no mid-air
  position. The slab fades into its lane (§ Motion, reduced motion; SDD § 4 MO-5). Under reduced
  motion nothing travels, and while motion is paused the travel still plays and the re-cut applies
  as written. *Not covered here:* whether a pointer press reaches the live page during a travel in
  Chrome, Edge and Safari. That is SDD § 11 R-1, the SDD's own open question, which its
  `slab-travel` test settles. It concerns how the press arrives, not where the next travel starts,
  so it changes nothing in this answer.

  **Earlier answers.** This item was opened by the run that answered the SDD's companion item 2.2,
  which confirmed the cross-document travel and its two visible results. This answer agrees with
  that one and rests on it. That answer has not yet been folded into the SDD, so the SDD's MO-4 and
  MO-5 still read "proposed". If the owner were to override it in favour of a script-drawn travel,
  the original "from where it is" would become reachable and this re-cut would have to be reversed.

  **Close call.** I came close to leaving this item for the owner, as a taste call on the product's
  signature move. What tipped it is that the UXD's requirement is already met, and the only thing
  given up is wording that went past the UXD. Keeping that wording has a structural cost, which the
  SDD names.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design tracker18`
