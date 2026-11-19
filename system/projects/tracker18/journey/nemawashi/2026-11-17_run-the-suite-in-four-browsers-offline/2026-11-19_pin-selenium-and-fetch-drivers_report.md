# 宿場 Shukuba refine — `2026-11-19_pin-selenium-and-fetch-drivers`

*Unit `2026-11-19_pin-selenium-and-fetch-drivers`, sealed Tobiishi, reviewed 2026-11-19. Key named by the caller.
Station `drivers-and-pins` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-19_drivers-and-pins` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 1 |
| 3 | the owner's act | owner | none — install Edge and Firefox on the Mac the gate runs on (ADR-0005: the browsers are the operator's own installs), run `uv run python tests/e2e/fetch_drivers.py` from the product root, then resume with `<CORE>/launchers/build-idea/launcher.sh tracker18` | 1 | Considered row 2 |
| 4 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1, 2, 3 | Considered row 2 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-19_pin-selenium-and-fetch-drivers`, `flow_findings/development-specs.md` | 0 blocking, 2 change-local: the driver manager's behaviour was never run at spec time (since run: Considered row 3); CP-483/CP-486 prescribe shape a spec should leave to design (record only) |
| flow findings | same unit, `flow_findings/development-design.md` | 0 blocking, 2 change-local: the manager options rest on unobserved behaviour, and no place was named for the by-hand evidence; the integrity pass ran and recorded both (Considered row 3) |
| flow findings | same unit, `flow_findings/development-plan.md` | 0 blocking, 3 change-local: by-hand evidence list and the `--collect-only` check missing from the plan; the integrity pass ran both (Considered row 3) |
| flow findings | same unit, `flow_findings/development-implementation.md` | 0 blocking, 2 change-local (a rule pair not proved alone; a shebang divergence labelled "followed"), 1 skill-general raised as a kaizen capture — none names work the route owes |
| code-integrity report | same unit, `code-integrity-report.md` | `Integrity: pass`; fixed one defect in place (the import walk missed a call under a renamed import, red `ccaa4682`, green `b50f2c3f`); three calls left to the Architect, Tech Lead and packet owner, each already taken and standing; surfaced nothing it could not fix |
| security report | same unit, `security-report.md` | `Security: clean`; § Left for the PM: none |
| developer's closing commit | `bfad62e3` | divergences: no shebang on the script (design's call), no `__version__`, failure reason read from the wrapper's exception rather than the binary's JSON — all reviewed and kept by the integrity pass |
| deferred decisions | same unit, `deferred_decisions.md` | two record gaps, both owned now: the harness (SE_OFFLINE, QC-76 walk half, QC-82) by seed line `four-browser-harness`; the README test section by seed line `setup-text` (Considered row 4) |
| the closing commit's `Deferred:` lines | `bfad62e3` | absent — `git log -1 --format=%B bfad62e3 \| grep '^Deferred:'` prints nothing |
| corrections owed | same unit, `tl_instruction.md` | absent — the plan has no § Corrections owed while there |
| work handed on | same unit, `change_spec.md` § Out of Scope | harness → `four-browser-harness`; README section → `setup-text`; card `Test command:` → `four-browser-harness`'s card bar, met through `product-card` once a test lands in `tests/e2e/` (NFDR § 10 preamble, version 14); Safari, network-off-when-cached, `SE_` settings, Windows and the other slices only fence |

## Upstream

`git log --since=2026-11-17T22:31:39+01:00 --name-status -- products/tracker18/docs/` lists only
`nfdr.md` (versions 10 to 14) and the architecture companion's rounds (cycles 7 to 10, self-answers 14
to 19). None of those moved QC-76, QC-82, ADR-0005 or § 10's e2e row against the seed: version 14's
§ 10 preamble now says the card runs `pytest tests/` alone until `tests/e2e/` holds a test, which is
what `four-browser-harness`'s card bar already expects. No live `*_open_issues.md` before this run;
this run opened `products/tracker18/docs/architecture_open_issues.md` (Moves row 1).

