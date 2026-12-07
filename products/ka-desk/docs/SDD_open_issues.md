# SDD open issues — ka-desk

Companion to `SDD.md` version 3. Answer inline in the **Keep or re-cut** slot, commit this file, then re-run `product-sdd`. The run preserves the answered file in `docs/trail/sdd/` before folding it. Its removal is the done signal.

The CTO drafted the proposal; the **Seat** field names who decides it. Your direction is already folded: complete workflows, starting with one small viewing-and-action loop (`trail/sdd/cycle-2.md:L25`). This question concerns the exact cuts only.

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

None.

### 2.1 Remove the resolved experience-alignment obligation

> Raised by this companion-self-answer run on 2026-12-07; no producing run wrote this item. Reading SDD review note RN-13 against the current experience document exposed a resolved correction still presented as owed.

- **Raised by:** CTO
- **Seat:** cto
- **Drafted into the SDD:** RN-13 still asks for the experience document's blanket water-edge restrictions to be aligned (`products/ka-desk/docs/SDD.md:L511`).
- **Proposed correction:** Remove that outstanding alignment obligation and point to the current experience requirements. Keep the SDD's reference baseline and quieter continuing motion requirements unchanged.
- **Rationale:** Checked 2026-12-07: UXD version 5 permits the reference water strokes' soft edges and requires quieter continuing background motion (`products/ka-desk/docs/UXD.md:L421-L435`; UX-I7 at L390). Those requirements agree with the SDD's own conditions (`products/ka-desk/docs/SDD.md:L211-L215`). This is resolved document consistency, not a new visual preference.
- **If overridden:** Identify a remaining conflicting clause before retaining an obligation to revise the experience document. Do not treat this correction as acceptance of the first-workflow proposal in item 3.2.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

### 3.2 Confirm seed picking as the first loop and the six expansions

- **Raised by:** CTO
- **Seat:** cpo
- **The cut as drafted:** `pick-and-see` opens one instance's project, asks the PM to pick when offered, and shows the confirmed result. Necessary setup, settings integrity, recovery and duplicate exclusion are inside that workflow. Six separate expansions follow: `run-and-stop`, `answer-and-follow`, `advance-journey`, `find-and-copy`, `switch-and-continue` and `install-and-use`. Each has a complete observable bar and explicit fence in SDD § 6. The later six depend on the first working app, but their displayed order is a preference, not a chain of dependencies.
- **The alternative cut:** Start with a `follow-and-stop` workflow: open a project with an existing run, observe it, ask to stop it, and observe the end. Then add seed picking and the other role moves, launcher starts, answers, list reach, instance switching and installation as complete workflows. This also follows your settled direction; it chooses controlling existing work as the first value instead of asking for a seed pick.
- **What changes if it moves:** The proposed first loop requires seed-pick eligibility and request reconciliation. The alternative requires authoritative launcher liveness, stop eligibility and end observation from the start. The initial app boundary and the dependencies in SDD § 7 move with the chosen first workflow. Neither option relaxes truthful outcomes, duplicate exclusion or the final PRD acceptance bars.
- **Why it is yours to call:** You asked the CTO to propose the exact cuts (`trail/sdd/cycle-2.md:L25`). Seed picking is proposed because one role intent and one observed result test both directions without the full launcher lifecycle. Which first workflow is worth receiving, and whether the six expansion boundaries are useful, are product-value calls. SDD § 6 contains the concrete proposal for review; RC-1 records what changed.
- **Keep or re-cut:**

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
