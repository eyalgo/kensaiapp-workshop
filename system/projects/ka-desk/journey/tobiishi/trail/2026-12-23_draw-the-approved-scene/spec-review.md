# Spec review: 2026-12-23_draw-the-approved-scene

Read at c342e2a5.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 927ddac26895723f

**Findings:** 6

## Coverage map

### The request

- `change_request.md` L14: "The sun on the horizon" → CP-541, `change_spec.md` L37: "the scene draws the sun: a disc filled with {colors.finish} (`#FFC83D`) with a 2px {colors.ink} outline, centred left to right in the scene, its centre on the horizon line"
- `change_request.md` L14: "its turning rays" → CP-542 and CP-558, `change_spec.md` L38: "the scene draws its rays: straight, hard-edged rays radiating from the sun's centre"; L63: "The rays make one full turn about the sun's centre every 140s, linearly, without end."
- `change_request.md` L14: "and its dashed sun ring" → CP-543 and CP-558, `change_spec.md` L39: "the scene draws the sun ring: a dashed {colors.ink} circle centred on the sun's centre, larger than the sun"; L63: "The sun ring makes one full turn about the same centre every 90s, linearly, without end"
- `change_request.md` L14: "(rays 140s turn, ring 90s turn, sun 6s swell from scale 1 to 1.035)" → CP-558, `change_spec.md` L63: "the sun swells from scale 1 to 1.035 and back over 6s, ease-in-out, without end"
- `change_request.md` L14: "The sun is the finish landmark and draws no finish words" → CP-541, `change_spec.md` L37: "The sun carries no word, and the scene draws no finish bar and no finish label anywhere"
- `change_request.md` L15: "the clouds and their drift go, and nothing replaces them" → CP-544, `change_spec.md` L40: "The scene draws no cloud and nothing that drifts. Above the horizon the sky is the flat {colors.sky} plane, with the sun, its rays and its ring as its only drawn things"
- `change_request.md` L15: "The reference screens' clouds must not be put back." → CP-544, `change_spec.md` L40: "(DESIGN RN-14, which outranks the reference screens' clouds)"
- `change_request.md` L16: "No white road." → CP-545, `change_spec.md` L41: "The scene draws no road: no strip, ramp or surface of any colour is drawn under, between or leading to the objects."
- `change_request.md` L16: "The stones are the path, lying on the tilted water along the reference's winding line" → CP-548 and CP-556, `change_spec.md` L47: "Each stone lies flat on the water plane, which is tilted 64 degrees away"; L58: "The stones' places follow the winding line of the approved running reference, nearest first"
- `change_request.md` L16: "with the gate at their far end" → CP-556, `change_spec.md` L58: "The gate stands across that line's far end (lines 124–134)"
- `change_request.md` L16: "an empty journey stays water and horizon only (UXD UX-S14)" → CP-540, `change_spec.md` L36: "Whenever the view's scene holds no object, the scene draws the sky, the horizon line and the water with its moving lines, and nothing else"
- `change_request.md` L17: "The approved gate — blue top beam, two yellow lanterns" → CP-550, `change_spec.md` L49: "two {colors.ink} legs; a {colors.primary} top beam with a {colors.ink} outline spanning both legs; and two lanterns filled {colors.finish} with {colors.ink} outlines"
- `change_request.md` L17: "and an opaque scene plate with the station's name" → CP-551, `change_spec.md` L50: "The plate shows exactly the name the view gives that gate … an opaque {colors.paper} ground"
- `change_request.md` L17: "the approved post, a thin dark post with a small white square on top" → CP-553, `change_spec.md` L52: "a thin {colors.ink} post with a small square cap on its top, filled {colors.paper} or {colors.white} with a {colors.ink} outline"
- `change_request.md` L17: "each standing where the reference places it rather than on one ground line" → CP-556, `change_spec.md` L58: "Objects do not stand on one shared left-to-right line. The line's shape is the reference's."
- `change_request.md` L18: "The running stone drawn white, not dark" → CP-548, `change_spec.md` L47: "A stone the view marks running is filled {colors.paper} or {colors.white} with a {colors.ink} outline, and never {colors.ink}."
- `change_request.md` L18: "with the running ball hopping on it" → CP-549, `change_spec.md` L48: "A ball stands on each stone the view marks running … With motion running it hops 36px up and back over 1.1s"
- `change_request.md` L18: "a dark stone stays the sign of a step not reached" → CP-548, `change_spec.md` L47: "A stone the view does not mark running is filled {colors.ink}"
- `change_request.md` L19: "Each object keeps its place and side when another object appears or goes." → CP-554, `change_spec.md` L56: "An object's place in the scene (how near or far it stands, and how far left or right) is set by its kind and its position among the view's objects of that kind … and by nothing else."
- `change_request.md` L20: "The water lines at the approved weight (a 2px line, not today's 6px)" → CP-546, `change_spec.md` L42: "The water lines are 2px strokes, one every 46px"
- `change_request.md` L20: "and the sea reaching the bottom and right edges of the scene with no strip of sky under it" → CP-547, `change_spec.md` L43: "Below the horizon every point of the scene is water, or a stroke or object drawn on it, out to the window's bottom edge and its right edge"
- `change_request.md` L22: "nothing in the scene asks for a move or takes input" → CP-560, `change_spec.md` L68: "a press anywhere on it reaches whatever part is drawn in front, or nothing, and changes nothing on screen"
- `change_request.md` L22: "the scene stays hidden from assistive technology, outside the keyboard order" → CP-560, `change_spec.md` L68: "stays hidden from assistive technology and inert. Nothing in it can take focus or is a Tab stop"
- `change_request.md` L22: "and carries nothing the panels do not also say (UX-A12)" → CP-561 and CP-551, `change_spec.md` L69: "The only words it shows are the gates' names on their plates."; L50: "which is the open station's name that \"Where the project stands\" shows in its \"Open station: {station name}\" line"
- `change_request.md` L22: "what the server does not give is never drawn as a guess, so no finish name, no seed rings and no steps the readings do not give are invented" → CP-561, `change_spec.md` L69: "it draws no step, seed ring, finish name or other object the view does not give"
- `change_request.md` L22: "every scene word sits on an opaque plate" → CP-551, `change_spec.md` L50: "No text of the scene is drawn outside a plate."
- `change_request.md` L22: "Pause and macOS reduced motion still stop every motion, the new sun, ray and ring motions included, leaving the unturned resting pose" → CP-559 and CP-563, `change_spec.md` L64: "none of the sun's, rays' or ring's motions runs. The sun stands at scale 1 and the rays and ring at their unturned resting pose"; L74: "turn pause on and reduced motion on in turn and find no animation running"
- `change_request.md` L22: "the live marks keep their keys and independent ages" → CP-562, `change_spec.md` L70: "the live marks keep their keys and independent ages"
- `change_request.md` L22: "and focus on the leading reading line and the reading order stay as the last unit left them" → CP-562, `change_spec.md` L70: "opening a project puts visible focus on its leading reading line, and the reading order is as it was"
- `change_request.md` L24: "a step-state change's movement in the scene" → Out of Scope, `change_spec.md` L165: "A step-state change's movement in the scene, which FDR R-57 and UXD UX-F2 step 5 ask for."
- `change_request.md` L24: "the word and movement when `read_change_step` or `read_walk_states` is withdrawn or returns" → Out of Scope, `change_spec.md` L166: "The word and the movement when `read_change_step` or `read_walk_states` is withdrawn or returns"
- `change_request.md` L24: "the panels' remarks in the feedback (the station card's length, the home-folder path and folder names on screen, the unturned or scrolling long panel, the grouped \"can't be shown yet\" lines, the trail band's placement)" → Out of Scope, `change_spec.md` L172: "The panels' remarks in the feedback: the station card's length, the home-folder path and folder names on screen, the unturned or scrolling long panel, the grouped \"can't be shown yet\" lines, and the trail band's placement."
- `change_request.md` L24: "narrow and 200% reflow and the offline typefaces" → Out of Scope, `change_spec.md` L173: "Narrow and 200% reflow and the offline typefaces as station item 8's own work. Only CP-566's check that the new plate draws in a typeface on the computer is in this change."
- `change_request.md` L24: "QC-36's warn lines, moving the motion assembly out of `motion/index.ts`, the two motion-rule tests, the SDD v11 desk-dispatch part, and the owner's real-Mac sign-off" → Out of Scope, `change_spec.md` L174: "QC-36's warn lines, moving the motion assembly out of `web/src/motion/index.ts`, the two motion-rule tests the station names, the SDD v11 desk-dispatch part, and the owner's real-Mac sign-off."
- `change_request.md` L12: "from the same scene the core already gives" → Out of Scope, `change_spec.md` L175: "this change adds no reading and no field the scene draws from beyond the objects' kinds, names, positions and running marks the view already gives"
- `change_request.md` L26: "the new cases this change adds (the sun, rays and ring drawn and moving, no clouds, no road, the gate's plate, stable places when an object is added) start red and the change turns them green" → Sizing decision, `change_spec.md` L28: "The cases this change adds (CP-540 to CP-568) start red and the change turns them green"

