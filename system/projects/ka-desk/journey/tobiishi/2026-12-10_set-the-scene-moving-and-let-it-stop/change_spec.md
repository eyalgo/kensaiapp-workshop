# Change Spec — Set the scene moving, and let the owner stop it

**Date:** 2026-12-10
**Category:** feature
**Behaviour:** changing
**Request:** the **Request**, the paragraph after it ("What must not be weakened") and the sizing paragraph of this folder's `change_request.md`, quoted whole:

> Bring ka-desk's project view to life, and let the owner stop it. Today the scene stands still: the fourth unit drew the sky, horizon, water, path and the scene's objects with no movement at all, and `web/src/motion/` does not exist. This change creates `web/src/motion/` as the one place every animation starts (NFDR QC-9, QC-13; SDD v10 § 3, the `motion-controller` row and RN-23), and gives the scene and the parts the motion DESIGN.md § Motion sets out for what this slice draws: the clouds in the sky (DESIGN.md line 517 — the renderer draws them as static sky objects, and motion moves them; they are not drawn today), the rays and sun ring, the water lines, the running ball's hop, the lanterns at the open station, the scene's turn toward the pointer, the panel entrance (staggered, capped, run only on opening a screen, finished at once by the first input), and the live state change's short rise of the changed mark. It also adds the one "Pause motion" control, visible and usable in every screen and layer, and reads macOS's reduced-motion setting live through `native-services`, so that pause and reduced motion each stop all motion, reduced motion keeps overriding the toggle when pause is turned off, and every state's word stays on screen (FDR R-57, R-59, R-60, R-61, R-126; UXD UX-I16; station item 7). Under either, the scene sits in its unturned resting pose with every element at its readable resting geometry, and new states appear at once with their words (DESIGN.md, the static paused state). The pause state is not saved: the one setting keeps only what SDD § 3 lets it keep. Its tests are the motion tests QC-13 names in `web/tests/ui/` (each of pause and reduced motion turned on in turn with no animation running, reduced motion toggled while running, controls and visible focus working during effects), with `web/src/motion/`'s state covered in `web/tests/unit/`.
>
> What must not be weakened: nothing on the screen asks for a move or sends an answer, and the app writes no journey file; no project list is worked out from folders and no state is judged from a folder's files; what the server does not give is never shown as empty or as a guess, so motion never stands for a finish line, a waiting item or a seed the three readings do not give; the renderer still draws and never animates, and motion never carries journey state or decides completion (SDD § 3); motion never delays an action or hides focus; every committed Behave scenario still passes through the test build at the close.
>
> Sizing (`<CORE>/prompts/pm_right_size.md`): the unit of acceptance is the PRD's "Motion that can be stopped" as S-1 carries it — the scene and parts moving as DESIGN.md sets out, and pause and live macOS reduced motion each stopping all of it with every word kept (station item 7, FDR R-57–R-61, R-126). Motion and its stopping are one capability: motion without its stop breaks R-59 and R-60 the moment it lands, so neither ships alone. Out of this unit, as separate capabilities of the same station: focus starting on the leading line (item 8), the narrow and 200% reflow and offline fallback typefaces (item 8), the timing proof with its scripted servers, the "shown again" wording the station's 2026-12-10 note leaves for the content seat, the QC-36 warn lines (item 10), and the owner's sign-off. Also out: the waiting animations and the quieter background motion while something waits (FDR R-58, R-127), because in this slice nothing waits that ka-desk can show, so no waiting stone, ball, ripple or flag is drawn to move; and `ka-desk-core`'s QC-47 architecture test with RN-31's three cycles, which the station hands to the next unit touching the core only once the card's `Setup command:` and `Dependencies command:` install `cargo-modules` — they do not yet. Red at open that this change turns green: none; the machine bar is green today, and the motion tests it adds are new.

