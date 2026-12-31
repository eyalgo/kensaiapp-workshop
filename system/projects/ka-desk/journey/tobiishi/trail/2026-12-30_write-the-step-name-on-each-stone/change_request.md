# Change request — 2026-12-30_write-the-step-name-on-each-stone

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain carries through the
pipeline. **Opened by hand.** No 宿場 Shukuba station stands behind it: when it was opened, ka-desk had
no picked seed and no open station. It rests on the owner's words of 2026-12-30, quoted below.
**Amended the same day**, after the owner saw a sketch of the first plan's layout. That plan is set
aside, on the branch `set-aside/first-plan-stone-names`, and is not the plan for this request: the
Tech Lead's `ad-hoc-plan` runs again from what stands here.*

---

**Request:** In the project screen's scene, each stone shows the name of its own step, in plain words, written on the stone.

The owner's words, 2026-12-30, when asking for it: "I think that the step name should be on the stones. white on the blue, blue on the current white." And: "open a change to add the step name on the proper stone in the project's screen. Later the tech lead will create an ad-hoc-plan". Later that day, after seeing the sketch: "Correct with some adjustments. Let's make the names "not technical". Capitalize, remove hyphens. The sudits should say which audit. then build it." ("sudits" is audits.) And then, on the capitals: "Make the steps "camel case" -> Example Spec Review , Not Spec review."

What is true today:

- The core gives every stone its step's name exactly as the journey server gives it, such as `code-integrity`, and nothing about which run it stands for (`products/ka-desk/crates/ka-desk-core/src/domain/scene.rs`, `running_stones`; `SceneObject` in `domain/view/project.rs`). The run is known one step earlier (`ShownEntry` in `domain/project/kept_steps.rs`) and is left out.
- The web scene keeps that name only in the `data-scene-for` attribute (`products/ka-desk/web/src/view/scene.ts`, `drawObject`). The only words the scene draws are the gates' names, each on its plate.
- A done stone is blue and a running stone is light with an ink ring (`products/ka-desk/web/src/style.css`, `.scene-stone-done` and `.scene-stone-running`). Every stone drawn is one or the other.
- The server gives each running audit as the step `audit` with a run of its own, `audit-development-<step>`, such as `audit-development-design`. The panel names a running step's run only when the step has more than one (`step_lines` in `domain/project_screen/running.rs`).

What must be true after:

1. **Every stone the scene draws carries its own step's name in plain form.** Each hyphen becomes a space and the first letter of every word becomes a capital: `spec-review` reads "Spec Review", `code-integrity` reads "Code Integrity", `red-behaviour` reads "Red Behaviour", `specs` reads "Specs". The words stay apart, with one space between them, as in the owner's example. Nothing else in the name changes. This is one rule for any name, with no list of known steps, so a step ka-desk has never seen follows it too. The name is never shortened, cut off or replaced by a number. If the rule would leave nothing to read, the name shows as given.
2. **A running audit's stone says which audit it is.** For the step `audit` with a run `audit-development-<step>`, the stone reads that step's plain name followed by "Audit": "Specs Audit", "Design Audit", "Plan Audit", "Content Audit", "Implementation Audit". This holds when several audits run and when only one does. An audit whose run does not have that form shows the run itself by the rule of item 1, so a run `audit-other-thing` reads "Audit Other Thing". With no readable run it reads "Audit". It never guesses which audit it is. A finished audit is one stone with no run, so it reads "Audit". Two running stones of any other step each carry that step's name.
3. The name is white on a blue stone and blue on a light one. When a running step becomes done, its name stays and changes colour with the stone. Only the audit's words change then, as item 2 says.
4. The name is on the stone it belongs to. It goes where the stone goes, including the one movement a changed step's stone makes, and leaves with it.
5. **Every name can be read, whole.** Its contrast is at least 4.5 to 1 against what is behind it (`products/ka-desk/docs/UXD.md` UX-A2). Its letters, measured on the screen after the scene's tilt and distance, are no smaller than the smallest text size `products/ka-desk/docs/DESIGN.md` gives, 11px today. Every part of it is inside its stone. Nothing in the scene hides any part of it, at any moment of a ball's hop: no other stone, gate, post, plate, ball or name, and not its own stone or its own ball either.
6. **Item 5 is proved by what is painted, not only by element boxes.** A name stood upright about its stone's centre sinks: its lower half goes under the stone's own surface in the tilted scene, while its box still measures as if all of it showed. So at least one proof has to fail when part of a name is not painted, and it has to be seen failing on a sunken name.
7. Items 5 and 6 hold in windows of 1440 by 900 and 960 by 900 CSS pixels, the two wide windows the tests already use. They hold with motion stopped and with motion running, including the scene's full turn toward the pointer (7 degrees). They are proved with the longest names, "Implementation Audit", "Implementation" and "Code Integrity", and with the fullest path a change walk gives: up to 12 done steps, `specs` to `security`, and the five audits running together (of `specs`, `design`, `plan`, `content` and `implementation`), 17 stones.
8. A reading panel in front of the scene may still cover part of it, as it does today, above all in a narrower window. That is not a failure of item 5, because the panels say the same facts (UX-A11, UX-A12). The two nearest stones and their balls stay clear of the panels, the header and the trail band in both wide windows, as a scenario already requires.
9. A step name or run that holds markup is shown as plain text and adds no element to the page.