The product-docs chain is not in flight: `system/logs/chain-tracker18-state.json` has `ended: settled`,
`pending: null`.

## Held

None. No change unit is open at the tobiishi root (`ls journey/tobiishi` → `drop`, `trail`). The walk
state file names this unit with `pending.refine` — that is this run.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1 (ADR-0005; NFDR § 9) | Both records state as current that the gate tool's empty home carries no Selenium driver cache and that the Chrome, Edge and Firefox legs fail under the gate for it; the pinned core now carries it, and the next station is designed against these records | `<CORE>/tools/empty_home.py:49` (`SE_CACHE_PATH`); `<CORE>/doctrine/engineering/testing_doctrine.md:163-171`; `products/tracker18/docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md:88-94`; `products/tracker18/docs/nfdr.md:479-482, 501-508` | `2c9e04f9` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-19_drivers-and-pins` | Its reached-when holds now, all five checks; the close is the Scrum Master's | bars 1–2: both `grep -c` print `1`, `uv lock --check --project products/tracker18` exit 0; bars 3–5, in a fresh clone at `9d52ef0e`: `fetch_drivers.py` exit 0 twice, each run `Chrome: driver already cached`, `Edge: not installed`, `Firefox: not installed`, `~/.cache/selenium/chromedriver/mac-arm64/157.0.8103.78/chromedriver` present; the full `pytest products/tracker18/tests/` → `3521 passed, 2 skipped`. The integrity report's run 1 shows the `driver fetched` form on an empty cache |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 38), station `four-browser-harness` — shape 6 | Order holds; the bar's own work is that station's, and its card bar is met by `product-card` after that unit seals and before its close (NFDR § 10 preamble). It cannot be met on this machine as it stands, though: QC-82 fails a missing browser's leg, the bar needs the whole Test command to exit 0, and this Mac has no Edge or Firefox. Nothing on the route installs them; ADR-0005 makes them the operator's installs, so it is the owner's act before the walk, not a reorder or a narrowing. Not a re-aim; 0 refine re-aims of this station so far | `products/tracker18/docs/nfdr.md:428-432` (QC-82); `products/tracker18/docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md:74`; `ls /Applications \| grep -i -E 'firefox\|edge\|chrome\|safari'` → `Google Chrome.app`, `Safari.app`; `fetch_drivers.py` output above |
| the specs, design and plan coverage findings (driver manager unobserved, by-hand evidence unrecorded, collect-only unchecked) | Measured since, so they name no open work | `code-integrity-report.md` § The finding, Task 3: three recorded runs, Edge and Firefox left absent, `pytest tests/ --collect-only` lists nothing under `tests/e2e/`; this run's second-clone run printed `driver already cached` (CP-480) |
| `deferred_decisions.md`'s two record gaps | Each has a carrier on the route already, so neither lost its owner | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 38) carries SE_OFFLINE, QC-76's walk half and QC-82; (line 41) carries `fetch_drivers.py`, `pytest tests/e2e/`, the driver cache and `test_start.py`'s check |
| the card's gate and the unit's added files | No `re-run the card` row: neither added file is a test file outside the gate | `git diff --name-only --diff-filter=A 9d52ef0e^1 9d52ef0e -- products/` → `tests/architecture/test_driver_fetch.py` (covered by `pytest products/tracker18/tests/`), `tests/e2e/fetch_drivers.py` (not collected: no `test_` name) |
| the seed's other stations and the five seeds in `unpicked/` | No finding touches them; no fact this run changed is stated in them | `grep -rln -i -E 'empty home\|driver cache\|SE_CACHE' system/projects/tracker18/journey` outside `trail/` and `drop/` → only the seed's line 37 (the machine's cache, still true) |
| skill-general kaizen capture `language-resolution-label-a-scope-narrowing-as-diverged` | Machinery, not the route | `flow_findings/development-implementation.md` |

## Absent

- The closing commit's `Deferred:` lines — none in `bfad62e3`.
- `tl_instruction.md` § Corrections owed while there — the plan has none.
- A halt report — a sealed unit produces none.
