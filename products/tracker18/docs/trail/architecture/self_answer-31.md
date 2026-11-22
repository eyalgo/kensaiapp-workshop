# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 23
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.4.0
- **Date:** 2026-11-22
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository.
  Every fact the four answers lean on is in the product's tree, its project card, or the
  code-integrity report of the change that added the end-to-end test.

## Items worked

All four items are in § 3, *Raised from downstream*, and the PM raised all four for one reason. The
end-to-end folder now holds a test, and the project card's `Test command:` now runs it. Each item
corrects a sentence that has gone false. None asks the constraint set to state something new, so
§ *A widening item waits until it occurs* does not apply to any of them. Each edit lands in
`nfdr.md`, the document this companion belongs to. Each binds only that document's accuracy, and I
can name no ground I cannot see. So all four are the Principal Architect's to answer, in the owner's
seat. Each item carries a draft for the fold, so I weighed each draft rather than answering from
scratch.

The facts all four rest on, each checked on disk:

- `products/tracker18/tests/e2e/test_smoke.py` holds one test, `test_the_first_page_opens`. It
  opens `/`, asserts the page opened, and asserts the driver gave a release. It touches no script.
- The card's `Test command:` (`system/projects/tracker18/project.md`, line 10) ends with
  `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`. Commit
  `2f954a3b` added that clause.
- The code-integrity report of the browser-harness change records the card's whole command run once
  through the gate tool, after its fix, on the owner's Mac (`Environment: owners-mac — no CI`). The
  run exited 1. Ruff, mypy and `pytest products/tracker18/tests/` passed. In the end-to-end run, the
  Chrome and Firefox cases passed and printed `Chrome release: 158.0.8127.36` and
  `Firefox release: 160.0.1`. `test_the_first_page_opens[safari]` errored with `SafariDidNotStart`,
  because Safari's remote automation is off. The change sealed with that case deferred. The run was
  made on 2026-11-22.
- `products/tracker18/web/surface/` holds only `.gitkeep`. No `motion.js` is tracked anywhere in the
  product.

The constraint set may not cite the change folder those facts come from (the definition set never
names the journey). So every answer below asks the fold to write the measurement as a dated
reading on the owner's Mac, the way § 9 already writes its 2026-11-20 reading of the socket.

### 3.1 — § 9's *no layer 1 to 4* bullet says `tests/e2e/` holds no test and the card does not run it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM is right that the sentence at `nfdr.md` lines 602 to 604 is now false on both of
  its reasons. `tests/e2e/` holds a test, and the card runs it. The draft replacement is sound. I add
  three things.

  *Check 2, the draft.* The old sentence asked two things: whether any leg catches a parse error,
  and whether any leg *runs green* under the empty home. The draft answers the second only in
  passing ("the Chrome and Firefox legs open the first page there"). That is the right answer, but
  it rests on a measurement the draft does not name, and it says nothing about Safari.
  **Addition 1:** name the measurement. On 2026-11-22, on the owner's Mac, the card's whole command
  run through the gate tool passed the Chrome and Firefox legs. Write it as a dated reading and cite
  no change folder. **Addition 2:** Safari's leg has not been measured under the gate, because its
  session did not start. A reader must not take "the legs run green" to cover all three.

  The draft's reason for the parse error, "because no test yet relies on the script", is true but
  understates the case. **Addition 3:** `motion.js` does not exist yet. `web/surface/` holds only
  `.gitkeep`. The bullet names QC-84's departing-mark test as the one that fails on a parse error,
  and that test arrives with `slab-travel`, which has not landed. So nothing can be measured until
  the script and that test both exist. The bullet's earlier sentence, "what fails is QC-84's
  departing-mark test", reads as present tense. It stays right as a rule about that test, and the
  fold should leave it alone.

  *Check 3, the settled record.* Nothing settled moves. QC-84's rule, QC-88's socket rule and
  ADR-0003 are unchanged. The bullet's sentence that the Chrome and Firefox legs reach the runtime
  through QC-88's socket under the gate is now borne out by the run rather than contradicted. I
  checked my answer against items 3.2 and 3.3 below, because all three name the same run. They name
  it the same way: a dated reading, Chrome and Firefox green, Safari not started.

  *Check 4, the failure paths.*
  - **Stale:** the measurement is one run, on one Mac, on one day. Writing it with its date keeps it
    true after the next run. Writing "runs green" undated would go stale the first time a leg fails.
  - **Refused:** Safari's leg is the refused case, and it fails rather than skips (QC-82). The
    answer names it, so a reader does not take Safari's leg as passing.
  - **Absent:** a machine with no container runtime fails the Chrome and Firefox legs (§ 9's *Layer 5
    runs on fewer systems* bullet). The measurement was made where the runtime answered, and the
    dated wording keeps that bound.

  *What would have changed the verdict.* If `motion.js` and the departing-mark test existed, I would
  have confirmed the draft as written and asked only for the measurement.

  *No record moves.* A sentence about what has been measured is a note, not a decision, and no ADR
  states it.

