# 宿場 Shukuba refine — `2026-11-21_browser-harness`

*Unit `2026-11-21_browser-harness`, sealed Tobiishi, reviewed 2026-11-22. The caller named the key.
`CONTEXT_PM.md` names the same key, with status `Sealed`. Station `2026-11-21_browser-harness` (root).
Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 2, the companion item raised |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh tracker18` | — | Considered row 1 |

Row 2 is the owner's part of `browser-harness`: turn on Safari's remote automation (`safaridriver
--enable`, which asks for the owner's password, or Safari Settings → Developer → Allow remote
automation). Once it is on, the station's bars 7 and 8 can be re-measured, and the close is the Scrum
Master's. Row 2 does not wait on the sweep, because the bar reads none of the four NFDR sentences the
sweep folds.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md`, `development-content.md`, `development-design.md`, `development-plan.md`, `development-implementation.md` | 0 blocking, 0 skill-general. 6 + 2 + 6 + 4 + 6 change-local, each about that step's own record: claims verified by reading a checker's source, walk branches with no planted case, an under-counted Step 1b, test-order edges, a module count. Three name something past the unit: CP-745's owner's network-off run (Considered row 3), the fixed driver ports (Considered row 4) and the content standard's scope (Considered row 5) |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. It fixed one code defect in place (the composition root imported Selenium) and three walks that passed code that broke their rule, and tightened one test. The card's command ran to one failure, `test_the_first_page_opens[safari]`, the developer's real deferral of task 10. Nothing surfaced that it could not fix |
| security report | `security-report.md` | `Security: clean`. § *Left for the PM*: none. Both `uv audit` runs and the scanners found nothing |
| developer's closing commit | `41dca142` | the harness is built and Chrome and Firefox open the first page. Its one divergence is task 7's: each driver's port is published at its own number (4444, 9515), because geckodriver refuses a Host port that is not its own |
| deferred decisions | `deferred_decisions.md` | one entry, with no owner: the failing legs naming the instructions' step for making a socket (FDR R-204, SDD § 4 TS-1, ADR-0008, NFDR QC-88). It now has one, `setup-text` (Moves row 1) |
| the closing commit's `Deferred:` lines | `41dca142` | one line: "task 10 — the first page opens in Safari: the owner has not turned on Safari's remote automation". Read as a (c) finding: no document and no spec is wrong, and the fix is the owner's setting. It is why the station is not reached (Considered row 1) |
| corrections owed | `tl_instruction.md` § *Corrections owed while there*. `change_design.md` reads `**Needs a plan:** yes`, so the plan is the source | four *Owed outside this change's reach* lines, all on `nfdr.md`: § 9's *no layer 1 to 4* bullet, § 9's *Layer 5 reads the machine* bullet, § 10's opening, and QC-80's *verified by*. None is said yet. All four became the companion items 3.1 to 3.4 (Moves row 2). The other two lines name files the unit opened itself |
| work handed on | `change_spec.md` § *Out of Scope* | the carried e2e tests (`carried-e2e-through-browsers`), the page-requests test and the network-off run (`network-off-run`) and the README text (`setup-text`) each sit on a station line already. The socket step in the legs' message now lands on `setup-text` (Moves row 1). The rest are fences: the tracker's code, `images/`, design's choices, Edge, Windows, Linux and the wording |

## Upstream

