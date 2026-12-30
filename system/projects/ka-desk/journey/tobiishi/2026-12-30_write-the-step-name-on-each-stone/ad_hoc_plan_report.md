# Plan report — 2026-12-30_write-the-step-name-on-each-stone

*Brief: none — the Request is the brief. 2026-12-30. Outcome: planned.*

## The ask, line by line

| Ask line | Carried by | Or why not |
|---|---|---|
| "In the project screen's scene, each stone shows the name of its own step, written on the stone." | CP-700, Task 1 | — |
| Item 1 — every stone carries its own step's name, whole and exactly as given; two stones of one step each carry it | CP-700, Task 1 | — |
| Item 2 — white on a blue stone, blue on a light one; the name stays and changes colour when the step becomes done | CP-701, Task 2 | — |
| Item 3 — the name is on its own stone, goes where it goes, including its one movement, and leaves with it | CP-702, Tasks 1 and 3 | — |
| Item 4 — contrast at least 4.5 to 1; letters at least 11px on screen; nothing covers it at any moment of a hop | CP-704, CP-705, CP-706, Tasks 2 and 3 | — |
| Item 5 — item 4 holds at 1440 by 900 and 960 by 900, motion running and stopped, longest names near and far, fullest path | CP-707, Task 3; Locked Answers Gaps 4 and 6 | — |
| Item 6 — a reading panel may still cover part of the scene | CP-707; TL Review Notes, "the measures leave the reading panels and the header out" | — |
| Item 7 — a name holding markup is plain text and adds no element | CP-703, Task 1 | — |
| "What is hard about it" — whether the words lie or stand up, and whether the stones' size, spacing or places change | Locked Answers Gaps 1, 2 and 3; design § 4 | — |
| "The design document changes with it" — the three plate sentences, version and notes | CP-709, Task 4; Locked Answers Gap 9 | — |
| "What pins the old state and has to follow" — the web test and the `createScene` comment | Task 1 (the replaced test, and two corrections riding it) | — |
| "What pins the old state" — QA's Behave step, its two features and the first one's description | — | QA's, and the developer edits nothing under `.behave/` (spec § Out of Scope); the plan states them as scenarios this change contradicts, and QA's step applies to this change |
| "What must not be weakened" | CP-708; Task 1's *Held by review*; Task 3's unchanged tests | — |
| "Not in this change" — dropping *Running now*, the instance screen, stones for steps to come, names on posts | spec § Out of Scope | out of scope, as the request says |

## Claims that did not hold as stated

- **The pins the request named are not all of them.** Checked by reading every test that walks the scene's text or overlapping stones. Two more change: `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` (`web/tests/ui/reflow-and-contrast.test.ts`), because the scene stands inside the project view (`web/src/view/project-view.ts`, `element.append(scene.element, region, partsList)`), and `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps` (`web/tests/ui/scene-look.test.ts`), which needs two stones that overlap. Both are planned (spec Gap 8). The end-to-end reader does not change, because the name carries no `data-scene-object` or `data-scene-for`.
- Every other claim held: the core gives each stone its step's name (`crates/ka-desk-core/src/domain/scene.rs`, `running_stones`); the web scene keeps it only in `data-scene-for` (`web/src/view/scene.ts`, `drawObject`); a done stone is `--primary` and a running stone `--paper` with an ink ring (`web/src/style.css`, `.scene-stone-done`, `.scene-stone-running`); DESIGN's smallest text size is 11px (`docs/DESIGN.md`, the `label` typography token); the three DESIGN sentences are at § *Colors*, the *Scene plate* paragraph and the *Rays* row.

## Picks the run made for itself

- The names stand upright, facing the viewer, rather than lie flat (spec Gap 1).
- The names use DESIGN's scene type, Space Grotesk 500 at 20px, on one line (spec Gap 2).
- The stones grow to hold their names and their places spread across the plane's width (spec Gap 3).
- The fullest path is sixteen stones: twelve done steps, `specs` through `security`, then the audit's four runs running (spec Gap 4).
- How a name's drawn size is measured (spec Gap 5), and that "motion running" is measured at motion's extremes: the full hop, the full lift and the full 7-degree turn toward each corner (spec Gap 6).
- Another stone's name may not cover a name either (spec Gap 7), and a running stone's own ball draws under its own name (TL Review Notes).
- `Publishes text: yes` — the change puts labels in front of a person, though every word is the journey server's step name shown as given (design, Architect Review Notes).

Whether a layout exists that meets items 1 to 5 together on all sixteen stones is not shown by this run, which drew nothing. A rough count from the stylesheet's numbers says it is tight at 900 CSS pixels high: about 650 CSS pixels of plane depth hold the stones, and a running stone's ball, at the top of its 36px hop, reaches about 79 screen pixels times the depth's scale above its stone's centre. Task 3's tests measure it directly. If the developer finds that no layout passes them, the deferral says which measure fails, and no name is dropped or made unreadable to pass it, as the request asks.

## What it left

- Branch `2026-12-30_write-the-step-name-on-each-stone`, worktree `.worktrees/2026-12-30_write-the-step-name-on-each-stone`.
- In `system/projects/ka-desk/journey/tobiishi/2026-12-30_write-the-step-name-on-each-stone/`: `change_spec.md` (stub), `change_design.md` (stub), `tl_instruction.md` (four tasks), and this report.
- The PM context, `system/projects/ka-desk/contexts/CONTEXT_PM.md`, was rewritten: it described the sealed `2026-12-26_keep-finished-steps-as-blue-stones`, and now names this change with `**Status:** Open`.
- The chain enters at `content`, because the design's `Publishes text:` line reads `yes`.
- The gate command: the card names no unit-tier command (`gate_suite.py unit-tier` exited 1); the narrowed run `(cd products/ka-desk/web && pnpm exec vitest run tests/unit/scene-place.test.ts)` ran 7 tests in the worktree, all passing. Every task's citations resolved with the task slicer, and its design coverage check passed.
- Next move: the change chain for ka-desk, `<CORE>/launchers/change/launcher.sh ka-desk`. Not run: running it is the owner's call.
