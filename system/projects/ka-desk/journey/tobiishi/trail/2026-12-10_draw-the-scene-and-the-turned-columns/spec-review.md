# Spec review: 2026-12-10_draw-the-scene-and-the-turned-columns

Read at 2ce36c24.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 6565010cbb9c9ac9

**Findings:** 6

## Coverage map

### The request

- `change_request.md` L12: "This change gives the project view the approved look, without motion yet: the scene with its depth behind the parts" → CP-441, `change_spec.md` L36: "While the body is the project view, a scene is drawn behind the parts."
- `change_request.md` L12: "the two columns of panels turned toward the centre" → CP-455, `change_spec.md` L57: "each column is turned about a vertical axis at its outer edge, so that its face turns toward the window's centre"
- `change_request.md` L12: "and the trail band at the bottom centre" → CP-454, `change_spec.md` L56: "*Walked so far* is the trail band: it lies horizontally between the two columns, its horizontal centre is within 1 CSS pixel of the window's horizontal centre, and its top edge is below the window's vertical middle"
- `change_request.md` L16: "The scene fills the window behind the parts" → CP-441, `change_spec.md` L36: "In a wide window it spans the window's full width and the body's full height below the header."
- `change_request.md` L16: "It draws water and a horizon, and on them only what the three readings give" → CP-441 and CP-442, `change_spec.md` L36: "It draws water, a sky above a horizon, and the horizon, and on them only the objects CP-442 to CP-446 name"; L37: "The scene draws no object but water, sky, horizon, the path, stones, gates and posts." (The closed set is also the subject of finding 2.)
- `change_request.md` L16: "the steps of the change in flight as stones on a path, from `read_change_step`" → CP-443 and CP-447, `change_spec.md` L38: "the scene draws one stone for each of those steps, the same number as the step lines under the change-in-flight line"; L42: "The scene draws a path exactly when it draws at least one stone, gate or post"
- `change_request.md` L16: "the open station as a gate" → CP-444, `change_spec.md` L39: "the scene draws one gate for each open station, in the server's order from near to far"
- `change_request.md` L16: "and the stations ahead on the seed as posts, from `read_journey`" → CP-445, `change_spec.md` L40: "the scene draws one post for each of the seed's stations that is neither ticked nor an open station"
- `change_request.md` L16: "With no journey or no reading it is water and horizon only, with no path drawn." Two readings: (a) no `read_journey` reading is shown; (b) a journey that gives no step, station or seed. The spec carries both: (a) by CP-446, `change_spec.md` L41: "the scene is water, sky and horizon only. It draws no path, no stone, no gate and no post, even where `read_change_step` gives steps"; (b) by CP-447, L42: "When it draws none of them, it draws no path." A project with no journey folder opens no project view in this slice (SDD L326), so no third case arises.
- `change_request.md` L16: "When a reading is old the scene stays as last drawn." → CP-448, `change_spec.md` L43: "the scene keeps what it drew from those readings and changes nothing"
- `change_request.md` L16: "The finish line and the seeds not yet picked are not drawn, because the server does not give them" → CP-442, `change_spec.md` L37: "It draws nothing that stands for the finish line, a seed not yet picked, a trail entry or a waiting item"; Out of Scope L164
- `change_request.md` L16: "the scene never draws a guess in their place" → CP-442, `change_spec.md` L37: "the scene never draws a guess in their place"
- `change_request.md` L16: "The scene carries nothing the parts do not also say" → CP-449, `change_spec.md` L44: "Any words it does show are words a part of the same view shows at that moment"
- `change_request.md` L16: "is hidden from assistive technology" → CP-450, `change_spec.md` L45: "The scene and every element inside it are absent from the accessibility tree"
- `change_request.md` L16: "and is not focusable (UX-A12)" → CP-450, `change_spec.md` L45: "No element of the scene is focusable"
- `change_request.md` L17: "the left column holds what waits, what is running and the seeds not yet picked" → CP-454, `change_spec.md` L53: "the left column holds *What waits on you*, *Running now* and *Seeds not yet picked*, in that order from top to bottom"
- `change_request.md` L17: "the right column holds where the project stands and the finish line" → CP-454, `change_spec.md` L54: "the right column holds *Where the project stands*". The finish line's place is inside that part (UXD L416, UX-S5), so the one part carries both.
- `change_request.md` L17: "the trail band sits at the bottom centre" → CP-454, `change_spec.md` L56 (quoted above)
- `change_request.md` L17: "The columns turn toward the centre" → CP-455, `change_spec.md` L57 (quoted above)
- `change_request.md` L17: "and depth carries order" → CP-443 to CP-445, `change_spec.md` L38: "Stones keep the server's order, the first nearest the viewer and each next one farther" (see finding 6)
- `change_request.md` L17: "Each part keeps exactly the words, copy controls and states the earlier units gave it." → CP-461, `change_spec.md` L74: "Every part keeps exactly the headings, lines, nested lines, old marks, \"Copy path\" controls and states the sealed units gave it"
- `change_request.md` L18: "Text over the scene holds UX-A2's contrast against the lightest and darkest colour the scene reaches behind it." → CP-459, `change_spec.md` L69: "holds at least 4.5 to 1, or 3 to 1 for large text, against both the lightest and the darkest colour the scene draws anywhere behind that text" (see finding 3)
- `change_request.md` L18: "No panel, scene object or turned column covers a focused control (UX-A5, UX-A13)." → CP-460, `change_spec.md` L70: "When Tab brings focus to any control in the project view, the control and its focus indicator lie wholly inside the window, and nothing is drawn over any part of either"
- `change_request.md` L18: "In a narrow window and at 200% text the turned columns flatten" → CP-458, `change_spec.md` L61: "no column is turned, and no part is drawn with a 3D turn"
- `change_request.md` L18: "and the parts stack in the order of prominence" → CP-458, `change_spec.md` L62: "the parts stand in one column, in the order of CP-456"
- `change_request.md` L18: "with no scrolling in two directions" → CP-458, `change_spec.md` L63: "nothing scrolls sideways: the page is no wider than the window"
- `change_request.md` L18: "and the scene may shrink or move behind (UX-A11)" → CP-458, `change_spec.md` L64: "the scene may shrink, be cropped or move behind the parts, and it never widens the page"
- `change_request.md` L19: "`products/ka-desk/web/tests/e2e/look-and-read.spec.ts` is created and collects at least one test" → CP-466, `change_spec.md` L82: "`web/tests/e2e/look-and-read.spec.ts` exists, collects at least one test"
- `change_request.md` L19: "pinning the scene and the frame above against the committed scripted server" → CP-466, `change_spec.md` L82: "It runs against the test build and the scripted server, with the real core"; (d) at L86 pins the frame
- `change_request.md` L19: "what the scene draws for a project with a change in flight" → CP-466 (a), `change_spec.md` L83
- `change_request.md` L19: "for one with no journey reading" → CP-466 (b), `change_spec.md` L84: "for a project whose server stops offering `read_journey`: water, sky and horizon only"
- `change_request.md` L19: "and that it is hidden from assistive technology" → CP-466 (c), `change_spec.md` L85
- `change_request.md` L21: "The look itself is the design seat's call ... the palette, sizes, depth and effect parameters come from `products/ka-desk/docs/DESIGN.md`" → Out of Scope, `change_spec.md` L170: "Any change to the colours, sizes, depth, angles or effect parameters DESIGN.md sets." (see finding 2)
- `change_request.md` L21: "through CSS as ADR-0006 fixes" → CP-452, `change_spec.md` L47: "The scene is drawn with page elements and CSS depth (fixed by ADR-0006)."
- `change_request.md` L21: "with no component framework (ADR-0007)" → CP-452, `change_spec.md` L47: "The web package depends on no component framework and no 3D engine"
- `change_request.md` L21: "Any word the scene or the frame newly shows is the content seat's, written into `change_text.md`" → CP-462, `change_spec.md` L75: "Any word the scene or the frame newly shows comes from this change's `change_text.md`"
- `change_request.md` L23: "nothing on the screen asks for a move or sends an answer" → CP-465, `change_spec.md` L78: "Nothing on the screen asks for a move or sends an answer."
- `change_request.md` L23: "and the app writes no journey file" → CP-465, `change_spec.md` L78: "ka-desk writes no file inside a journey folder"
- `change_request.md` L23: "no project list is ever worked out from folders" → CP-465, `change_spec.md` L78: "No list of projects is worked out from an instance's folders."
- `change_request.md` L23: "and no state is judged from a folder's files" → CP-465, `change_spec.md` L78: "No part's state, and nothing the scene draws, is judged from a folder's files"
- `change_request.md` L23: "what the server does not give is never shown as empty or as a guess, in the scene as much as in the parts" → CP-442, CP-446 and CP-461, `change_spec.md` L37: "the scene never draws a guess in their place"; L74: "No word that any of them shows changes."
- `change_request.md` L23: "the change's close runs every committed Behave scenario through the test build, the earlier units' included, and they must still pass" → CP-471, `change_spec.md` L93: "Every Behave scenario committed under `.behave/features/`, the earlier units' included, passes through the test build"
- `change_request.md` L23: "a change on disk still appears within 2 seconds with no reload and no focus moved" → CP-464, `change_spec.md` L77: "A change on disk still appears in the project view within 2 seconds, with no reload and no focus moved"
- `change_request.md` L23: "and a lost server still leaves every reading marked old" → CP-464, `change_spec.md` L77: "A lost server still leaves every part's reading marked old"
- `change_request.md` L23: "NFDR QC-47's import-cycle check ... must hold for any module this change adds" → CP-467, `change_spec.md` L89: "The web package's modules form no import cycle ... Where this change adds a module to `ka-desk-core` or to the `ka-desk-app` library, that unit's QC-47 test holds too"
- `change_request.md` L23: "Nothing moves yet: no animation and no transition is added." → CP-463, `change_spec.md` L76: "No element of any body has a CSS animation or a CSS transition"
- `change_request.md` L25: "all motion, the header's \"Pause motion\" control and macOS reduced motion" → Out of Scope, `change_spec.md` L161 and L162; `deferred_decisions.md` L14 and L21
- `change_request.md` L25: "visible focus starting on the leading line" → Out of Scope, `change_spec.md` L163; `deferred_decisions.md` L28
- `change_request.md` L25: "and offline fallback typefaces" → Out of Scope by its absence of a new rule; CP-470, `change_spec.md` L92, keeps the existing no-network check passing, which the request's own L27 ("every check in the project card's test command passes today and must pass after it") requires. Locked Answers Gap 11, L186, records it.
- `change_request.md` L25: "the timing proof at tracker18's size and with 79 trail stations" → Out of Scope, `change_spec.md` L165: "A new timing test in `look-and-read.spec.ts`, at tracker18's size and with 79 trail stations."
- `change_request.md` L25: "the wording issue the station's refine of 2026-12-10 carries" → Out of Scope, `change_spec.md` L166
- `change_request.md` L25: "the warn lines the first unit's adapters still owe under NFDR QC-36" → Out of Scope, `change_spec.md` L167
- `change_request.md` L25: "and the owner's sign-off on a real Mac" → Out of Scope, `change_spec.md` L168
- `change_request.md` L27: "with UXD § 4, UX-S14, UX-A2, UX-A5, UX-A11, UX-A12 and UX-A13 as its acceptance obligations" → CP-441, CP-443 to CP-450, CP-454, CP-458 to CP-460 (each quoted above)
- `change_request.md` L27: "The red cases this change turns green: the machine bar's `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`" → CP-466, `change_spec.md` L82: "`pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` passes"
- `change_request.md` L27: "It leaves none red: every check in the project card's test command passes today and must pass after it." → CP-471, `change_spec.md` L93: "The project card's `Test command:` passes in full"

