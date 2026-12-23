# Change request — 2026-12-14_start-keyboard-reading-on-the-leading-line

**Request:** When I open a project, put keyboard focus on the line that leads its reading, with the focus mark visible immediately. In this read-only slice, that is “Nothing waits on you that ka-desk can show”, rather than a path's copy button. Keep keyboard use working during the panels' entrance, through live readings and when the project list closes. This delivers the focus part of the open station's item 8, under UX-I14 and UX-I19 (`products/ka-desk/docs/UXD.md:448,458`; `ka-desk · shukuba · 2026-12-08_look-and-read`, Reached when, item 8).
**Category:** bug
**Behaviour:** changing
**Lane:** full
**Classified because:** The first focus target changes from the first button selected by `products/ka-desk/web/src/view/project-view.ts:207` to the leading waiting line required by `products/ka-desk/docs/fdr.md:224` and `products/ka-desk/docs/UXD.md:448`; this repairs an existing keyboard contract.

## The change

Make opening the project view start keyboard reading at the leading line supplied by the view, before entrance motion starts. For S-1's partial waiting information, use the existing qualified waiting line; do not invent a waiting item or infer that nothing waits. UX-I14 owns the other information states; implement only forms this slice actually receives (`products/ka-desk/docs/UXD.md:448`; `products/ka-desk/docs/SDD.md`, § 6 S-1).

The target must be an accessible reading target with a visible focus mark, rather than a decorative container or a fabricated action. Tab then reaches the existing controls in UX-I14's order, with the header following the reading parts. Enter, Space and Escape keep their existing meanings; add no positive tabindex, single-key shortcut, move control or answer field (`products/ka-desk/docs/UXD.md:448,469`; `products/ka-desk/docs/fdr.md:223-225`; `ka-desk · shukuba · 2026-12-08_look-and-read`, Guardrail).

Keep the focused line and its complete focus treatment visible from the first frame. The panel holding focus keeps the specified entrance rise at full opacity, and first input finishes entrance motion without consuming that input. Pause and reduced motion keep focus visible with no movement. Keep the existing design's 2px paper separator and 3px ink ring, with no clipping or covering by the scene or turned columns (`products/ka-desk/docs/DESIGN.md:445-451,527-539`; `products/ka-desk/docs/UXD.md:458,469`; `products/ka-desk/docs/fdr.md:217`).

An ordinary poll, age update, lost reading or recovered reading must not steal focus or scroll from a surviving target. When a focused item disappears, keep the replacement-focus rule. Escape from the project list returns focus to its opener; a successful opening through that list places focus at the project's leading line, including reopening the same project (`products/ka-desk/docs/UXD.md:445,448`; `products/ka-desk/web/src/view/list-layer.ts`, dismiss/update and focusProject contract; `products/ka-desk/web/src/view/project-view.ts:85-130`).

## Diagnosis and places to read

The project view's `firstControl` chooses its first button, falling back to the whole section, and the renderer focuses that result when replacing a body; the same callback is used after a project opens from the list (`products/ka-desk/web/src/view/project-view.ts:207`; `products/ka-desk/web/src/view/renderer.ts:95,122`). The renderer already places focus before calling the entrance, and the entrance already distinguishes the panel holding focus; preserve those contracts while repairing the target (`products/ka-desk/web/src/view/renderer.ts:122-140`; `products/ka-desk/web/src/motion/entrance.ts:42-61`).

Read `products/ka-desk/web/src/view/project-view.ts`, `renderer.ts`, `list-layer.ts`, `panel.ts` and `products/ka-desk/web/src/style.css` for the repair. Keep screen meaning in the core and focus/content in the renderer; every animation stays in the motion module, with no framework or server contract change (`products/ka-desk/docs/SDD.md`, § 3 view-renderer and motion-controller seam; `products/ka-desk/docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, Decision; `products/ka-desk/docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, Decision).

## Acceptance and proof

Verify the whole keyboard-opening operation, rather than only the target selector:

