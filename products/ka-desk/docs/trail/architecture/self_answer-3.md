# Self-answer report — ka-desk architecture records

## Header

- **Companion:** `products/ka-desk/docs/architecture_open_issues.md`
- **Document:** `products/ka-desk/docs/adr/` and `products/ka-desk/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Inputs read:** NFDR Settled (4) · ADR-0001–0009 Accepted, searched whole for slice names · ADR index no Status line · SDD Settled (8), § 6 S-1 and S-2, § 7, § 10 RC-2 and the Review Notes · `architecture_decisions.md` no Status line, searched for slice names · the architecture companion no Status line · `trail/architecture/self_answer-2.md` no Status line
- **Sources re-read:** None. The answer rests only on the SDD and the NFDR, both in this repository. It relies on no claim about an outside source.

This run answered the one open item, the Principal PM's request to name the new first slice's browser check in the CI rule.

## Items worked

### 3.1 — Name `look-and-read`'s browser check in the CI obligation

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** Make the correction. The NFDR names a CI browser check that the settled SDD no longer requires, and the fix adds two things the request did not say.

  **Seat.** The change lands in `nfdr.md`, which is this companion's own document, and it binds only the NFDR's agreement with the SDD. It is a technical rule another step already decided. Nothing in it commits money, a risk or a person, so it is not the owner's to decide. The owner's own call is upstream and already made: the 2026-12-08 re-cut put `look-and-read` first and kept installation and CI second (SDD RC-2, RN-10).

  **What I was handed.** The item carries a requested correction, which I read as a draft. Its argument holds for the reason it gives. NFDR QC-45 names `pnpm --dir web exec playwright test tests/e2e/pick-and-see.spec.ts` as CI's required browser check (`nfdr.md:L485-L502`). SDD § 6 S-2 now names `tests/e2e/look-and-read.spec.ts` instead, and SDD RN-14 says QC-45 "must be re-derived to `look-and-read`'s". QC-45 traces itself to SDD S-2, so a fact in it is now false. This corrects a statement found false and does not widen the document, so the rule that holds a widening back until it occurs does not apply.

  **Addition 1: the § 10 row changes as a whole.** A search of the NFDR finds the old test name in two places only: QC-45 and the QC-45 row of § 10 (`nfdr.md:L487,L612`). § 8's prose, RN-4, RN-15 and RN-19 name no test file. No ADR and no entry of `architecture_decisions.md` names a slice. The § 10 row also carries the label "first viewing-and-action workflow". `look-and-read` is read-only and shows no move control (SDD § 6 S-1, *Reached when* and *Not in this slice*), so that label is false too. It becomes the first workflow, `look-and-read`. The request's words "any row of § 10 … that repeats its test name" reach the command and not the label, so the addition is the label.

  **Addition 2: the old check is removed, not kept beside the new one.** `pick-and-see` cannot start until the journey server offers contracts it does not offer today (SDD RC-2; SDD § 6 intro). A required check for it would fail on every CI run, and under QC-45 a failed check blocks the installer. So every installer would be blocked until a server change outside ka-desk lands. That would contradict S-2, which requires a checked installer second in the order. The check joins CI when `pick-and-see` is delivered, under QC-45's own clause that applicability follows the delivered SDD workflows. The request says this for later slices in general. The addition is that it applies to `pick-and-see` too, which QC-45 names today.

  **Against the settled record.** S-2's *Rests on* has `install-and-use` depend on `look-and-read`, and SDD § 7 has the same edge. So when CI is built, the slice whose test it requires is already delivered, and the test file exists. RN-14 reuses the NFDR's verification map and test strategy, including Behave. Nothing in the correction touches them, or QC-46's provenance rules, or the § 9 layer table. Layer 5 there already lives in `web/tests/e2e/` and names no file. The item also gives a journey entry under *Tracked by*. The fold should cite SDD § 6 S-2 and RN-14 for the change, not that entry, because a definition document never names the journey (`<CORE>/doctrine/setup/setting_up_a_project.md` § *The definition set never names the journey*). This is also why the answer says so in the slot.

  **Failure paths.**
  - *Empty:* the new test file may be missing, or collect nothing. QC-45 already fails the installer gate on both, and S-1's machine bar requires the file to exist and collect at least one test. Nothing to add.
  - *Stale:* the next slice will need its check named the same way. The applicability clause covers it, and the § 10 row's new label names a slice, not a position in the order, so a later re-cut cannot make it false the way "first viewing-and-action workflow" became false.
  - *Absent:* if CI were built before `look-and-read` is delivered, the required check would fail. The `depends_on` edge rules that order out, and a failure there would be correct: the gate is meant to fail on a missing test.
  - *Concurrent:* QC-46 already rejects a result or image from another commit. Nothing changes.
  - *Refused:* not reached. The item involves no request that anyone can refuse.

  **Where I was close to another verdict.** I nearly wrote *confirmed*, since both additions follow from the request's own logic. What tipped it: a fold that reads only the request would leave the § 10 label false, and might keep the old check as well as the new one. Both mistakes would stay in a settled record.

  No field of the project's card is owed anything by this answer.

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot was skipped.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
