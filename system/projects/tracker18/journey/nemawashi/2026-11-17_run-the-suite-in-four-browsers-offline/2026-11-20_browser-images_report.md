# 宿場 Shukuba refine — `2026-11-20_browser-images`

*Unit `2026-11-20_browser-images`, halted Tobiishi, reviewed 2026-11-21. Key named by the caller.
Station `browser-images` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | — | Considered row 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-20_browser-images`, `flow_findings/development-specs.md` (branch `2026-11-20_browser-images__audit-development-specs`) | 0 blocking, 4 change-local (rows read not run, prescribed downstream shape, edge rows, CP-492 wording), 0 skill-general; none names work left without an owner |
| flow findings | same unit, `flow_findings/development-design.md` (its audit branch) | 0 blocking, 4 change-local; the one naming a gap, no check holding the base image's digest, is Considered row 3 |
| flow findings | same unit, `flow_findings/development-plan.md` (its audit branch) | 0 blocking, 5 change-local (a missing task edge, gate placement, three coverage gaps), all about this plan |
| flow findings | same unit, `flow_findings/development-content.md` (its audit branch) | 0 blocking, 3 change-local on the words of this change's own strings |
| flow findings | same unit, `flow_findings/development-implementation.md` (its audit branch) | 0 blocking, 4 change-local on the closing commit's evidence, already repaired or recorded by the integrity pass |
| code-integrity report | same unit, `code-integrity-report.md` (branch `2026-11-20_browser-images`) | `Integrity: pass`; fixed three bugs in the layer-6 checks and one test that could not fail; surfaced one note for the Architect, apt's other spellings of `trusted`, which is Considered row 4 |
| security report | same unit, `security-report.md` (branch) | `Security: clean`; § Left for the PM: none |
| developer's closing commit | `4633a4bc` | divergences: seven forbidden substrings compared case-insensitively (stricter than the plan, kept by integrity); the closing run red three times on timing tests under load, green once the load fell |
| deferred decisions | same unit, `deferred_decisions.md` (branch) | three entries, each `Owner: none — for shukuba-refine`: the README section is carried by `setup-text`; the harness's start from the images by `browser-harness`; what the harness must match in the images (the `# tracker18-image:` name, `DOCKER_HOST` read as the build command reads it) was carried by no line, and now is (Moves row 1) |
| the closing commit's `Deferred:` lines | `4633a4bc` | absent: `git log -1 --format=%B 4633a4bc \| grep -c '^Deferred:'` → `0` |
| corrections owed | same unit, `tl_instruction.md` § Corrections owed while there (branch) | two *Owed outside this change's reach* lines, NFDR QC-1 and SDD § 3 not naming `images/`; not raised yet (Considered row 2) |
| work handed on | same unit, `change_spec.md` § Out of Scope (branch) | README text → `setup-text`; the harness, the card's end-to-end line and `pytest tests/e2e/` at a gate → `browser-harness`; the carried tests → `carried-e2e-through-browsers`; the rest only fences |
| halt report | the unit's worktree, `halt_report.md` (untracked, not on the branch) | `deliver-precondition-failed`: the seal's run of the card's test command exited 1, 4 failed, 3569 passed, 2 skipped in 2472.92s, all four in `tests/integration/test_timed_run.py`; nothing joined, sealed or merged |

## Upstream

`git log --since=2026-11-20T00:00 --name-status -- products/tracker18/docs` lists, after the last refine:
SDD v5 and v6 Settled (`3ccfee1a`, `465957df`), FDR v4 and v5 Settled (`1cd44663`, `3c1ad201`), and the
owner's ruling of 2026-11-21 that the timed run leaves the suite (`c2973e87`), folded into NFDR v19
(`fa5f863d`) and v20, Settled (`d5017dd6`). QC-48 now says the measurement runs once, at
`development-implementation`, and in no gate the card runs, with a layer-6 walk "written with the change
that takes the measurement out of `tests/integration/test_timed_run.py`"
(`products/tracker18/docs/nfdr.md:473-499`). QC-80 keeps the 1,000-slab timing out of the card's
end-to-end run, left out in the change that writes it (`products/tracker18/docs/nfdr.md:501-515`). RN-28
says raising the fresh-clone test's 4-second stand-in deadline "is owed now"
(`products/tracker18/docs/nfdr.md:1436-1444`). `docs/findings/2026-11-21_a-real-clock-test-in-the-gate-suite-halts-seals-under-machine-load.md`
records the machinery side, which is not the route's.

Live companions: none (`find products/tracker18/docs -name '*_open_issues.md'` → nothing). The
product-docs chain is not in flight: `system/logs/chain-tracker18-state.json` → `ended: settled`,
`pending: null`.

## Held