1. A successful first opening focuses the actual qualified waiting line before entrance starts, even when later parts contain copy buttons. Focus and its full ring are visible during entrance; immediate keyboard input works and finishes the entrance.
2. With pause on and, separately, reduced motion on, the same opening target and keyboard order hold without animation.
3. Tab follows the existing reading controls and then the header; the scene has no keyboard stop. Use the actual offered controls, without adding future slice controls.
4. Success through the project list, including reopening the same project, returns to the leading line. Escape without opening returns to the opener. A refused opening retains the field and the server's refusal, without moving into the project view.
5. Polls, mark ages, reading loss and recovery preserve a surviving focused target and scroll; removing a focused item hands focus to its replacement. Check both the initial reading target and a later copy control.

These are the completion conditions of UX-I11, UX-I14, UX-I19, UX-A5 and FDR R-124/R-126, applied to this slice (`products/ka-desk/docs/UXD.md:445,448,458,469`; `products/ka-desk/docs/fdr.md:188,217`). Add discriminating UI tests under `products/ka-desk/web/tests/ui/` and browser proof through the existing test build under `products/ka-desk/web/tests/e2e/`, including the named S-1 browser spec; prove the new opening assertion fails against the old selector. Keep existing focus replacement, list, motion and scene checks green. Use NFDR § 9's prescribed layers and environments; browser proof does not stand in for the owner's native Mac check (`products/ka-desk/docs/nfdr.md:632-654`; `products/ka-desk/docs/SDD.md`, § 6 S-1 Machine bar).

## One honest merge and lane

The acceptance boundary is opening an already-readable project for immediate keyboard reading, including its entrance, list return and live-focus preservation. Its source is S-1's focus clause and UX-I14/UX-I19, not a general accessibility sweep (`products/ka-desk/docs/SDD.md`, § 6 S-1; `products/ka-desk/docs/UXD.md:448,458`). Keep the repair and all five proof cases together in one flow. The red-to-green case is the opening-target assertion against the current first-button selector; no executed baseline result is claimed, and no known red is assigned to a later change (`products/ka-desk/web/src/view/project-view.ts:207`).

The lane is full: the focus-target representation and complete keyboard progression need specification/design, and proof touches entrance timing, failing small-lane clauses 2 and 5. Clauses 1, 3, 4 and 6 are assessed against the bounded result above, the source diagnosis, the existing renderer/motion area and the cited product requirements; they do not override those two failures (`<CORE>/doctrine/flow/development_flow.md`, § The small lane).

## Scope and fit

FDR verdict: in-scope — this repairs R-65/R-109 while preserving R-124/R-126, with no FDR edit (`products/ka-desk/docs/fdr.md:188,217,224-225`). The destination remains the project's PRD success bars, through the open S-1 station (`system/projects/ka-desk/finish_line.md`, Done is every success bar in the PRD; `ka-desk · shukuba · 2026-12-08_look-and-read`).

Preserve the station's read-only boundary, server-owned facts, unavailable-state wording and Behave close. No folder-derived list or state, journey writes, offered move, answer field, installer or later delivery slice belongs in this change (`ka-desk · shukuba · 2026-12-08_look-and-read`, Guardrail). Keep the live mark keys and independent ages intact. Reflow/offline-font work, scene/availability transitions, logging, motion-module cleanup, architecture-test/card work and owner sign-off stay outside this keyboard-opening operation (same station, dated refine notes and Reached when).

Context inventory: SDD, FDR, ADR directory and NFDR are present under `products/ka-desk/docs/`; the relevant owners are cited above. Language resolution: the project's Languages field selects Rust and TypeScript at step 1; both packet routers were opened, with the proposed production repair confined to the TypeScript surface (`system/projects/ka-desk/project.md`, Languages; `<CORE>/doctrine/engineering/languages/rust/README.md`; `<CORE>/doctrine/engineering/languages/typescript/README.md`).

**Sealed:** 2026-12-23 — accepted; merged to `main` via `--no-ff`.
