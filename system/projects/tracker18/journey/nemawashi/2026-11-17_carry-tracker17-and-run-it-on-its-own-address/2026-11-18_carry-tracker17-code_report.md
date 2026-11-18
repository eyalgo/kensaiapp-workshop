# 宿場 Shukuba refine — `2026-11-18_carry-tracker17-code`

*Unit `2026-11-18_carry-tracker17-code`, sealed Tobiishi, reviewed 2026-11-18. The key was the caller's,
and it matches the sealed unit the project's PM context names. Station `2026-11-18_carry-the-code` (root).
Seed `2026-11-17_carry-tracker17-and-run-it-on-its-own-address`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 2 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh tracker18` | — | Considered row 1 |
| 3 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |

The open station's only unmet item is item 10, the owner's by-hand AC-22 check. Its close, and the
`setup-instructions` change after it, come once the owner has written the result under `## Owner's check`.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-18_carry-tracker17-code`, `flow_findings/development-specs.md` | 0 blocking, 5 change-local, 0 skill-general; every one is about the spec's own wording and ends with the unit |
| flow findings | the same unit, `flow_findings/development-design.md` | 0 blocking, 5 change-local; the domain file count (16, not 15) and the CP-1 to CP-3 identity held by review, not by a suite test, both end with the unit (Considered row 4) |
| flow findings | the same unit, `flow_findings/development-plan.md` | 0 blocking, 4 change-local, 0 skill-general; all about the plan's own gates and counts |
| flow findings | the same unit, `flow_findings/development-content.md` | 0 blocking, 2 change-local: the README opening names an instance file, and "tracker17's tracker" is not explained (Considered row 3) |
| flow findings | the same unit, `flow_findings/development-implementation.md` | 0 blocking, 4 change-local; all about the closing commit's evidence lines |
| code-integrity report | the same unit, `code-integrity-report.md` | `Integrity: pass`, everything fixed on the branch in test code and docstrings. *Calls made* item 1: two timing tests of `test_timed_run.py` fail on a heavily loaded machine, "that belongs to a seed of its own" (recommendation 2) |
| security report | the same unit, `security-report.md` | `Security: reported`, no holes, scanners clean. Its one line under § *Left for the PM*, "the NFDR names no dependency audit", became the companion item (Moves row 2) |
| developer's closing commit | `0ee36b0` | No divergence beyond what the plan allowed. The timed run shows about 1 s on one action in about one run in three, as tracker17's copy does. The closing run's first gate call failed two timing cases under a load of 12 to 19 and passed when repeated |
| deferred decisions | the same unit, `deferred_decisions.md` | 6 entries, all `Owner: none`. Setup instructions: held by this seed's `setup-instructions` line. Four-browser layer: held by the suite seed. Surface, stage and slabs: held by the design-system and board seeds. Theme and pause sentence (FDR R-137), and display choices, pause and themes: no seed holds them (recommendation 1). Timed-run patched measurements: no seed holds it (recommendation 2) |
| the closing commit's `Deferred:` lines | `0ee36b0` | absent — the body holds no line that begins `Deferred:`, which the integrity report also records |
| corrections owed | the same unit, `tl_instruction.md` | absent — the plan has no § *Corrections owed while there* (`grep -n -i "corrections owed"` printed nothing) |
| work handed on | the same unit, `change_spec.md` § Out of Scope | Setup instructions → this seed, `setup-instructions`. Theme and pause sentences, and display choices, pause and themes → no seed (recommendation 1). Four-browser suite and the `domain/` docstrings naming e2e modules → `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Surface → `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`. Stage and slabs → `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`. AC-22 → the open station's item 10. tracker17's own copy and any rule or look change: fences only, nothing handed on |

## Upstream

`git log --since=2026-11-17T22:31:39+01:00 --name-status -- products/tracker18/docs/` printed nothing:
no product document changed since the seed was first committed. `find products/tracker18/docs -name
'*open_issues*'` printed nothing before this run, so no companion was live. This run opened one (Moves row 2).

## Held

None. The product-docs chain is not in flight (`system/logs/chain-tracker18-state.json`: `ended` is
`settled`, `pending` is null). The walk's state file names this unit with only `refine` pending, which
is this run. No change unit is open at the Tobiishi root (`journey/tobiishi/` holds only `trail/`).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address` (line 104) | The `setup-instructions` line still listed the removal of the README's `web/surface/` and Selenium sentences as work to do, but the carry already did it. The line now says they are gone and stay gone, the bar is unchanged, and the divergence is logged in the seed (line 58) | the unit's `change_spec.md`, Locked Answers, Gap 1 (CP-27); `grep -nE "web/surface\|Selenium\|selenium" README.md` in a clone at `9dd156b`: no match | `304a904` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, for `nfdr.md` QC-40 and § 10 | The security review could not run a dependency audit because the NFDR names none. Per the method, that line is a companion item on the NFDR, not a hole | the unit's `security-report.md`, § Left for the PM; `products/tracker18/docs/nfdr.md` L304-317 | `d4e20cc` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-18_carry-the-code` | Items 1 to 9 hold now, and item 10 does not. The station file has no `## Owner's check` heading, so the close is not owed yet. Item 10 is the owner's own check, so the next move is the owner's act. It has been re-aimed by no refine: every divergence line on it comes from the route cut and the blind-review fixes | In a clone at `9dd156b`: `uv lock --check` printed "Resolved 14 packages"; `pyproject.toml` L4, L16-18, L24, L30 hold the floor, pins, `py311` and `3.11`; the README holds 0 of the three "not built yet" sentences and holds both start sections; `main.py` L31 `ADDRESS = ("127.0.0.1", 8018)`; `.behave/features/` holds four feature files beyond the starter's three; `uv run --locked pytest tests/architecture` gave 122 passed; `close_verdict.md`: "close passed — 9 scenarios passed at 5138a9e"; `grep -n "Owner's check"` on the station: none |
| `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`, `setup-instructions` | Shape 6. Everything its bar needs exists now or is its own work: the carried tracker and `main.py` on 8018 exist, UXD UX-S1 states the README order, and the new fresh-clone test is the station's own. Its bar's last line, the whole suite passing, is at risk on a loaded machine (recommendation 2), but the suite passed on both of the unit's repeated gate runs | the code-integrity report, *Test evidence* (3435 passed, 2 skipped); `0ee36b0` body, *Closing run* |
| `products/tracker18/README.md` opening (content findings) | Not moved. `setup-instructions` rewrites the README's "what tracker18 is" part in UX-S1's order, and its own content step decides those words. Neither finding names work with no owner | the unit's `flow_findings/development-content.md` |
| design and plan findings on the CP-1 to CP-3 identity check | Not moved. The identity was checked and holds at this seal, and the design-system seed changes the look on purpose, so a standing check against tracker17's copy has no later station to serve | the unit's `flow_findings/development-design.md` and `development-plan.md`; `code-integrity-report.md`, *The verdict, in brief* |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` | Not moved. It carries the four-browser layer the deferred entry names. The `domain/` docstrings naming e2e modules (QC-11) are stated in this seed's Out section as that seed's, and its stations carry `tests/e2e/`, which is where those modules land | the unit's `deferred_decisions.md`, third entry; this seed's `## Out` section |
| `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`, `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage` | Not moved. Between them they carry the surface, stage and slabs the deferred entry lists | the unit's `deferred_decisions.md`, fourth entry; each seed's checklist |

## Absent

The closing commit's `Deferred:` lines (none written). The plan's § *Corrections owed while there* (not
in this plan). No live product companion before this run. No halt report, because the unit sealed.
