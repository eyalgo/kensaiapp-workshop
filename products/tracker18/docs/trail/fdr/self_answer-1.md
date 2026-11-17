# Self-answer report — FDR

## Header

- **Companion:** products/tracker18/docs/fdr_open_issues.md
- **Document:** products/tracker18/docs/fdr.md, version 1
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:** None. Every answer below rests on documents in this repository: tracker18's PRD, SRS, SDD and FDR, and tracker17's FDR and SDD. No answer rests on a vendor's or platform's published claim.

## Items worked

### 2.1 — Carry tracker17's FDR at version 8 by reference, under the same IDs

- **Bucket:** 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** The draft is taken as it stands, because each claim it rests on holds when checked at its
  source. tracker17's FDR is Settled at version 8. Its header says it was read from tracker17's PRD
  at version 9, SRS at version 8 and SDD at version 23, and those are still those documents' current
  versions. They are also the versions tracker18's SRS § 3.1 and SDD § 4 carry under the same IDs.
  So tracker17's rules are the behaviour of exactly what tracker18 carries, as the draft says. The
  counts in *If overridden* hold too. tracker17's FDR has R-1 to R-131, PD-1 to PD-16 and OOS-1 to
  OOS-17. Taking out the restated and dropped entries leaves 124 rules, 11 product decisions and 14
  exclusions, and its Examples table has 41 rows.
  Check 3 asked whether any carried rule rests on a tracker17 SDD entry that tracker18's SDD changed.
  tracker18 restates RT-4, RT-5, SEC-3, TS-1, TS-3, TS-4, EX-2 and EX-10. In tracker17's FDR the
  entries citing RT-4 are R-11, R-119, R-120, PD-8 and PD-12, which are restated or not carried, and
  R-124 to R-126, PD-6 and PD-7, which are carried. Those carried entries cite RT-4 for the tool that
  sets up the test environment, for "only the tests have dependencies", and for exact versions.
  tracker18's RT-4 keeps all three ("As tracker17's RT-4, with the browser-driving library changed";
  its heading, "Only the tests have dependencies, and each is fixed to an exact version"). No rule
  cites the other restated entries. RT-5's address
  lands in carried R-4 and PD-10 as "fixed", with no value, so tracker18's new address breaks
  nothing. tracker17's SEC-3 allowed no script and tracker18's allows one. No tracker17 rule mentions
  a script, so nothing carried depends on that change.
  Check 4. *Stale:* tracker17's FDR may move past version 8. The pin and PD-5's sentence keep
  tracker18 on version 8 until this document says otherwise. *Absent:* tracker17 may be stopped. The
  instance's structure rule says a stopped project's product folder does not move
  (`kensaiapp_structure.md` § *When a project stops*), so `products/tracker17/docs/fdr.md` stays
  where the reference points. The draft says the pin is the owner's because no input names
  tracker17's FDR. That is true, but it does not make the call the owner's alone. The owner already
  confirmed this same way of carrying for the SRS (SRS RN-1), and the SDD carries the same way. What
  would have tipped this to an override: a carried rule that read differently under tracker18's
  restated SDD. None was found.

### 2.2 — Make "tracker18 imports no code from tracker17" a product decision

