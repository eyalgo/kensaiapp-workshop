# Change request — 2026-12-30_write-the-step-name-on-each-stone

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain carries through the
pipeline. **Opened by hand.** No 宿場 Shukuba station stands behind it: when it was opened, ka-desk had
no picked seed and no open station. It rests on the owner's words of 2026-12-30, quoted below, and on
their answer the same day to open it now. The Tech Lead's `ad-hoc-plan` comes later, when the owner
asks for it.*

---

**Request:** In the project screen's scene, each stone shows the name of its own step, written on the stone. The owner's words, 2026-12-30: "I think that the step name should be on the stones. white on the blue, blue on the current white." And: "open a change to add the step name on the proper stone in the project's screen. Later the tech lead will create an ad-hoc-plan".

What is true today:

- The core already gives every stone its step's name (`products/ka-desk/crates/ka-desk-core/src/domain/scene.rs`, `running_stones`). The web scene keeps that name only in a data attribute (`products/ka-desk/web/src/view/scene.ts`, `drawObject`). The only words the scene draws are the gates' names, each on its plate.
- A done stone is blue and a running stone is light with an ink ring (`products/ka-desk/web/src/style.css`, `.scene-stone-done` and `.scene-stone-running`). Every stone drawn is one or the other.

What must be true after:

1. Every stone the scene draws carries its own step's name, whole and exactly as the journey server gives it. It is never shortened, cut off or replaced by a number. Two stones of one step, such as two runs of it, each carry the name.
2. The name is white on a blue stone and blue on a light one. When a running step becomes done, its name stays and changes colour with the stone.
3. The name is on the stone it belongs to. It goes where the stone goes, including the one movement a changed step's stone makes, and leaves with it.
4. Every name can be read. Its contrast is at least 4.5 to 1 against what is behind it (`products/ka-desk/docs/UXD.md` UX-A2). Its letters, measured on the screen after the scene's tilt and distance, are no smaller than the smallest text size `products/ka-desk/docs/DESIGN.md` gives, 11px today. No other stone, gate, post, plate or ball covers any part of it, at any moment of a ball's hop.
5. Item 4 holds in windows of 1440 by 900 and 960 by 900 CSS pixels, the two wide windows the tests already use, with motion running and with motion stopped. It is proved with the chain's longest step names, `implementation` and `code-integrity`, on near and far stones. It is also proved with the fullest path a real change walk gives: every earlier step done, and the audit's several runs of one step running together.
6. A reading panel in front of the scene may still cover part of it, as it does today, above all in a narrow window. That is not a failure of item 4, because the panels say the same words (UX-A11, UX-A12).
7. A step name that holds markup is shown as plain text and adds no element to the page.

**What is hard about it.** Tried on 2026-12-30 with the present stylesheet and 13 stones at 1440 by 900, a bold 15px name laid flat on each stone comes out about 13px high in all on the nearest stone and about 6px on the farthest, because the plane is tilted and shrinks with distance. The stones also overlap: the farther ones are 26 to 45px high and stand 16 to 28px apart. So putting the words in is not enough for item 4. This request does not say how to meet it. Whether the words lie on the stone or stand up, and whether the stones' size, spacing or places change, is a design call. It is made where the design is made, and recorded there with its reason. If the places of the stones have to change, the scenarios and tests that pin them change with them. If no way meets items 1 to 5 together, the planning run says so and names what fails, and no name is quietly dropped or made unreadable.

**The design document changes with it.** The owner approved, on 2026-12-30, that this change includes the small edit `products/ka-desk/docs/DESIGN.md` needs. Three places there do not fit words written directly on a stone: "Scene words always have an opaque label plate" (§ *Colors*), the *Scene plate* paragraph, which gives step labels the same upright plate as station labels, and "all words remain on opaque plates" (the *Rays* row under *Motion*). After the change they say what is true of the stones, and the document's version and notes record why. The rule stays as it is for every other scene word, such as a gate's name. No readable text sits over moving water or rays, because the stone's own flat colour is behind it. No other rule in that document changes unless meeting item 4 needs it.

