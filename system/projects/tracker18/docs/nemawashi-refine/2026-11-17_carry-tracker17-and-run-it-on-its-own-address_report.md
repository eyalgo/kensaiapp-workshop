# 根回し Nemawashi refine — `2026-11-17_carry-tracker17-and-run-it-on-its-own-address`

*The Principal PM's answer to the seed retired to
`journey/nemawashi/trail/2026-11-17_carry-tracker17-and-run-it-on-its-own-address` at `4e3cc84`, and
the pool re-read behind it, 2026-11-18. The slug came from the caller: "answering the retired seed
2026-11-17_carry-tracker17-and-run-it-on-its-own-address". The run is a `principal-pm` session
invoking the skill, not a launch through the skill launcher.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | cut from the product's documents | Principal PM | `<CORE>/launchers/skill/launcher.sh seeds-from-product-docs tracker18` | — | `2026-11-18_carry-tracker17-code #1`, `2026-11-18_write-setup-instructions #1`; § The docs cut |
| 2 | pick a seed | PM | `<CORE>/launchers/skill/launcher.sh seed-pick tracker18` | 1 | § Candidates (root empty, pool of four) |
| 3 | cut the route | PM | `<CORE>/launchers/skill/launcher.sh stations-from-seed tracker18` | 2 | row 2 |

The table ends at the route cut. The docs cut adds seeds this run cannot see yet, so whether the
picked seed's first station is the chain's or the owner's is not known here. The owner reads the
route the cut leaves, then starts the walk or walks the station.

**Row 1 will likely stop until the NFDR settles.** `products/tracker18/docs/architecture_open_issues.md`
is still live: item 2.1 (may the fresh-clone test keep using the system's `git`, `/bin/sh` and command
folders) waits on the owner's "confirm" or "override". The docs cut does not cut against a document
with a standing companion. So answer item 2.1, let `product-architecture` fold it, then run row 1.
No sweep row is written: the companion still has an unanswered item, and this run wrote none.

## Recommendations

| Recommendation | Answer | What was done | Why | Source |
|---|---|---|---|---|
| `2026-11-18_carry-tracker17-code #1`: cut seeds for SDD slices `long-motion-and-pause` and `two-themes` (the other five weighed with them) | docs cut | Named as row 1 | The SDD already states both slices, and the five after `first-board` too. No candidate carries any of them, so no document is owed a change. | `products/tracker18/docs/SDD.md:L902-L904` (S-3, `long-motion-and-pause`), `:L961-L963` (S-4, `two-themes`), `:L841`, `:L1012`, `:L1054`, `:L1090`, `:L1116` (S-2, S-5 to S-8); `ls journey/nemawashi/unpicked/` |
| `2026-11-18_carry-tracker17-code #2`: cut a seed for the timed-run harness's measurement seams and its timing tests under load | cut from an idea | Brief written and cut by `seeds-from-idea` at `f3a42bc`: `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`, which carries every ask line | It is a change to the tests and the harness, not something a product document should state, and no candidate carried it. | the recommendations file L25-L38; `system/projects/tracker18/docs/seeds-from-idea/2026-11-18_steady-the-timed-run-tests_report.md` § The ask, line by line |
| `2026-11-18_write-setup-instructions #1`: cut seeds for `two-themes` and `long-motion-and-pause`, each carrying its README lines | docs cut | Follows `2026-11-18_carry-tracker17-code #1`: row 1 | Same ask. The README's theme and pause lines are stated by FDR R-137, SRS FR-44 and UXD UX-S1, so a seed cut from each slice carries them. | the recommendations file L8-L22; the unit's `deferred_decisions.md` entry 2 |
| `2026-11-18_write-setup-instructions #2`: retire this seed once its last station closes | ignored | none | Already done: the Scrum Master retired it at `4e3cc84`, which this run answers. | `git log -1 --format=%s 4e3cc84`: "retire: nemawashi/2026-11-17_carry-tracker17-and-run-it-on-its-own-address → trail/" |

## Candidates

| Candidate | Verdict | What changed | Why | Source |
|---|---|---|---|---|
| `2026-11-17_draw-the-board-as-slabs-on-the-stage` | modified | `## Source` now names tracker18's own `products/tracker18/web/pages.py` as the markup to restyle, not tracker17's, at `3e5d2cd` | The carry landed tracker18's own copy, and ADR-0007 has tracker18 import nothing from tracker17. Everything else still holds. | `ls products/tracker18/web/pages.py`; the retired seed's `carry-the-code` line |
| `2026-11-17_put-the-design-system-on-every-page` | kept | — | Its claims still hold: `web/surface/` holds only `.gitkeep`, and the carried pages use tracker17's `style.css`. Serves `design-to-the-edge`, moves bar 4. | `ls -a products/tracker18/web/surface` |
| `2026-11-17_run-the-suite-in-four-browsers-offline` | kept | — | `tests/e2e/` holds only `.gitkeep`, and its `setup-text` station already took the README lines the setup unit handed on (the PM's refine). Its `test_start.py` clause matches the test on disk. | `ls -a products/tracker18/tests/e2e`; `products/tracker18/tests/integration/test_start.py:L690-L693` |
| `2026-11-18_steady-the-timed-run-tests` | kept | — (cut in this run at `f3a42bc`) | New from recommendation `2026-11-18_carry-tracker17-code #2`. | the cut's report |

## The docs cut

Owed: the SDD's slices `slab-travel`, `long-motion-and-pause`, `two-themes`, `narrow-and-sort`,
`summary-towers`, `comments-and-name` and `delete-and-rename` (`products/tracker18/docs/SDD.md` L841 to
L1118) carry no candidate, and the pool's four seeds cover only `first-board`'s shares and the timed
run.

## Found while reading

| Defect | Where | What was done | Source |
|---|---|---|---|
| The board seed named tracker17's `web/pages.py` as the markup to restyle, once tracker18 had its own | `system/projects/tracker18/journey/nemawashi/unpicked/2026-11-17_draw-the-board-as-slabs-on-the-stage.md:L22` | repaired at `3e5d2cd` | ADR-0007; `ls products/tracker18/web/pages.py` |
| Dead journey pointers | the live seedbeds, `docs/findings/` and product `docs/` | none found, before and after the moves | `check_journey_links.py`: "every pointer in the live seedbeds, docs/findings/ and product docs/ resolves." |

## Held and refused

No chain is in flight: `system/logs/chain-tracker18-state.json` has `ended: could_not_be_settled` and
`pending: null`, so nothing was held. No skill refused a move. The NFDR's companion is live with
item 2.1 open for the owner, which is why row 1 above may stop.
