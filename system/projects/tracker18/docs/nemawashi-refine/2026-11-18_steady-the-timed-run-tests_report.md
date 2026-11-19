# 根回し Nemawashi refine — `2026-11-18_steady-the-timed-run-tests`

*The Principal PM's answer to the seed retired to
`journey/nemawashi/trail/2026-11-18_steady-the-timed-run-tests` at `0af8732`, and the pool re-read
behind it, 2026-11-19. The slug came from the caller: "answering the retired seed
2026-11-18_steady-the-timed-run-tests". The run is the `principal-pm` agent; its prompt said the
launch had already resolved the reasoning effort, medium.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | cut from the product's documents | Principal PM | `<CORE>/launchers/skill/launcher.sh seeds-from-product-docs tracker18` | — | `2026-11-18_measurement-seams #1`; § The docs cut |
| 2 | route across projects | Principal PM | none — a `principal-pm:` session, on `2026-11-18_measurement-seams #2` | — | `2026-11-18_measurement-seams #2` |
| 3 | pick a seed | PM | `<CORE>/launchers/skill/launcher.sh seed-pick tracker18` | 1 | § Candidates (root empty, pool of seven) |
| 4 | cut the route | PM | `<CORE>/launchers/skill/launcher.sh stations-from-seed tracker18` | 3 | row 3 |

The table ends at the route cut. Row 1 may add a seed this run cannot see, so whether the picked
seed's first station is the chain's or the owner's is not known here. The owner reads the route the
cut leaves, then starts the walk or walks the station.

**Row 1 carries a date.** The Playwright pin in `.behave/` has to move, or the owner has to record a
dated exception under QC-40, by 2026-12-11 (the 2026-11-17 Chrome fixes by 2026-12-17). The owner's
exception is the other way to meet it, and it is the owner's to take; the cut does not take it.

No sweep row is written: the product's `docs/` holds no live open-issues companion, and this run
wrote no companion item.

## Recommendations

| Recommendation | Answer | What was done | Why | Source |
|---|---|---|---|---|
| `2026-11-18_measurement-seams #1` — cut a seed to move the `.behave/` Playwright pin, or have the owner record a dated exception, by 2026-12-11 | docs cut | none here; named as Next moves row 1 | QC-40 already states the 30-day window for a critical advisory, the dated-exception path, and that it reaches the browser build `.behave/`'s browser-driving library installs; the document owes no change, the work does. The unit sealed, so the docs cut can read its design. No candidate carries it: the four-browser seed puts `.behave/` out of its scope. | `products/tracker18/docs/nfdr.md:304-310` (QC-40); `products/tracker18/.behave/pyproject.toml:8` (`playwright==1.65.1`); `tracker18 · tobiishi · 2026-11-18_measurement-seams`, `change_design.md` lines 285–296; `system/projects/tracker18/journey/nemawashi/unpicked/2026-11-17_run-the-suite-in-four-browsers-offline.md:47-49` |
| `2026-11-18_measurement-seams #2` — decide whether the Python packet's "no default on a collaborator" rule exempts the composition root | route across projects | named as Next moves row 2; filed as a finding at `94247cc` | The rule is shared core's and binds every Python product, so neither tracker18's documents nor its route can settle it. The finding gives the question a home the next reader meets. | `core/doctrine/engineering/languages/python/conventions.md:141-142`; `core/doctrine/engineering/arch_defaults.md:51-55`; `products/tracker18/tests/timed_run.py:1821-1841`; `tracker18 · tobiishi · 2026-11-18_measurement-seams`, `deferred_decisions.md` lines 7–12 |
| `2026-11-19_timing-under-load #1` — retire the seed `steady-the-timed-run-tests` once its last station closes | ignored | none | It names this seed, and the retire it asks for already happened. | `0af8732` (`retire: nemawashi/2026-11-18_steady-the-timed-run-tests → trail/`) |

## Candidates

| Candidate | Verdict | What changed | Why | Source |
|---|---|---|---|---|
| `2026-11-17_draw-the-board-as-slabs-on-the-stage` | kept | — | Still the first-board slice toward bars 1 and 4; its `speed-bar` command still runs, since the walk kept `python3 tests/timed_run.py` working. | `unpicked/2026-11-17_draw-the-board-as-slabs-on-the-stage.md:31`; `journey/nemawashi/trail/2026-11-18_steady-the-timed-run-tests/seed.md:41` |
| `2026-11-17_put-the-design-system-on-every-page` | kept | — | Nothing the walk found touches the surface it builds. | `unpicked/2026-11-17_put-the-design-system-on-every-page.md:25-30` |
| `2026-11-17_run-the-suite-in-four-browsers-offline` | kept | — | Its full-suite bar is now steadier under load, which the walk showed; nothing it says changed. | `unpicked/2026-11-17_run-the-suite-in-four-browsers-offline.md:29-35`; `journey/nemawashi/trail/2026-11-18_steady-the-timed-run-tests/seed.md:46` |
| `2026-11-18_add-long-motion-and-the-pause-control` | kept | — | Untouched by the walk. | `unpicked/2026-11-18_add-long-motion-and-the-pause-control.md:26-31` |
| `2026-11-18_add-night-and-day-themes` | kept | — | Untouched by the walk. | `unpicked/2026-11-18_add-night-and-day-themes.md:26-30` |
| `2026-11-18_fresh-clone-test-builds-its-own-repository` | modified | its relation line now says the retired seed worked in two other test files and did not overlap, at `e23ae73` | The line spoke of the seed as still to come and named one of its two files. | `unpicked/2026-11-18_fresh-clone-test-builds-its-own-repository.md:35-37`; `journey/nemawashi/trail/2026-11-18_steady-the-timed-run-tests/seed.md:5-16` |
| `2026-11-18_travel-a-slab-to-its-new-lane` | modified | its relation line now says the harness entry was reshaped and still runs as written, at `e23ae73` | The line said "reshapes", of work now done; `main` takes each measurement as an input that defaults to the real one. | `unpicked/2026-11-18_travel-a-slab-to-its-new-lane.md:39-42`; `products/tracker18/tests/timed_run.py:1821-1841` |

## The docs cut

Owed: the NFDR's QC-40 states work no candidate carries, the `.behave/` Playwright pin's move by
2026-12-11 (`products/tracker18/docs/nfdr.md:304-310`, `products/tracker18/.behave/pyproject.toml:8`).
The cut reads the pool and adds only what is missing.

## Found while reading

| Defect | Where | What was done | Source |
|---|---|---|---|
| Stale relation line: the retired seed spoken of as still to come | `unpicked/2026-11-18_travel-a-slab-to-its-new-lane.md:39-40` | repaired at `e23ae73` | `journey/nemawashi/trail/2026-11-18_steady-the-timed-run-tests/seed.md:41-42` (both stations ticked) |
| Stale relation line: one of the retired seed's two files named | `unpicked/2026-11-18_fresh-clone-test-builds-its-own-repository.md:35-36` | repaired at `e23ae73` | `journey/nemawashi/trail/2026-11-18_steady-the-timed-run-tests/seed.md:5-16` |
| The Python packet's no-default rule and the composition-root default disagree about `main` | `core/doctrine/engineering/languages/python/conventions.md:141-142` | filed in docs/findings/ at `94247cc` | `tracker18 · tobiishi · 2026-11-18_measurement-seams`, `deferred_decisions.md` lines 7–12 |

The journey link check found no dead pointer before the run or after it.

## Held and refused

None. The product chain is not in flight: its state reads `"ended": "settled"`, every spine
document settled.
