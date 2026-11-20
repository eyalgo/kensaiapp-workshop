# 宿場 Shukuba refine — `2026-11-19_pin-selenium-and-fetch-drivers`

*Unit `2026-11-19_pin-selenium-and-fetch-drivers`, sealed Tobiishi, reviewed 2026-11-20. Key named by the caller.
Station `drivers-and-pins` (trail/, closed in fb91be26 after the review of 2026-11-19). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.
This run replaces the report of 2026-11-19 whole. That report stays in git at d94827a6.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves rows 2 and 3 |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1 | Moves row 1; Considered row 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-19_pin-selenium-and-fetch-drivers`, `flow_findings/development-specs.md` | 0 blocking, 2 change-local (the driver manager never run at spec time; CP-486 prescribes shape), 0 work owed; both are moot now that the fetch leaves the design (Considered row 3) |
| flow findings | same unit, `flow_findings/development-design.md` | 0 blocking, 2 change-local (manager options on unobserved behaviour; no place named for by-hand evidence), both measured by the integrity pass |
| flow findings | same unit, `flow_findings/development-plan.md` | 0 blocking, 3 change-local (by-hand evidence list, `--collect-only` check, by-hand rows), all run by the integrity pass |
| flow findings | same unit, `flow_findings/development-implementation.md` | 0 blocking, 2 change-local, 1 skill-general kaizen capture, which is machinery and not the route |
| code-integrity report | same unit, `code-integrity-report.md` | `Integrity: pass`; fixed the import walk's renamed-import miss in place (red `ccaa4682`, green `b50f2c3f`); surfaced nothing it could not fix |
| security report | same unit, `security-report.md` | `Security: clean`; § Left for the PM: none |
| developer's closing commit | `bfad62e3` | divergences: no shebang, no `__version__`, failure reason read from the wrapper's exception, all kept by the integrity pass; the script they describe is now removed by `browser-images` |
| deferred decisions | same unit, `deferred_decisions.md` | the harness gap now sits on `browser-harness` (its `SE_OFFLINE` half is gone from the design, NFDR v18 QC-76), and the README gap on `setup-text`, re-aimed in this run to FDR v3's rows; both owned (Moves row 1) |
| the closing commit's `Deferred:` lines | `bfad62e3` | absent: `git log -1 --format=%B bfad62e3 \| grep -c '^Deferred:'` → `0` |
| corrections owed | same unit, `tl_instruction.md` | absent: `grep -c -i 'corrections owed' tl_instruction.md` → `0` |
| work handed on | same unit, `change_spec.md` § Out of Scope | harness → `browser-harness`; README section → `setup-text`; card `Test command:` → `browser-harness`'s card bar; Safari, `SE_` settings, Windows and later slices only fence |

## Upstream

The product's documents moved under the route since the review of 2026-11-19. `git log --since=2026-11-19T21:53 --name-status -- products/tracker18/docs/ system/projects/tracker18/finish_line.md`
lists the owner's ruling of 2026-11-20 ("a stranger should not be forced to install browsers", `products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) folded down the whole set:
SDD v4 (`4318d936`), SRS v4 (`8994a14e`), FDR v3 (`add0355c`), PRD v4 (`4269f40a`), finish line round 2 (`90b326a9`), UXD v3 (`31aa5826`),
and ADR-0008 Accepted with NFDR v18, Settled (`1c617e46`). Edge is dropped. Chrome and Firefox run from images built on the machine by one setup command, Safari stays the Mac's own,
the runtime is reached only through the socket `DOCKER_HOST` names or `/var/run/docker.sock` (QC-88), and the driver fetch, the driver cache and `SE_OFFLINE` leave the design
(`products/tracker18/docs/SDD.md:306-330`, `:513-528`, `:812-820`; `products/tracker18/docs/nfdr.md:350-400`, `:500-506`; `products/tracker18/docs/fdr.md:93-135`).
`docs/findings/2026-11-20_the-end-to-end-exception-names-no-browser-started-from-an-image.md` (`fd908ebc`) records that shared core's testing rule does not yet cover a browser started from an image.

Live companions before this run: none (`ls products/tracker18/docs | grep open_issues` → nothing). This run opened two (Moves rows 2 and 3).
The product-docs chain is not in flight: `system/logs/chain-tracker18-state.json` → `ended: settled`, `ended_reason: every spine document is settled`.

## Held