### 3.2 — § 9's *Layer 5 reads the machine in two ways* bullet says no gated run has been measured

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM is right. "No run under the gate tool itself has been measured, because
  `tests/e2e/` holds no test yet" (`nfdr.md` lines 639 to 640) is false on both counts. The draft,
  which names the run as the first measurement under the gate with Safari's leg still waiting, is
  sound. I add two things.

  *Check 2, the draft.* The draft's figures match the code-integrity report: the whole card command
  through the gate tool, Chrome 158.0.8127.36 and Firefox 160.0.1 printed, Safari's session not
  started. **Addition 1:** state the whole result, not only the two release lines. The run exited 1,
  on Safari's leg alone, and that leg failed rather than skipped. That is QC-82 working as written,
  and a reader of this bullet needs it. Otherwise "the first measurement under the gate" reads as a
  green run. Write it as a dated reading on the owner's Mac, and cite no change folder, for the
  reason given at the head of this section.

  **Addition 2:** the bullet's surrounding sentences are about *which socket* the legs reach. The
  run did not record whether `DOCKER_HOST` was set or `/var/run/docker.sock` answered. So the fold
  should not claim the run used one or the other. The 2026-11-20 reading of `/var/run/docker.sock`
  and the Linux rootless-Podman sentence both stay as they stand.

  *Check 3, the settled record.* Nothing settled moves. The bullet's claim that the gate tool's
  empty home needs no change is borne out: the Chrome and Firefox legs reached the runtime under it.
  The owner's widened exception (cycle 14 § 1.2) and ADR-0008's *Consequences* are untouched. This
  answer names the run the same way as 3.1 and 3.3, and the three were decided together.

  *Check 4, the failure paths.*
  - **Refused:** Safari's leg is refused by its own setting. The answer says the leg failed and the
    run exited 1, so a reader does not take the gate as passing on this Mac.
  - **Stale:** the release lines are the releases of one day. They are written as that day's
    reading, and QC-40's review already compares the last run's release lines with each vendor's
    current release, so a later reader has a place where staleness is caught.
  - **Absent:** the run says nothing about Linux, where the socket sits under `XDG_RUNTIME_DIR`.
    The bullet's Linux sentence stays as the unmeasured case it is.

  *What would have changed the verdict.* If the run had recorded which socket answered, I would have
  asked the fold to name it, and the 2026-11-20 sentence might then have gone.

  *No record moves.*