`git log --since=2026-11-17T22:31:39+01:00 -- products/tracker18/docs/` (the seed's first commit).
Since the last review, the documents moved three times, each by its own companion round on
2026-11-21: the SDD to version 7, which places `images/` outside both units (`22ab98a3`); the NFDR to
version 21, which folds `images/` into QC-1 (`95768ee7`); and the NFDR to versions 22 and 23, which
correct QC-48's timer wording (`66f19004`, `32ac06c3`). None moves what an unticked station line
reads. Before this run, no `*_open_issues.md` was live under `products/tracker18/docs/`. This run
opened `architecture_open_issues.md` (Moves row 2).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is
in flight. `system/logs/chain-walk-tracker18-state.json` is pending on this refine itself.
`journey/tobiishi/` holds only `drop/` and `trail/`, so no unit is open.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 52, `setup-text`; divergence line 29) | the unit parked the socket step for its message with no owner. FDR R-204 and SDD § 4 TS-1 ask the failing legs to name the README's step for making a socket, and the README holds none yet. The step is `setup-text`'s, so the message that names it lands there too | `deferred_decisions.md`, its one entry; `products/tracker18/tests/e2e/failures.py:40-53`, the `NoRuntime` message naming `DOCKER_HOST` and no step; `grep -c -i 'DOCKER_HOST\|socket' products/tracker18/README.md` → 0; `products/tracker18/docs/fdr.md:114`, `:428` | `0d100864` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` §§ 3.1 to 3.4, on `nfdr.md` § 9, § 10 and QC-80 | the plan's four corrections owed outside its reach. Each sentence still says `tests/e2e/` holds no test or the card leaves its run out, and both are now false | `products/tracker18/docs/nfdr.md:519-522`, `:602-604`, `:639-640`, `:766-768`; `system/projects/tracker18/project.md` **Test command**, ending with the `tests/e2e/` run; `products/tracker18/tests/e2e/test_smoke.py` | `70400119` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-21_browser-harness` | not reached. The integrity run's whole card command failed on nothing but Safari's leg. Bar 7 asks for a Safari release line and exit 0, and bar 8 for the whole command to exit 0, and Safari's leg cannot start until the owner turns on its remote automation. It is not parked, because nothing is left to build. What remains is the owner's setting, so it goes to the owner (Next moves row 2). No refine has re-aimed its bar since the last review asked the owner about it | `safaridriver -p 47999` with a `POST /session` for Safari, run 2026-11-22 → `"session not created"`, "You must enable 'Allow remote automation' in the Developer section of Safari Settings"; `code-integrity-report.md` § The test evidence (2 passed, 1 error `[safari]`); the station's guardrail, last bullet; `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, report `2026-11-21_timed-run-out-of-the-suite`, Next moves row 3 |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `browser-harness` line (line 49) | not re-aimed. Under shape 6 every bar is this station's own work or already landed. The one thing left is Safari's setting, which only the owner can change and which the line already names | the station's bars 7 and 8; `tracker18 · shukuba · 2026-11-21_browser-harness` (line 27) |
| CP-745, the owner's network-off run of what this change adds | already carried. `network-off-run` asks for the whole suite in a run with outbound network denied, and for the owner's run with the network off (SRS AC-2) | `flow_findings/development-specs.md`, the CP-745 finding; `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 51) |
| the fixed driver ports, 4444 for Firefox and 9515 for Chrome | no move. No product document states how a driver's port is published, so nothing upstream went false. The cost, that two end-to-end runs at once on one machine collide, is a fact of the harness and not work any station owes | `grep -rn -i 'host port\|runtime picks\|4444\|9515' products/tracker18/docs --include='*.md' --exclude-dir=trail` → no output; `code-integrity-report.md` § Calls made, 1 |
| `products/tracker18/docs/CONTENT.md` § Scope, and the end-to-end run's messages | no item. `CONTENT.md` says it "governs no output of a script a developer runs to check or measure the tracker", which is a stated fence, not a gap. The design's `Publishes text: yes` is a record of the change, not a product document | `change_text.md` § Findings for the Content Manager; `products/tracker18/docs/CONTENT.md:25-28`; `flow_findings/development-content.md`, second finding |
| the design's other findings: the adapter's error conversions with no layer-1 test, and `page_opened` relying on the tracker's 403 having an empty body | no carrier. Neither occurs: no failure was measured, and the refusal body is empty today | `flow_findings/development-design.md`, findings 1 and 3; `code-integrity-report.md` § The test evidence |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `carried-e2e-through-browsers` and `network-off-run` (lines 50, 51) | sources unchanged. The harness they run on now exists, and nothing they read moved | `22ab98a3`, `95768ee7`, `66f19004`, `32ac06c3` |
| the three seeds in `unpicked/` | not touched. Each is a design seed that comes after this one, and nothing they cite moved under them | `ls system/projects/tracker18/journey/nemawashi/unpicked` |
| re-run the card | no row. Every test file the merge added sits under `products/tracker18/tests/`, which the card's two pytest runs cover, `tests/e2e/` by the second | `git diff --name-only --diff-filter=A 02eb9221^1 02eb9221 -- products/tracker18`; `system/projects/tracker18/project.md` **Test command** |

## Absent

None. Every source the sealed shape produces was on disk.