### The records

- `docs/DESIGN.md` L517: "Rays | 140s linear turn; dashed sun ring 90s linear turn" → CP-558, `change_spec.md` L63: "The rays make one full turn about the sun's centre every 140s … The sun ring makes one full turn about the same centre every 90s"
- `docs/DESIGN.md` L518: "Sun | 6s ease-in-out, scale 1 to 1.035 and back | Holds the finish landmark; finish text does not swell." → CP-558 and CP-541, `change_spec.md` L63: "the sun swells from scale 1 to 1.035 and back over 6s, ease-in-out"
- `docs/DESIGN.md` L519: "Water lines | 9s linear, 46px forward travel" → CP-546, `change_spec.md` L42: "They travel forward 46px every 9s, linearly and without end"
- `docs/DESIGN.md` L385: "Radial opacity mask: ellipse 52% by 90%, centred at 50% 62%; fully opaque through 30%, fading to transparent at 78%" → CP-546, `change_spec.md` L42: "an ellipse 52% by 90% centred at 50% 62%, opaque through 30% and fading to transparent at 78%"
- `docs/DESIGN.md` L523: "Running ball | 1.1s ease-in-out, 36px hop when nothing waits" → CP-549, `change_spec.md` L48: "it hops 36px up and back over 1.1s, ease-in-out, without end"
- `docs/DESIGN.md` L525: "Lanterns | 3.4s ease-in-out, 5 degrees each way | Locates the open station; its name plate stays upright." → CP-550 and CP-551, `change_spec.md` L49: "each lantern swings 5 degrees each way over 3.4s, ease-in-out"; L50: "It stands upright facing the viewer, does not swing with the lanterns"
- `docs/DESIGN.md` L384: "Tilt 64 degrees away; upright objects counter-rotate by the same angle" → CP-548, CP-550, CP-553, `change_spec.md` L47: "tilted 64 degrees away"; L49: "Each gate stands upright on the water, counter-rotated to face the viewer"
- `docs/DESIGN.md` L381: "Scene-label shadow | 4px 4px, zero blur, ink" → CP-551, `change_spec.md` L50: "a 4px 4px zero-blur {colors.ink} shadow"
- `docs/DESIGN.md` L388: "Scene outline | 2px labels, 3px gate/ball/seed details, all ink" → the label part: CP-551, `change_spec.md` L50: "a 2px {colors.ink} outline"; the gate and ball part: not carried (finding 1)
- `docs/DESIGN.md` L297–298: "Scene words always have an opaque label plate; no readable text sits directly over translucent rays or moving water." → CP-551, `change_spec.md` L50: "stays opaque while the scene turns. No text of the scene is drawn outside a plate."
- `docs/DESIGN.md` L329: "Never scale down text to fit." → CP-552, `change_spec.md` L51: "the text is drawn at one size whatever the name's length, so a longer name never draws smaller text"
- `docs/DESIGN.md` L392–393: "Clamp pointer turn before a scene label could overlap a reading panel." → CP-552, `change_spec.md` L51: "each plate lies wholly clear of every part of the project view and of the header, at the scene's unturned pose and at every turn the pointer can cause"
- `docs/DESIGN.md` L402–404: "Hard-edged rays may alternate their uniform colour with empty space. Opacity over time remains limited to the approved entry and ripple motions" → CP-542 and CP-558, `change_spec.md` L38: "each a uniform {colors.rays} … alternating with empty sky, with no blended colour ramp"; L63: "None of these motions changes a colour or an opacity"
- `docs/DESIGN.md` L550–551: "Paused or reduced motion is static … Set the scene to its unturned resting pose and every element to its readable resting geometry" → CP-559, `change_spec.md` L64: "The sun stands at scale 1 and the rays and ring at their unturned resting pose"
- `docs/DESIGN.md` L726–727: "A run that reads the reference screens must not put the clouds back from them" → CP-544, `change_spec.md` L40: "(DESIGN RN-14, which outranks the reference screens' clouds)"
- `docs/UXD.md` L425: "No journey, or no reading: water and horizon only, with no path drawn." → CP-540, `change_spec.md` L36
- `docs/UXD.md` L425: "Old reading: the scene stays as last drawn" → CP-561, `change_spec.md` L69: "While the journey server is lost, the scene draws what the last held reading gives, CP-541 to CP-543 included"
- `docs/UXD.md` L425: "The steps of the change in flight as stones on a path, … the seeds not yet picked as rings with their count in words, and the finish line on the horizon" → Out of Scope and `deferred_decisions.md`, `change_spec.md` L167–L169
- `docs/UXD.md` L466: "Controls, focus indicators and the shapes that carry a step's state hold 3 to 1 (1.4.11)." → not carried (finding 3)
- `docs/UXD.md` L476: "The scene is hidden from assistive technology, and it is not focusable. Everything it shows is also said in the parts." → CP-560 and CP-561, `change_spec.md` L68, L69
- `docs/UXD.md` L477: "No effect covers, blurs or moves a control or a line of text out of reach once a transition ends, including the scene's turn toward the pointer" → CP-552 for the plates, `change_spec.md` L51; for focus and controls during the new motions, not carried (finding 2)
- `docs/fdr.md` L211: "With motion on, a change of state must be shown as a movement, never as a silent redraw." → Out of Scope and `deferred_decisions.md` L7, `change_spec.md` L165
- `docs/fdr.md` L214–215: "One control must pause all motion." / "With the operating system's reduced-motion setting on, nothing on the screen moves on its own." → CP-559, `change_spec.md` L64
- `docs/fdr.md` L217: "Motion must never delay an action or hide focus." → not carried for the new motions (finding 2)
- `docs/fdr.md` L213 and DESIGN L541–542: the quieter background while something waits → Out of Scope and `deferred_decisions.md` L35, `change_spec.md` L170
- `docs/nfdr.md` L69–73: QC-2, "verified by: named review gate at `development-design`" → CP-565, `change_spec.md` L76: "The design review at `development-design` confirms the surface still holds no journey rule (NFDR QC-2)."
- `docs/nfdr.md` L93–96: QC-4, "no component framework and no 3D engine, and no module asks a canvas for a `webgl` or `webgl2` context" → CP-565, `change_spec.md` L76
- `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` L19: "The web surface draws the scene, its depth and its motion as page elements" → CP-565, `change_spec.md` L76: "drawn as page elements with CSS"
- `docs/nfdr.md` L130, L138, L149, L175: QC-8, QC-9, QC-47, QC-48 → CP-565, `change_spec.md` L76: "holds `web/src/view/`'s, `web/src/motion/`'s, `web/src/bridge/`'s and `web/src/logger.ts`'s import rules"
- `docs/nfdr.md` L214–218: QC-13, "every animation is started through `web/src/motion/` … With either on, no animation runs" → CP-563, `change_spec.md` L74
- `docs/nfdr.md` L219: QC-13, "Effects neither delay actions nor hide focus." → not carried (finding 2)
- `docs/nfdr.md` L279–283: QC-18, "a view test that draws a seed named `<img src=x onerror=alert(1)>`" → CP-564, `change_spec.md` L75: "A view test draws a gate named `<img src=x onerror=alert(1)>`"
- `docs/nfdr.md` L434: QC-32, "A change to a journey file appears on the screen within 2 seconds" → CP-567, `change_spec.md` L78
- `docs/nfdr.md` L461: QC-35, "With no network, every part of the screen works, drawn in fallback typefaces" → CP-566, `change_spec.md` L77
- `docs/nfdr.md` L527: QC-49, "The complete Rust and TypeScript suite named by the project card's `Test command:`" → CP-568, `change_spec.md` L79
- `docs/SDD.md` L329: S-1's "**Machine bar:**" commands → CP-568, `change_spec.md` L79: "and so does each command of SDD § 6 S-1's machine bar that runs from `products/ka-desk`"
- `docs/nfdr.md` L653 and L749: layer 7, "the FDR's rules as Behave scenarios", `behave .behave` → not carried (finding 4)