None. The only open unit is the one under review, which holds neither its station nor its seed
(`ls journey/tobiishi` → `2026-11-20_browser-images`, `drop`, `trail`). No product-docs chain is in flight.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 46) | Work the unit surfaced that nothing carries (shape 4), whose source moved under the route (shape 3): the NFDR at v20 takes the timed run out of the card's gates and owes the fresh-clone deadline's raise now, and no seed or station carried either, so the station `timed-run-out-of-the-suite` is added after `browser-images`, before `browser-harness`, whose seal runs the same suite | the halt report's four failing tests; `products/tracker18/tests/integration/test_timed_run.py:90`, `:221`, `:502`, `:803` (`harness.main(tmp_path)`, no timer); `products/tracker18/tests/integration/test_fresh_clone.py:456` (`STAND_IN_DEADLINE_SECONDS = 4`); `products/tracker18/docs/nfdr.md:473-499`, `:1436-1444`; `grep -rln "test_timed_run\|STAND_IN_DEADLINE" system/projects/tracker18/journey` outside `trail/` and `drop/` → no station carrying it | `51ed18b7` |
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 47) | An owned deferral that became unowned (shape 1): the unit's deferred decisions hand `browser-harness` the images' names and the build command's reading of `DOCKER_HOST`, an empty value included, and its line named neither, so it now does | the branch's `images/build.sh:41`, `:51-56`; `images/chrome/Dockerfile:1`, `images/firefox/Dockerfile:1` (`# tracker18-image:`); `deferred_decisions.md` § *What the harness must match in the images and the build command* | `51ed18b7` |
| modify a seed | `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage` (line 33) | Its source moved (shape 3): `speed-bar` read both speed bars as suite checks, and QC-48 and QC-80 now run them by hand at implementation and keep the 1,000-slab test out of the card's end-to-end run, left out in the change that writes it | `products/tracker18/docs/nfdr.md:473-515` | `51ed18b7` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · tobiishi · 2026-11-20_browser-images` | Not dropped: its subject still holds and its work is whole. It halted on load, not on its code, which needs only a re-run of the seal, ideally on a quiet machine; the walk re-enters at the first step whose evidence is missing, the seal. Integrity ran the card's command green on its code | the halt report (4 timing failures, 2472.92s against 473s quiet); `code-integrity-report.md` § Test evidence (3573 passed, 2 skipped, exit 0); `system/logs/chain-walk-tracker18-state.json` → `close_passed: true`, `ended: halted` at the seal |
| `products/tracker18/docs/nfdr.md` QC-1 and `products/tracker18/docs/SDD.md` § 3 | The plan's two *Owed outside this change's reach* lines make records false only once `images/` lands on `main`, and the unit has not landed; the refine the walk runs after the seal raises them | `git ls-tree main products/tracker18/images` → nothing; `tl_instruction.md` § Corrections owed while there (branch) |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `browser-images` station line | Not carried: a check that every committed `FROM` keeps its digest. The form, a `FROM` without `@sha256`, does not occur | `git show 2026-11-20_browser-images:products/tracker18/images/firefox/Dockerfile \| grep -n '^FROM'` → `27:FROM debian:trixie-20261104-slim@sha256:a72b…`; the Chrome definition's `FROM`, line 18, is the same reference |
| `products/tracker18/docs/nfdr.md` QC-87 | Not raised: apt's other spellings of `trusted` do not occur in either definition | `git show 2026-11-20_browser-images:products/tracker18/images/{chrome,firefox}/Dockerfile \| grep -n trusted` → nothing |
| `tracker18 · shukuba · 2026-11-20_browser-images` | Open, not reached: its unit has not landed, so its bars 1 to 4 do not hold on `main`; under shape 6 every bar is the station's own work or exists now, and bar 6 was met on its code on a quiet machine | `git ls-tree main products/tracker18/tests/e2e` → `fetch_drivers.py` still there; `code-integrity-report.md` § Test evidence |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `timed-run-out-of-the-suite` (shape 6, the station this run placed) | Reachable where it stands: the four tests, the harness and the fresh-clone test exist now, the walk and the raise are the station's own work, and QC-48's defining clause asks nothing of a later station | `products/tracker18/docs/nfdr.md:479-499`; `products/tracker18/tests/timed_run.py` present |
| `tracker18 · nemawashi · 2026-11-18_travel-a-slab-to-its-new-lane` | Holds: its `python3 tests/timed_run.py exits 0 and covers a move` is still what QC-48 asks of a change that adds a listed action | `products/tracker18/docs/nfdr.md:477-478`; `tracker18 · nemawashi · 2026-11-18_travel-a-slab-to-its-new-lane` (line 34) |
| the other unpicked seeds | Nothing in them names the timed run, the images or the documents that moved | `grep -rln "timed_run\|QC-48\|QC-80\|DOCKER_HOST" system/projects/tracker18/journey/nemawashi/unpicked` → only the two seeds above |

## Absent

- The unit's commits through a merge: none, the unit halted before the seal (`git log --grep 'merge: 2026-11-20_browser-images'` → nothing); its commits are `git log main..2026-11-20_browser-images`.
- The card's gate check: owes no row, because a halted unit landed nothing on `main`.