- **Bucket:** 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** PD-20 is taken, with one bound added. The draft's reasons hold. A reader's trace ends at
  tracker18's own code (SRS NFR-9 and its RN-18), and tracker17 stays the finished record the
  instance keeps. There is one reason more than the draft gives. PD-5 already says a change to
  tracker17's PRD, SRS or FDR reaches tracker18 only when tracker18's own documents say so. PD-20 is
  the same promise for code, and with both in place nothing tracker17 changes can change tracker18.
  This is a product decision and not only an SDD trade-off. It binds every later change, and it
  states something an operator can observe: changing tracker17 changes nothing about tracker18. It
  names no module, path or mechanism, so it stays inside the FDR's "keep the *how* out" rule. It
  agrees with SDD § 9 TO-5 and goes against nothing settled.
  **The addition comes from check 4.** Read literally, "tracker18 runs only code in its own copy"
  would forbid any check that starts tracker17. R-133 and R-135 need tracker17 running beside
  tracker18, and SRS AC-22 checks them with an owner run-through that starts both. That is two
  separate programs, each run from its own copy. Neither imports the other's code, and TO-5 does not
  exclude it. So the fold should say, in PD-20 or RN-13, that PD-20 covers what tracker18 imports
  and runs as part of itself, and not starting tracker17 as a separate program beside it. Without
  that sentence, a later Product Owner or QA run could read the AC-22 check as a breach of PD-20.
  It was close to a plain *confirmed*. What tipped it was that R-133 sits in this same document, so
  the conflict would show up on the FDR's own first reading.

### 2.3 — What the FDR says about running the end-to-end tests on Linux

- **Bucket:** 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft's PD-8 is taken. The addition is that the SDD gap it names is now raised on
  the SDD itself.
  Check 1 looked at where the answer lands. The FDR half lands in the FDR and is this seat's to
  answer: what the FDR says while the SDD gives no Linux list. The gap lands in the SDD, which is the
  CTO's document. That is breadth, one question with a wide reach, and not two questions. The FDR's
  answer stands whatever the CTO finds, so the item is answered whole here, and the SDD's change is
  carried on the SDD's companion.
  Check 2 found the draft's reason sound. tracker17's SDD § 4 RT-3, carried unchanged into tracker18's
  SDD § 4, says "The end-to-end suite runs on fewer Linux systems than the tracker, and RT-4 says
  which". tracker17's RT-4 gave those systems as the Linux systems Playwright supports. tracker18's
  restated RT-4 swaps Playwright for Selenium and the machine's installed browsers, and names no Linux
  system. Its opening, "As tracker17's RT-4, with the browser-driving library changed", even leaves it
  unclear whether tracker17's list survives. It cannot, because that list belongs to a library
  tracker18 does not use. An FDR rule naming Linux systems now would be a guess with no source, and
  the FDR is not the document to measure it.
  Check 3 went through the override's two branches. *A list of Linux systems* has no source to come
  from until the SDD names one. *Dropping Linux* would break carried R-10, which tells the reader
  "macOS and Linux" are supported, and carried RT-3. It would also break PRD § Core Features and SRS
  C-5, where tracker18 has exactly tracker17's features and rules. It is a product change, not an
  FDR call, and no input asks for it. The restated PD-8 matches SRS NFR-11 ("The Safari leg runs
  where the machine is a Mac") and SDD § 4 RT-4.
  Check 4. *Absent:* on a Linux where one of the browsers or its driver is missing, SDD § 4 RT-4
  says the leg fails and names the fetch command, and R-138 has the instructions say what each
  browser needs. So a Linux reader is told, not left guessing. *Stale:* if the CTO's round names a
  list, this FDR is owed a rule like tracker17's R-120. That reaches the FDR through a `product-fdr`
  run after the SDD is folded, and the SDD item says so.
  Because the slot names it, the SDD companion was committed and checked before the slot was
  written. It would have been a plain *confirmed* if the SDD already had a companion carrying this gap.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/SDD_open_issues.md** — **opened** — companion to `SDD.md`, landed in commit `943b1e8`

## Notes for the producing skill and the template

- **The SDD companion template's `Raised by:` field.** Its header fixes §§ 1–3's `Raised by:` to the
  three lane seats, the CTO, the CPO and the CDO. This skill puts an item it raises into § 2,
  choices to confirm, and that item was raised by none of the three. The opened file names the real
  raiser and says why in its provenance note. It does not name a lane seat that did not raise the
  item. Changing the template or the skill is core's work, not this run's, so it is recorded here.

## Launchers owed

- **products/tracker18/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr tracker18`
- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 SDD`