## Not carried

### 1. The gate's and ball's outline width

`docs/DESIGN.md` L388: "Scene outline | 2px labels, 3px gate/ball/seed details, all ink"
`change_spec.md` L49: "a {colors.primary} top beam with a {colors.ink} outline spanning both legs; and two lanterns filled {colors.finish} with {colors.ink} outlines"
`change_spec.md` L48: "a disc filled {colors.primary} (`#1F3FD1`) with a {colors.ink} outline"

DESIGN fixes the gate's and the ball's details at a 3px ink outline. The spec gives the sun's outline (2px, L37) and the plate's outline (2px, L50) a width, but CP-550's beam and lanterns and CP-549's ball get only "a {colors.ink} outline", with no width. The change redraws the gate as a whole, so the 3px value applies to it, and the spec does not state it or park it.

### 2. The new motions neither delay an action nor hide focus

`docs/nfdr.md` L219: "Effects neither delay actions nor hide focus."
`docs/nfdr.md` L222–223: "and exercise controls and visible focus during effects"
`docs/fdr.md` L217: "Motion must never delay an action or hide focus."
`change_spec.md` L74: "The layer-4 motion tests, with a scene holding the sun, rays and ring, turn pause on and reduced motion on in turn and find no animation running, toggle reduced motion while motion runs, and find every recurring motion the scene draws still running"

