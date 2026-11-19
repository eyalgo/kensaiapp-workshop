# 根回し Nemawashi refine — `2026-11-18_fresh-clone-test-builds-its-own-repository`

*The Principal PM's answer to the seed retired to
`journey/nemawashi/trail/2026-11-18_fresh-clone-test-builds-its-own-repository` at `b994fb3`, and the
pool re-read behind it, 2026-11-19. The slug came from the caller: "answering the retired seed
2026-11-18_fresh-clone-test-builds-its-own-repository". The run is the `principal-pm` agent; its prompt
said the launch had already resolved the reasoning effort, medium.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | cut from the product's documents | Principal PM | `<CORE>/launchers/skill/launcher.sh seeds-from-product-docs tracker18` | — | `2026-11-19_drop-the-data-read #2` |
| 2 | pick a seed | PM | `<CORE>/launchers/skill/launcher.sh seed-pick tracker18` | 1 | § Candidates (root empty, pool of six) |
| 3 | cut the route | PM | `<CORE>/launchers/skill/launcher.sh stations-from-seed tracker18` | 2 | row 2 |
| 4 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 3 | row 3 |

Row 4 can be written before the pick: no candidate's first station is one only the owner walks, and the
work the docs cut is owed for is a change to a test helper, which the chain walks. No sweep row: the
product's `docs/` holds no live open-issues companion, and this run wrote no companion item.

## Recommendations

The seed's first `shukuba-refine` run left one recommendations file, read:
`2026-11-19_build-the-repository` — "Nothing to recommend."
(`trail/2026-11-18_fresh-clone-test-builds-its-own-repository/2026-11-19_build-the-repository_recommendations.md:8`).
It contributes no item. The second run's file carries two:

| Recommendation | Answer | What was done | Why | Source |
|---|---|---|---|---|
| `2026-11-19_drop-the-data-read #1` — retire the seed once its last station closes | ignored | none | The retire it asks for has already happened: the seed is in `trail/` at `b994fb3`, with both stations ticked. | `…/2026-11-19_drop-the-data-read_recommendations.md:8-13`; `trail/…/seed.md:29-30`; `git log -1 --grep='^retire: nemawashi/'` → `b994fb3 retire: nemawashi/2026-11-18_fresh-clone-test-builds-its-own-repository → trail/` |
| `2026-11-19_drop-the-data-read #2` — cut a seed for the Behave README scenarios' copy | docs cut | none here; named as Next moves row 1 | NFDR version 13 already states the work. The copy is to be built from the files on disk, every file of the repository at its own path, and the bullet says the scenario still clones the commit and that changing `readme_copy.py` is the delivery tier's. No document is owed a change, and no candidate carries the work. | `products/tracker18/docs/nfdr.md:560-585` (Settled, version 13, `nfdr.md:3-5`); `products/tracker18/.behave/features/readme_copy.py:158-165` (`rev-parse --show-toplevel`, `rev-parse HEAD`, then `git clone`); `grep -rln "readme_copy\|Behave README\|README scenario\|clone_repository"` over `unpicked/` prints nothing (exit 1) |

## Candidates

| Candidate | Verdict | What changed | Why | Source |
|---|---|---|---|---|
| `2026-11-17_draw-the-board-as-slabs-on-the-stage` | kept | — | Still slice `first-board` toward bars 1 and 4; the walk changed only the fresh-clone test and NFDR § 9's bullet on it. | `unpicked/2026-11-17_draw-the-board-as-slabs-on-the-stage.md:13-14`, `:26-32` |
| `2026-11-17_put-the-design-system-on-every-page` | kept | — | Its "today" claim still holds: `web/surface/` holds only `.gitkeep`. | `unpicked/2026-11-17_put-the-design-system-on-every-page.md:5-6`; `ls -A products/tracker18/web/surface` → `.gitkeep` |
| `2026-11-17_run-the-suite-in-four-browsers-offline` | kept | — | `tests/e2e/` still holds only `.gitkeep`, and the card's Test command still lacks the e2e run its harness station puts back. Its Out line leaves Behave scenarios to the chain's QA step; the docs cut decides where the `readme_copy.py` work goes, so this seed is not widened to take it. | `unpicked/2026-11-17_run-the-suite-in-four-browsers-offline.md:32`, `:47-49`; `ls -A products/tracker18/tests/e2e` → `.gitkeep`; `system/projects/tracker18/project.md` **Test command:** |
| `2026-11-18_add-long-motion-and-the-pause-control` | kept | — | Its claims still hold: no `data-motion` in `web/`, no `domain/display.py`. | `unpicked/2026-11-18_add-long-motion-and-the-pause-control.md:5-6`; `grep -rln "data-motion" products/tracker18/web` exit 1; `ls products/tracker18/domain/display.py` → no such file |
| `2026-11-18_add-night-and-day-themes` | kept | — | No `data-theme` in `web/` yet; untouched by the walk. | `unpicked/2026-11-18_add-night-and-day-themes.md:5`; `grep -rln "data-theme" products/tracker18/web` exit 1 |
| `2026-11-18_travel-a-slab-to-its-new-lane` | kept | — | No `view-transition` in `web/` yet, and `domain/workflow.py` is still there as its divergence says; untouched by the walk. | `unpicked/2026-11-18_travel-a-slab-to-its-new-lane.md:7`, `:24-25`; `grep -rln "view-transition" products/tracker18/web` exit 1; `ls products/tracker18/domain/workflow.py` |

## The docs cut

Owed. NFDR § 9 states work no candidate carries: the Behave README scenarios' copy still clones the
commit, and the document says it is to be built from the files on disk (`products/tracker18/docs/nfdr.md:560-585`).
The work's inputs exist now, since `readme_copy.py` and the fresh-clone test's own copy, built from the
same listing, are both on disk. The cut reads the pool and adds only what is missing. The SDD slices
`narrow-and-sort`, `summary-towers`, `comments-and-name` and `delete-and-rename` are still uncut, and the
last refine left them uncut for the reason that still holds: each rests on `first-board`, which is not
built (`system/projects/tracker18/docs/nemawashi-refine/2026-11-19_move-the-behave-browser-pin_report.md`
§ The docs cut).

## Found while reading

None. The journey link check found no dead pointer before the run (`check_journey_links.py` →
"every pointer in the live seedbeds, docs/findings/ and product docs/ resolves", exit 0). Every pointer
at a journey artifact in the six candidates is already in the triple form.

## Held and refused

None. The product chain is not in flight: `system/logs/chain-tracker18-state.json` reads
`"ended": "settled"`. The walk chain's state reads `"ended": "sealed"` for `2026-11-19_drop-the-data-read`.
