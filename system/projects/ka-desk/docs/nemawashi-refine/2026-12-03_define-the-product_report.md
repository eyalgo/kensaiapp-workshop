# 根回し Nemawashi refine — `2026-12-03_define-the-product`

*The Principal PM agent's answer to `ka-desk · nemawashi · 2026-12-03_define-the-product`, retired at `8f8fbd285cda98a9f2688fbd154309e69ce2ad99`, and the pool re-read behind it, 2026-12-08. The slug came from the caller: “invoke the nemawashi-refine skill for the ka-desk project, answering the retired seed 2026-12-03_define-the-product.”*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | Architecture companion § 3.1, raised in this run; the project card's Definition is full. |
| 2 | cut from the product's documents | Principal PM | `<CORE>/launchers/skill/launcher.sh seeds-from-product-docs ka-desk` | 1 | SDD § 6: the complete first workflow and five later expansions need candidates; preserve the updated installation candidate. |
| 3 | pick a seed | PM | `<CORE>/launchers/skill/launcher.sh seed-pick ka-desk` | 2 | Empty seedbed root; pick from the complete pool after the cut. |
| 4 | cut the route | PM | `<CORE>/launchers/skill/launcher.sh stations-from-seed ka-desk` | 3 | The seed the PM picks. |
| 5 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1, 4 | The route left by row 4, using the swept constraints. |

The companion sweep is owed because this run raised an item; its answer slot remains open for the next round (`products/ka-desk/docs/architecture_open_issues.md:L22-L34`). The owner accepted `pick-and-see` first and installation with CI second; the other five expansions are not technically dependent on installation (`products/ka-desk/docs/SDD.md:L399-L408`).

**Before starting this table through the queue:** run `<CORE>/launchers/product-card/launcher.sh ka-desk` to derive the card and place the skeleton. The `build-idea` dry run exited 1 before reading the table because the card's Behave value remains `behave | none — <reason>`, despite the NFDR's decided `behave` value (`system/projects/ka-desk/project.md:L11-L14`; `products/ka-desk/docs/nfdr.md:L517-L522`; `<CORE>/launchers/product-card/launcher.sh:L28-L37,100-L100`). This prerequisite has no kind in the refine table's closed set, so it is stated here, outside the command cells, and filed as a machinery finding at `4ca33f09b78ca6f475167f3b1436191881dd19af`. It was not run here.

The cut must preserve the real-server entry gates and distinguish fixtures from external readiness; this report authorizes no server change (`products/ka-desk/docs/SDD.md:L318-L325,495-L495,517-L521`). Card derivation before skeleton use is an existing prerequisite the cut must account for, rather than a new product choice (`products/ka-desk/docs/SDD.md:L118-L126,507-L507`; `system/projects/ka-desk/project.md:L10-L14`). Native installation and visual acceptance remain the owner's checks in the resulting routes (`products/ka-desk/docs/SDD.md:L335-L339`; `products/ka-desk/docs/PRD.md:L191-L196`). None of these next moves was run here.

## Recommendations

**0 recommendations.** The retired seed is a single file, with its definition checklist complete and no recommendation folder; no change-unit recommendations accompanied it (`ka-desk · nemawashi · 2026-12-03_define-the-product`, lines 36–105; retire commit `8f8fbd285cda98a9f2688fbd154309e69ce2ad99`; file inventory confirmed `retired_seed_is_file: true` and `recommendation_files: []`).

## Candidates

All five candidates were assessed against the PRD-bound finish line and the two Ways, retaining their `show-it-real` purpose while applying the accepted workflow boundaries (`system/projects/ka-desk/finish_line.md:L12-L21`; `system/michi.md:L11-L25`; `products/ka-desk/docs/SDD.md:L312-L318`).

| Candidate | Verdict | What changed | Why | Source |
|---|---|---|---|---|
| `ka-desk · nemawashi · 2026-11-25_add-the-first-instance-and-keep-the-list` | dropped | `nemawashi-drop` moved it unchanged from the candidate pool at `0c262dbd86db0703de699e9b8a2739fb3d0aad63`. | Its stopping point is a list before any project opens; first-instance setup now belongs inside the complete pick/observe workflow, with multiple-instance management in S-7. | Candidate lines 5, 17–27; `products/ka-desk/docs/SDD.md:L320-L329,386-L395`; owner's accepted boundaries in `products/ka-desk/docs/trail/sdd/cycle-3.md:L17-L25`. |
| `ka-desk · nemawashi · 2026-11-25_find-a-core-the-owner-names` | dropped | `nemawashi-drop` moved it unchanged at `7075ad31d8d66874608f20b415ef891da66f09aa`. | Core discovery, choice and missing-core recovery are necessary handling inside S-1; a separate later delivery would duplicate that workflow. | Candidate lines 5, 15–20; `products/ka-desk/docs/SDD.md:L324-L328`. |
| `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` | modified | Updated at `8002428b0bab9e2d8c878f79d08939dbcfa5f565`: CI checks and revision-linked installer, useful installed pick/observe workflow, S-1 prerequisite, native owner verification and the S-2 fence; no item ticked. | Installation remains an independently useful delivery, but a skeleton-only prerequisite and the former first-use-first source no longer describe the owner's second workflow. | `products/ka-desk/docs/SDD.md:L331-L340,399-L409`; `products/ka-desk/docs/trail/sdd/cycle-3.md:L25-L25`; modified candidate lines 5–25. |
| `ka-desk · nemawashi · 2026-11-25_say-what-is-missing-before-anything-else` | dropped | `nemawashi-drop` moved it unchanged at `1c8d85d728c29e1ad4ca597983b4c62b9905b72d`. | Missing-tools handling belongs inside S-1; its separate missing-core-pointer gap has also been resolved in the behavioral contract. | Candidate lines 15–25; `products/ka-desk/docs/SDD.md:L324-L328`; `products/ka-desk/docs/fdr.md:L102-L116,273-L273`. |
| `ka-desk · nemawashi · 2026-11-25_set-an-unreadable-settings-file-aside` | dropped | `nemawashi-drop` moved it unchanged at `0cbb0c4cb001861797ddbb101496ff83c5dca08b`. | Settings integrity and damaged-setting recovery are part of the complete first workflow, including failed preservation and whole-setting validation; they are not deferred to a separate seed. | Candidate lines 5, 15–20; `products/ka-desk/docs/SDD.md:L324-L328`; `products/ka-desk/docs/fdr.md:L85-L89`; `products/ka-desk/docs/nfdr.md:L306-L323`. |