### 3.3 — § 10's opening says the card leaves the `pytest tests/e2e/` run out

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The PM is right. § 10's opening (`nfdr.md` lines 766 to 768) says the card runs
  `pytest tests/e2e/` "once that folder holds a test" and leaves it out "until then". The folder
  holds a test and the card's `Test command:` ends with that run, so the sentence now tells a reader
  that no `pytest tests/e2e/` row is gated when they are. The draft is sound: the run is in, and a
  row is gated only as far as its own layer-5 test exists. Most of those rows (QC-9, QC-34, QC-36,
  QC-55, QC-79, QC-83 and the rest) still have no test written, and the smoke test checks none of
  them. I add two things.

  *Check 2, the draft.* **Addition 1:** the draft's rule, read alone, covers QC-80's row too, whose
  command is `pytest tests/e2e/ · layer 5, its timing test alone`. That row is the one the card's run
  must not gate. QC-80 keeps the timing test out of the card's end-to-end run, and the row's *Gated
  at* reads `development-implementation`. The closing paragraph under the table already says QC-80's
  measurement is never gated in the suite. The opening should say the same, so the two do not seem
  to disagree. **Addition 2:** the old sentence says the run goes "in each of the end-to-end layer's
  browsers". The smoke test runs once for each browser the machine can drive, and QC-82's walk
  allows Safari's leg to be absent on a machine that is not a Mac. The fold should say Chrome and
  Firefox wherever a container runtime answers, and Safari on a Mac, so "each browser" is not read
  as three everywhere.

  The old reason, "by the owner's call, because a pytest run that collects nothing fails every
  seal", goes with the sentence. The owner's call was about the empty folder, and the folder is no
  longer empty. The version-14 Review Note that records that call stays as history.

  *Check 3, the settled record.* Nothing settled moves. The QC-62 half of the opening and the
  `product-card` sentence stand. This answer agrees with 3.4's: both now say the card's end-to-end
  run is already in. I decided them together, because 3.4's draft points at this opening.

  *Check 4, the failure paths.*
  - **Refused:** on the owner's Mac today, Safari's leg cannot start, and QC-82 makes it fail rather
    than skip. So every gate that runs the card's command on that Mac exits non-zero until Safari's
    remote automation is turned on or the case stays deferred. That is the rule working, not a gap
    in the sentence. I name it here so the owner knows the gate is real, and I do not ask the fold
    to write it, because it is a state of one machine and not a constraint.
  - **Empty:** a row whose test is not written yet is not gated by the card's run. The draft's
    "only as far as its layer-5 test exists" covers that.
  - **Absent:** on a machine with no container runtime, the Chrome and Firefox legs fail (§ 9). The
    draft's rule still holds there: the run is in and fails.

  *What would have changed the verdict.* If QC-80's row did not sit in the same table, I would have
  confirmed the draft as written.

  *No record moves.*

### 3.4 — QC-80's *verified by* says the change that writes the timing test is the first to put a test in `tests/e2e/`

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed
- **Why:** The PM is right, and the draft is right for the reason it gives. QC-80's *verified by*
  (`nfdr.md` lines 519 to 522) says the change that writes the timing test "also first puts a test
  in `tests/e2e/`, which brings the card's end-to-end run in". The smoke test is already there and
  the card already runs the folder, so that clause is false. The rule it supports does not move. The
  exclusion must still land in the change that writes the timing test. Without it, the card's
  end-to-end run would collect the test and run the measurement at that change's own seal. The
  draft says exactly that, with the right reason.

  *Check 2, the draft.* It holds as written. The rule now rests on a fact that is true (the run is
  in the card) instead of one that was a forecast. The only thing the fold must also do is drop the
  pointer "(§ 10's opening)", because item 3.3 rewrites that opening and the pointer would then
  point at a sentence that no longer says it. That is part of applying the draft, not an addition
  to it, so the verdict stays *confirmed*.

  *Check 3, the settled record.* QC-80's measurement, its *Gated at* in § 10, and the rule that
  `development-design` reviews the exclusion all stand. This answer agrees with 3.3's first
  addition, which asks § 10's opening to name QC-80's row as the one the card's run must not gate.
  I decided the two together.

  *Check 4, the failure paths.*
  - **Concurrent:** if two changes in flight both add end-to-end tests, only the one that writes the
    timing test owes the exclusion. The rule already names that change, so it does not widen.
  - **Stale:** if the card's end-to-end run were ever taken out again, the clause would be wrong in
    the other direction. That would be a card change, which § 10 already says is written from this
    document, so the fold of that change would meet this clause.
  - **Refused:** the exclusion cannot be checked before it is written. The rule already gives that
    to `development-design`'s review, and nothing here changes it.

  *What would have changed the verdict.* If the draft had moved the exclusion to a later change, I
  would have overridden it. A later exclusion leaves one seal running the measurement.

  *No record moves.*

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