**What pins the old state and has to follow.** The case `the_scenes_only_text_is_each_gates_name_on_its_plate` in `products/ka-desk/web/tests/ui/scene.test.ts`, and the comment above `createScene` in `scene.ts` ("shows no word but the gates' names"). In QA's folder `products/ka-desk/.behave/`: the step "no word of the scene lies outside a plate" (`features/steps/approved_scene_plate_steps.py`), the two features that use it (`ka_desk_draws_the_approved_gate_post_and_stones.feature` and `ka_desk_draws_the_scene_behind_the_project_view.feature`), and the first one's description, which calls the gate's name "the scene's only words". Every edit under `.behave/` is QA's, and the developer makes none there.

**What must not be weakened.** The panels keep every step word they show today: the step's name, its run, and `done`. The scene stays hidden from assistive technology, takes no focus and no click, and shows nothing the panels do not also say (UX-S14, UX-A12). A blue stone still means done and a light stone with its ball still means running. Pause and macOS reduced motion still stop all motion with every word kept. An old reading kept after the server is lost keeps its stones and their names. The scene still draws only the steps ka-desk was given, so no stone and no name appears for a step that is still to come. The app still asks for no move and writes no journey file.

**Not in this change:**

- Dropping the *Running now* panel. The owner wants that separately, afterwards: "I meant only to drop *Running now*. Once the steps are there, I don't need it." Because the scene is hidden from assistive technology, that later change has to settle where the panels say the step words then.
- The instance screen, and anything on it.
- Stones for steps not reached yet, and names on the posts.

Sizing: the acceptance boundary is items 1 to 7, one capability: a stone says which step it is. The stylesheet, the scene code, the design document's words and the tests are obligations of that one capability and land together. No case known to be red when this change opens is turned green by it, and it leaves no known red.

**Category:** feature
**Behaviour:** changing
**Lane:** full
**Classified because:** "the step name should be on the stones": the scene shows words it does not show today, and a committed test and a committed scenario step pin that it shows none outside a gate's plate.
**Size:** not shown — before a plan there are no task loads to read. The largest piece that must land whole is the name drawn on the stone, its look in the stylesheet and the tests that pin the scene's words, because those tests go red the moment the name appears. Estimated about 14 files, about 2 of them new: the web scene, its stylesheet and perhaps its places, the web scene tests, `DESIGN.md`, and QA's features and steps. Set beside the sealed change `2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges` (41 files, 14 new, +2540 −129 lines), it is not clearly bigger, so it stays whole.
**Behaves differently:** each stone in the scene shows its step's name, white on blue when done and blue on light when running; today a stone shows no word. `the_scenes_only_text_is_each_gates_name_on_its_plate` in `web/tests/ui/scene.test.ts` and the Behave step "no word of the scene lies outside a plate", used by two features, must expect the stones' names. Tests that pin the stones' places or size (`web/tests/unit/scene-place.test.ts`, `web/tests/ui/scene-look.test.ts`, `ka_desk_keeps_each_scene_object_in_its_place.feature`) change only if meeting item 4 moves or resizes the stones.
**Why this lane:** full, because a decision about what is delivered is still open: "Whether the words lie on the stone or stand up, and whether the stones' size, spacing or places change, is a design call." No way of meeting "Every name can be read" on the far, overlapping stones is known yet, and the trial above shows that the plain way fails.
**Why not the others:** not medium, because medium needs the request to settle what a person sees, and here the look of the words and perhaps of the whole path is open; the gate's plate is no piece to copy, since it stands upright on its own paper ground and the owner asked for words on the stone's own colour. Not small, because the screen shows something new, which is neither wording with the same meaning, clean-up, tests nor a record.
