# Flow Findings — development-specs  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Audited `change_spec.md` against `change_request.md`, the product's `docs/nfdr.md`, and the base tree
(`fe5c8cf`). Checked on disk: the grep, the four test names, the two timing tests, the docstring, the
QC-28 and QC-64 walks, the three constants, and the base `main`'s measurement calls and what each is
handed. All agree with the spec's claims. Lenses 1, 2, 3, 5, 6 and 8 found nothing.

- **[non-blocking · change-local · divergence-record]** CP-451 ("no file outside `tests/timed_run.py` and `tests/integration/test_timed_run.py` in the tracker18 product changes") goes beyond the request, which only forbids touching tracker17 and the two timing tests. It is a new constraint with no entry in `## Locked Answers`; Gaps 1–6 explain every other added rule (CP-446, CP-447, CP-448–CP-450) but not this one. Where: `change_spec.md §Rules, §Locked Answers`. Record the reason (or the request sentence it derives from) so a later step can tell a deliberate fence from an accident.
- **[non-blocking · change-local · evidence]** The CP-450 claim that mypy "does not reach `tests/`" rests on reading the QC-62 row of `docs/nfdr.md` (the command's argument list), not on running the command. That is a verdict about what a command covers, derived from reading rather than run. Where: `change_spec.md §Verified Claims`, the CP-450 mypy row. Low risk, since the claim is only that a path is absent from an argument list, but the section's own standard is run, not read. Direction: run `mypy` as QC-62 states it and record the result, or mark the claim as a read.

## Coverage notes (no finding)

- `## Verified Claims` is present and carries the conditions each run was made under (load average about 91 for the timed run, which the spec states). The claims of the form "a command decides X" (CP-442, 444, 445, 448, 449, 450 Ruff) were run, not read.
- Classification: `nfdr` / `changing` copied verbatim from the request, in vocabulary.
- CP-439 leaves the naming and shape of the inputs to development-design, stated as such, with no role told what to do.
