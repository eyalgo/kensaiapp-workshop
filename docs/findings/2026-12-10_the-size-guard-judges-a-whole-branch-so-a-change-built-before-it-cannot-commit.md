# Finding — the size guard judges a whole branch, so a change built before it cannot commit

Found by an owner's session walking ka-desk on 2026-12-10, while fixing the close of the change
`2026-12-10_set-the-scene-moving-and-let-it-stop`.

## What happened

The change's walk halted at the close at 08:31 on three scenarios the change had made out of date. The
fix was one QA commit to a scenario and its step. `git commit` refused it:

> products/ka-desk/crates/ka-desk-core/src/domain/desk/tests.rs: this test file has 1411 counted lines
> at the base and 1480 in this commit, over its budget of 800, and this commit does not shrink it.

and the same for two more Rust test files (982 → 986, 1420 → 1517) and for the step file the fix
touched (902 → 905, over its budget of 400). The QA commit changed none of the three Rust files.

## The defect

The size guard (`core/tools/kensai/entrypoints/check_size_guard.py`, run by `core/githooks/pre-commit`
and `core/githooks/pre-merge-commit`) judges every source file "whose content the index changes from
the base" (`core/tools/kensai/domain/staged_change.py:145-171`), and on a branch the base is the merge
base with main. So it judges what the whole branch changed, not what the commit changes.

The guard landed on KensaiApp's main at 02:59 (`b7e6ff3ac`), and the test-file budget of 800 at 08:56
(`a9a00ff17`), after the developer had grown those three test files under the rules of the night before
and after the walk halted. From then on, every commit on the branch was refused, whatever it touched: a
QA fix to a scenario, and the seal's merge into main, which `pre-merge-commit` judges the same way. A
change in flight when the guard lands cannot be finished without first undoing growth it made lawfully.

Two consequences worth weighing:

- A role is made to do another role's work before it may do its own. Here a QA fix needed a developer
  commit first.
- The chain has no step for it. The walk only halts; nothing names the shrink as owed, and no seat is
  launched to make it.

What might close it, for KensaiApp to judge: hold a branch to the rule from the commit the guard
landed in, or judge a commit only by the files that commit changes, or let the chain route a refused
commit to the developer as a repair.

## The commit guard and the measurement hold a file to two different rules

The commit guard lets an over-budget file through when the commit leaves it smaller than at the base:
"A file over its budget need not come within it." The code-quality measurement, with `size_budget` at
`"fail"`, fails any production or test file over its budget, however much it shrank. So the first
recovery below satisfied the guard, and the walk then halted at `code-quality` on the same three files
(844, 1371 and 1409 lines, test file budget 800). A seat that follows the guard's own advice, and shrinks
a file a piece at a time, still has its walk halted. One rule, stated once, would remove the gap.

## Recovery taken here

On the owner's word, three commits on the change:

- `19b7da25`, Role Developer: each of the three Rust test files hands one group of its tests, whole and
  unchanged, to a child test file beside it (`desk/following/tests/withdrawal.rs`,
  `desk/tests/copying.rs`, `project_screen/tests/change_lines.rs`), so each ends smaller than on main.
  152 tests before and after, ka-desk-core's tests pass, and clippy and rustfmt are clean.
- `64bad96d`, Role QA: the scenario fix, with its step moved out of the over-budget step file into
  `steps/missing_tools_steps.py`.
- `ba9d1444`, Role Developer, after the measurement halted the walk: the three files keep their shared
  helpers and hand every test, whole and unchanged and by topic, to child test files, so every Rust test
  file ends within 800 lines (the largest 626). 152 tests before and after.
