# Change Spec — Keep finished steps as blue stones

**Date:** 2026-12-26
**Category:** feature
**Behaviour:** changing
**Request:** While a project is open, ka-desk keeps the steps of the change in flight that it has seen running, and shows the ones the walk has gone past as done: a blue stone on the path in the scene, and the word `done` beside that step in the parts. Today each new `read_change_step` answer replaces the one before it (`products/ka-desk/crates/ka-desk-core/src/domain/project.rs`, `Held::take`), and `running_stones` in `products/ka-desk/crates/ka-desk-core/src/domain/scene.rs` draws only the steps of the answer held now, so a step's stone goes as soon as the walk moves on. The owner saw "only one blue ball" and asked where the path of previous steps was. `products/ka-desk/docs/UXD.md` UX-F2 steps 3 and 4 ask for it ("The done ones are blue"), and `products/ka-desk/docs/CONTENT.md` § Item updates, *A kept step* (lines 225–239), says exactly when a kept step may be called `done` and when it may not. Follow that rule as written, all of it: a step is `done` only when an answer since the project was opened gave it running, and a later answer for the same change gives a step that was not given beside it and gives no entry for the first step. A step that is given again is running again. One of several parallel runs leaving while another is still given leaves the step running. A walk that halted or ended with no step taking its place says only that the information is no longer given. A step from before the project was opened, or still to come, is neither drawn nor given a word, and the last step of a change is never called done. The running step's stone stays white with its hopping ball. The kept stones go when the change in flight is another one, and nothing is kept between launches. What the scene shows, the parts say in words too (UX-A12). These must not be weakened. Nothing on the screen asks for a move or sends an answer, and the app writes no journey file. No state is judged from a folder's files. What the server does not give is never shown as empty or as a guess: an old reading kept after the server is lost never turns a step done, and the step's place in the chain still says it cannot be shown yet (`products/ka-desk/docs/SDD.md` RN-21). Both panel columns stay straight and the scene keeps covering every edge of the window. Pause and macOS reduced motion still stop all motion with every word kept. Every committed Behave scenario still passes at the close.
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened. No rule here renders a language-level fact (step names are the server's values and `done` is a word the product chooses), so neither packet decides a rule.

**Review folded:** e449581309a36592

---

## Change Summary

While a project is open, ka-desk keeps each step of the change in flight that it saw running. Once a later answer shows the walk went past a step, the scene keeps that step as a blue stone and *Running now* shows `done` beside it, under `CONTENT.md`'s *A kept step* rule. Today a step's stone and line disappear as soon as the walk moves on.

Throughout, an **answer** is one `read_change_step` answer that the core takes as the reading in force: it is for the open project, it is complete and of the declared shape, and it is not an old reading kept after a loss (`fdr.md` R-111, R-123). A **step** is identified by its step name, and an **entry** is one step-and-run pair an answer gives. The **change** is identified by the change name the answer gives. **This project was opened** counts from the most recent time the project view came onto this project from another project, or from ka-desk's start. Choosing this project again while no other project was opened in between, from the header or from the project list, and coming back to the project view from another screen, do not open it anew (`## Locked Answers` Gap 2).

---

## Rules

### Which steps are done

- **CP-672:** A step of the change in flight is **done** when both of these hold, and not otherwise (`CONTENT.md` § Item updates, *A kept step*):
  1. an answer taken since this project was opened gave an entry for the step, for that change; and
  2. a later answer for the same change gives no entry for the step, and gives at least one step that was not given in the most recent answer that gave the step an entry.

  "A later answer" means any later answer while the kept steps last (CP-676), not only the next one. So a step whose stone and line left under CP-673's *No step takes its place* turns done at a later answer that meets item 2, and is drawn again, done, at its place (CP-680). Run names play no part: an answer that gives any entry for a step, under any run name, gives that step.

  **Once done, a step stays done** through every later answer that gives no entry for it, whatever else that answer gives or leaves out: an answer with no steps, an answer that gives only steps already given, and an answer whose change has halted. It stops being done only when an answer gives an entry for it again (CP-673, *Given again*), or when the kept steps go (CP-676). CP-673's *No step takes its place* never applies to a done step.
- **CP-673:** In these cases a step that had been shown is **not done** (`CONTENT.md` § Item updates, *A kept step*, "When a later answer gives less"):
  - **No step takes its place.** The step is not done, a later answer gives no entry for it, and every step that answer gives was in the most recent answer that gave the step an entry. That covers an answer with no steps at all, and an answer whose change has halted or ended. The step's stone and its line leave at once, and *Running now* says only that something shown there is no longer given, with the line `Something shown here before is no longer given · {age}` as today. They stay out until an answer gives the step again, which makes it running, or meets CP-672, which makes it done.
  - **Given again.** An answer that gives an entry for a done step makes it running again: it loses `done`, and is drawn and listed as a running step (CP-679).
  - **Parallel runs.** While any entry for the step is given, the step is running, however many of its runs have left.
- **CP-674:** ka-desk shows no stone and no line for a step that no answer since this project was opened has given an entry for, whether it ran before the project was opened or is still to come. As a result, the last step a change gives is never called done: no later answer for that change gives another step after it.
- **CP-675:** Nothing but an answer that meets CP-672 turns a step done, and nothing else counts as evidence for it:
  - an old reading kept after the journey server is lost (`CONTENT.md`: "An old reading kept after the server is lost never turns a step done");
  - an answer the core cannot use, or one it refuses (`fdr.md` R-111);
  - an answer for another project, a late reply from before this project was last opened, or an answer from an older server process (`fdr.md` R-123);
  - an answer that gives a running change with no name.

  Item 1 of CP-672 needs an answer that names the change, and item 2 needs an answer that names the same change.
- **CP-676:** **How long the kept steps last.** ka-desk keeps the steps of one named change, for the open project, in memory only.
  - **They go when:** an answer names a different change as running; another project is opened; or ka-desk quits.
  - **They stay through:** the same project opened again with no other project opened in between; another screen shown and then the project view again; and a lost journey server.
  - **Nothing written:** ka-desk writes nothing for them, inside a journey folder or anywhere else, and keeps nothing of them between launches (`fdr.md` R-13, R-49, R-90; SDD § 3, *What is held*).

  When the change is another one, the kept stones leave at once, with no movement, and the new change's stones are drawn as stones of a replaced change are today.
- **CP-677:** Kept steps are drawn only while the answer held now gives the same named change as running. In every other case the scene draws no stone and *Running now* no line for a kept step, and the kept steps are still held under CP-676. The other cases are: no change in flight (the walk ended, nothing pending, no state file); a state file the server could not read, or one that is not a change walk's; a change with no name; and a change-step reading that is not offered, cannot be shown or was never read.

### The scene

- **CP-678:** Each done step is **one stone** on the path, however many runs it had. A done stone is blue, in the design language's colour for completed steps (`DESIGN.md` § Colors, *Ordinary work* `{colors.primary}`; UXD UX-F2 step 4). It carries no ball, and it differs both from a running stone and from an ink stone.
- **CP-679:** A running step's stone stays as it is today: one stone for each entry the answer gives, light (`{colors.paper}`) with an ink ring, and a ball that hops on it.
- **CP-680:** **The order of the stones, nearest first.**
  - The stones follow the order in which an answer since this project was opened first gave each step an entry for this change.
  - Steps first given by the same answer keep that answer's order.
  - The stones of one step given by several runs stand together, at that step's place, in the order the answer gives its runs.
  - A step keeps its place in this order while the kept steps last (CP-676): as a running stone, as a done stone, after its stone has left and come back as done, and when it is given again.
  - When a stone leaves, the stones farther than it close up.

  So a step that turns done stays where its stone stood, no other stone moves because of it, and a step newly given stands farther than every stone already drawn.
- **CP-681:** A done stone never moves on its own, with motion running or stopped. It turns blue where it stands, or appears blue at its place, with no movement. The movement that marks the change is its line's mark in *Running now* (CP-685; `DESIGN.md` § Components, *Motion*, *Live state change*). A running stone moves exactly as it does today: a newly given step's stone, and a step given again, move once in the view that first marks the step's line, while motion runs.
- **CP-682:** A done stone holds a contrast of at least 3 to 1 against the scene behind it, since it is a shape that carries a step's state (UXD UX-A2, WCAG 2.2 1.4.11).
- **CP-683:** The scene stays hidden from assistive technology and cannot take focus (UX-A12). It carries no word for a done stone. The word `done` for it is in *Running now* (CP-684), as the design language puts every scene state's word in the reading panels (`DESIGN.md` § Components, *Scene plate*: "Required state information is also in the reading panels").

### Running now

- **CP-684:** Each done step has one line in *Running now*, nested under the change's line `Change in flight: {change key}`, where the step lines stand today.
  - The line reads `Step: {step name}`, with the word `done` beside it as that line's state word, on the design language's done state chip (`DESIGN.md` § Components, *State chip*, `{components.chip-done}`; UXD UX-F2 step 3).
  - The word is exactly `done`. No line says the step passed, was approved, succeeded or merged, or when it ended (`CONTENT.md` § Item updates, *A kept step*).
  - A done step's line carries no `Identified as {run name}` line under it. It keeps the line `Its place in the chain can't be shown yet.` under it, as every step line does (SDD RN-21).
- **CP-685:** **The step lines' order, and their marks.**
  - *Running now* lists the change's step lines in the order of its stones, nearest first (CP-680), so the parts say what the scene shows (UX-A12).
  - A step line that is not in the view drawn before it carries the mark `New · {age}`. That covers a step shown for the first time, and a step whose stone and line left under CP-673's *No step takes its place* and are drawn again, whether it comes back running or done.
  - A step line in the view drawn before it whose step turns done, or turns running again, carries the mark `Updated · {age}`.
  - A done step's line drawn again once CP-677 lets kept steps be drawn again is not marked for coming back. A mark it carried before keeps its first-shown age, under the lifetime below.
  - Each age counts from the view that first showed that difference, and the mark stays until that line changes again or the owner switches project (`CONTENT.md` § Item updates; UXD UX-I8).
- **CP-686:** A step turning done, or turning running again, is not announced to assistive technology (UXD UX-A9; `CONTENT.md` § Accessibility of text: "do not narrate every clock tick or running-step update").
- **CP-687:** The word `done` holds a text contrast of at least 4.5 to 1 against its ground (`fdr.md` R-63; UXD UX-A2).

### Motion stopped, and a lost server

- **CP-688:** With "Pause motion" on, or with macOS's reduced-motion setting on, no stone moves and no animation runs. A step that turns done still turns blue in the scene, and its line still shows `done` and its mark, both with no movement (`fdr.md` R-59, R-60, R-61; UXD UX-I16, UX-A7).
- **CP-689:** While the journey server cannot be reached, the scene keeps its done stones as last drawn. *Running now* keeps their lines, marked old with the reading's read time as every line of that reading is today (`fdr.md` R-50; UXD UX-S14). No step turns done until an answer comes again (CP-675). The first answer after the server answers again counts under CP-672 like any other.

### What stays as it is

- **CP-690:** These do not change:
  - nothing on the screen asks for a move or sends an answer;
  - ka-desk writes no journey file;
  - no state is judged from a folder's files (`fdr.md` R-41, R-49, PD-1, PD-3);
  - every step line, done or running, keeps `Its place in the chain can't be shown yet.` (SDD RN-21);
  - the scene still covers every edge of the window, and both panel columns still stand straight.

### Checks the records above the change require

- **CP-691:** The core decides which steps are done, the order of the stones and lines, and the word `done`, and puts them in the view it sends. The web surface draws them in the order given, and sorts, filters and derives none of them (NFDR QC-2; ADR-0004). This is NFDR QC-2's named review gate at `development-design`.
- **CP-692:** The kept steps and the rule that decides `done` live in `ka-desk-core` and reach no process, network, file, environment variable or clock. A mark's age comes from the moments the core is already given (NFDR QC-11, checked by `cargo clippy --workspace --all-targets -- -D warnings`).
- **CP-693:** Any animation a done stone, a done line or its mark takes is started through `web/src/motion/`. With pause or reduced motion on, none runs, and the word stays (NFDR QC-13, checked by `pnpm --dir web exec vitest run tests/ui`, and its layer-6 check that `animate(` appears only in `web/src/motion/`).
- **CP-694:** A done step's name reaches the page as text only, through no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` (NFDR QC-18). A done step named `<img src=x onerror=alert(1)>` shows as those characters and adds no element.
- **CP-695:** Whatever the view gains for kept steps holds no personal data. It holds the step names the journey server gives and whether each step is done, and nothing else (NFDR QC-31, its named review gate at `development-specs`, re-reviewed at `development-design` because the change adds to the view).
- **CP-696:** A done stone and its line appear in the same view as the answer that makes the step done. So they appear within the 2 seconds NFDR QC-32 allows after the journey file changes.
- **CP-697:** Each unit's committed list of public items matches its public items, and no unit gains an import cycle (NFDR QC-47). This applies to `crates/ka-desk-core/tests/architecture/core-public-items.txt` wherever the core's view or domain gains a public item.
- **CP-698:** The done rule is tested at the layers NFDR § 9 assigns:
  - **Layer 1** (`cargo test -p ka-desk-core`): each case of CP-672 to CP-677 and CP-680, as unit tests of the core.
  - **Layer 4** (Vitest Browser Mode, `web/tests/ui/`): the surface draws a done stone blue with no ball, distinct from a running stone and an ink stone; draws the given order; and starts no motion for a done stone.
  - **Layer 7** (Behave, `.behave/`): UX-F2 steps 3 and 4 for kept steps, through the browser way in.
- **CP-699:** At the close, every committed Behave scenario passes, as does `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`. That includes the new kept-step scenarios, and the scenario clauses `## Locked Answers` Gap 11 names, as changed there. No scenario is deleted or skipped, and no clause is loosened (NFDR QC-45).

---

## Examples

The change is `2026-12-09_x` unless a row names another. `{plan}` is an answer that gives one entry, for `plan`, and `{}` is an answer that gives the change as running with no steps.

| Scenario | Expected behavior | Rules |
|---|---|---|
| Opened on `{plan}`, then `{review}` | `plan` is done: a blue stone nearest, with `Step: plan` and `done` and the mark `Updated · just now`. `review` is a light stone with a hopping ball, one place farther, with `Step: review` and the mark `New · just now`. `plan`'s stone does not move. | CP-672, CP-678, CP-679, CP-680, CP-681, CP-684, CP-685 |
| Opened on `{plan, build}`, then `{review, build}` | `plan` is done and stays nearest. `build` stays at the second place and stays running. `review` stands third and moves once while motion runs. Nothing but `review`'s stone moves. | CP-672, CP-680, CP-681 |
| Opened on `{plan, review}`, then `{plan}` | `review` is not done. Its stone and line leave at once, and *Running now* ends with `Something shown here before is no longer given · just now`. | CP-673 |
| Then `{}` | `plan` is not done. Its stone and line leave, and the removal line says only that something is no longer given. | CP-673 |
| Opened on `{plan}`, then `{review}`, then `{}` | At the second answer `plan` is done. At the third, `plan` stays done: its blue stone and its `done` line stay, with the mark they had. `review` is not done: its stone and line leave at once, and *Running now* ends with `Something shown here before is no longer given · just now`. | CP-672, CP-673 |
| Opened on `{plan}`, then `{plan, review}`, then `{plan, close}` | `review` is done: a blue stone at the second place, with `Step: review` and `done`. `close` stands third, marked `New · just now`. | CP-672, CP-680, CP-685 |
| Opened on `{plan, review}`, then `{plan}`, then `{close}` | At the third answer `plan` is done. `review` is done too: the most recent answer that gave it an entry was the first, and `close` was not in it. Nearest first: `plan`, `review` (both blue), then `close`. `plan`'s line is marked `Updated · just now`. `review`'s line was not in the view before, so it is marked `New · just now`, as is `close`'s. | CP-672, CP-680, CP-685 |
| Opened on `{plan, review}`, then `{plan}`, then `{plan, review}` | At the second answer `review`'s stone and line leave. At the third `review` is running again at its place, light with a ball, and its line is marked `New · just now`. | CP-673, CP-680, CP-685 |
| `plan` is done, then an answer gives `{plan, close}` | `plan` is running again where its stone stood, light with a ball, its line without `done` and marked `Updated · just now`. | CP-673, CP-680, CP-681, CP-685 |
| `{plan run-1, plan run-2}`, then `{plan run-1, review}` | `plan` stays running. One run left, and another is still given. | CP-673 |
| `{plan run-1, plan run-2}`, then `{review}` | `plan` is done as one blue stone and one line, with no `Identified as` line. | CP-672, CP-678, CP-684 |
| A project opened while a change is on its fifth step, so the first answer gives `{design}` | One light stone for `design` and no other. Nothing is drawn or said for the four steps before it or the steps still to come. | CP-674 |
| `{close}`, then the walk ends and the answer gives no change in flight | No stone and no step line. `close` is never called done. | CP-674, CP-677 |
| `{plan}`, the server is lost, and while it is lost the server's file moves on to `review` | The scene keeps `plan`'s stone as last drawn, and the lines are marked old. Nothing turns done while the reading is old. | CP-675, CP-689 |
| The server then answers again with `{review}` | `plan` is done, and `review` moves once, starting in the first view after the server answers. | CP-672, CP-689 |
| An answer gives a running change with no name, after `plan` was seen for `2026-12-09_x` | `A change is in flight, but its name can't be shown.` No stone and no line for a kept step. `plan` is not done, and its kept record stays. | CP-675, CP-677 |
| `plan` is done for `2026-12-09_x`, an answer gives a running change with no name, then an answer gives `2026-12-09_x` with `{review}` | `plan`'s blue stone and `done` line are drawn again, with no mark for coming back. A mark the line carried before keeps its first-shown age. | CP-677, CP-685 |
| `2026-12-09_a` has a done `plan`, then an answer gives `2026-12-09_b` running with `{plan, build}` | `2026-12-09_a`'s stones leave at once. `2026-12-09_b`'s two stones move once by the change line's mark. Nothing is done for `2026-12-09_b`. | CP-676 |
| `plan` is done, and the owner opens the same project again from the header | `plan`'s blue stone and its `done` line are still drawn, with the mark at its first-shown age. | CP-676, CP-685 |
| `plan` is done, the owner opens project `ledger`, then opens `tracker18` again | `tracker18`'s first answer gives `{review}`: one light stone for `review` and nothing done. | CP-676 |
| ka-desk quits and opens again on the same project | Nothing is done until a new answer turns a step done under CP-672. | CP-676 |
| "Pause motion" on, then `{plan}` gives way to `{review}` | `plan`'s stone is blue at its place, and `review`'s stone stands at the next place. No animation runs. `done` and both marks are shown. | CP-681, CP-688 |
| macOS reduced motion on, the same answers | The same as with "Pause motion" on. | CP-688 |
| A step named `<img src=x onerror=alert(1)>` is done | Its line shows those characters as text, and no element is added. | CP-694 |
| A step turns done while focus is in the "Project name" field | The field keeps its text and focus, and nothing is announced. | CP-686 |
| The file moves from `plan` to `review` | `plan`'s blue stone and its `done` line, and `review`'s stone, all show within 2 seconds. | CP-696 |
| The scene's done stone against the water behind it | At least 3 to 1. | CP-682 |
| The word `done` on its chip | At least 4.5 to 1. | CP-687 |
| A done step is shown | No move or answer is offered anywhere on the screen, no file is written, and its line keeps `Its place in the chain can't be shown yet.` | CP-684, CP-690 |
| Any view with a done stone | The surface draws the stones and lines in the order the view gives. The done decision is in the view, not worked out by the page. | CP-691 |

Rule-to-Example coverage: CP-672 to CP-690 and CP-694, CP-696 each have a row above. The remaining check rules have no Example row, because each is a check on the build rather than an observable scenario:

- CP-692 is clippy's verdict over the core.
- CP-693 is the motion module's layer-4 and layer-6 checks; CP-688's rows exercise its observable side.
- CP-695 is a review of what the view holds.
- CP-697 is the architecture test's list comparison.
- CP-698 names the test layers.
- CP-699 is the suite's verdict at the close.

---

## Verified Claims

The base is commit `12512a22`, the tree the change's worktree was cut from. Every test below was run there, in the change's own worktree, before anything was changed.

| Claim | Verified by | What came back |
|---|---|---|
| Today each `read_change_step` answer replaces the held one whole | `crates/ka-desk-core/src/domain/project.rs:L52-L62`, `Held::take`, read | An `Answer::Read` sets `value: Some(value.clone())` over the slot. Nothing of the earlier value is kept. |
| Today the scene draws stones only for the answer held now, each marked running | `crates/ka-desk-core/src/domain/scene.rs:L29-L41`, `running_stones`, read | One stone per entry of `change.steps`, each with `running: true`. |
| Today *Running now* lists only the answer's entries, each with its place line | `crates/ka-desk-core/src/domain/project_screen/running.rs:L112-L134`, `step_lines`, read; words at `crates/ka-desk-core/src/domain/words.rs:L216-L218` | `Step: {step name}`, an `Identified as {run name}` line only where a name is shared, and `Its place in the chain can't be shown yet.` |
| A stone's place depends only on its kind and its position among that kind, nearest first | `web/src/view/scene-place.ts:L78-L92`, `placeOf`, read | Position 0 is the reference's nearest stone, and later positions stand strictly farther. |
| Today a step that gives way to another under the same key is marked `Updated` | `cargo test -p ka-desk-core --lib -- domain::desk::tests::change_marks::a_published_change_is_marked_and_a_tick_that_changes_nothing_publishes_nothing` | `12512a22`: ok. It asserts `Step: review` carries `Updated · just now` after `plan` gave way. |
| CP-679: a running stone is light with an ink ring and a ball (unchanged) | `tests/ui/scene-look.test.ts` › `a_running_stone_is_light_with_an_ink_ring_and_another_stone_is_ink`, in the Vitest run in the CP-688 row; `cargo test -p ka-desk-core --lib -- domain::scene::tests::the_stones_of_a_running_change_are_marked_running` | `12512a22`: both ok. |
| CP-673: a step that leaves with no step taking its place leaves at once, with the removal line (unchanged) | `cargo test -p ka-desk-core --lib -- domain::change_marks::tests::running_now::a_nested_line_leaving_draws_the_gone_line`; `uv run --locked behave features/ka_desk_marks_a_step_leaving_running_now.feature` | `12512a22`: ok; Behave 1 scenario passed. |
| CP-676: a replaced change's stones each move once by the change line's mark (unchanged for the new change) | `cargo test -p ka-desk-core --lib -- domain::scene::moves::tests::the_change_replaced_moves_every_stone`; Behave `ka_desk_moves_the_stone_of_a_step_that_changes.feature`, "A change in flight that is replaced…" | `12512a22`: ok; Behave passed (6 of 6 scenarios in that feature). |
| CP-677: with no running change there is no stone (unchanged) | `cargo test -p ka-desk-core --lib -- domain::scene::tests::only_a_running_change_draws_stones`; Behave `ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature`, scenario 2 | `12512a22`: ok; Behave passed. |
| CP-689: a lost server keeps the scene's objects (unchanged) | `cargo test -p ka-desk-core --lib -- domain::scene::tests::a_lost_server_keeps_the_objects_it_held` | `12512a22`: ok. |
| CP-684, CP-690: every step line says its place cannot be shown yet (unchanged) | `cargo test -p ka-desk-core --lib -- domain::project_screen::tests::running_now::a_running_change_names_its_key_and_its_step_and_says_the_place_cannot_be_shown_and_names_no_role` | `12512a22`: ok. |
| CP-688: pause and reduced motion stop every animation and keep every word (unchanged) | `pnpm exec vitest run tests/ui/scene-look.test.ts tests/ui/motion.test.ts tests/ui/reduced-motion.test.ts -t "a_running_stone_is_light\|pause\|reduced\|no_animation\|stop"`, run from `web/` in Chromium | `12512a22`: 3 files, the 21 matching tests passed, among them `nothing_runs_on_any_body_with_pause_on_or_with_reduced_motion_on`, `the_words_and_controls_are_the_same_with_motion_running_and_stopped` and `with_reduced_motion_emulated_no_css_animation_runs_and_get_animations_holds_none_running_on_each_body`. |
| CP-690: nothing on the screen asks for a move or sends an answer (unchanged) | `uv run --locked behave features/ka_desk_reads_through_the_cores_own_journey_server.feature -n "nothing offers a move"`, run from `.behave/` | `12512a22` (the product is unchanged at the branch tip `93ffb99e`): 1 scenario passed, ending "the screen offers no move control and no answer field". |
| CP-690: both panel columns stand straight, and the scene covers every edge of the window (unchanged) | `uv run --locked behave features/ka_desk_stands_both_panel_columns_straight.feature features/ka_desk_keeps_the_turned_scene_over_every_edge_of_the_window.feature`, run from `.behave/` through the browser way in | `12512a22`: 2 features, 4 scenarios passed. |
| The five Behave clauses Gap 11 names pass today, on the old behaviour | `uv run --locked behave` over the four features holding them, with `ka_desk_marks_a_step_leaving_running_now.feature` | `12512a22`: 5 features, 27 scenarios passed. |
| `core-public-items.txt` lists the scene object's fields | `crates/ka-desk-core/tests/architecture/core-public-items.txt:L150`, read | `pub struct SceneObject { pub key, pub kind, pub name, pub running, pub moves }`. |
| The next free rule number | every `CP-<n>` under the project's `journey/tobiishi/` and the product, searched | The highest in use is CP-671. |

---

## Out of Scope

- **UXD UX-F2 step 3's other step words.** The words `running`, `waiting on you` and `not reached` beside each step are out of scope. Today a step line carries its name and its place line and no state word (`crates/ka-desk-core/src/domain/project_screen/running.rs:L112-L134`). The request asks only for `done`. Handed on as a record gap in `deferred_decisions.md`.
- **Where UX-F2 step 3 puts the step list.** UX-F2 step 3 shows the change in flight and its steps in the open station's part. The product shows them in *Running now* (`crates/ka-desk-core/src/domain/project_screen/running.rs:L85-L110`), and this change puts `done` where the step lines stand today. Handed on as a record gap.
- **Anything that needs the change's whole chain.** That covers the chain's order, a step's place in it, and stones for steps not reached. The journey server gives no chain (SDD RN-21; `fdr.md` R-21, R-68).
- **Ending a change.** The last step of a change is never called done (CP-674). How a change's end reaches the trail stays with the journey reading.
- **The walks reading.** Steps under `read_walk_states`'s walks (*The walk is running.* and its step lines) are not kept and never called done. Only the change in flight's steps are.
- **Unchanged looks and motions.** The running stone's look, the ball's hop, the waiting treatment and every other scene object's look and motion stay as they are.
- **Keeping kept steps across launches.** Nothing is saved to the settings file (`fdr.md` R-13).
- **The owner's sign-off.** The owner's real-Mac visual sign-off stays with the station after this one, not this change (`fdr.md` PD-7).

---

## Locked Answers (the divergence record — self-review 2026-12-26)

- **Gap 1 — what "beside it" and "a later answer" mean (b):**
  - **Choice:** "Not given beside it" is read against the most recent answer that gave the step an entry. "A later answer" is any later answer while the kept steps last, not only the next one (CP-672).
  - **Reason:** `CONTENT.md` says a step is not done when "the walk halted or ended and no step takes its place". Under the most-recent reading, `{plan}`, `{plan, review}`, `{review}` leaves `plan` not done, because no step took its place. Read against any earlier answer, `plan` would be done, which that line rules out.
  - **"Any later answer":** this follows the rule's own words, which ask for no next answer. So `{plan, review}`, `{plan}`, `{close}` makes `review` done at the third answer.
  - **Once done, stays done:** `CONTENT.md`'s evidence for `done` is an answer that gave another step and none for the first. Once ka-desk has shown that answer, a later answer that gives nothing new does not take it back. `CONTENT.md`'s "no step takes its place" describes a step no other step replaced, and a done step was replaced. So `{plan}`, `{review}`, `{}` keeps `plan` done and takes `review` away (CP-672, CP-673).
- **Gap 2 — how long the kept steps last (b):**
  - **Choice:** they stay through the same project opened again with no other project in between, through another screen and back, and through a lost server. They go when another project is opened (CP-676).
  - **Reason:** "since this project was opened" is read as counting from when the project view came onto this project from another project or from ka-desk's start, and choosing the same project again does not open it anew (Change Summary). `CONTENT.md`'s point is that ka-desk claims nothing it was not shown, and ka-desk showed every answer it keeps while the project view stayed on this project. UXD UX-I8 ends a mark's life when "the owner switches project", not when the owner picks the same project again, and the kept steps follow the same line.
  - **Why this way:** the product already keeps a project view's marks through the same project opened again, and drops them on a switch to another project (Behave `ka_desk_keeps_marks_when_another_reading_changes.feature`; `ka_desk_marks_each_change_of_state_where_it_happened.feature`, "Switching to another project and back shows no mark on either"). Dropping kept steps on a same-project reopen would draw a "no longer given" line for steps the server still gives.
- **Gap 3 — a change with no name (b):**
  - **Choice:** an answer that gives a running change with no name adds no evidence, turns no step done and draws no kept step. It keeps the record (CP-675, CP-677).
  - **Reason:** "the same change" cannot be established without a name, and claiming less is the reversible choice. It is not known to be another change, so the request's "kept stones go when the change in flight is another one" does not clear the record.
- **Gap 4 — the order of the stones and lines (b):**
  - **Choice:** stones and lines follow the order in which each step was first given, and a step keeps its place (CP-680, CP-685).
  - **Reason:** a step turning done then moves no other object, as the scene already promises: "An object's place in the scene depends only on its kind and its position among the objects of that kind, so a stone, gate or post that appears or goes moves no other object" (Behave `ka_desk_keeps_each_scene_object_in_its_place.feature`). Done stones nearest-first in the answer's order would move `build` one place farther in the second Example row.
  - **What it costs:** two orders differ from today. Where an answer changes the order of steps already drawn, or interleaves runs of one step with another step, the stones no longer follow the answer's order. No existing test pins either case (searched under `crates/ka-desk-core/src/` and `web/tests/`).
- **Gap 5 — one stone and one line per done step (b):**
  - **Choice:** a done step is one blue stone and one line with no run line, however many runs it had (CP-678, CP-684).
  - **Reason:** done-ness belongs to the step, by `CONTENT.md`'s wording, and the runs are no longer given.
- **Gap 6 — a done stone never moves (b):**
  - **Choice:** a done stone turns blue in place with no movement (CP-681).
  - **Reason:** `fdr.md` R-57's movement for that change of state is the line's mark rising in *Running now*, which the design language gives a live state change. UX-F2 step 5's movement in the scene is the new step's stone, which still moves.
  - **Also:** this keeps the clause "every stone, gate and post but the stone of review stood still" in `ka_desk_moves_the_stone_of_a_step_that_changes.feature`'s first scenario.
- **Gap 7 — no word in the scene (b):**
  - **Choice:** the word `done` is in *Running now*, not beside the stone in the scene (CP-683).
  - **Reason:** the design language puts every scene state's word in the reading panels (`DESIGN.md` § Components, *Scene plate*, and the *Motion* table's "its state is also in the panel"). The running stone carries no word in the scene today either. So `fdr.md` R-62's "beside it" is met the way the product already meets it.
- **Gap 8 — `New` on the newly given step (b):**
  - **Choice:** when `plan` gives way to `review`, `review`'s line carries `New · {age}`, where today it carries `Updated · {age}` (CP-685).
  - **Reason:** with `plan` kept, `review` is an item newly shown, and `CONTENT.md` § Item updates allows `New` only for that and `Updated` only for a difference in an item already shown.
  - **A line that left and comes back:** it is not in the view drawn before it, so it is newly shown and carries `New`, whether it comes back running or done (CP-685).
  - **A line CP-677 kept from being drawn:** a done step's line drawn again once kept steps are drawn again is not marked for coming back. Nothing about the step was newly observed, and `CONTENT.md` says an unavailable reading alone is not a new item or an update. This is the choice that claims less, and it can be reversed.
- **Gap 9 — a step given again (b):**
  - **Choice:** a step given again is shown as a running step is today, with no `running` word (CP-673, CP-679).
  - **Reason:** `CONTENT.md`'s "call it running" is met by its place under *Running now* as a running step, with no `done`. A `running` word beside every running step is UX-F2 step 3's, which this change hands on (Out of Scope).
- **Gap 10 — checks the records require (e):** CP-691 to CP-699 state checks that NFDR QC-2, QC-11, QC-13, QC-18, QC-31, QC-32, QC-45, QC-47 and § 9 require of this change. The request names only the Behave suite, so each of the others is stated here as a rule citing its record.
  - QC-31's review at `development-specs` was carried out: the view gains only server-given step names and a done state (CP-695).
- **Gap 11 — existing tests named as changing (f):** The request asks the spec to name the tests that change, and also says "Every committed Behave scenario still passes at the close."
  - **How that sentence is read:** every scenario still passes at the close, with no scenario deleted or skipped and no clause loosened. The five Behave clauses below pin the old model, in which a step that gives way leaves, and the kept steps the request asks for cannot be built while they stand as written. Each is replaced by an assertion at least as strict.
  - Every test below passes at `12512a22` (Verified Claims).
  - **Behave clauses:**
    1. `ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature`, "With "Pause motion" on…": `the stone of "review" stood in every frame where the stone of "plan" stood before it`. It becomes: the stone of `review` stood at one place in every frame, the next place farther than `plan`'s, and the stone of `plan` stood where it stood before, now done. The scenario keeps asserting the mark on `Step: review` and that no animation runs.
    2. `ka_desk_moves_the_stone_of_a_step_that_changes.feature`, "A step that gives way to another…": `…came to rest within 0.4 seconds of that view, where the stone of "plan" stood before it`. The words from "where the stone of plan" onward become "at the third place, farther than the stone of build". The scenario keeps asserting the single movement and its timing, that every other object stood still (`plan`'s done stone included), the ball on `review`, `review`'s unchanged colour and opacity, every ball hopping and every lantern swinging.
    3. The same feature, "A step that changed while the server was lost…": the same words become "at the next place farther than the stone of plan". The scenario keeps asserting the single movement in the first view after the server answers, and its timing.
    4. `ka_desk_keeps_marks_when_another_reading_changes.feature`, its first scenario's last answer `{close}`: `And "Running now" nowhere shows "Step: plan"`. It becomes: *Running now* shows `Step: plan` with `done`. The scenario keeps asserting the mark on `Step: close` and the station's mark.
    5. `ka_desk_marks_each_change_of_state_where_it_happened.feature`, "A new step under the same change…": `And "Running now" nowhere shows "Step: review"`. It becomes: *Running now* shows `Step: review` with `done`. The scenario keeps asserting `close`'s mark.
  - **Rust tests in `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`:** these change only the mark word on the newly given step, from `Updated` to `New` (Gap 8), at the same age. Each keeps asserting the mark's key, its age and everything else it asserts now:
    - `a_published_change_is_marked_and_a_tick_that_changes_nothing_publishes_nothing`
    - `the_same_project_opened_again_by_name_keeps_the_mark_with_its_age`
    - `another_screen_advances_nothing_and_the_next_project_view_marks_the_change_at_just_now`
    - `pending_refused_and_superseded_openings_keep_the_published_opening_serial`
    - `published_marks_keep_both_lifetimes_across_independent_readings`
    - `same_project_reopening_keeps_both_stamps_through_the_journey_only_view`
    - `a_newer_running_answer_after_reopening_compares_with_the_last_drawn_answer`
    - `a_withdrawal_or_return_gives_the_header_its_mark_and_the_return_mark_replaces_the_updated_one`
  - **Rust tests in `crates/ka-desk-core/src/domain/desk/tests/change_marks/moves.rs`:**
    - `a_mark_that_ages_to_two_minutes_gives_no_moves` and `lost_with_a_standing_mark_and_answering_with_the_same_steps_draws_it_again_and_moves_nothing` change the same way (`Updated` to `New`).
    - `a_step_change_gives_the_published_stone_moves_and_the_next_view_has_none` and `lost_while_plan_runs_and_answering_with_review_gives_moves_in_the_first_view_after` expect the scene's movements as `[None, Some(key)]` in place of `[Some(key)]`: `plan`'s done stone is first and does not move, and `review`'s stone moves by its mark. Both keep asserting that the movement is given once, in the view named.
  - **Not changed by this:**
    - The scene and running-part tests (`crates/ka-desk-core/src/domain/scene/tests.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/`) each draw one answer, so no step can turn done in them.
    - The web tests under `web/tests/` draw the view they are given, and `tests/e2e/project.spec.ts` asserts nothing about the step that turns done in it.
    - Whether a test must also change to construct a type the design alters is the design's to say, not a behaviour this spec changes.

---

## Review fold

1. A done step that an answer with nothing new follows is both done and not done — fixed: CP-672 (once done, a step stays done; a step that left turns done at a later answer meeting item 2), CP-673 (*No step takes its place* applies only to a step that is not done), two Example rows, Locked Answers Gap 1
2. "Since this project was opened" excludes the steps the spec keeps through a reopening — fixed: Change Summary (defines when this project was opened), CP-675 (a late reply from before this project was last opened), Locked Answers Gap 2
3. The spec narrows the screen-wide promise that nothing asks for a move — fixed: CP-690 (nothing on the screen asks for a move or sends an answer), its Example row, a Verified Claims row run at the base
4. The mark on a step line that left and comes back as done is not decided — fixed: CP-685 (a line not in the view drawn before it carries `New`; a done line drawn again after CP-677 is not marked for coming back), three Example rows, Locked Answers Gap 8
