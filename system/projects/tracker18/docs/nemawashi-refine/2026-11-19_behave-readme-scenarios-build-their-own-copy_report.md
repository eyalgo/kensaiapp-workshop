# 根回し Nemawashi refine — `2026-11-19_behave-readme-scenarios-build-their-own-copy`

*The Principal PM's answer to the seed retired to
`journey/nemawashi/trail/2026-11-19_behave-readme-scenarios-build-their-own-copy` at `332e77af`, and
the pool re-read behind it, 2026-11-19. The slug came from the caller: "answering the retired seed
2026-11-19_behave-readme-scenarios-build-their-own-copy". The run is the `principal-pm` agent. Its
prompt said the launch had already resolved the reasoning effort as medium.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | pick a seed | PM | `<CORE>/launchers/skill/launcher.sh seed-pick tracker18` | — | § Candidates (root empty, pool of six) |
| 2 | cut the route | PM | `<CORE>/launchers/skill/launcher.sh stations-from-seed tracker18` | 1 | row 1 |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 2 | row 2 |

Row 3 can be written before the pick, because no candidate's first station is one only the owner
walks. There is no sweep row: the product's `docs/` holds no live open-issues companion (`find
products/tracker18/docs -name "*_open_issues*"` prints nothing), and this run wrote no companion item.

Outside this table, and not a move this run can name: the project card's `Test command:` still runs
pytest alone. NFDR version 14 says `product-card` writes the three QC-62 commands onto it, and until
then nothing runs them. The owner can start it with `<CORE>/launchers/product-card/launcher.sh
tracker18`. § Found while reading has the finding.

## Recommendations

| Recommendation | Answer | What was done | Why | Source |
|---|---|---|---|---|
| `2026-11-19_build-the-copy-from-disk #1`: retire this seed once its station closes | ignored | none | The retire it asks for has already landed: the Scrum Master closed the station (d96b8ba2) and filed the seed in `trail/` (332e77af). | `trail/2026-11-19_behave-readme-scenarios-build-their-own-copy/2026-11-19_build-the-copy-from-disk_recommendations.md:10-15`; `git log --oneline -2` → 332e77af, d96b8ba2 |

The station's report also raised companion item 3.2 on the architecture companion (a0290173). The
owner's sweep has folded it: NFDR version 14 drops the sentence that said the scenarios still clone
the commit (e0a2cd92). Nothing on it is left for this seat.

## Candidates

| Candidate | Verdict | What changed | Why | Source |
|---|---|---|---|---|
| `2026-11-17_put-the-design-system-on-every-page` | kept | — | Still the first step of bar 4, Shows the design. The walk changed only `.behave/features/readme_copy.py`, which the seed does not touch. | the seed's § Source; merge f02e3d0e touched `.behave/` only |
| `2026-11-17_draw-the-board-as-slabs-on-the-stage` | kept | — | Still slice `first-board`'s board, and nothing the walk found bears on it. | the seed's § Source |
| `2026-11-17_run-the-suite-in-four-browsers-offline` | kept | — | Its Out line leaves `.behave/` to the chain's QA step under NFDR § 9, which is still true. Its card bar appends the e2e run, and a later `product-card` run that adds the QC-62 commands (§ Found while reading) does not change what that bar asks for. | the seed's § Out and `four-browser-harness` line; `products/tracker18/docs/nfdr.md:622-630` |
| `2026-11-18_add-long-motion-and-the-pause-control` | kept | — | Still slice `long-motion-and-pause`, and nothing the walk found bears on it. | the seed's § Source |
| `2026-11-18_add-night-and-day-themes` | kept | — | Still slice `two-themes`, and nothing the walk found bears on it. | the seed's § Source |
| `2026-11-18_travel-a-slab-to-its-new-lane` | kept | — | Still slice `slab-travel`, and nothing the walk found bears on it. | the seed's § Source |

None of the six names `readme_copy`, `rev-parse` or the NFDR § 9 clone sentence (`grep -rln
"readme_copy\|rev-parse\|still clones" system/projects/tracker18/journey/nemawashi/unpicked` prints
nothing), so the walk leaves none of them false.

## The docs cut

No docs cut is owed. Since the last cut, the product documents changed only in NFDR versions 12 to 14.
The work they state is either done by walked seeds (the fresh-clone test and the Behave README copy,
both now in `trail/`) or is the card's `Test command:`. That line is `product-card`'s to write, not a
seed's (`products/tracker18/docs/nfdr.md:628-630`). The four SDD slices still uncut
(`narrow-and-sort`, `summary-towers`, `comments-and-name`, `delete-and-rename`) all rest on slice
`first-board`, which the pool's first-board seeds have not built yet. A seed cut from one now would
need inputs that do not exist yet. The last refine left them for the same reason
(`system/projects/tracker18/docs/nemawashi-refine/2026-11-19_move-the-behave-browser-pin_report.md`
§ The docs cut).

## Found while reading

| Defect | Where | What was done | Source |
|---|---|---|---|
| The card's `Test command:` does not yet run the three QC-62 commands that NFDR version 14 gates there, and nothing schedules the `product-card` run that writes them. The refine's closed list of next moves has no row for that run. | `system/projects/tracker18/project.md:10`; `products/tracker18/docs/nfdr.md:626-630` | filed in docs/findings/ at bb38744b | `git log --oneline -1 -- system/projects/tracker18/project.md` → 3ccd947d, before e0a2cd92 |

Before the run, the journey-link check found no dead pointer: "every pointer in the live seedbeds,
docs/findings/ and product docs/ resolves." This run dropped nothing, so no re-check was needed.

## Held and refused

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, so no chain is in flight and no
document is held.
