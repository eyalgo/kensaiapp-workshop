# 宿場 Shukuba refine — `2026-11-20_browser-images`

*Unit `2026-11-20_browser-images`, sealed Tobiishi, reviewed 2026-11-21. Key named by the caller.
Station `browser-images` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.
This run replaces the review of the same unit made while it was halted; that report stays in git.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-20_browser-images` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves rows 1 and 2 |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1, 2 | Considered row 2 |

Row 3 waits on the sweep because the next station, `timed-run-out-of-the-suite`, reads the NFDR, which
the sweep folds.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-20_browser-images`, `flow_findings/development-specs.md` | 0 blocking, 4 change-local (rows read not run, prescribed downstream shape, edge rows, CP-492 wording), 0 skill-general; none names work left with no owner |
| flow findings | same unit, `flow_findings/development-design.md` | 0 blocking, 4 change-local; the one naming a gap, no check holding the base image's digest, is Considered row 4 |
| flow findings | same unit, `flow_findings/development-plan.md` | 0 blocking, 5 change-local (a task edge, gate placement, three coverage gaps), all about this plan |
| flow findings | same unit, `flow_findings/development-content.md` | 0 blocking, 3 change-local on this change's own strings |
| flow findings | same unit, `flow_findings/development-implementation.md` | 0 blocking, 4 change-local on the closing commit's evidence, repaired or recorded by the integrity pass |
| code-integrity report | same unit, `code-integrity-report.md` | `Integrity: pass`; fixed three bugs in the layer-6 checks and one test that could not fail; noted for the Architect apt's other spellings of `trusted` (Considered row 5) |
| security report | same unit, `security-report.md` | `Security: clean`; § Left for the PM: none |
| developer's closing commit | `4633a4bc` | divergence: all seven forbidden substrings compared case-insensitively, stricter than the plan and kept by integrity |
| deferred decisions | same unit, `deferred_decisions.md` | three entries, each `Owner: none — for shukuba-refine`; each still has a carrier: the README section is `setup-text` (line 50), the harness's start from the images is `browser-harness` (line 47), and what the harness matches in the images (the `# tracker18-image:` name, the Podman `localhost/` prefix, `DOCKER_HOST` read as `images/build.sh` reads it) is `browser-harness` (line 47), placed there by the halted-unit review (`51ed18b7`) |
| the closing commit's `Deferred:` lines | `4633a4bc` | absent: `git log -1 --format=%B 4633a4bc \| grep -c '^Deferred:'` → `0` |
| corrections owed | same unit, `tl_instruction.md` § Corrections owed while there | two *Owed outside this change's reach* lines: NFDR QC-1 does not name `images/` → Moves row 1; SDD § 3 does not place `images/` or say whether the card names `Shell` → Moves row 2 |
| work handed on | same unit, `change_spec.md` § Out of Scope | README text → `setup-text` (line 50); the harness, the card's end-to-end line and `pytest tests/e2e/` at a gate → `browser-harness` (line 47); the carried tests → `carried-e2e-through-browsers` (line 48); the rest only fences |

## Upstream

`git log --oneline c654f088..HEAD -- products/tracker18/docs` → nothing before this run's own two
companion commits: nothing under `docs/` moved since the halted-unit review, which listed what moved
since the seed was cut (SDD v5 and v6, FDR v4 and v5, NFDR v19 and v20, all Settled). Live companions
before this run: none (`find products/tracker18/docs -name '*_open_issues*'` → nothing). This run
opened two (Moves rows 1 and 2). The product-docs chain is not in flight:
`system/logs/chain-tracker18-state.json` → `ended: settled`, `pending: null`.

## Held