**Where the words are made.** The core makes them, because it owns every word the page draws, and the page only draws what it is given. The words are given beside the name the server gave, not in its place. The name as given stays on the scene object and in `data-scene-for`, because the tests and QA's scenarios find each stone by it and their stated contract is the name "exactly as the server gives it".

**The panels gain one line in one case.** The scene may show nothing the panels do not also say (UX-S14, UX-A12). "Code Integrity" on a stone and "Step: code-integrity" in the panel are the same fact, so that holds. One case does not: when a single audit runs, the panel says only "Step: audit" while the stone would say "Design Audit". So a running `audit` step names its run in the panel even when it is the only one, with the line the panel already uses for several, "Identified as audit-development-design". No other panel word changes in this change: a step still reads "Step: code-integrity", as given.

**The direction the owner accepted.** The sketch showed larger stones in rows of about three, in place of today's single winding line, with the names standing upright on them. The owner answered "Correct with some adjustments", so that direction stands: larger stones, rows of about three, names upright. The exact sizes, places and stance are the design's to settle and record with their reason.

What the trials showed, as evidence and not as a prescription. All were throwaway pages using the real stylesheet, drawn at rest, without the turn, and with only each name's first letter a capital. Capitals on every word make some names slightly wider:

- On today's stones and places, names laid flat came out between 11 and 5px on the 17-stone path, and the farthest stones covered each other's names. Putting the words in is not enough.
- With larger stones in rows of three, all 17 names came out between 13 and 19px at 1440 by 900 and at 960 by 900, and no stone covered another stone's name. Two faults were left: "Implementation Audit" reached slightly outside its stone, and one ball at the top of its hop touched it. A small adjustment should clear both.
- An upright name sank as item 6 says. Lifting it off the stone's surface before standing it up worked in the sketch.
- At 960 by 900, with panels 300 and 480px high standing in for the real ones, four names were wholly or partly behind the right panel. Item 8 allows it, but the fewer the better.

If no arrangement meets items 1 to 9 together, the run that finds out says so and names what fails. No name is quietly dropped, shortened or made unreadable to pass.

**Two documents change with it.**

- `products/ka-desk/docs/DESIGN.md`. The owner approved this edit on 2026-12-30. Three places do not fit words written directly on a stone: "Scene words always have an opaque label plate" (§ *Colors*), the *Scene plate* paragraph, which gives step labels the same plate as station labels, and "all words remain on opaque plates" (the *Rays* row under *Motion*). After the change they say what is true of the stones. The rule stays for every other scene word, such as a gate's name. No readable text sits over moving water or rays, because the stone's own flat colour is behind it. Where the document describes the stones' size or path, it says the new one. No other rule in it changes unless item 5 needs it.
- `products/ka-desk/docs/CONTENT.md`. This edit follows from the owner's words that the names be "not technical" and read "Spec Review , Not Spec review". Three rules there do not fit that. One asks for sentence case: "Authored labels, headings and status words must use sentence case" (§ *Grammar and mechanics*). Two keep names as their source gives them: "Preserve the spelling of product names, role names and names supplied by a project" (the same section) and "Names, file paths, quoted questions and returned reasons must remain faithful to their source" (above the banned-word table). They gain one stated exception: a step's name on a stone of the project screen takes the plain form of items 1 and 2, with a capital on every word. Every other authored label keeps sentence case. Every other name, and every step name outside the scene, stays as given.

Each document's version and notes record why.

**What pins the old state and has to follow.**

