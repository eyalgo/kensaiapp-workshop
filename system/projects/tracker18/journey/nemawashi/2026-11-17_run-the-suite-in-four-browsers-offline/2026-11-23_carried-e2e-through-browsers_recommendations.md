# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-23_carried-e2e-through-browsers`

*From the review of unit `2026-11-23_carried-e2e-through-browsers`, 2026-11-23. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Work for the Projects and Tasks entry points to name the carried end-to-end modules that check them

- **Kind:** a seed to cut
- **Why:** NFDR QC-11 asks each landed feature's entry point to name "the test modules that check it". `tests/e2e/test_first_project.py` and `tests/e2e/test_tasks.py` now check the Projects and Tasks features, and neither `domain/projects.py` nor `domain/tasks.py` names them. The unit could not edit `domain/`, and no seed or station on this project's route edits those two docstrings. It is small. It could ride any seed whose station already edits `domain/`, in place of a seed of its own. That call is yours.
- **Source:** `tracker18 · tobiishi · 2026-11-23_carried-e2e-through-browsers`, `deferred_decisions.md` entry 4 ("Owner: none — for shukuba-refine") and `tl_instruction.md` § Corrections owed while there, the QC-11 line; site: `products/tracker18/domain/projects.py:13-24` and `products/tracker18/domain/tasks.py:18-27` list modules under `tests/unit` and `tests/integration` only; `products/tracker18/docs/nfdr.md:96-101`
- **Why no companion carries it:** the NFDR already states the rule; what is missing is the product meeting it, which is work, not something a document should state.
