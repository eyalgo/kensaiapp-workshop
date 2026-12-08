# Self-answer report — ka-desk architecture records

## Header

- **Companion:** `products/ka-desk/docs/architecture_open_issues.md`
- **Document:** `products/ka-desk/docs/adr/` and `products/ka-desk/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Inputs read:** NFDR Settled (5), whole · ADR-0003 Accepted, whole · `architecture_decisions.md` no Status line, D-1 · the architecture companion no Status line · FDR Settled (14), R-79 to R-83, R-94 to R-96, PD-1 · `fdr_decisions.md` no Status line, D-15 · SRS Settled (6), FR-13, DR-9, NFR-9, AC-3 and the data note on an instance's core · PRD Settled (8), the note on hosts and satellites and § Core Features, *Finding KensaiApp* · the open seed the item names under *Tracked by*, read for context only · `trail/architecture/self_answer-3.md` no Status line, read for the report's shape
- **Sources re-read:** KensaiApp's shared core, outside this repository, read 2026-12-08 in the pinned core this run resolved.
  - `.claude/hooks/resolve_core.py`, `_read_core_from_env` and `_resolve`. The reader stops at the first line, not blank and not a comment, whose key is `CORE`, and returns its value trimmed of spaces and quotes. `_resolve` takes that value, and uses `core/` only when the value is missing or empty (`raw = _read_core_from_env(...) or DEFAULT_CORE`). A relative value is resolved from the instance root. Nothing checks that the folder the line names exists. Before all of this, a run whose hook sits inside a pin takes that pin's core. That step applies to a run launched from a pin, not to a terminal in an instance.
  - A search of the core's `tools/`, `mcp/` and `launchers/` for any other reader of the `CORE=` line found none. The hook is KensaiApp's only reading of it.

This run answered the one open item: the NFDR ranks an instance's own `core/` above its `CORE=` line, which is the reverse of KensaiApp's order.

## Items worked

### 3.1 — QC-41 ranks an instance's own `core/` above the core its `CORE=` line names, the reverse of KensaiApp's own order, so ADR-0003's promise that an instance's work runs on the core a terminal in it would use cannot hold for an instance that has both

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** QC-41 should follow KensaiApp's order: the `CORE=` line first, then `core/`, then the folder the owner chose. A `CORE=` line that names an unusable folder means the core is not found. ka-desk does not fall back to `core/` in that case.

  **Seat.** The edit lands in this companion's own records. QC-41 is revised in place, and the order ADR-0003 restates is corrected by a new record. The answer binds only whether the records agree with each other and with KensaiApp. It commits no money, no person and no risk the owner carries. The owner's own call is upstream and already made: ka-desk learns an instance's core "in KensaiApp's own words" (PRD, the note on hosts and satellites, owner-confirmed in `trail/prd/cycle-4.md` § 2.7; PRD § Core Features, *Finding KensaiApp*). Which order realizes that is a technical choice for the Principal Architect, so it is not the owner's to make. I considered whether the FDR owes a rule for an instance that has both. R-79 states the host and satellite cases, and both readings of the order satisfy it for every instance that is only one of the two. The case of both is the faithful reading of KensaiApp's layout, which the architecture records own (ADR-0003's platform facts). So no item is raised on the FDR.

  **The question.** It has no draft. The item offers two ways out, and the text under *Where it shows* leans toward the first one, so I read that as a lean and tested it. It is a correction: four statements in the records cannot all hold. It asks the records to state nothing new, so the rule that holds a widening back until it occurs does not apply. It is one question, so there is nothing to split.

  **Why KensaiApp's order, and not a stated departure.**
  1. ADR-0003 says its purpose in its Consequences: "A move for an instance runs on the core that instance reads, as it would from a terminal in that instance." With `core/` ranked first, an instance that has both runs its moves on a core its own terminal sessions do not read. That is the drift the first alternative ADR-0003 ruled out ("running its moves on a different one would make that finding pointless").
  2. RN-12 already settled that ka-desk reads the line the way KensaiApp reads it, because two readings would disagree. Ranking the line differently is the same disagreement one step later.
  3. No reason to depart from KensaiApp is written anywhere in the records. QC-41's order traces to ADR-0003 and to FDR R-79 to R-83, R-94 and R-96. None of them ranks `core/` first, and R-96 ranks only a core found from the instance above the owner's choice, which both orders keep. So stating a departure would mean writing a reason no input supports.

  **Checked at the source, not the record.** ADR-0003's second platform fact says KensaiApp takes `core/` "when there is no such line". I re-read `resolve_core.py` in the pinned core: `_resolve` takes the line's value, and uses `core/` only when there is none or the value is empty. No other part of KensaiApp's core reads the line. The record and the source agree, so the order the item asks for is the source's.

  **Against the settled record.**
  - *SRS DR-9:* the `CORE=` value counts only when it names a folder that can be a core, "otherwise the instance's core counts as not found". So a line naming an unusable folder means not found. ka-desk then goes to the folder the owner chose, or asks (R-81, R-94). Falling back to `core/` would contradict DR-9. It would also run moves on a core the instance's terminal does not use, because KensaiApp takes the named path whether or not it exists.
  - *FDR R-96 and `fdr_decisions.md` D-15:* a core found from the instance still comes before a chosen one. Unchanged.
  - *SRS AC-3 and FDR R-80:* a host with no `CORE=` line, and a satellite whose line names a core that is there, open without asking. Unchanged.
  - *NFDR QC-42:* it keeps the domain's order fixed when KensaiApp moves where a host holds its core, how a satellite names one, or the start line. It does not list the order of precedence, which is part of ADR-0003's second platform fact. So nothing here contradicts it. I record that the precedence is a KensaiApp fact the domain's order now follows. If KensaiApp ever changes it, the domain changes too, and QC-42 does not claim otherwise.
  - *NFDR QC-25, QC-20, QC-22 and SRS NFR-9:* ka-desk still reads only whether `core/` is there and the `CORE=` value. Nothing more is read, and nothing more is kept.
  - *The decision log is append-only.* ADR-0003 is Accepted, and its Decision states the old order in its own words ("the core the instance holds, else the core its `CORE=` line names"), not only by pointing at QC-41. So the correction is a new record that supersedes ADR-0003 and repeats its decision with the order corrected. ADR-0003 stays, marked superseded. Editing its Decision in place would lose the record that the order was once stated the other way. Which form the new record takes is the producing skill's call.
  - *The item's `Tracked by:` line* names a journey seed. The fold should cite this answer and the source above, not that seed, because a definition document never names the journey (`<CORE>/doctrine/setup/setting_up_a_project.md` § *The definition set never names the journey*). The slot's answer cites no journey entry for that reason.

  **Failure paths.**
  - *Empty:* no `.env`, or an `.env` with no `CORE=` line, gives `core/`. A `CORE=` line with an empty value also gives `core/`, because KensaiApp's reader returns the empty value and `_resolve` replaces it with `core/`. The answer states this case, and QC-41's fixtures gain it.
  - *Absent:* the named core is gone, or lacks QC-21's two entries. The core is not found (DR-9), and ka-desk uses the chosen folder or asks. It never uses `core/`. The fixtures gain an instance that holds `core/` and whose line names a core that is gone.
  - *Stale:* ka-desk finds a core again on every run and stores none it found (ADR-0003; QC-29). An instance whose `.env` changes while ka-desk is open keeps the core found at that run's start until the next run. A terminal session reads the line at its own start, the same way. This is not covered by the answer and is not changed by it. I name it because it is the one case where the two can differ for a time.
  - *Concurrent:* two instances that both resolve to the same core share one server, by canonical path (QC-39). Changing the order does not change that.
  - *Refused:* a named core that QC-21 refuses is the absent case above.
  - *The pin step:* KensaiApp's hook takes a pin's core first when the hook itself sits in a pin. That is the core of a run a launcher started, not a fact of the instance, so the instance's order does not include it.

  **What the fold adds to QC-41's verification.** Three fixture instances join the `instance_core` tests and the domain's order tests: one holding `core/` whose `CORE=` line names another usable core (the named core is used), one holding `core/` whose line names a core that is gone (not found, not `core/`), and one whose `CORE=` value is empty (`core/`).

  **Where I was close to another verdict.** I nearly left this for the owner, on the reading that which core runs an instance's moves is something they would feel. It is the owner's call only if they want ka-desk to forgive more than a terminal does, by using `core/` when the named core is gone. Nothing in the PRD, FDR or SRS says so, and DR-9 says the opposite. If the owner wants it, the change is DR-9's in the SRS, not QC-41's.

  No field of the project's card is owed anything by this answer.

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot was skipped.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
