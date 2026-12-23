# Change request — 2026-12-23_draw-the-approved-scene

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain
(`core/launchers/change/launcher.sh <project>` → `core/tools/chain_development.py`) carries
through the pipeline. Lives at `system/projects/<name>/journey/tobiishi/<key>/change_request.md` (`<key>` =
`<YYYY-MM-DD>_<slug>`). The PM writes this when opening the Tobiishi, through `tobiishi-open`; `development-specs`
reads it as the pipeline's first input — it does **not** coin the key or scan a queue. **No `Project:`
field** — the project is implied by which project's `journey/tobiishi/` this sits in.*

---

**Request:** Make the scene behind the project view the approved scene. Today it is not: the owner tried the app and said "It doesn't look good", and the review beside the feedback lists where the drawing leaves the approved look (`system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md`, *The scene is not yet the approved scene* and *The mid-walk capture*). This change draws the scene as `products/ka-desk/docs/DESIGN.md` version 8 and the approved reference screens (`docs/proposals/2026-11-19_kensaiapp-management-app/material/`, at the instance root) draw it, from the same scene the core already gives:

- **The sun on the horizon, its turning rays and its dashed sun ring**, with their motions from DESIGN.md § *Motion* (rays 140s turn, ring 90s turn, sun 6s swell from scale 1 to 1.035). Today `web/src/view/scene.ts` draws none of them. The sun is the finish landmark and draws no finish words, because the finish line cannot be shown yet (station item 5).
- **No clouds**, by DESIGN.md RN-14: the clouds and their drift go, and nothing replaces them. The reference screens' clouds must not be put back.
- **No white road.** The stones are the path, lying on the tilted water along the reference's winding line, with the gate at their far end; an empty journey stays water and horizon only (UXD UX-S14).
- **The approved gate** — blue top beam, two yellow lanterns, and an opaque scene plate with the station's name — and **the approved post**, a thin dark post with a small white square on top, each standing where the reference places it rather than on one ground line.
- **The running stone drawn white, not dark**, with the running ball hopping on it; a dark stone stays the sign of a step not reached.
- **Each object keeps its place and side when another object appears or goes.** Today the stylesheet sets an object's side by whether its place among the scene's children is odd and its depth by its place divided by the count, so one new stone moves every other object at once; the feedback names this as the likely cause of the weird refresh the owner saw at a step switch.
- **The water lines at the approved weight** (a 2px line, not today's 6px), and the sea reaching the bottom and right edges of the scene with no strip of sky under it.

What must not be weakened, from the station's guardrail and the design: nothing in the scene asks for a move or takes input; the scene stays hidden from assistive technology, outside the keyboard order and carries nothing the panels do not also say (UX-A12); what the server does not give is never drawn as a guess, so no finish name, no seed rings and no steps the readings do not give are invented; every scene word sits on an opaque plate; Pause and macOS reduced motion still stop every motion, the new sun, ray and ring motions included, leaving the unturned resting pose; the live marks keep their keys and independent ages, and focus on the leading reading line and the reading order stay as the last unit left them.

Out of this change, and still the station's own for later units: a step-state change's movement in the scene and the word and movement when `read_change_step` or `read_walk_states` is withdrawn or returns (the two 2026-12-14 deferrals), the panels' remarks in the feedback (the station card's length, the home-folder path and folder names on screen, the unturned or scrolling long panel, the grouped "can't be shown yet" lines, the trail band's placement), narrow and 200% reflow and the offline typefaces, QC-36's warn lines, moving the motion assembly out of `motion/index.ts`, the two motion-rule tests, the SDD v11 desk-dispatch part, and the owner's real-Mac sign-off.

**Sizing decision.** The acceptance boundary is the drawn scene of the project view, one system responsibility: SDD § 6 S-1's "approved look (scene with depth …)" (station item 5) as DESIGN.md version 8 gives its objects and their ambient motions, and UXD UX-S14. Every item above is an unmet obligation of that one drawing — the objects, their placement, their motions and their stillness under Pause — so they stay together; the panels and the state transitions are other responsibilities and stay out. Red when it opens: none of the product's committed cases; the new cases this change adds (the sun, rays and ring drawn and moving, no clouds, no road, the gate's plate, stable places when an object is added) start red and the change turns them green.
**Category:** feature
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's item 5 asks for the project view "in the approved look (scene with depth, panels, trail band)", and this change adds the sun, rays, sun ring, the gate's name plate and their motions, which the scene does not draw today, and changes where every scene object stands — new observable behaviour, so `changing`, and adding behaviour makes it a `feature`. Full lane: the placement rule and the reference's geometry need a spec and a design to settle; the request does not give exact values for every object.
**Size:** not shown — no plan exists yet, so no task's load can be set against a run's room. Estimate: about 15–25 files (the scene module and stylesheet, the motion timings and ambient module for the sun, rays and ring, their unit and end-to-end tests, a Behave scenario, possibly the core's scene type for the gate's name), few of them new, mostly reworking files that are there. Set beside `2026-12-10_draw-the-scene-and-the-turned-columns` (32 files, 10 new) and `2026-12-10_set-the-scene-moving-and-let-it-stop` (96 files, 38 new), it is not clearly bigger than either, so it stays whole. The largest piece that must land whole is the placement rule, because every object's drawing depends on it.

---

> One change = one `change_request.md`. The chain finds the single active `journey/tobiishi/<key>/` and carries it on the full lane: specs → spec-review → spec-fold → red-behaviour → design → plan (only when the design's `Needs a plan:` line reads `yes`) → content → implementation → changelog → code-integrity → security → close → audit → seal, then sealed to `journey/tobiishi/trail/` on merge.

**Sealed:** 2026-12-23 — accepted; merged to `main` via `--no-ff`.