CP-563 carries the parts of QC-13's check about pause, reduced motion and continuing motion, but not its clause that effects neither delay actions nor hide focus, nor the test that exercises controls and visible focus while effects run. The change adds three recurring motions and new scene elements (the sun, rays, ring and plates), so the check binds them. CP-560 (L68) says a press reaches the part in front and CP-552 (L51) keeps the plates clear of the parts. No rule says a control still answers at once, or that focus stays visible, while the sun swells and the rays and ring turn.

### 3. Contrast of the stone that carries the running state

`docs/UXD.md` L466: "Controls, focus indicators and the shapes that carry a step's state hold 3 to 1 (1.4.11)."
`change_spec.md` L47: "A stone the view marks running is filled {colors.paper} or {colors.white} with a {colors.ink} outline, and never {colors.ink}."

The change alters the running stone, the shape that carries a step's running state, from a dark fill to a light one lying on the light {colors.water}. UX-A2 requires a shape that carries a step's state to hold 3 to 1. No rule in the spec states that requirement for the light stone or the dark one, or names a check that would show it held.

### 4. The Behave scenarios the change alters are not required to pass

`docs/nfdr.md` L653: "| 7 — Specification | the FDR's rules as Behave scenarios | Behave | `.behave/` |"
`docs/nfdr.md` L749: "| QC-45 | FDR scenarios for the delivered workflows through the real-core browser bridge | `behave .behave` (layer 7) |"
`change_spec.md` L79: "The project card's `Test command:` passes whole, run as the close runs it (NFDR QC-49), and so does each command of SDD § 6 S-1's machine bar that runs from `products/ka-desk`."