None. No change unit is open (`ls system/projects/tracker18/journey/tobiishi` → `drop`, `trail`), and no
product-docs chain is in flight. The walk's state file shows only this refine pending
(`system/logs/chain-walk-tracker18-state.json` → `pending: refine`).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, on `nfdr.md` QC-1 | Shape 5, from the plan's corrections owed: QC-1 lists what the product root holds and says no other top-level code part exists, and the root now holds `images/` with a bash command, which QC-1 does not place | `ls products/tracker18/images` → `build.sh chrome firefox`; `products/tracker18/docs/nfdr.md:57-67`; `grep -n "images/" products/tracker18/docs/nfdr.md` → nothing | `a1bb3e8f` |
| raise a companion item | `products/tracker18/docs/SDD_open_issues.md` § 5.1, on `SDD.md` § 3 | Shape 5, from the plan's corrections owed: § 3's units frame does not place `images/`, and the card's `Languages:` line names no language for `images/build.sh` | `products/tracker18/docs/SDD.md:236-252`; `grep -n "images/" products/tracker18/docs/SDD.md` → nothing | `6f42fea8` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-20_browser-images` | Reached; its close is owed to the Scrum Master. Bar 1: both definitions start `FROM` a tag with a digest. Bar 2: both images are in the store at `/var/run/docker.sock`. Bar 3: the layer-6 test and its planted cases are on `main`. Bar 4: the fetch and its test are gone. Bar 5: the lock check exits 0. Bar 6: the seal's run of the card's command passed, or the merge would not exist | `grep -n '^FROM' products/tracker18/images/*/Dockerfile` → `debian:trixie-20261104-slim@sha256:a72b…` in both; `curl --unix-socket /var/run/docker.sock http://d/images/json` → `tracker18-chrome:e2e`, `tracker18-firefox:e2e`; `products/tracker18/tests/architecture/test_image_definitions.py`; `ls -a products/tracker18/tests/e2e` → `.gitkeep`; `grep -rl fetch_drivers products/tracker18 --include='*.py'` (no `.venv`) → nothing; `uv lock --check` → exit 0; merge `470171dc` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `timed-run-out-of-the-suite` (line 46), shape 6 | Reachable where it stands: the four `harness.main(tmp_path)` calls, the 4-second deadline and the harness all exist now, and the walk, the raise and the card's green run are this station's own work. QC-48 and RN-28 have not moved since the station was placed. Placed by one refine, so it is under the two re-aims that send a station to the owner | `products/tracker18/tests/integration/test_timed_run.py:90`, `:221`, `:502`, `:803`; `products/tracker18/tests/integration/test_fresh_clone.py:456`; `products/tracker18/tests/timed_run.py` present; `products/tracker18/docs/nfdr.md:473-499`, `:1436-1444`; `51ed18b7` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `browser-harness` (line 47) | Holds: it already carries each of the unit's handed-on items, and its QC-76 walk's "an import of `fetch_drivers.py`" is what QC-76's verified-by line still asks | `products/tracker18/docs/nfdr.md:350-361` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `browser-images` station line (line 45) | Not carried: a check that every committed `FROM` keeps its digest. The form, a `FROM` without `@sha256`, does not occur | `grep -n '^FROM' products/tracker18/images/*/Dockerfile` → both lines carry `@sha256:a72b…` |
| `products/tracker18/docs/nfdr.md` QC-87 | Not raised: apt's other spellings of `trusted` do not occur in either definition | `grep -n trusted products/tracker18/images/*/Dockerfile` → nothing |
| `products/tracker18/docs/nfdr.md` QC-76 | Not raised: its clause on `tests/e2e/fetch_drivers.py` binds "while that file remains", so the file's removal leaves it true. An import of the file does not occur | `products/tracker18/docs/nfdr.md:354-355`; `grep -rl fetch_drivers products/tracker18 --include='*.py'` (no `.venv`) → nothing |
| the card's `Test command:` | Covers the unit's new tests: both landed under `tests/architecture/`, and the card runs `pytest products/tracker18/tests/`, so no card re-run is owed | `git diff --name-only --diff-filter=A 470171dc^1 470171dc -- products/tracker18` → `tests/architecture/test_image_definitions.py`, `tests/architecture/test_selenium_imports.py` and the three `images/` files; `system/projects/tracker18/project.md:10` |
| the five unpicked seeds | Nothing in them names the images, the driver fetch or the two records the companions reopen | `grep -rln "images/\|fetch_drivers\|QC-1\b" system/projects/tracker18/journey/nemawashi/unpicked` → nothing |

## Absent

- The halt report: a sealed unit produces none.
