# 宿場 Shukuba refine — `2026-11-22_carried-e2e-through-browsers`

*Unit `2026-11-22_carried-e2e-through-browsers`, halted Tobiishi, reviewed again 2026-11-23 on new
input: the owner's ruling of that day. The caller named the key. `CONTEXT_PM.md` named the same key
with status `Open`, and `system/logs/chain-walk-tracker18-state.json` read `ended: halted`, reason
"stopped at implementation: red-suite". Station `2026-11-22_carried-e2e-through-browsers` (root at the
start of this run, `parked/` now). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

**The new input.** The owner's ruling, given in the session that ran this refine on 2026-11-23,
verbatim: "Use WebKit." Safari's end-to-end leg, driven through `safaridriver` on the owner's Mac,
passes only while Safari's window stays in front and nobody touches the machine ("whenever safari
loses focus, the test stops"; "it is not workable like that"). Of three ways offered (the released
Safari outside the gate, the released Safari in a separate macOS session or virtual machine, or
headless WebKit through a browser-engine library such as Playwright), the owner chose headless
WebKit. Told that it reverses SRS NFR-11's "released browsers", the alternative ADR-0005 and ADR-0008
ruled out, and ADR-0008's Safari-on-the-Mac decision, and that the gate would lose real-Safari
evidence for ADR-0003's dependence on Safari not focusing a button on a click, the owner confirmed:
"Use WebKit."

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | the five companion items raised (Moves rows 3 to 7) |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1 | Moves row 1; Considered row 1 |

The sweep folds the owner's ruling into the PRD, SRS, SDD, FDR and the architecture records. Each item
already carries the owner's words in its answer slot, so no seat needs to ask the owner again. The walk
then opens the `webkit-leg` station, the next unticked item on the seed. That station builds the
headless WebKit leg against the folded documents. The carried tests come back after it, from the
parked station.

## Read

The unit's branch tip is `fc461c75`, the same tip the earlier review of this key read
(`git log --oneline -1 2026-11-22_carried-e2e-through-browsers`). The rows below were read again
against that tip. What they say is unchanged from that review, and only what the ruling changes is
new here.

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — the walk stopped at `development-implementation`, before any audit ran; the branch holds no `flow_findings/` in the unit's folder | none |
| code-integrity report | absent — the walk stopped before `development-code-integrity` | none |
| security report | absent — the walk stopped before `development-security` | none |
| the halt report | absent — none of the places `DiskReader.halt_report` looks holds `halt_report.md` | the walk state's `ended_reason`, "stopped at implementation: red-suite", stands in for it |
| developer's closing commit | `fc461c75` | all 13 tasks landed; 35 passed and 15 failed in `tests/e2e/`, and all 15 failures were Safari's (navigation status `None`, a page-replaced wait timing out, and timeouts that vary from run to run). Chrome and Firefox passed. The ruling takes the Safari leg out of the route, so these findings now describe a leg that will not be built |
| deferred decisions | branch `deferred_decisions.md` | two entries, both already carried by the earlier review (`3fa2db97`): the not-found page's end-to-end check and the `/style.css` move, on `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`. Both still have that owner |
| the closing commit's `Deferred:` lines | `fc461c75` | absent: no line of its body begins `Deferred:` |
| corrections owed | branch `tl_instruction.md` § *Corrections owed while there* (`change_design.md` reads `**Needs a plan:** yes`) | the two *Owed outside this change's reach* lines, QC-11's *Checked by* lines and ADR-0008 / SDD § 4 TS-1's "runs every test once in Chrome, once in Firefox, and once in Safari". The unit is dropped and landed nothing on `main`, so neither is false. TS-1's Safari words go to the SDD item for the ruling's own reason (Moves row 6) |
| work handed on | branch `change_spec.md` § *Out of Scope* | the page-requests test and the network-off run are on `network-off-run`, the README text is on `setup-text`, and the not-found test and `/style.css` move are on the design-system seed. Unchanged |

## Upstream

