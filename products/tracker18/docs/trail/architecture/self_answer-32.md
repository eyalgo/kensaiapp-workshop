# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 24
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.4.0
- **Date:** 2026-11-22
- **Sources re-read:** the owner's Mac, which is the one source outside this repository the answer
  rests on: whether Safari's remote automation is on. Re-read by running the leg, not by reading the
  PM's record of it. In a disposable clone of `b32cdce3`, outside the gate tool,
  `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -k safari -q -s`
  printed `Safari release: 26.6.2` and `1 passed, 2 deselected`. The clone was removed afterwards.

## Items worked

### 3.1 — Two § 9 bullets say Safari's remote automation is off, and it is now on

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The draft holds, and three things are added.

  *Whose it is.* The edit lands in `nfdr.md` § 9, the document this companion belongs to. It binds
  only that document's accuracy, and I can name no ground I cannot see. So it is the Principal
  Architect's to answer, in the owner's seat. It corrects two sentences that have gone false and asks
  the document to state nothing new. So § *A widening item waits until it occurs* does not apply,
  and no occurrence is needed. It is one question, so there is nothing to split.

  *Is the draft sound?* Yes. The two sentences are at `nfdr.md` lines 605 to 607 and 648 to 650,
  and they say the setting "is off" and "is not turned on". Both were true when version 24 was folded
  and are false now. The PM's evidence is the browser-harness station's refine report. In a disposable
  clone of `f49cea3d`, the card's whole `Test command:` printed release lines for Chrome, Firefox and
  Safari, then "3 passed", and exited 0. I did not take that record on trust: check 3 reads a claim
  about the machine at the machine. My own run of Safari's leg passed, as the header says. The draft
  keeps the gate run's reading as history and adds the new reading beside it. That is the right
  shape: that run did happen, and its failure was correct for the machine as it stood. It also keeps
  "Safari under the gate tool's empty home is not measured". That is still true, because neither
  outside run went through the gate tool.

  *What is added:*
  1. **The stale case.** The setting belongs to the owner's machine, and the owner can turn it off
     again. A present-tense sentence about it is exactly what went false here. So the fold writes it
     as a dated reading, "on 2026-11-22 it was on", never "it is on". What happens when it is off
     needs no new sentence, because QC-82 (line 549) already says it: Safari's leg fails and does not
     skip when its driver is not turned on.
  2. **The first bullet's reason.** That bullet's "not measured, because its session did not start:
     Safari's remote automation is off" gives a reason that no longer holds. The leg is still not
     measured under the gate, but now only because nothing has run it under the gate tool since the
     setting was turned on. The gate run's failure stays the second bullet's to record, so the two
     bullets do not tell it twice.
  3. **A second measurement.** My run is a second reading outside the gate tool, at a later commit
     (`b32cdce3`) and with the same release, Safari 26.6.2. The fold may cite it beside the PM's.

  *Checks 3 and 4.* No other sentence in `nfdr.md`, `adr/`, the SDD or the SRS says the setting is
  off. ADR-0005 and ADR-0008 say `safaridriver --enable` turns it on, and that stays true. SDD
  line 1907 holds an open question, whether that command asks for the administrator's password. It is the CTO's,
  and this answer does not touch it. The failure cases: *Absent* (a machine that is not a Mac) is
  QC-82's walk exception, which is unchanged. *Refused* (the setting off) is QC-82's fail-and-do-not-
  skip rule, so it holds. *Stale* is addition 1. *Not measured under the gate* is kept by name. I was
  close to a plain **confirmed**. Addition 1 tipped it, because without it the fold would write the
  same present-tense sentence the other way round.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