The spec's Locked Answers change two feature files (L196–L197: "`.behave/features/ka_desk_draws_the_scene_behind_the_project_view.feature`" and "`.behave/features/ka_desk_sets_the_scene_moving.feature`"). But no rule requires the Behave suite, or those scenarios, to pass. No rule of the spec names `behave` or layer 7. CP-568 names the card's test command and S-1's machine bar, and the machine bar (`docs/SDD.md` L329) names only cargo, Vitest and Playwright commands. So the spec does not say that the changed scenarios must end green.

## Contradicted

None.

## Not checkable

### 5. Stones "follow the winding line" of the reference

`change_spec.md` L58: "The stones' places follow the winding line of the approved running reference, nearest first … The line's shape is the reference's. Its exact coordinates, and how it extends for more stones than the reference's thirteen or more posts than its four, are the design run's, within CP-554 and CP-555."
`change_request.md` L16: "The stones are the path, lying on the tilted water along the reference's winding line"

The clauses "follow the winding line of the approved running reference" and "The line's shape is the reference's" set no tolerance and no coordinates, and leave both to a later run. As written, no test could show that a given set of stone places follows, or fails to follow, the reference's line. Only the clause "Objects do not stand on one shared left-to-right line" names a result a reader could observe (the example at L106 checks only that). How far a drawing may move from the reference line and still pass is not stated anywhere a later session can read.

### 6. The post's "thin" and "small"

`change_spec.md` L52: "a thin {colors.ink} post with a small square cap on its top, filled {colors.paper} or {colors.white} with a {colors.ink} outline, the cap wider than the post"
`change_request.md` L17: "a thin dark post with a small white square on top"

"Thin" and "small" have no measure, so no test could show a post too thick or a cap too large. The one comparison the rule gives, "the cap wider than the post", can be checked, but it bounds neither the post's width nor the cap's size. The rule cites reference lines 40–41 but, unlike CP-543 (L39), it does not say the reference's sizes are the ones to meet.
