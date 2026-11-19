# Flow Findings — development-plan  (audited 2026-11-19)

Findings for this step's output only (`tl_instruction.md`), produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read against `change_design.md` and `change_spec.md`. `docs/adr/`, `docs/nfdr.md` and `docs/fdr.md` were taken as the design quotes them. Classification (`nfdr` / `changing`) is copied verbatim from the spec and design. The gate command matches `project.md` `Test command:`. The atomic-landing edge is carried as one task (Task 1) and stated as a property, with no downstream role named. Every divergence from the design (Task 2's two added import forms, the build order, the Task 2 red) has an entry in TL Review Notes with its reason.

- **[non-blocking · change-local · coverage]** The by-hand evidence list in Task 3 drops two things the design and spec name as evidence. Where: `tl_instruction.md` Task 3 `#### Deliverables verified by review`, last bullet, against `change_design.md §5` (rows "No cache location set", "A second fresh copy", "Edge not installed, before and after") and `change_spec.md` CP-479 / CP-480.
  - The bullet asks for stdout, stderr, exit status, the `git status --porcelain` comparison and the second run. It does not ask for the cache's contents after the run, which the design names as evidence. It does not ask for Edge still absent with no window opened, which is CP-479's check. It does not ask for the second-clone run (CP-480's "every installed browser says `driver already cached`") or for where the drivers landed.
  - The bullet lists CP-479 among the rules it shows, but the evidence it asks for cannot show that the cache gained nothing for Edge or Firefox.
  - Direction: add those three records to the by-hand criterion, or record in TL Review Notes that they are left to the owner.

- **[non-blocking · change-local · coverage]** `pytest tests/ --collect-only` (CP-484's second command, "lists no item under `tests/e2e/`") is in no task's gate or criteria. Where: `tl_instruction.md` Task 3 `#### Verification gate` and `Deliverables verified by review`, against `change_design.md §5` row for CP-484. Only `pytest tests/e2e/` exit 5 is carried. The second half of the rule has no downstream row. Direction: add the collect-only check beside the exit-5 one.

- **[non-blocking · change-local · coverage]** Four of the by-hand-or-review rows in `change_design.md §5` have no named home in the plan. These are the all-three-installed run, the none-installed run (exit 0), the Chrome-network-off run (mixed exit 1 with the later browsers still printing), and the CP-478 updated-browser case. Where: `tl_instruction.md` Task 3 `Deliverables verified by review`. The criteria cover them only through a generic bullet, "reading the run loop against CP-477". The network-off error path (one stderr line, no traceback, carry on to the next browser) has no criterion that names the rule-implied edge, and the design left that run "at the implementer's choice". Direction: name each edge as its own review criterion, so the reviewer's checklist matches the design's table.

_No blocking findings. Lenses 7 (implementation only), 9 (implementation only) and 10 (content only) do not apply to a plan step._