Since the earlier review, nothing moved under `products/tracker18/docs/` except this run's own five
companions (`git log --since=2026-11-23T00:00 --oneline -- products/tracker18/docs/` lists only
`eeddcc8d`, `e0da8c0f`, `d6540131`, `8708010b` and `d13a772a`). The ruling contradicts these
settled records: PRD lines 5 and 88 to 90; SRS NFR-11 (lines 329 to 337), RN-12 (654 to 660), AC-2
(464 to 469), § 8's first rule (444), FR-44 (133 to 135), § 5.3 (391 to 396); FDR R-138 to R-140,
R-200, PD-8, PD-12 and two example rows (lines 104 to 136, 322 to 341, 425 to 426); SDD § 1 (153 to
158), § 4 RT-4 (351 to 357), TS-1 (556 to 566), § 6 `first-board` (836, 854 to 855), § 9 TO-3 (1303
to 1317), § 11 R-5 (1370 to 1379) and its Open Question (1907); ADR-0008's Safari decision and
alternative (lines 145 to 147); ADR-0005 (44 to 47); ADR-0003's *Dependence* (91 to 92); and NFDR
B-4 (275), the audit clause (335 to 338), QC-76 (360 to 368), QC-82 (549 to 555), § 9 (585, 605 to
660) and § 10's preamble (785 to 786). The UXD names Safari only as a browser the operator uses
(lines 104 to 105) and states nothing about the test legs (`grep -n -i 'safaridriver\|safari
leg\|end-to-end' UXD.md` prints nothing), so it owes no item. Before this run there was no live
`*_open_issues.md` (`find products/tracker18/docs -name '*_open_issues*'` printed nothing). Now there
are five, this run's own.

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is
in flight. `chain-change-tracker18-state.json` does not exist. The only open unit was the one under
review, which holds neither its own station nor its seed.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`: a new `webkit-leg` line before `carried-e2e-through-browsers` (line 52); `carried-e2e-through-browsers` re-aimed to Chrome, Firefox and the WebKit leg (line 53); `setup-text`'s `safaridriver --enable` clause replaced by the WebKit build's setup step (line 55); *What it is* corrected (line 9); divergence logged (line 31) | the station's bar rested on Safari passing, and the owner no longer wants that leg. The WebKit leg is a harness capability, not part of carrying tests, so it gets its own station first. It waits on the documents folding the ruling, so the next walk builds against what they say | the owner's ruling, quoted above; `fc461c75` body (15 Safari failures); seed (line 49, the ticked `browser-harness` line, left untouched) | `c0117874` |
| modify a station | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers`: title, *What it is*, bars 3 and 4 and the guardrail name the WebKit leg; bar 2 narrowed to the four carried files; the first unit's drop and kept branch noted; a dated amendment added; item number 5 → 6 | the station is set down until `webkit-leg` lands, and a parked station is taken up again against its bar as it stands, so the bar had to stop asking for Safari first. Bar 2's `--include='test_*.py'` also listed `test_smoke.py`, which the guardrail forbids changing (shape 6, found by the earlier review and held then to save a re-aim; this run re-aims the bar anyway). The item number went false when `webkit-leg` took item 5 | earlier report's Considered row 3; `10cfb098` body; station (line 3, lines 12 to 14, line 27) | `c0117874`, `dc5606bf` |
| park a station | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` | unreached: on `main`, `ls products/tracker18/tests/e2e` lists no carried file (bar 1). It cannot be walked before the WebKit leg exists. Its item stays unticked | `ls products/tracker18/tests/e2e` (no `test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py`, `test_start_command.py`) | `fff510e1` |
| raise a companion item | `products/tracker18/docs/PRD_open_issues.md` § 4.1 | PRD § Success Metrics has every automated check pass in the current release of each browser, the released Safari included | `PRD.md` lines 5, 88 to 90 | `eeddcc8d` |
| raise a companion item | `products/tracker18/docs/SRS_open_issues.md` § 3.1 | NFR-11 and RN-12 require the released Safari and rule out engine builds. AC-2, § 8, FR-44 and § 5.3 follow them | the SRS lines in § Upstream | `e0da8c0f` |
| raise a companion item | `products/tracker18/docs/SDD_open_issues.md` § 5.1 | RT-4, TS-1, `first-board`, TO-3 and R-5 drive the released Safari through `safaridriver`. MO-4's focus evidence comes from the released Safari | the SDD lines in § Upstream | `8708010b` |
| raise a companion item | `products/tracker18/docs/fdr_open_issues.md` § 3.1 | R-138 to R-140, R-200, PD-8 and PD-12 tell the operator about Safari's driver and the released browser | the FDR lines in § Upstream | `d6540131` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1 | ADR-0008 decides Safari on the Mac and, with ADR-0005, rules out engine builds. ADR-0003 depends on the released Safari's focus behaviour. NFDR B-4, QC-76, QC-82, § 9 and § 10 are written for `safaridriver`. Whether a superseding ADR is owed is that fold's call | the ADR and NFDR lines in § Upstream | `d13a772a` |
| drop the halted unit | `tracker18 · tobiishi · 2026-11-22_carried-e2e-through-browsers` | its intake, spec, design and plan build a Safari leg through `safaridriver`, which the owner ruled out, so the upstream it serves has moved away from it. The route now splits the work into the WebKit leg first and the carried tests after it, as separate units. Left open, a walk would re-run the same Safari intake into the same red. Its branch is kept at `fc461c75`, where Chrome and Firefox passed | the owner's ruling; `change_request.md` (now under `drop/`); `fc461c75` body | `fd9136bf` |

Each companion item's **Answer** slot holds the owner's words, "Use WebKit.", as relayed by the session
that ran this refine. They are the owner's own answer, copied into the slot so the fold does not ask
again. They are not the PM's answer. The PM's draft for each fold sits in the item's *Where it shows*.

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `webkit-leg` (line 52), shape 6 | reachable where it stands. Its bar needs (a) the documents to say the WebKit leg. That is the sweep, which lands first (Next moves row 1). It needs (b) the harness's WebKit leg, its library pin and its QC-76 and QC-82 walks, which are this station's own work. And it needs (c) `test_smoke.py`'s one test to pass in WebKit, which no record shows to be false. No later station lands any of it. It has never been re-aimed, so no owner's-act row is owed | the station line itself; the folds the five items ask for |
| the parked `carried-e2e-through-browsers` station's re-aim count | two re-aims now: the refine of 2026-11-20 and this run. It is not the next station to walk, so no owner's-act row is written here. The review after `webkit-leg` seals will owe one if it is the next station to walk then | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 25, line 31) |
| `network-off-run` (line 54) | not moved. It denies outbound network to a run, and the WebKit build's offline install is `webkit-leg`'s bar (QC-76) | seed (line 52, line 54) |
| `tracker18 · nemawashi · 2026-11-18_travel-a-slab-to-its-new-lane` (lines 9, 27) | not moved. It names Safari as a browser that draws the travel, which is product behaviour. Safari stays supported for the operator (NFR-13), and the ruling changed only the test leg. Whether `second-press`'s evidence of Safari not focusing a button holds in WebKit is on the SDD and architecture items | `grep -n -i safari` over `unpicked/` |
| the other `unpicked/` seeds | no line names Safari or `safaridriver` | `grep -rn -i safari journey/nemawashi/unpicked` lists only the travel seed |
| UXD | no item. It names Safari only as the operator's browser (lines 104 to 105) | § Upstream |
| re-run the card | no row. A dropped unit landed nothing on `main`, and the card already ends with the `tests/e2e/` run | `system/projects/tracker18/project.md` **Test command** |

**What the ruling does not settle. Each item names these, and none is answered here:**

- Firefox: the owner said nothing about it, so it stays the released Firefox from its built image.
- Whether Safari stays a supported browser for the operator, and whether the owner's own checks are
  still made in the released Safari: left as the documents say now (yes).
- Where the WebKit leg runs: only on a Mac, or in a Linux image as well.
- Which library and pin, how its WebKit build is installed at setup and kept out of every run, and
  what the release line names.
- How ADR-0003's and SDD MO-4's dependence on the released Safari not focusing a button on a click is
  checked, now that the gate drives WebKit.

## Absent

Flow findings, the code-integrity report, the security report and the halt report are absent, for the
reasons in § Read. The closing commit has no `Deferred:` lines.