### The records

- `docs/UXD.md` L100–L103: "In the approved look the scene fills the window behind the parts. The left column holds what waits, what is running and the seeds not yet picked. The right column holds where the project stands ... The trail is a band at the bottom centre." → CP-441 and CP-454, `change_spec.md` L36 and L52–L56 (quoted above)
- `docs/UXD.md` L198–L199: "In the scene the open station is the gate, the stations ahead on the seed are posts past the gate, and the finish line stands on the horizon." → the gate and posts by CP-444 and CP-445; "past the gate" not carried (finding 1); the finish line put out by CP-442 and Out of Scope L164
- `docs/UXD.md` L425 (UX-S14): "No journey, or no reading: water and horizon only, with no path drawn. ... Old reading: the scene stays as last drawn ... It carries nothing the parts do not also say" → CP-446, CP-448 and CP-449, `change_spec.md` L41, L43, L44. Its *Success* rings and finish line → Out of Scope L164; its motion → Out of Scope L161.
- `docs/UXD.md` L466 (UX-A2): "Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it" → CP-459, `change_spec.md` L69 (see finding 3)
- `docs/UXD.md` L467 (UX-A3): "A colour never carries a meaning alone; its word is beside it" → CP-451, `change_spec.md` L46: "that state's word stands beside the object in the scene"
- `docs/UXD.md` L469 (UX-A5): "No panel, layer, scene object or turned column covers the focused control" → CP-460, `change_spec.md` L70
- `docs/UXD.md` L475 (UX-A11): "In a narrow window, or at high zoom, the parts stack into one column in the order of prominence, with no scrolling in two directions" → CP-458, `change_spec.md` L60–L64
- `docs/UXD.md` L476 (UX-A12): "The scene is hidden from assistive technology, and it is not focusable." → CP-450, `change_spec.md` L45
- `docs/UXD.md` L477 (UX-A13): "No effect covers, blurs or moves a control or a line of text out of reach" → CP-460, `change_spec.md` L70: "no scene object, panel, turned column or trail band is drawn over any part of another part's text or control"
- `docs/UXD.md` L448 (UX-I14): "Tab follows the visible order" → CP-456, `change_spec.md` L58; its first stop → Out of Scope L163
- `docs/DESIGN.md` L345–L347: "At widths below 960 CSS pixels, use one column, remove both column turns" → CP-458, `change_spec.md` L60: "at every width below the one at which DESIGN.md § Layout sets two columns"
- `docs/DESIGN.md` L353–L355: "The two desktop columns are a visual placement, not a second reading or keyboard order." → CP-456, `change_spec.md` L58
- `docs/DESIGN.md` L387: "Panel columns | Turn 5 degrees inward, at 1400px perspective, anchored to their outer edges" → CP-455, `change_spec.md` L57: "The angle and the perspective are DESIGN.md's"
- `docs/DESIGN.md` L389: "Layer order | Scene, reading panels, open body layer, header, focus ring" → CP-441 and CP-460, `change_spec.md` L36: "The project list's layer, opened over the project view, covers the scene as it covers the parts"
- `docs/DESIGN.md` L391–L394: "Depth orders the steps from near to far ... The scene never intercepts input, is not focusable and is hidden from assistive technology" → CP-443 and CP-450, `change_spec.md` L38 and L45 (see finding 6)
- `docs/DESIGN.md` L278: "Needs the owner | {colors.waiting} | ... No other state uses it." → CP-451, `change_spec.md` L46
- `docs/DESIGN.md` L522 and L524: the running ball "Locates running work"; the lanterns "Locate the open station" → contradicted by CP-442 (finding 2)
- `docs/fdr.md` L221 (R-62): "A colour must never carry a meaning alone." → CP-451, `change_spec.md` L46
- `docs/fdr.md` L222 (R-63): "Text must keep a contrast of at least 4.5 to 1 against what is behind it." → contradicted by CP-459 (finding 3)
- `docs/fdr.md` L225 (R-109): "The keyboard focus must move through the project view in the order of the screen." → CP-456, `change_spec.md` L58
- `docs/fdr.md` L130 (R-22): "With 28 unpicked seeds and 79 trail stations, the first three parts must be on screen without scrolling." → CP-457, `change_spec.md` L59
- `docs/fdr.md` L234 (R-68): "A part of the project view, or a move, that needs something the journey server does not give must not be offered." → CP-442, `change_spec.md` L37
- `docs/fdr.md` L185 (R-49): "ka-desk must never write a file inside a journey folder." → CP-465, `change_spec.md` L78
- `docs/PRD.md` L421: "text keeps a contrast of at least 4.5 to 1" → contradicted by CP-459 (finding 3)
- `docs/SRS.md` L300 (AC-24): "Text keeps a contrast of at least 4.5 to 1." → contradicted by CP-459 (finding 3)
- `docs/SDD.md` L326 (S-1): "`web/tests/e2e/look-and-read.spec.ts` exists and collects at least one test" → CP-466, `change_spec.md` L82. Its timing test → Out of Scope L165; its owner check on a real Mac → Out of Scope L168; its pause, first focus and offline clauses → Out of Scope L161–L163.
- `docs/SDD.md` L215: "Match the approved look through CSS and Web Animations, as ADR-0006 fixes." → CP-452, `change_spec.md` L47
- `docs/nfdr.md` L61–L67 (QC-2): "the surface draws them in the order given, without sorting, filtering or deriving them" → CP-453, `change_spec.md` L48: "It works none of it out from the parts' words or from anything else, and sorts or filters none of it"
- `docs/nfdr.md` L85–L88 (QC-4): "The web package depends on no component framework and no 3D engine, and no module asks a canvas for a `webgl` or `webgl2` context." → CP-452, `change_spec.md` L47
- `docs/nfdr.md` L113–L117 (QC-8): "`web/src/view/` may import `web/src/motion/` and the `type` declarations of `web/src/bridge/`." → CP-468, `change_spec.md` L90 (see finding 4)
- `docs/nfdr.md` L118–L121 (QC-9): "`web/src/motion/` may import nothing of the product but `web/src/logger.ts`." → CP-468, `change_spec.md` L90
- `docs/nfdr.md` L122–L127 (QC-10): "`web/src/bridge/` must not import from `web/src/view/` or `web/src/motion/`." → CP-468, `change_spec.md` L90
- `docs/nfdr.md` L129–L147 (QC-47): "The modules inside each unit of two or more modules form no import cycle ... madge comes in through `web/package.json`. A missing tool fails the test; it never skips it." → CP-467, `change_spec.md` L89
- `docs/nfdr.md` L296–L299 (QC-24): "a change that adds a crate to a `Cargo.toml` or a package to `web/package.json` names it and why in its design" → CP-467, `change_spec.md` L89: "madge comes in through `web/package.json`, and the design names it and why"
- `docs/nfdr.md` L187–L188 (QC-13, layer 6): "`animate(` and `console.` appear only in `web/src/motion/` and `web/src/logger.ts`" → CP-463, `change_spec.md` L76. Its motion tests → `deferred_decisions.md` L22 and Locked Answers Gap 9, L184.
- `docs/nfdr.md` L242–L247 (QC-18): "Text that comes from the journey ... reaches the page as text only." → CP-449 and CP-469, `change_spec.md` L44 and L91
- `docs/nfdr.md` L248–L253 (QC-19): "The page runs under a content security policy" → CP-452, `change_spec.md` L47: "It draws under the page's content security policy, which this change leaves as it is"
- `docs/nfdr.md` L382–L387 (QC-30): "Nothing about the owner's projects leaves the computer." → CP-452 and CP-470, `change_spec.md` L47 and L92
- `docs/nfdr.md` L388–L391 (QC-31): "re-reviewed whenever a change adds a field to the settings file or to the view" → CP-453, `change_spec.md` L48: "It holds no personal data"
- `docs/nfdr.md` L395–L403 (QC-32): "A change to a journey file appears on the screen within 2 seconds ... on a project of 28 seeds not yet picked and 79 stations in its trail as well as on one of tracker18's size." → CP-464, `change_spec.md` L77
- `docs/nfdr.md` L422–L429 (QC-35): "With no network, every part of the screen works, drawn in fallback typefaces" → CP-470, `change_spec.md` L92
- `docs/nfdr.md` L344–L354 (QC-27): "It persists only the settings file" → CP-465 and CP-470, `change_spec.md` L78 and L92
- `docs/nfdr.md` L635: "**Behave:** behave" → CP-471, `change_spec.md` L93
- `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L39: "Every new thing on the screen needs a field in the view the core sends" → CP-453, `change_spec.md` L48
- `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` L20: "It uses no WebGL canvas and no 3D engine." → CP-452, `change_spec.md` L47
- `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md` L16–L17: "It uses no component framework" → CP-452, `change_spec.md` L47
- `docs/CONTENT.md` L229: "the duplicate journey scene must add no spoken narration (UX-A12)" → CP-450, `change_spec.md` L45
- `docs/CONTENT.md` L270: "UX-S14 scene ... No unique information or duplicate spoken text." → CP-449 and CP-450, `change_spec.md` L44 and L45

## Not carried

### 1. The posts stand past the gate

`docs/UXD.md` L198–L199: "In the scene the open station is the gate, the stations ahead on the seed are posts past the gate"
`change_spec.md` L180: "Where the gate stands between the stones and the posts, and how far apart they are, is the design's."
`change_spec.md` L40: "the scene draws one post for each of the seed's stations that is neither ticked nor an open station, in the server's order from near to far"

The UXD places the posts past the gate. No rule of the spec says so. CP-445 orders the posts among themselves, and Locked Answers Gap 5 hands the gate's place among the stones and the posts to the design. The only words that put a post farther than the gate are in the Examples table, `change_spec.md` L101: "1 post for \"Harbour gate\", farther than the gate". So an example asserts an order that the rules leave open and that Gap 5 says is the design's. A design that drew a post nearer than the gate would meet every rule and break the UXD.

## Contradicted

### 2. The closed set of scene objects shuts out the lanterns and the running ball

`change_spec.md` L37: "The scene draws no object but water, sky, horizon, the path, stones, gates and posts. It draws nothing that stands for the finish line, a seed not yet picked, a trail entry or a waiting item, and no other object, such as a sun, a finish marker, a seed ring or a lantern."
`change_spec.md` L177: "In DESIGN.md the sun and its rays share the finish line's colour, so a sun could read as the finish line, which the server does not give. ... The set is closed now so that \"no guess\" can be tested."
`docs/DESIGN.md` L524: "Lanterns | 3.4s ease-in-out, 5 degrees each way | Locates the open station; its name plate stays upright."
`docs/DESIGN.md` L522: "Running ball | 1.1s ease-in-out, 36px hop when nothing waits | Locates running work, with its step name in the panel."
`change_request.md` L21: "The look itself is the design seat's call, made in the run that owns it: the palette, sizes, depth and effect parameters come from `products/ka-desk/docs/DESIGN.md` and the approved material it cites"

DESIGN.md gives the lanterns to the open station and the ball to the running step, and both facts come from the three readings: `read_journey` gives the open station, and `read_change_step` gives the step that runs. The request asks only that the scene draw nothing the readings do not give. CP-442 names the lantern as forbidden, and its closed list leaves no place for the ball. Gap 2's reason holds for the sun, which carries the finish line's colour, but it does not hold for an object that stands for a fact the server gives. That object is no guess. Closing the set this far makes a call on the look that the request leaves to the design seat.

### 3. Large text over the scene at 3 to 1, where the FDR, PRD and SRS ask 4.5 to 1

`change_spec.md` L69: "Text whose ground at any point is the scene, rather than an opaque panel or label plate, holds at least 4.5 to 1, or 3 to 1 for large text, against both the lightest and the darkest colour the scene draws anywhere behind that text. ... (UXD UX-A2; FDR R-63; the request, item 3)"
`docs/fdr.md` L222: "**R-63:** Text must keep a contrast of at least 4.5 to 1 against what is behind it."
`docs/PRD.md` L421: "text keeps a contrast of at least 4.5 to 1"
`docs/SRS.md` L300: "**AC-24:** **Readable for everyone.** Text keeps a contrast of at least 4.5 to 1."
`docs/UXD.md` L466: "Text holds a contrast of at least 4.5 to 1, and large text at least 3 to 1 (WCAG 2.2, 1.4.3)."

CP-459 cites FDR R-63 for a floor of 3 to 1 on large text. R-63, the PRD and the SRS's acceptance bar AC-24 name 4.5 to 1 for all text, with no exception for large text. Only the UXD allows 3 to 1. The records disagree with each other, and the spec takes the lower floor while citing the record that forbids it. It does not record the disagreement or say why the UXD wins over the FDR.

### 4. The view's allowed imports gain `web/src/logger.ts`, which QC-8 does not allow

`change_spec.md` L90: "A module under `web/src/view/` imports only `web/src/view/`, `web/src/motion/`, the `type` declarations of `web/src/bridge/` and `web/src/logger.ts`. ... (fixed by NFDR QC-8, QC-9, QC-10; checked by `pnpm --dir web exec vitest run tests/architecture`)"
`docs/nfdr.md` L113–L114: "**QC-8:** `web/src/view/` may import `web/src/motion/` and the `type` declarations of `web/src/bridge/`."
`docs/nfdr.md` L92–L93: "The one graph. Each module's allowed and forbidden imports are stated together here and nowhere else."

QC-8's allowed list for `web/src/view/` does not name `web/src/logger.ts`. QC-9 allows the logger only to `web/src/motion/`. CP-468 says it is "fixed by" QC-8, but it lets a view module import the logger, which QC-8 does not allow. NFDR § 1.2 says the graph is stated there and nowhere else. A view module built to CP-468 could import the logger and break the architecture test that the same rule names as its check.

### 5. CP-449 forbids a path that CP-447 requires

`change_spec.md` L44: "The scene shows no count, no path and no state word that no part shows"
`change_spec.md` L42: "**The path.** The scene draws a path exactly when it draws at least one stone, gate or post, and the path runs through every object drawn."
`change_request.md` L16: "the steps of the change in flight as stones on a path"

Throughout the spec, "path" means the scene object that the stones lie on (CP-442 at L37, CP-446 at L41 and CP-447 at L42). No part of the view shows such a path. Read in the spec's own sense, CP-449 forbids the scene to show the path that CP-447 requires and that the request asks for. CP-449 probably means a file's path, but its words do not say so. Read one way, the two rules cannot both be met.

## Not checkable

### 6. "Near" and "far" in the scene have no stated measure

`change_spec.md` L38: "Stones keep the server's order, the first nearest the viewer and each next one farther (DESIGN.md § Elevation & Depth: \"Depth orders the steps from near to far\")."
`change_spec.md` L39: "the scene draws one gate for each open station, in the server's order from near to far"
`change_spec.md` L40: "in the server's order from near to far"
`docs/DESIGN.md` L391: "Depth orders the steps from near to far, never the text's importance."
`change_request.md` L17: "and depth carries order"

CP-443 to CP-445 rest on "nearest the viewer" and "from near to far". In a scene drawn with CSS 3D transforms, nothing in the spec says what a test should read to decide which of two objects is nearer: the position along the scene's depth axis, the drawn position on the screen relative to the horizon, or the drawn size. CP-466 (a), at L83, checks only how many stones, gates and posts there are, not their order. As written, no test or command named in the spec could show that the depth order is met or broken.