None. No change unit is open (`ls journey/tobiishi` → `drop`, `trail`). The walk state names this unit with `ended: sealed`. No product-docs chain is in flight.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` | Its sources moved (shape 3). The SDD's artifact line now rules out the driver fetch this unit built. The harness's legs need built images that nothing on the route landed (shape 6). Every unticked line named four browsers or Edge. So `browser-images` is added before the harness, `four-browser-harness` becomes `browser-harness` with QC-86, QC-88 and the v18 QC-76 walk and no `SE_OFFLINE`, `carried-e2e-through-browsers` runs in every supported browser, and `setup-text` takes FDR v3's rows. The ticked line is untouched, and the divergence line is in the seed | `products/tracker18/docs/SDD.md:812-820` ("`tests/e2e/` holds no driver fetch"; the build definitions); `products/tracker18/docs/nfdr.md:350-400`, `:500-506`; `products/tracker18/docs/fdr.md:93-135`; ADR-0008 § Decision; `ls products/tracker18/tests/e2e` → `fetch_drivers.py` | `453dfe14` |
| modify a seed | `tracker18 · nemawashi · 2026-11-18_travel-a-slab-to-its-new-lane` | It names Edge among the browsers that draw the travel, and runs QC-84 "in all four browsers", which SRS v4 no longer has (the repair-everywhere rule) | `products/tracker18/docs/SDD.md:436-442`; SRS v4 Version line; `grep -rn -i edge journey/nemawashi/unpicked` | `453dfe14` |
| modify a seed | `tracker18 · nemawashi · 2026-11-18_add-long-motion-and-the-pause-control` | `checks-and-readme` ran AC-25 and AC-26 "in four browsers" (the repair-everywhere rule) | the same grep; SRS v4 AC-2 | `453dfe14` |
| raise a companion item | `products/tracker18/docs/SDD_open_issues.md` § 5.1 | The settled SDD still says the owner has not answered how a test reaches the container runtime, and the owner has. A design read against the SDD alone finds no answer | `products/tracker18/docs/SDD.md:1668-1673`, `:1623`; `products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2; ADR-0008 § Traces to | `cc887d8d` |
| raise a companion item | `products/tracker18/docs/fdr_open_issues.md` § 3.1 | ADR-0008 and QC-88 say the instructions tell a machine with no socket how to make one, and no FDR rule states it | `grep -c -i -E 'DOCKER_HOST\|socket' products/tracker18/docs/fdr.md` → `0`; `products/tracker18/docs/fdr.md:104-110` (R-138); ADR-0008 § Decision, § Consequences | `926ec1ea` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 43), `browser-images`: shape 6 | It can be reached where it stands. The build definitions, the build command, QC-87's test and the removal are its own work. The runtime the build needs answers at the socket on this Mac, and both clients are installed. Nothing in the product outside `docs/` refers to the fetch but the two files it removes | `products/tracker18/docs/SDD.md:306-330` (RT-4), `:812-820`; `products/tracker18/docs/nfdr.md:372-388` (QC-87); `curl --unix-socket /var/run/docker.sock http://d/version` → `Podman Engine 6.1.3`, `linux/arm64`; `which docker podman` → both; `grep -rln fetch_drivers products/tracker18` outside `docs/` → `tests/architecture/test_driver_fetch.py`, `tests/e2e/fetch_drivers.py` |
| the review of 2026-11-19's owner's act (install Edge and Firefox) | Moot. The owner's ruling dropped Edge and moved Chrome and Firefox into built images, so nothing is to be installed. The owner's resuming past that row answered it | ADR-0008 § Decision; `ls /Applications \| grep -i -E 'firefox\|edge'` → nothing, which no station now needs |
| `browser-harness`: re-aims and Safari | Not the next station to walk, so the owner's-act count does not apply yet. It has 1 refine re-aim (this run). Whether Safari's driver is turned on on this Mac I don't know. The leg names that step when it fails, and `safaridriver --enable` asks for the owner's password (SDD § 11 R-5), so the harness walk may stop on it | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 44); not measured: it needs a Safari session started on the owner's machine |
| shared core's testing rule, end-to-end exception | Not this route's to fix. Until the pinned core widens it, the Chrome and Firefox legs rest on the owner's answer, not the rule's text, and `browser-harness`'s integrity pass may raise it. A finding already carries it to the machinery owner | `<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0 (pinned); `docs/findings/2026-11-20_the-end-to-end-exception-names-no-browser-started-from-an-image.md`; ADR-0008 § Consequences |
| the specs, design and plan coverage findings | They were measured by the integrity pass, and the script they cover now leaves the product | `code-integrity-report.md` § The finding, Task 3; Moves row 1 |
| the earlier review's architecture companion item on the empty home's driver cache | Folded, and moot under ADR-0008, since no driver cache is read | `products/tracker18/docs/trail/architecture/cycle-14.md` (the companion moved to trail in `1c617e46`); ADR-0008 § Consequences |
| the card's gate and the unit's added files | No `re-run the card` row. `tests/architecture/test_driver_fetch.py` is under `pytest products/tracker18/tests/`, and `tests/e2e/fetch_drivers.py` is not collected (no `test_` name) | `git diff --name-only --diff-filter=A 9d52ef0e^1 9d52ef0e -- products/`; project card `Test command:` |
| `network-off-run` | Unchanged. It names no browser count, and AC-2's network-off pass holds with images already in the runtime's store | `products/tracker18/docs/SRS.md:464-469`; ADR-0008 § Consequences |
| the other three seeds in `unpicked/` | No browser count, no Edge, no fetch stated in them; only the Way's name `design-to-the-edge` matched | `grep -rn -i -E 'edge\|four browser\|all four\|fetch_drivers\|driver cache' journey/nemawashi/unpicked` |

## Absent

- The closing commit's `Deferred:` lines: none in `bfad62e3`.
- `tl_instruction.md` § Corrections owed while there: the plan has none.
- A halt report: a sealed unit produces none.
- Whether Safari's driver is turned on on this Mac: not measured (Considered row 3).
