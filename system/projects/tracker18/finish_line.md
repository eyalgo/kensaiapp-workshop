# Finish line — tracker18's "done"

*The **project**-level declaration: this project's **finish line** — the terminus that defines when the
product is done, set by the CPO. A **declaration**, not a queue. A project has **no Michi** (it serves
the instance's Way — `system/michi.md`). `project-stamp` stamps this into
`system/projects/tracker18/finish_line.md`. Upkeep that outlives done, such as a re-check on a cadence or a
correction when the world changes, does not keep the project open. It moves to the instance's upkeep
register, `system/upkeep.md` (`<CORE>/doctrine/setup/kensaiapp_structure.md` § App-level).*

---

tracker18 is done when **the owner can use it locally, easily, by themselves**. That is the same terminus
tracker17 reached (`system/projects/tracker17/finish_line.md`). The owner shows it by passing all four
bars on one run-through: works, simple to set up, simple to read, and shows the design. The owner
gave this answer in the project-setup interview on 2026-11-17
(`system/projects/tracker18/trail/finish_line/cycle-1.md` § 1.1). The four bars are the ones
`products/tracker18/docs/PRD.md` § Success Metrics says are "checked before the product is called done".

**Reached when** all four bars pass on one run-through:

1. **Works.** The owner runs Key Use Cases 3, 4 and 5 in the browser with no error and no wrong result.
   A right result is the one tracker17's rules give. The full automated suite passes, with its unit,
   integration and end-to-end layers all present. The same suite also passes with the machine's network
   turned off. That run also checks that every screen shows the design system's three type families,
   and that the tracker loads nothing from outside the machine (`products/tracker18/docs/PRD.md`
   § Success Metrics, **Works**).
2. **Simple to set up.** The owner starts from a fresh copy, on a machine with only the stated
   prerequisites, and follows only the written setup instructions. They reach the tracker open in the
   browser in no more than three commands and within ten minutes. Nothing along the way asks for an
   account, a key or a sign-up (`products/tracker18/docs/PRD.md` § Success Metrics, **Simple to set up**).
3. **Simple to read.** The owner reads the code cold and judges it simple. They also trace one Core
   Feature, picked at the time of the check, from the product definition to its code and its tests.
   They reach each step by following what the documents and the code point to, never by searching.
   Both are the owner's pass/fail calls (`products/tracker18/docs/PRD.md` § Success Metrics, **Simple to
   read**).
4. **Shows the design.** Both of its parts pass (`products/tracker18/docs/PRD.md` § Success Metrics,
   **Shows the design**):
   - The owner uses tracker18 and judges that it shows what Claude design can do, with depth, 3D, motion
     and effects as the tracker18 design system describes them. This is the owner's pass/fail call.
   - Every limit in `system/experience/visual_restrictions.md` and
     `system/experience/voice_restrictions.md` passes its own check on every screen. The checks run in
     both themes, Night and Day. They run with the machine's reduced-motion setting off, and again with
     it on.

**Where each bar is checked.** Every automated check in these bars passes in the release of Chrome and of
Firefox that is current on the day of the check, and in headless WebKit, Safari's engine, in place of
the released Safari. Headless WebKit stands in for the released Safari, so the automated checks do not
show what only the released Safari does. Safari stays a supported browser where the machine is a Mac,
and the owner may make each of their own pass/fail calls in any one of the supported browsers the
machine has, the released Safari included (`products/tracker18/docs/PRD.md` § Success Metrics, § UX
Notes, *Where people use it*, and § Out of Scope, *Automated checks in the released Safari*). The owner
ruled on 2026-11-23 that the checks use WebKit, because the released Safari stops whenever its window
loses focus and so cannot run unattended (`products/tracker18/docs/trail/prd/cycle-5.md` § 4.1). This
paragraph took that change from the PRD on a stand-in's answer, not the owner's
(`system/projects/tracker18/trail/finish_line/cycle-3.md` § 2.1). Edge was one of four supported
browsers until the PRD dropped it (`system/projects/tracker18/trail/finish_line/cycle-2.md` § 2.1).

**What this finish line does not require.** It does not require tracker18 to be published, or to be
tried by an outside reader (`system/projects/tracker18/trail/finish_line/cycle-1.md` § 1.1). tracker18 is
public anyway, because it is built in this public instance (`products/tracker18/docs/PRD.md`
§ Assumptions). The PRD also says the owner's own judgement stands in for an outside reader's until one
arrives. If an outside reader would judge the bars differently, the PRD says they "would need
revisiting" (`products/tracker18/docs/PRD.md` § Assumptions). That is a revision of the PRD, and it
reaches this finish line through the PRD. The PRD's re-check of the bars "again on every later release"
is upkeep after done, not a condition of it (`products/tracker18/docs/PRD.md` § Success Metrics).
