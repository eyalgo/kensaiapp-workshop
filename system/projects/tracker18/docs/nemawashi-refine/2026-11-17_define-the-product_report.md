# 根回し Nemawashi refine — `2026-11-17_define-the-product`

*The Principal PM's answer to the seed retired to `journey/nemawashi/trail/2026-11-17_define-the-product`
at `31c120b`, and the pool re-read behind it, 2026-11-17. The slug came from the caller: "answering the
retired seed 2026-11-17_define-the-product". The run is the one the skill launcher started for
tracker18 (`system/logs/skill-nemawashi-refine@tracker18.run.json`, started 2026-11-17T14:15:55Z).*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | cut from the product's documents | Principal PM | `<CORE>/launchers/skill/launcher.sh seeds-from-product-docs tracker18` | — | § The docs cut |
| 2 | pick a seed | PM | `<CORE>/launchers/skill/launcher.sh seed-pick tracker18` | 1 | § Candidates (pool empty) |
| 3 | cut the route | PM | `<CORE>/launchers/skill/launcher.sh stations-from-seed tracker18` | 2 | row 2 |

The table ends at the route cut. The pool is empty, so which seed is picked, and whether its first
station is the chain's or the owner's, depends on what the docs cut writes. The owner reads the route
the cut leaves, then starts the walk or walks the station themselves.

**Run row 1 after the product-docs chain in flight has ended.** That chain is writing the FDR now, and
the ADR and the NFDR after it (§ Held and refused). The docs cut draws from those three documents, so a
cut run before they land would cut from the SDD alone and need a re-cut.

## Recommendations

The retired seed is a file, `trail/2026-11-17_define-the-product.md`. No `shukuba-refine` ever wrote
into it, so it carries no recommendation.

## Candidates

`unpicked/` holds only `.gitkeep`. There is no candidate to keep, modify or drop.

## The docs cut

Owed. The pool is empty, and the product's documents still hold work no seed carries. The SDD is
Settled (`products/tracker18/docs/SDD.md:3`) and sets the whole build, and no candidate exists to carry
any of it.

## Found while reading

| Defect | Where | What was done | Source |
|---|---|---|---|
| The retired seed says the foundation step (FDR, ADR, NFDR) "arrives as its own seed, one per product, seeded by the Principal PM when the definition above has settled". | `system/projects/tracker18/journey/nemawashi/trail/2026-11-17_define-the-product.md`, closing paragraph | Not cut. The product-docs chain in flight is already writing the three records (its spine runs through FDR, ADR and NFDR, and it is on the FDR now), so a foundation seed would repeat that work. Not a defect: the seed calls itself a recommendation. | `system/logs/chain-tracker18-state.json`: `spine` ends `FDR, ADR, NFDR`, `current_document: FDR`, `ended: null` |
| The setup seed's stations were never opened as Shukuba (tracker18's `shukuba/trail/` is empty). | `system/projects/tracker18/journey/shukuba/trail/` | Already filed; nothing new to file. | `docs/findings/2026-11-17_the-definition-chain-leaves-the-setup-seed-unwalked.md` |
| The product card ran before the foundation existed and ended the earlier walk. | `system/logs/chain-tracker18.log`, tail | Already filed (`18ae289`); nothing new to file. | `docs/findings/2026-11-17_the-card-runs-before-the-foundation-and-ends-the-walk.md` |
| Dead journey pointers | the whole instance | None found. | `check_journey_links.py --repo <instance root>`: "every pointer in the live seedbeds, docs/findings/ and product docs/ resolves." |

## Held and refused

Every document on the in-flight chain's spine is held: PRD, FINISH_LINE, SRS, UXD, DESIGN, CONTENT, SDD,
FDR, ADR and NFDR, and each one's companion. Walk `ce072763-92e8-44cd-8978-18c12899adfc` has `ended`
null and an FDR producer launch pending, and both of that launch's processes were alive when this run
checked. Nothing was raised on any of these documents. No product companion is live
(`products/tracker18/docs/` holds no `*_open_issues.md`), so no sweep is owed.

No move was refused.
