# 根回し Nemawashi refine — `2026-11-19_move-the-behave-browser-pin`

*The Principal PM's answer to the seed retired to
`journey/nemawashi/trail/2026-11-19_move-the-behave-browser-pin` at `3ccda8b`, and the pool re-read
behind it, 2026-11-19. The slug came from the caller: "answering the retired seed
2026-11-19_move-the-behave-browser-pin". The run is the `principal-pm` agent; its prompt said the
launch had already resolved the reasoning effort, medium.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | pick a seed | PM | `<CORE>/launchers/skill/launcher.sh seed-pick tracker18` | — | § Candidates (root empty, pool of seven) |
| 2 | cut the route | PM | `<CORE>/launchers/skill/launcher.sh stations-from-seed tracker18` | 1 | row 1 |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 2 | row 2 |

Row 3 can be written before the pick: no candidate's first station is one only the owner walks, and no
docs cut is owed that could add one. No sweep row: the product's `docs/` holds no live open-issues
companion, and this run wrote no companion item.

## Recommendations

The seed's one `shukuba-refine` run left one recommendations file, read: `2026-11-19_behave-browser-build-note`
— "Nothing to recommend." (`trail/2026-11-19_move-the-behave-browser-pin/2026-11-19_behave-browser-build-note_recommendations.md:8`).
It contributes no item. The second station, `owner-call`, was the owner's and landed no change unit, so
no refine ran after it.

## Candidates

| Candidate | Verdict | What changed | Why | Source |
|---|---|---|---|---|
| `2026-11-17_draw-the-board-as-slabs-on-the-stage` | kept | — | Still slice `first-board` toward bars 1 and 4; the walk touched only `.behave/`'s browser build, which this seed does not use. | `unpicked/2026-11-17_draw-the-board-as-slabs-on-the-stage.md:26-38`; `trail/2026-11-19_move-the-behave-browser-pin/seed.md:46-49` |
| `2026-11-17_put-the-design-system-on-every-page` | kept | — | Nothing the walk found touches the surface it builds. | `unpicked/2026-11-17_put-the-design-system-on-every-page.md:25-30` |
| `2026-11-17_run-the-suite-in-four-browsers-offline` | kept | — | Its Out line already leaves `.behave/` to the chain's QA step, and QC-40 still says the four browsers are the operator's installs, not a pin; RN-20 changes neither. | `unpicked/2026-11-17_run-the-suite-in-four-browsers-offline.md:47-49`; `products/tracker18/docs/nfdr.md:312-315` |
| `2026-11-18_add-long-motion-and-the-pause-control` | kept | — | Untouched by the walk. | `unpicked/2026-11-18_add-long-motion-and-the-pause-control.md:26-31` |
| `2026-11-18_add-night-and-day-themes` | kept | — | Untouched by the walk. | `unpicked/2026-11-18_add-night-and-day-themes.md:26-30` |
| `2026-11-18_fresh-clone-test-builds-its-own-repository` | kept | — | Still grounded in NFDR § 9, which version 11 did not move; the walk worked in no test file. | `unpicked/2026-11-18_fresh-clone-test-builds-its-own-repository.md:20-25`; `products/tracker18/docs/nfdr.md:5` (version 11 changes QC-40's trace and adds RN-20 only) |
| `2026-11-18_travel-a-slab-to-its-new-lane` | kept | — | Untouched by the walk. | `unpicked/2026-11-18_travel-a-slab-to-its-new-lane.md:27-32` |

## The docs cut

Not owed. The owner's exception (RN-20) settles QC-40's browser-build obligation until the pin moves or
2027-01-15. The move waits on a Playwright release that does not exist yet, and QC-40's review at
`development-design` watches for it, so there is no work to cut now (`products/tracker18/docs/nfdr.md:937-960`,
`:321-323`). The SDD slices `narrow-and-sort`, `summary-towers`, `comments-and-name` and
`delete-and-rename` are still uncut, but each rests on slice `first-board`, which the pool's
first-board seeds have not built yet. A seed cut from one now would need inputs that do not exist
when it starts. The last two docs cuts left them for that reason (`b327bd9`, `5988945`), and no
product document has moved since except the NFDR's QC-40 trace and RN-20 (`954f4bf`).

## Found while reading

None. The journey link check found no dead pointer before the run (`check_journey_links.py` →
"every pointer in the live seedbeds, docs/findings/ and product docs/ resolves").

## Held and refused

None. The product chain is not in flight: `system/logs/chain-tracker18-state.json` reads
`"ended": "settled"`, with no `pending`.