- Rust, under `products/ka-desk/crates/ka-desk-core/`: the scene's tests (`src/domain/scene/tests.rs`), the view record's tests and its documented example (`src/domain/view/tests.rs`, `src/domain/view/project.rs`), the tests that build scene objects (`src/domain/scene/moves/tests.rs`), and the list of public items (`tests/architecture/core-public-items.txt`), where the scene object gains the words. The *Running now* tests (`src/domain/project_screen/tests/running_now.rs`) gain the single-audit case.
- Web, under `products/ka-desk/web/`: the scene object's type (`src/bridge/port.ts`) and the test fixtures that build one (`tests/ui/support/`). `the_scenes_only_text_is_each_gates_name_on_its_plate` (`tests/ui/scene.test.ts`). `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` (`tests/ui/reflow-and-contrast.test.ts`). `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps` (`tests/ui/scene-look.test.ts`), if no two stones overlap any more. The tests of the stones' places (`tests/unit/scene-place.test.ts`). The comments above `createScene` in `src/view/scene.ts` and above the places in `src/view/scene-place.ts`.
- Readers of `data-scene-for`, in the web tests, `tests/e2e/look-and-read.spec.ts` and QA's folder, keep reading the name as given and need no change for the new words.
- QA's folder, `products/ka-desk/.behave/`: the step "no word of the scene lies outside a plate" (`features/steps/approved_scene_plate_steps.py`) and the two features that use it, `ka_desk_draws_the_approved_gate_post_and_stones.feature`, whose description calls the gate's name "the scene's only words", and `ka_desk_draws_the_scene_behind_the_project_view.feature`, whose description says the scene "shows no word a part does not show". `ka_desk_keeps_each_scene_object_in_its_place.feature` pins the winding line, its title and description included, and 13 stones to the reference's places. Every edit under `.behave/` is QA's, and the developer makes none there.

**What must not be weakened.** The panels keep every step word they show today: the step's name, its run, and `done`. The scene stays hidden from assistive technology and takes no focus and no click. A blue stone still means done, and a light stone with its ball still means running. A stone's place still depends only on its position among the stones, so one that appears or goes moves no other, and each further step's stone still stands farther away. Every stone still stands nearer than the gate, and the gate nearer than the posts. Pause and macOS reduced motion still stop all motion with every word kept. An old reading kept after the server is lost keeps its stones and their names. The scene still draws only the steps ka-desk was given, so no stone and no name appears for a step that is still to come. The app still asks for no move and writes no journey file.

**Not in this change:**

- Dropping the *Running now* panel, or changing its step words beyond the one line above. The owner wants the panel gone afterwards: "I meant only to drop *Running now*. Once the steps are there, I don't need it." `products/ka-desk/docs/PRD.md` version 11 says what replaces it, and that is a later change.
- The instance screen, and anything on it.
- Stones for steps not reached yet, and names on the posts.

Sizing: the acceptance boundary is items 1 to 9, one capability: a stone says, in plain words, which step it is. The words, their look, the stones' new arrangement, the panel's one line, the two documents and the tests are obligations of that one capability and land together. No case known to be red when this change opens is turned green by it, and it leaves no known red.

**Category:** feature
**Behaviour:** changing
**Lane:** full
**Classified because:** "the step name should be on the stones" and "The sudits should say which audit": the scene shows words it does not show today, the core gives the page something new, and committed tests and a committed scenario step pin that the scene shows no word outside a gate's plate.
**Size:** not shown — before a plan there are no task loads to read. The largest piece that must land whole is the stones' new arrangement with the names standing on them: the scene's drawing, its stylesheet, its places and the tests that pin all three. Estimated about 30 files, about 4 of them new: the core's scene, its view record, the panel's step lines and their tests, the public-items list, the web scene, its places, its stylesheet and its bridge type, the web scene tests and fixtures, `DESIGN.md`, `CONTENT.md`, and QA's features and steps. Set beside the sealed change `2026-12-26_keep-finished-steps-as-blue-stones` (47 files, 6 new, +3179 −123 lines), which crossed the same core and web parts, it is not clearly bigger, so it stays whole.
**Behaves differently:** each stone in the scene shows its step's name in plain words, white on blue when done and blue on light when running, and a running audit says which audit it is; today a stone shows no word. The stones are larger and stand in rows of about three instead of one winding line. The panel names the run of an audit that runs alone; today it names a run only when there are several. The tests that must expect something else are the ones listed under "What pins the old state and has to follow".
**Why this lane:** full, because a decision about what is delivered is still open: "The exact sizes, places and stance are the design's to settle", and they are what a person sees of the whole path. No arrangement is yet known to meet items 5 to 7: the sketch left "two faults" and was "drawn at rest, without the turn".
**Why not the others:** not medium, because medium needs the request to settle what a person sees, and here the direction is settled but the arrangement of 17 stones that keeps every name whole through the hop and the turn is not; the gate's plate is no piece to copy, since it stands on its own paper ground and these names stand on the stone's colour. Not small, because the screen shows new words, a new arrangement and a new panel line, which is neither wording with the same meaning, clean-up, tests nor a record.

**Sealed:** 2026-12-31 — accepted; merged to `main` via `--no-ff`.
