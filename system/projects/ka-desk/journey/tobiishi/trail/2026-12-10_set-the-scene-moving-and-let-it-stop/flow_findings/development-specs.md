# Flow Findings — development-specs  (audited 2026-12-10)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Audited: `change_spec.md` as folded at `6fbe1a47`, against `change_request.md`, `spec-review.md`,
`deferred_decisions.md` and the product's records. Later steps' commits and records are cited only
where they show what a statement in the spec turned out to be.

- **[blocking · skill-general · evidence]** The spec closes the list of committed Behave steps this change makes false at three, and a fourth was false. Where: `change_spec.md §Rules` CP-501 ("no other committed step changes"), §Locked Answers Gap 11, §Examples (last row), §Verified Claims. The step "the screen offers no move and no answer, only \"Check again\" and copying" (`ka_desk_checks_for_the_tools_kensaiapp_needs.feature` line 18 at `6fbe1a47`) cannot hold once CP-482 puts "Pause motion" on the missing-tools screen, so CP-482 and CP-501 could not both be met. No Verified Claims row records a search or a run behind "no other": the spec had itself verified that CP-482 adds a control to headers that held a heading alone, and did not look for steps that list a screen's controls. The close stopped red on that step's three examples and QA changed it (`64bad96d`). The scenario is repaired; the sealed spec still says three. Direction: a claim that only the named tests change needs the run or search that could have found another. → kaizen `specs-closed-list-of-broken-tests-unverified`.

- **[non-blocking · change-local · evidence]** An Example and a clause of CP-473 describe a state that the product cannot produce, and no claim checked whether it can. Where: `change_spec.md §Examples` row 2 ("the scene draws stones for the steps the walk waits on, and *Running now* shows none of them as running"); `§Rules` CP-473. Stones are drawn only for the steps of the running change (CP-443 of the earlier unit; `running_stones` in `crates/ka-desk-core/src/domain/scene.rs` marks each one running). QA could not build the case and asked which reading gives it (`qa_record.md` review note 9); the design records that "today every stone is a running step". Direction: say that the no-ball case holds by construction today, or give the reading that reaches it.

- **[non-blocking · change-local · contract]** CP-479, CP-480 and CP-488 cannot all hold, read as written, for the panel that holds focus. Where: `change_spec.md §Rules`. Every reading panel enters with a rise and an opacity change (CP-479), focus is placed as with motion stopped, which on the project view is inside a panel (CP-480), and the focus ring is wholly visible at every moment of every effect and "does not move or animate" (CP-488). The spec's Locked Answers do not mention the collision. The design had to choose a reading and set the strict one aside (`deferred_decisions.md`, "CP-488's \"the ring itself does not move\"").

- **[non-blocking · skill-general · constraint-handed-down]** Rules name downstream steps and assign them work, where a rule should state the property the change is bound by. Where: `change_spec.md §Rules` CP-497 ("re-reviewed at `development-design`") and CP-498 ("The reviews … are held at `development-design`", "Its `development-security` step screens the dependencies"). The NFDR already assigns those gates, so restating them as CP rules adds a second owner and gives implementation and tests nothing to meet. Locked Answers Gap 10 shows this was done on purpose, as folding in a check a record requires. Direction: state the property (no personal data, every new entry point and package named with its reason) and leave the gate to the record that assigns it. → kaizen `specs-rules-assign-work-to-downstream-steps`.

- **[non-blocking · change-local · evidence]** Two Verified Claims rows do not show what they say they show. Where: `change_spec.md §Verified Claims`. The row "The two Behave scenarios Locked Answers Gap 11 names as changing pass today" ran the turned-frame feature's "Nothing moves" pair, one of which Gap 11 says is unchanged; Gap 11's changing step at line 122 of the scene feature is in neither that run nor any other row's. The CP-490 row names a Behave scenario as passed and gives no command for it.

Lenses with no finding:

- **Coverage:** apart from the items above, each part of the request reaches a rule, and the parts this slice does not draw or build are recorded in Out of Scope, Locked Answers or `deferred_decisions.md`.
- **Altitude:** the mechanism and part names in CP-483, CP-491, CP-493, CP-495 and CP-499 come from the request, NFDR QC-12 and QC-13 and SDD § 3, and are cited as such. No finding.
- **Classification propagation:** `Category: feature` and `Behaviour: changing` match `change_request.md`.
- **Divergence record:** the departures from the request (rays and sun ring not drawn, the added waiting-kind test, the changed Behave steps) are recorded with reasons. The wrong count of changed steps is the first finding.
- **Step-specific contract:** the `## Verified Claims` section is present and the nine review findings are listed as folded.
- **New logic in the part that owns it** and **words the product can keep:** not applicable to this step.
