# Flow Findings — development-plan  (audited 2026-12-24)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read `tl_instruction.md` against `change_design.md` and `change_spec.md`. I walked every row of the design's § 5 test table, the file list of § 2 and the sub-job edges of § 3 into the 13 tasks.

- **[non-blocking · change-local · divergence-record]** The design's § 2 file table lists `crates/ka-desk-core/src/domain/scene/tests.rs` ("Proves the scene's objects") and `.../project_screen/tests/running_now.rs`. The plan's layout and tasks open neither, and its TL Review Notes record a drop for `renderer.test.ts` but not for these two. Where: `tl_instruction.md` § Project layout / § TL Review Notes. `running_now.rs` is stated unchanged in the design's § 5, so only `scene/tests.rs` is silent. No `SceneObject` literal sits in that file today, so no edit is owed. Direction: one line in the notes saying why it is not touched.
- **[non-blocking · change-local · contract-realized]** Several tasks that state `Dependencies: None` or a partial set edit the same file, and the plan states no order between them. `desk/tests/change_marks.rs` is edited by Tasks 3, 4, 8 and 9, and Task 9 and Task 8 have no edge between them. `core-public-items.txt` is edited by Tasks 1, 6 and 7, and Tasks 6 and 7 have no edge between them. Where: `tl_instruction.md` Tasks 1, 6, 7, 8, 9 `Dependencies:`. The design's "Parallel start" is about sub-jobs, not these files. If the tasks run in parallel they collide on one file. Direction: state the file order or the serial run as a property.

Checked and clean:
- **Coverage.** Every row of the design's § 5 maps to a task's behaviours: A1 to Tasks 1–5, A2 to Tasks 6–9, C to Task 11, C+D to Task 12, D to Task 12, A1 page to Task 13. The rule-implied edges are covered.
- **Classification.** `feature` / `changing` was copied verbatim from the design and spec.
- **Altitude.** The plan carries the design's hints and decides no member names or test shapes beyond what the design gives. The one test the plan adds is recorded with its reason.
- **Divergence record.** The task split, the reorder of the stamp ahead of the hand-off, the public-item list riding with each item, the already-green shapes and the function-budget property are all in TL Review Notes with reasons.
- **Handed-down constraints.** The design's no-atomic-landing-edge statement and the Behave-scenarios-stay-red statement are carried. The plan does not enact either.
- **Optional documents.** `docs/adr/`, `docs/nfdr.md`, `docs/fdr.md` were read as present in the design and raised no mismatch.
