# Plan report — 2026-12-30_write-the-step-name-on-each-stone

*Brief: none — the Request is the brief. 2026-12-30. Outcome: planned.*

## The ask, line by line

| Ask line | Carried by | Or why not |
|---|---|---|
| "In the project screen's scene, each stone shows the name of its own step, in plain words, written on the stone." | CP-700, CP-703; Tasks 1, 2, 4 | — |
| 1. Every stone carries its step's name in plain form | CP-700; Task 1, Task 2 | — |
| 2. A running audit's stone says which audit it is | CP-701, CP-702; Task 1, Task 2 | — |
| 3. White on blue, blue on light, changing with the stone | CP-704; Task 5 | — |
| 4. The name is on its stone, goes and leaves with it | CP-705; Task 4 | — |
| 5. Every name can be read, whole | CP-707; Task 5, Task 6 | — |
| 6. Proved by what is painted, seen failing on a sunken name | CP-708; Task 6 | — |
| 7. Both wide windows, motion stopped and running, the full turn, the longest names, the 17-stone path | CP-709; Task 6 | — |
| 8. A reading panel may still cover part of the scene; the two nearest stones stay clear | CP-710; Task 6 | — |
| 9. Markup is plain text | CP-706; Task 4 | — |
| "Where the words are made": the core, beside the name as given | CP-703; Task 2 | — |
| "The panels gain one line in one case" | CP-711; Task 3 | — |
| "The direction the owner accepted": larger stones, rows of about three, names upright | Locked Answers Gap 6; Tasks 5, 6 | — |
| `DESIGN.md` changes with it | CP-713; Task 7 | — |
| `CONTENT.md` changes with it | CP-714; Task 8 | — |
| "What pins the old state and has to follow" — Rust and web tests, the public-items list, comments | Tasks 2, 3, 4, 6; `## Corrections owed while there` | — |
| "What pins the old state" — QA's folder | — | out of scope: every edit under `.behave/` is QA's (spec `## Out of Scope`) |
| "What must not be weakened" | CP-712; held-by-review lines in Tasks 2, 4, 6 | — |
| "Not in this change" | spec `## Out of Scope` | out of scope, as the request says |

## Claims that did not hold as stated

none — every file, symbol, test name and quoted sentence the request names was opened on the main working tree and found as stated (`scene.rs` `running_stones`, `SceneObject`, `ShownEntry`, `drawObject`, `.scene-stone-done` / `.scene-stone-running`, `step_lines`, the tests it lists, `DESIGN.md`'s three plate sentences and 11px floor, `CONTENT.md`'s three rules, UX-A2, UX-A11, UX-A12, UX-S14).

## Picks the run made for itself

- What a word is for the capital, and that each hyphen is exactly one space (spec Gap 1).
- "Nothing to read" means empty or only spaces (spec Gap 2).
- A readable audit run, and `audit-development-` with nothing after it (spec Gap 3).
- The words travel in an optional field beside `name`, absent on gates and posts (spec Gap 4; design: `words`).
- The 12 done steps of the fullest path, from the chain's step table (spec Gap 5).
- The words' type is the scene type, sized to hold 11px on the farthest stone (spec Gap 7).
- A stone given no words draws no words element; the lone audit's run line reuses the existing line (plan TL Review Notes).

## What it left

- Branch `2026-12-30_write-the-step-name-on-each-stone`, worktree `.worktrees/2026-12-30_write-the-step-name-on-each-stone`.
- `system/projects/ka-desk/journey/tobiishi/2026-12-30_write-the-step-name-on-each-stone/change_spec.md`, `change_design.md` and `tl_instruction.md` (eight tasks), with this report, committed on the branch.
- The PM context (`system/projects/ka-desk/contexts/CONTEXT_PM.md`) was rewritten: it described the sealed change before this one, and now names this change as `Open`.
- The design reads `Publishes text: yes`, so the chain enters at `content`: the Content Editor writes `change_text.md` (the "Audit" word and the panel line) before any code.
- The gate commands were run once in the worktree in their narrowed forms and passed: `cargo test -p ka-desk-core --lib domain::scene` (29), `--lib -- domain::scene domain::view` (52), `--lib domain::project_screen` (124), `--test architecture` (9), `--doc SceneObject` (1); `vitest run tests/unit/scene-place.test.ts` (7) and `tests/ui/scene.test.ts` (34). The card names no unit-tier command.
- Next move: the change chain for ka-desk, `<CORE>/launchers/change/launcher.sh ka-desk`, which the owner starts.
