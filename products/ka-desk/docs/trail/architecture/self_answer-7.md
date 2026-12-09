# Self-answer report — adr/ and nfdr.md

## Header

- **Companion:** products/ka-desk/docs/architecture_open_issues.md
- **Document:** products/ka-desk/docs/adr/ and products/ka-desk/docs/nfdr.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-09
- **Sources re-read:** two files of the shared core, outside this repository, that item 3.5's answer
  rests on, re-read at the pin this run resolved. `<CORE>/tools/security_bookkeeping.py`: the default
  window is 7 days for a Critical or unscored advisory and 30 for High, Medium and Low (line 45), and a
  lapse date is counted from the latest renewal's `on` date, or from the advisory's publication where
  there is none (line 431). `<CORE>/prompts/senior_engineer_repair_dependencies.md` § *The exception
  record*: that default is the owner's ruling of 2026-10-23, the NFDR's own window replaces it where
  the NFDR names one, a lapsed entry is decided again as a fresh advisory, and a renewal starts a new
  window from its own date. Both agree with what the NFDR and its records say.

## Items worked

### 3.5 — The NFDR names no window for an advisory exception, so the security step's 7-day default decides it, and it had lapsed by the time the first exception was written

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** No change. QC-23 keeps naming no window, and the security step's default keeps deciding
  it. The item had no draft, so it was answered from scratch.

  *It does not widen the document.* The item asks whether the NFDR should state a window it now leaves
  out on purpose. It cites a real occurrence: the chrono exception, renewed 2026-12-09, next lapse
  2026-12-16. So the "not until it occurs" rule does not dispose of it, and it is answered on its
  merits.

  *Whose it is.* You already answered this question in your own words: "The NFDR names no deadline of
  its own" (`trail/architecture/cycle-1.md` § 2.10, recorded as `architecture_decisions.md` D-8 and
  QC-23). RN-10 records that you accepted the security step flagging "default window used — raise it
  into the NFDR" on every run that writes or renews such an exception. Keeping QC-23 as it stands
  applies that ruling and binds no one to anything new, so I can give that answer in your seat.
  Naming a window would reverse your ruling and change how long a security exception goes unchecked.
  That would be your decision, and this answer does not make it. The last round left this item for
  you with the same answer (`trail/architecture/self_answer-6.md`, § Left for the owner). I am now
  writing it into the slot. The reason that round gave for leaving it was that the weekly upkeep falls
  on you, and that is not what the register says. In `system/upkeep.md`, the chrono row's reminder is
  the next ka-desk change's security step, which does the renewal as part of its own run. So the item
  carried no open call of yours. It carried a question your ruling already answers.

  *Is the item's premise sound?* Its fact is right: the advisory was published 2026-09-14, and the
  entry was first written on 2026-12-09. Its reading needs one correction. The lapse happens only when
  an entry is first written, because the tool counts the window from the advisory's publication when
  there is no renewal yet (`security_bookkeeping.py` line 431). Any advisory more than 7 days old
  therefore arrives already lapsed, and the renewal written that same day ends it. From then on, each
  renewal starts a 7-day window of its own. So the lapse is not a sign the window is wrong.

  *Does it contradict anything settled?* No. D-8, QC-23, RN-10, QC-45 ("CI adds no advisory
  deadline") and the shared security rules all say the same thing. No ADR is involved.

  *The failure paths.*
  - **Empty:** with no exception in the record, the window decides nothing.
  - **Absent:** if no ka-desk change runs for a week, the entry lapses and nothing fails. No audit
    reads the record yet, as the security report found and as the PM's recommendation to the Principal
    PM carries, and `cargo audit` lets the warning through. The next security step finds the entry
    lapsed and decides the advisory again, with fresh facts.
  - **Stale:** a dependency change that turned on serde_with's chrono feature would make chrono
    reached. While an exception holds, the security step does nothing with it, so the window is how
    long that could go unseen. Today that is at most 7 days, and QC-24's design review of an added
    dependency also stands guard. A longer window lengthens that gap. This is the real cost of
    changing it.
  - **Concurrent:** two changes in one week: the first renews the entry, and the second finds it
    holding.
  - **Refused:** if the tool refuses a lapse date, the exception is not written and the report raises
    it for the PM, under the shared rules.

  *What would have tipped it.* If keeping the default needed anything you had not already ruled, such
  as renewals you have to make by hand or a release gate the default holds up, I would have left the
  item for you again. If you want fewer renewals, the change I would suggest is the same as last
  round's: a window for one case only, an advisory with no fixed release that ka-desk does not reach
  (for example 90 days), with QC-23 still requiring a fix for anything ka-desk reaches. That would also
  end the recurring flag. To make that change, override this answer.

  The answer touches no field of the project's card.

## Left for the owner

None this run.

## Skipped

None this run. The companion held one open item and no filled answer slot. Its other sections read
"None."

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