**Pool left:** one candidate, the modified installer; no active seed or open station. Each drop was a pure rename, with no picked-context line to remove because its origin was the candidate pool (the four drop commits above; `read_journey(ka-desk)` returned `seed_picked: false`, `open_stations: []`; the post-move inventory contained only the installation seed and `.gitkeep` in `unpicked/`).

## The docs cut

**Owed after the companion sweep.** The pool carries installation, while SDD S-1 and S-3–S-7 describe complete work no surviving candidate carries; the cut must draw those workflows from the settled documents without duplicating S-2 (`products/ka-desk/docs/SDD.md:L320-L395`; candidate verdicts and commits above). The CI enforcement correction reaches that cut through architecture companion § 3.1 and row 1 (`products/ka-desk/docs/architecture_open_issues.md:L22-L34`).

## Found while reading

| Defect | Where | What was done | Source |
|---|---|---|---|
| Operational environment still derived from no CI despite the accepted CI workflow. | `products/ka-desk/docs/nfdr.md:L409-L412,589-L594` | Opened architecture companion § 3.1 at `f9ad57667182be6012ff0b4419a352229d14ba11`; product records left for their producing round. | `products/ka-desk/docs/SDD.md:L335-L340,513-L513`; companion § 3.1. |
| Installer candidate's skeleton-only prerequisite and old first-delivery direction conflict with the accepted cut. | `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`, original lines 5, 11, 21, 25 | Repaired with the candidate update at `8002428b0bab9e2d8c878f79d08939dbcfa5f565`. | `products/ka-desk/docs/SDD.md:L331-L340,399-L409`; `products/ka-desk/docs/trail/sdd/cycle-3.md:L25-L25`. |
| Separate core-choice candidate hardcodes the former core marker. | `ka-desk · nemawashi · 2026-11-25_find-a-core-the-owner-names`, line 5 | Candidate dropped at `7075ad31d8d66874608f20b415ef891da66f09aa`; the document cut of S-1 must use current QC-21/QC-39, not that historical marker. | `products/ka-desk/docs/nfdr.md:L214-L225,418-L434`; `products/ka-desk/docs/SDD.md:L324-L325`. |
| Missing-tools candidate says no document defines the core-help state. | `ka-desk · nemawashi · 2026-11-25_say-what-is-missing-before-anything-else`, line 25 | Candidate dropped at `1c8d85d728c29e1ad4ca597983b4c62b9905b72d`; the current behavior remains in the documents for S-1's cut. | `products/ka-desk/docs/fdr.md:L102-L116,273-L273`; `products/ka-desk/docs/SDD.md:L324-L328`. |
| The queue refuses the undecided card before it can enter the companion sweep, and the closed next-move set cannot carry card derivation. | `<CORE>/tools/pin_run.sh:L390-L410,453-L460`; refine prompt § Name what comes next | Filed `docs/findings/2026-12-08_refine-queue-stops-before-the-card-derivation-it-cannot-name.md` at `4ca33f09b78ca6f475167f3b1436191881dd19af`; named the existing recovery command above. | `preview_launcher(build-idea, ka-desk)` exited 1, reporting the unresolved Behave call; `system/projects/ka-desk/project.md:L11-L14`; `products/ka-desk/docs/nfdr.md:L517-L522`; `<CORE>/launchers/product-card/launcher.sh:L28-L37,100-L100`. |

The initial journey-link check and every post-drop check exited 0 with “journey links: every pointer in the live seedbeds, docs/findings/ and product docs/ resolves.” The final Step 4 check returned the same output; no pointer repair or machinery finding was owed by those checks (`<CORE>/tools/locked_python.sh <CORE>/tools/check_journey_links.py --repo <the instance>`).

## Held and refused

**No held document or refused drop/commit.** The definition chain has `ended: "settled"` and `pending: null`, so it holds no spine document; the journey server likewise returned the product-docs walk as ended and the other three walks as `no-state-file` (`read_walk_states(ka-desk)`). All six seedbed/companion action commits landed, as named above.

**Queue preview refused; no queue started.** `preview_launcher(build-idea, ka-desk)` exited 1 with: “build-idea: project ka-desk has not made its Behave call, so the launch stopped and wrote nothing into the product.” It named the card's placeholder and the `product-card` recovery. This was an executed dry-run refusal, not a permission denial; it was not retried. The journey server read the committed report and returned all five next-move rows (`read_walk_states(ka-desk)`). The blocker is recorded in the machinery finding, and the prerequisite is above the report's detailed decisions.