**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`

**Review folded:** 3a08aef9766b52fb

---

## Change Summary

The project view's scene and panels gain the motion DESIGN.md § Components, *Motion* sets out for
what this slice draws (water lines, clouds, the running ball, the lanterns, the turn toward the
pointer, the panels' entrance and the rise of a change line), and the scene gains the clouds,
lanterns and running ball that motion needs. A "Pause motion" control on every screen and macOS's
reduced-motion setting, read while ka-desk runs, each stop all of it, with every word kept and
nothing kept between launches.

**Terms used below.** *Motion runs* means the "Pause motion" control is off **and** macOS's
reduced-motion setting is off. *Motion is stopped* means either is on. *The DESIGN row for X* means
the row for X in the table under DESIGN.md § Components, *Motion*, read with the paragraphs under
that table; this spec cites the row and does not copy its values. *A change line* is a line the
view gives to say that a part's state changed, with how long ago: today exactly the lines CP-439
gives, "No longer given by KensaiApp's journey server · {age}" and "… shown again · {age}"
(`products/ka-desk/crates/ka-desk-core/src/domain/words.rs` lines 248–249 and 260–261). The
product's location is `project.md` `Product path:`; paths below are relative to it.

---

## Rules

### What the scene draws for its motion

- **CP-472:** While the scene is drawn (CP-441), it draws clouds in its sky: at least one, wholly
  above the horizon, behind every part, the header and every layer. Clouds stand for nothing,
  carry no word and no name, and are drawn in every state of the scene, including the scene with
  no journey reading (water, sky and horizon). How many clouds, their shapes and their places are
  the design's, within DESIGN.md. This widens CP-442's set by exactly the clouds; nothing else in
  that set changes (Locked Answers, Gap 3).
- **CP-473:** While the scene draws a gate (an open station), it draws lanterns at that gate, and
  draws them exactly while that gate is drawn. While *Running now* shows a step as running and the scene
  draws that step's stone, it draws the running ball on that stone. It draws no ball on any other
  stone, and none at all while no step whose stone it draws is shown as running. Both are marks
  CP-442 already admits: lanterns at the gate of an open station, and a ball on the stone of a step
  *Running now* shows as running, each drawn exactly while its gate or stone is drawn and its fact
  is shown (DESIGN.md § Components, *Motion*: the running ball "Locates running work"). Where more
  than one step whose stone is drawn is shown as running, whether one ball or one per running step
  is the design's (Locked Answers, Gap 1).
- **CP-474:** The scene still draws no sun, no rays, no sun ring, no finish marker, no seed ring
  and no waiting stone, waiting ball, ripple or flag, so none of them moves. The journey server
  gives no finish line and no seed not yet picked (FDR R-68; CP-442), and in this slice ka-desk
  shows no waiting item (station item 5). No moving thing stands for a fact the parts do not show
  at that moment (UXD UX-A12; Locked Answers, Gap 2).

### What moves while motion runs

- **CP-475:** While motion runs and the scene is drawn, the water lines travel as the DESIGN row
  for *Water lines* sets, without end.
- **CP-476:** While motion runs, each cloud drifts as the DESIGN row for *Clouds* sets, without
  end, and stays wholly above the horizon at every moment of its drift.
- **CP-477:** While motion runs, the running ball hops as the DESIGN row for *Running ball* sets
  for the case where nothing waits, and the lanterns swing as the DESIGN row for *Lanterns* sets,
  each without end and each for as long as it is drawn.
- **CP-478:** While motion runs, the scene turns toward the pointer as DESIGN.md § Elevation &
  Depth, *Pointer turn* sets: never more than its maximum angle on either axis, following the
  pointer over its stated time. Only the scene turns: the parts, the header, the trail band, every
  open layer and every control stay exactly where they are while the pointer moves. When the
  pointer leaves the window, the scene returns to its unturned pose (Locked Answers, Gap 7).
- **CP-479:** While motion runs, when a screen opens, its reading panels enter as the DESIGN row
  for *Panel entrance* sets, staggered in reading order with the stagger and its cap the paragraph
  under that table gives. *A screen opens* when the body becomes a screen it was not showing —
  at launch, and on every change between first use, checking, missing tools, looking for a core,
  choosing a core, the project list and the project view — and when the project view comes to
  show a project it was not showing. A newer view of the same screen and project never runs the
  entrance, and neither does opening or closing the project list's layer or a confirmation
  (Locked Answers, Gap 4).
- **CP-480:** The entrance never holds the owner back (UXD UX-I19; FDR R-126). Focus lands on the
  same element, at the same moment, as it does with motion stopped. Every control on the screen
  works while the entrance runs. A key press, a pointer press or a scroll during the entrance
  finishes it at once, every panel at its resting place and fully opaque; the press or key also
  does what it does with motion stopped. A pointer that only moves does not finish it. No panel is
  ever left partly transparent or away from its resting place once the entrance has ended (Locked
  Answers, Gap 5).
- **CP-481:** While motion runs, when a newer view of the project on screen makes a change line
  appear in a part, or replaces one change line with the other, that line rises as the DESIGN row
  for *Live state change* sets, then stands still. Its words are on screen from the moment the
  view is drawn, and stay after the rise. The rise ends within its duration even when a later view
  arrives during it. A change of the line's age words alone ("just now" → "1 min ago") does not
  move. A change line already present when a screen opens takes the entrance (CP-479), not the
  rise (Locked Answers, Gap 8).

### The "Pause motion" control

- **CP-482:** Every screen's header carries one control whose visible label is "Pause motion", at
  the header's right end and as the header's last keyboard stop: on the first-use, checking,
  missing-tools, looking-for-core, core-choosing, project-list and project-view screens, and while
  the project list's layer or a confirmation is open over the project view, where it stays
  visible and usable. It is a toggle: a pointer press, Enter or Space turns it on, and the same
  turns it off. While it is on, it reads as pressed to assistive technology and the words "Motion
  paused" stand beside it; while it is off, it reads as not pressed and those words are absent.
  Its accessible name holds its visible label, its focus ring is DESIGN.md's *Focus* treatment and
  its target meets DESIGN.md's *Action* minimum (UXD UX-I16, UX-A4, UX-A10). The header stays
  above any open layer and may wrap to hold the control and the words beside it. Neither the
  control nor "Motion paused" or "Motion reduced by macOS" covers any of a part, the trail band or
  an open layer's content, and nothing in the header covers the focused control or its focus ring
  (DESIGN.md § Layout: "The pause control remains reachable without covering the project's state.
  No fixed header overlaps focus.").
- **CP-483:** With the control on, nothing on the screen moves on its own (FDR R-59): no element
  has a CSS animation or a CSS transition, `document.getAnimations()` holds no animation in the
  running state, the scene is in its unturned pose, every panel and change line is at its resting
  place and fully opaque, each cloud, the running ball, each lantern and the water lines stand at
  the point their DESIGN row's motion starts from and returns to (a cloud with none of its lateral
  travel, the ball on its stone with none of its hop, a lantern hanging with none of its swing, the
  water lines with none of their forward travel), and moving the pointer turns nothing. Turning the
  control on takes effect at the press: an entrance, a rise, a turn, a drift, a hop, a swing or the
  water lines' travel under way ends at once at that resting state, never frozen part way
  (DESIGN.md, the paragraph on paused or reduced motion: "every element to its readable resting
  geometry"). Turning it off,
  with macOS's reduced-motion setting off, starts the water lines, clouds, ball, lanterns and the
  turn toward the pointer again; it replays no entrance and no rise.
- **CP-484:** The pause state is not kept between launches. Each launch starts with the control
  off, and the settings file holds exactly what FDR R-13 and NFDR QC-29 name, and no pause state
  (SDD § 3, the `local-settings` row; UXD UX-I16).

### macOS's reduced-motion setting

- **CP-499:** macOS's reduced-motion setting is read by the `native-services` part of
  `crates/ka-desk-app`, the part SDD § 3 gives reduced motion, and reaches the core across the
  Core ↔ `native-services` seam as its motion preference (SDD § 3, the `native-services` row and the
  seams table; the request: "reads macOS's reduced-motion setting live through `native-services`").
  On the page, `web/src/motion/` owns the pause control's state and the reduced-motion setting (NFDR
  QC-13). The adapter that reads the setting is a new port's adapter, so it joins NFDR QC-12's list
  (CP-495). What the adapter and its port are named, and how the setting reaches the page, are the
  design's (Locked Answers, Gap 12).
- **CP-485:** With macOS's reduced-motion setting on, nothing on the screen moves on its own,
  exactly as CP-483 states for the control, and the words "Motion reduced by macOS" stand beside
  the control (FDR R-60; UXD UX-I16).
- **CP-486:** ka-desk follows the setting while it runs (FDR R-126). Turning the setting on in
  macOS stops all motion as CP-483 states for a press, and turning it off starts the recurring
  motions again when the control is off, each with no restart of ka-desk and no input in it. While
  the setting is on, the control still toggles — its pressed state and "Motion paused" follow each
  press — but turning it off starts no motion, and "Motion reduced by macOS" stays beside it. With
  both on, both "Motion paused" and "Motion reduced by macOS" stand beside the control (Locked
  Answers, Gap 6).

### What motion never does

- **CP-487:** Motion carries no state (FDR R-61; UXD UX-I8, UX-A3; SDD § 3). At every moment, the
  words, lines, controls and their order on screen are the same with motion running as with motion
  stopped; only where a drawn element stands, how it is turned and, during the entrance alone, how
  opaque a panel is may differ. With motion stopped, a change line appears at once at its resting
  place with its words, and nothing fades in.
- **CP-488:** Motion never delays an action or hides focus (FDR R-126; UXD UX-A13). During every
  effect, each control acts at the press exactly as it does with motion stopped, and sends the
  same command at the same moment. The focus ring of the focused control is wholly visible and
  covered by nothing at every moment of every effect, the turn toward the pointer included, and
  the ring itself does not move or animate (DESIGN.md, *Focus*). Once an effect ends, no control
  or line of text is out of the window or under another element because of it.
- **CP-489:** Every line of text holds a contrast of at least 4.5 to 1, and large text at least 3 to
  1, against its ground (FDR R-63; UXD UX-A2). Every control's outline, the focus ring and each
  shape that carries a step's state hold at least 3 to 1 against theirs (UXD UX-A2; DESIGN.md
  § Do's and Don'ts: "required outlines and focus marks to 3:1"). Where the scene is that ground or
  shows behind it, the ratio is measured against both the lightest and the darkest colour the scene
  reaches behind the element over the whole of every motion — each cloud's full travel and the
  turn's full range included — and holds against each (UXD UX-A2: "against the lightest and the
  darkest colour the scene reaches behind it").
- **CP-500:** No animation this change adds flashes (UXD UX-A8; DESIGN.md § Components, *Motion*:
  "No animation of luminance flashes or alternating full-panel colour is used"). None alternates an
  element between light and dark or alternates a whole panel's colour, and nothing on the screen
  flashes more than three times in any second while motion runs.
- **CP-490:** The scene, with its clouds, lanterns and ball, stays hidden from assistive
  technology, holds nothing focusable, is never a keyboard stop and lets every pointer press
  through to what is in front of it, while it moves and while it turns (UXD UX-A12; CP-441).

### Checks the records require of this change

- **CP-491:** Every animation on the page is started through `web/src/motion/`, and `animate(` and
  `console.` appear only in `web/src/motion/` and `web/src/logger.ts`, checked by the layer-6
  test NFDR QC-13 names (`pnpm --dir web exec vitest run tests/architecture`). The view starts no
  animation (SDD § 3, the `view-renderer` row).
- **CP-492:** The motion tests NFDR QC-13 names exist in `web/tests/ui/` and pass under
  `pnpm --dir web exec vitest run tests/ui`, with motion running where a test needs it: (a) with
  the control on, and separately with reduced motion on, no animation runs on each screen; (b)
  reduced motion turned on and off while motion runs stops and restarts motion as CP-486 states,
  and turning the control off while reduced motion is on starts nothing; (c) for each of FDR
  R-27's four kinds of waiting item in turn — a stopped question, a gone walk, a choice only the
  owner makes, a waiting definition document — a project view whose waiting part holds an item of
  that kind, drawn from a given view, keeps the water lines, clouds, ball and lanterns running
  while motion runs, and runs none with the control on or reduced motion on; (d) controls work and
  the focus ring stays visible during the entrance, a rise and the turn. `web/src/motion/`'s state
  is covered by unit tests in `web/tests/unit/` (NFDR § 9, layer 1) (Locked Answers, Gap 10).
- **CP-493:** The import checks of NFDR § 1.2 hold with `web/src/motion/` present, each by its
  layer-6 test in `pnpm --dir web exec vitest run tests/architecture`: `web/src/motion/` imports
  nothing of the product but `web/src/logger.ts` (QC-9); `web/src/view/` imports only what QC-8
  names; `web/src/logger.ts` imports nothing of the product (QC-48); the web package forms no
  import cycle and exposes no public item (QC-47); it depends on no component framework or 3D
  engine and asks no canvas for a WebGL context (QC-4); and no module of `web/src/` uses
  `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` (QC-18).
- **CP-494:** The page sends the core only the commands NFDR QC-26 lists, and the core's
  registered command list matches what its layer-2 test asserts (`cargo test -p ka-desk-app`).
- **CP-495:** The adapter CP-499 adds to `ka-desk-app`, and any other adapter this change adds,
  joins NFDR QC-12's list as the one owner of its machine access, checked by `cargo test -p ka-desk-app --test
  architecture`; and each failure one of them continues past writes one `warn` line to the system log and
  to standard error, naming the adapter, what failed and why continuing is correct, with safe
  fields only, asserted in both fake sinks by its layer-2 test (NFDR QC-36).
- **CP-496:** NFDR QC-35's no-network run, with both font hosts refused and then left unanswered,
  presses "Pause motion" on each screen it draws and asserts that the control turns on and off as
  CP-482 states (`pnpm --dir web exec playwright test`).
- **CP-497:** No field this change adds to the view or to the settings file holds personal data:
  the pause state and the words "Pause motion", "Motion paused" and "Motion reduced by macOS" are
  not personal data, and the settings file gains no field (NFDR QC-31, re-reviewed at
  `development-design`).
- **CP-498:** The reviews the NFDR names for a change of this shape are held at
  `development-design`: that motion reads no journey state and the surface derives none (QC-2, for a
  change touching `web/src/view/`); that any package added to `web/package.json` or crate added to a
  `Cargo.toml` is named with its reason (QC-24); and that any point where data enters ka-desk that
  the change adds — macOS's reduced-motion setting read by CP-499's adapter among them — is reviewed
  against QC-25's set. Its `development-security` step screens the dependencies as QC-23 states.
- **CP-501:** Every committed Behave scenario under `.behave/` passes through the test build at the
  close (NFDR § 9, layer 7, `behave .behave`, and QC-45's row for it; the request: "every committed
  Behave scenario still passes through the test build at the close"). The committed steps Locked
  Answers Gap 11 names change as it says, each keeping what it says it keeps asserting, and no other
  committed step changes (Locked Answers, Gap 11).

---

## Examples

| Scenario | Expected behavior |
|---|---|
| Motion runs; tracker18 is open with the change walk running on steps `plan` and `review`, the open station "Walk it" and the post "Harbour gate". | The water lines travel and the clouds drift; at least one ball hops on a stone; lanterns swing at the "Walk it" gate; no sun, rays, sun ring or seed ring is drawn (CP-472 to CP-477, CP-474). |
| Motion runs; the scene draws stones for the steps the walk waits on, and *Running now* shows none of them as running. | No ball is drawn on any stone (CP-473). |
| Motion runs; the project view of a project with no journey reading. | Water, sky with clouds drifting, and horizon; the water lines travel; no path, stone, gate, post, lantern or ball (CP-472, CP-473, CP-475, CP-476). |
| Motion runs; the owner moves the pointer from the window's left edge to its right edge, then out of the window. | The scene turns toward the pointer, never past DESIGN.md's maximum angle, and back to unturned when the pointer leaves; no part, header control or trail band moves by a pixel (CP-478). |
| Motion runs; ka-desk launches on the project list. | Its panels enter in reading order with the capped stagger; the "Pause motion" control and "Open the project" work during it; focus lands where it lands with motion stopped (CP-479, CP-480). |
| Motion runs; the owner presses Tab while the project view's entrance is under way. | The entrance ends at once with every panel in place and fully opaque, and focus moves as Tab moves it with motion stopped (CP-480). |
| Motion runs; the owner only moves the pointer during the entrance. | The entrance runs to its end (CP-480). |
| Motion runs; the project view is on screen and a newer view of the same project arrives with new step names. | No entrance runs (CP-479). |
| Motion runs; the server stops offering the journey reading, so "Where the project stands" gains "No longer given by KensaiApp's journey server · just now". | That line's words appear with the view and the line rises once as the *Live state change* row sets, then stands still; a minute later its words read "· 1 min ago" with no movement (CP-481, CP-487). |
| The first-use screen is open, and the project list's layer is open over the project view. | "Pause motion" is at the header's right end on both, visible and pressable (CP-482). |
| Motion runs; the owner presses "Pause motion" during the entrance while the pointer turns the scene. | Every panel is at once at its resting place and fully opaque, the scene unturned; "Motion paused" stands beside the control, which reads as pressed; no element has a CSS animation or transition and no animation runs; moving the pointer turns nothing (CP-482, CP-483). |
| Motion runs; the owner presses "Pause motion" while the ball is at the top of its hop, a lantern is swung out and a cloud is far along its drift. | At the press the ball sits on its stone, the lantern hangs straight, the cloud stands at its drift's starting point and the water lines at theirs (CP-483). |
| Pause and reduced motion are both on; the header carries "Pause motion", "Motion paused" and "Motion reduced by macOS" over the project view with the project list's layer open. | The header wraps where it must; none of the three covers any part, the trail band or the layer's content, and the focused control's ring is wholly visible (CP-482). |
| Pause is on; the server stops offering the journey reading. | The change line appears at once at its resting place with its words; nothing moves or fades (CP-483, CP-487). |
| Pause is on; the owner quits ka-desk and opens it again. | The control is off and motion runs; the settings file holds only the instances and the project open last (CP-484). |
| ka-desk runs with motion running; the owner turns on reduced motion in macOS. | All motion stops at once, with no restart and no input in ka-desk; "Motion reduced by macOS" stands beside the control (CP-485, CP-486). |
| Reduced motion is on; the owner presses "Pause motion" twice. | The control reads pressed with "Motion paused", then not pressed; nothing moves at any point; "Motion reduced by macOS" stays throughout; with the control on, both words stand beside it (CP-486). |
| Reduced motion is on and the control is off; the owner turns reduced motion off in macOS. | The water lines, clouds, ball, lanterns and the turn toward the pointer start again; no entrance or rise is replayed (CP-486). |
| Motion runs, then is stopped; the screen is compared at each moment. | The same words, lines and controls, in the same order (CP-487). |
| Motion runs; the owner presses "Copy path" while a change line rises and the scene turns. | The path is copied at the press, as with motion stopped; the focus ring on "Copy path" stays wholly visible (CP-488). |
| Motion runs; a cloud drifts behind the header and the scene turns. | Each line of header text holds 4.5 to 1, and the pause control's outline and the focus ring 3 to 1, against both the lightest and the darkest colour the scene reaches behind them over the cloud's full travel and the turn's full range (CP-489). |
| Motion runs on the project view with every scene animation of this change running. | No element alternates between light and dark or flashes more than three times in any second (CP-500). |
| Motion runs; the owner presses the pointer on a hopping ball, and presses Tab round every control twice. | The press reaches what is in front of the scene; no scene element ever holds focus (CP-490). |
| A module of `web/src/view/` calls `animate(`. | The layer-6 test fails (CP-491). |
| The motion tests of `web/tests/ui/` run. | Each of (a) to (d) runs and passes; for a project view whose waiting part holds a stopped question, the background animations keep running with motion running and none runs with pause on (CP-492). |
| `web/src/motion/` imports a module of `web/src/view/`. | The layer-6 test fails (CP-493). |
| The page sends the core a command not on QC-26's list. | The layer-2 command-list test fails (CP-494). |
| ka-desk reads macOS's reduced-motion setting while motion runs. | The setting is read by `native-services`' adapter in `ka-desk-app`, which is on QC-12's list; the pause state and the setting are held in `web/src/motion/` (CP-499). |
| The adapter that reads macOS's setting meets a failed read once. | One `warn` line naming the adapter, the failure and why continuing is correct reaches both sinks; the adapter is on QC-12's list (CP-495). |
| Both font hosts refuse their requests; the no-network run reaches the first-use screen. | "Pause motion" turns on and off there (CP-496). |
| The design adds the pause state to the view. | The field holds no personal data; the settings file gains no field (CP-497). |
| The design reads macOS's setting through a new adapter and adds no package. | The design's review names the new entry point against QC-25 and states that no package or crate was added (CP-498). |
| The change closes. | `behave .behave` passes every committed scenario through the test build, with only Gap 11's three steps changed (CP-501). |

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| The page has no motion today and no `web/src/motion/` (Change Summary; CP-491 to CP-493 are new). | Read `web/src/style.css` lines 4–5 and 31–37; `ls web/src` in the product worktree. | Every element is given `animation: none; transition: none`; `web/src/` holds no `motion/` (e38729aa). |
| The scene draws no cloud, sun, ray, lantern or ball today (CP-472, CP-473, CP-474). | `grep -rniE "sun\|ray\|cloud\|lantern\|ball" web/src` in the product worktree. | No match (e38729aa). |
| CP-474 keeps CP-442's set for everything but the clouds: no sun, rays, finish marker, seed ring or waiting object, and nothing but the readings' objects and their marks. | `uv run --locked behave features/ka_desk_draws_the_scene_behind_the_project_view.feature -n "stones, the open station a gate"`, from `.behave/`, test build, Chromium. | Passed (e38729aa). |
| CP-490 keeps the scene hidden from assistive technology, unfocusable and click-through. | `pnpm exec vitest run tests/ui/scene.test.ts -t "hidden_from_assistive\|scene_shows_no_text\|click_on_a_scene_object"`; Behave scenario "The scene is hidden from assistive technology, takes no focus, and lets every click through to the parts". | Passed (e38729aa). |
| CP-485's reduced-motion stop holds on each body today. | `pnpm exec vitest run tests/ui/reduced-motion.test.ts`, Chromium with reduced motion emulated. | Passed (e38729aa), with nothing moving at the base. |
| Every layer-4 test runs with reduced motion emulated, so a test of CP-492 that needs motion running needs a context without it. | Read `web/vitest.config.ts`. | The `ui` project's Playwright provider sets `reducedMotion: "reduce"` (e38729aa). |
| CP-484: the settings file holds exactly the instances and the project open last, and no other field. | `cargo test -p ka-desk-app --test settings_file -- a_saved_setting_reads_back_with_exactly_the_cp_28_keys after_a_project_opens_the_settings_file_holds_exactly_instances_and_last_open_with_that_project the_setting_holds_no_window_size_no_mark_and_no_found_core`. | 3 passed (e38729aa). |
| CP-494: QC-26's list names "set motion paused", and the registered commands are seven, all within the list. | Read `docs/nfdr.md` QC-26; `cargo test -p ka-desk-app --test configuration -- the_registered_commands_are_within_qc_26s_list`; read `crates/ka-desk-app/tests/entrypoints.rs` lines 43–57. | QC-26 names it; 1 passed; the seven named do not include it (e38729aa). |
| CP-491, CP-493: the architecture checks hold today, QC-9's vacuously. | `pnpm exec vitest run tests/architecture`; read `web/tests/architecture/imports.test.ts` line 43. | 13 passed; the motion check loops over no file (e38729aa). |
| The body draws no move control and no answer field (the request's guardrail, kept by CP-487). | `pnpm exec vitest run tests/ui/project-view.test.ts -t no_move_control`. | Passed (e38729aa). |
| A change line exists only for the journey reading's withdrawal and return (CP-481's domain; the record gap in Out of Scope). | Read `crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 15–34 and `words.rs` lines 248–249, 260–261. | Only `Stands` and `Walked`, only on the journey reading withdrawn or back (e38729aa). |
| The header on every screen but the project view is its heading alone (CP-482 adds the control there). | Read `web/src/view/header.ts` lines 47–53. | Any other screen removes the project controls and keeps the heading (e38729aa). |
| The two Behave scenarios Locked Answers Gap 11 names as changing pass today. | `uv run --locked behave features/ka_desk_stands_the_project_view_in_its_turned_frame.feature -n "Nothing moves"`, from `.behave/`. | 2 passed: "Nothing moves on the project view, and nothing follows the pointer" and its reduced-motion twin (e38729aa). |
| QC-31's review at `development-specs`: no field CP-482 to CP-486 adds holds personal data (CP-497). | Read `docs/nfdr.md` QC-31 and UXD UX-I16's words. | A pause flag and three fixed phrases; none is about a person. |
| No rule pins output that renders a language-level fact, so no packet line decides a rule here. | Read both packets' `README.md`. | packet does not fix it — every rendered word is a product-chosen phrase. |

---

## Out of Scope

- **The waiting animations and the quieter background motion while something waits** — FDR R-58
  and R-127, UXD UX-I7, DESIGN.md's *Waiting stone*, *Waiting ripples*, *Waiting ball* and
  *Leading waiting panel* rows and its "Waiting owns attention" paragraph. The request's words:
  "Also out: the waiting animations and the quieter background motion while something waits (FDR
  R-58, R-127)". Today ka-desk shows no waiting item: the waiting part leads with "Nothing waits on
  you that ka-desk can show." (`crates/ka-desk-core/src/domain/words.rs` line 196). Parked in
  `deferred_decisions.md` as a record gap. CP-492 (c)'s test, which QC-13 requires, still lands:
  it asserts that background motion continues, which holds without the quieter treatment.
- **A word mark and a movement for a change of state the view gives no change line for** — such as
  a step appearing in *Running now*, a station opening, or the header's state words changing (FDR
  R-57 and R-61; UXD UX-I8). The product marks only the journey reading's withdrawal and return
  (`crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 15–34). Parked in
  `deferred_decisions.md` as a record gap. CP-481 moves every change line the view does give.
- **The sun, its rays and sun ring, a finish marker and the seed ring.** The journey server gives
  neither the finish line nor the seeds not yet picked, so FDR R-68 keeps them off the scene
  (CP-442, CP-474). They, and their motion, arrive when the server gives those facts. A gate on the
  server, not a gap.
- **What the screen does when ka-desk cannot tell whether macOS asks for reduced motion.** Parked
  in `deferred_decisions.md` as a direction: neither "motion runs" nor "motion stopped" is safe
  without words saying so, and those words are the content seat's.
- **Station item 8** (focus starting on the leading line; the narrow and 200% reflow; offline
  fallback typefaces), **the timing proof**, **the "shown again" wording**, **the QC-36 warn lines
  of the adapters that exist today** (item 10), **`ka-desk-core`'s QC-47 test and RN-31's three
  cycles**, and **the owner's sign-off** — each the station's own later work. QC-35's no-network
  run still covers the new control (CP-496), and QC-36 still binds the adapter this change adds
  (CP-495, CP-499).
- **Move controls, answer fields, project lists worked out from folders, any state judged from a
  folder's files, and any journey file written.** This change adds none, and motion never decides
  what is shown or when a thing is done (CP-487). The one thing it adds that ka-desk reads from the
  machine is macOS's reduced-motion setting (CP-499), which is no folder's files and no journey
  state.
- **Announcing the control's state to assistive technology as a status message.** UXD UX-A9 lists
  no such announcement; the control's pressed state is read from the control itself (CP-482).

---

## Locked Answers (the divergence record — self-review 2026-12-10)

- **Gap 1 — The lanterns and the running ball are drawn (b):** CP-473 draws lanterns at each gate
  while it is drawn, and a running ball on the stone of a step *Running now* shows as running, while
  that stone is drawn and that step is shown as running — because the request asks for
  "the running ball's hop" and "the lanterns at the open station", and neither can move unless it
  is drawn; today neither is (`grep` in Verified Claims). CP-442 already admits both, as marks of a
  drawn stone or gate standing for a fact a part shows, so drawing them guesses nothing. The
  choice is additive and reversible. A ball is never drawn on a stone whose step no part shows
  as running, because the ball's one duty in DESIGN.md is to locate running work. How many balls,
  where more than one step is shown as running, stays the design's.
- **Gap 2 — The rays and sun ring get no motion (a):** the request lists "the rays and sun ring"
  among the motion "for what this slice draws", but this slice draws neither: CP-442 keeps the sun
  and its rays off the scene, because the server gives no finish line (FDR R-68), and DESIGN.md
  gives the sun the finish landmark's duty. The request does not ask to draw them, and drawing
  them would show a fact the server does not give, which the request's own guardrail forbids. So
  CP-474 keeps them undrawn, and they move when a later change draws them.
- **Gap 3 — Clouds in every state of the scene (b):** the request says the renderer draws clouds
  "as static sky objects". DESIGN.md gives clouds to the sky plane, which the scene draws in every
  state, so CP-472 draws them wherever the sky is, the no-reading scene included. UXD UX-S14's "water
  and horizon only" for that case names no journey object; the sky is drawn there today too.
- **Gap 4 — What "opening a screen" covers (b):** DESIGN.md runs the entrance "only on opening a
  screen, never on a poll" without listing the cases. CP-479 closes the set by domain: a change of
  the body's screen, or the project view coming to show another project. Layers and confirmations
  are not screens, and a newer view of the same screen is a poll.
- **Gap 5 — What "first input" is (b):** UXD UX-I19 and DESIGN.md say the first input finishes the
  entrance. CP-480 counts a key press, a pointer press and a scroll, and not a pointer that only
  moves, because moving the pointer is how the scene's turn is used, and counting it would cut
  nearly every entrance short. The pick is reversible.
- **Gap 6 — Both words when both are on (b):** UXD UX-I16 gives "Motion paused" to the control and
  "Motion reduced by macOS" to the setting, and does not say what stands when both hold. CP-486
  shows both, because each is true and neither hides the other.
- **Gap 7 — The pointer leaving the window (b):** DESIGN.md sets the turn's following, not what
  happens when the pointer leaves. CP-478 returns the scene to its unturned pose, the pose DESIGN.md
  gives stopped motion, so the scene never stays turned toward a pointer that is gone.
- **Gap 8 — Which changes rise (b):** the request asks for "the live state change's short rise of
  the changed mark". CP-481 applies it to every change line the view gives, when it appears or
  turns into the other change line, and not to its age words, because UXD UX-I8 says a counting
  clock "updates without moving", and not at a screen's opening, which the entrance covers.
- **Gap 9 — Motion after reduced motion turns off (b):** CP-486 starts the recurring motions again
  and replays nothing, because UXD UX-I16 has ka-desk follow the setting, and an entrance or rise
  replayed late would mark no change.
- **Gap 10 — The waiting-kind motion test (e):** NFDR QC-13's check asserts "continuing background
  motion for each waiting kind with motion enabled", and the request's list of QC-13's tests leaves
  it out. CP-492 (c) states it, because a check a record requires folds in whatever the request
  defers. It can pass without the quieter treatment the request rules out: it asserts only that
  the background keeps running, on a view the test gives. The same holds for CP-491, CP-493,
  CP-494 and CP-497, which the request names only in part, and for CP-495 (NFDR QC-12, QC-36) and
  CP-496 (NFDR QC-35), which bind the new control and the adapter this change adds although the
  request puts item 8 and item 10 out, and for CP-498 (NFDR QC-2, QC-23, QC-24, QC-25), the reviews
  those entries name for a change of this shape.
- **Gap 11 — Behave scenarios that change (f):** three committed steps assert what this change
  makes false. In `ka_desk_stands_the_project_view_in_its_turned_frame.feature`, the scenario
  "Nothing moves on the project view, and nothing follows the pointer" asserts no animation runs
  with motion running (CP-475 to CP-478); it keeps asserting that no part moves while the pointer
  moves, and its reduced-motion twin is unchanged. In
  `ka_desk_draws_the_scene_behind_the_project_view.feature`, the step "the scene draws nothing but
  water, sky, horizon, a path, stones, gates, posts and marks of the stones and gates it draws"
  (line 61) and the step "the scene draws water, a sky and a horizon only, with no path, no stone,
  no gate and no post" (line 122) meet the clouds (CP-472); each keeps asserting everything it
  asserts, with clouds added to what the scene may draw. Tests that measure geometry with motion
  running, in `web/tests/e2e/` and the Behave scenarios not opened with reduced motion, keep what
  they assert — the resting geometry — and are not named as changing. The request asks that every
  committed Behave scenario "still passes"; CP-501 keeps that bar for every scenario, and these three
  steps are the one departure from leaving them as committed, because the motion and the clouds the
  request asks for make their old words false. Each changed step still passes, and still asserts
  what is said above that it keeps.
- **Gap 12 — Where the setting is read and what owns it (e):** the request names `native-services`
  for the setting; SDD § 3 gives that part, in `crates/ka-desk-app`, reduced motion, and the Core ↔
  `native-services` seam the motion preference; NFDR QC-13 gives `web/src/motion/` the pause
  control's state and the setting. Those records leave no choice to make, so CP-499 states each,
  citing it, and NFDR QC-12's "a new port's adapter joins it" makes CP-495 bind the adapter rather
  than leave it optional. What the adapter and its port are named, and how the setting reaches the
  page, stay the design's. QC-26 lists "set motion paused" among the page's commands, and SDD § 3
  keeps pause state out of `local-settings` (CP-484).

---

## Review fold

1. Where the reduced-motion setting is read, and which part owns it and the pause state — fixed: new CP-499; CP-495 and CP-498 bind CP-499's adapter; Out of Scope (item 10 line); Examples; Locked Answers Gap 10 and Gap 12
2. The scene's moving objects at their resting geometry when motion stops — fixed: CP-483 (clouds, ball, lanterns and water lines at rest, and every drift, hop, swing and travel ends at once); Examples
3. The pause control not covering the project's state — fixed: CP-482 (the header stays above any open layer, may wrap, and covers no part, trail band, layer content or focus ring); Examples
4. Contrast of controls and focus marks while the scene moves behind them — fixed: CP-489 (controls' outlines, the focus ring and step-state shapes hold 3 to 1); Examples
5. The flash limit on the motion this change adds — fixed: new CP-500; Examples
6. No state judged from a folder's files — fixed: Out of Scope (the move-controls line names it)
7. Every committed Behave scenario passing at the close — fixed: new CP-501; Examples; Locked Answers Gap 11
8. The running ball tied to any stone, not to running work — fixed: CP-473 (the ball only on the stone of a step *Running now* shows as running); Examples; Locked Answers Gap 1
9. Text contrast "at every moment of every effect" — fixed: CP-489 (measured against the lightest and the darkest colour the scene reaches behind the element over each motion's full range)
