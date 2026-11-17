# FDR open issues — tracker18

> Companion to `fdr.md`. The Principal PM authored the FDR (Functional Design Requirements)
> non-interactively. This file holds what the run could not settle from its inputs: the PRD, the SRS
> and the SDD.
> **Answer inline** — fill each **Confirm or override** slot — **commit this file**, then re-run
> `product-fdr`. It folds your answers into the FDR and drops the resolved items. When nothing is left
> open, `product-fdr` **deletes this file**: no file means the FDR is done.
>
> Your answers are never thrown away. Each time the Principal PM folds them in, it first copies this
> file whole to `products/tracker18/docs/trail/fdr/`, so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is the odd one, and worth reading twice.** The Principal PM writes the FDR *and* is the seat
> most likely to raise an item against it later, when it cuts the same product's documents into
> seeds. The two are different acts at different times, and § 3 keeps the later one visible.

---

## 1. Open issues — behavioural questions with no answer yet

None. Every question the run met had an answer it could draft, so each is a choice in § 2.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 Carry tracker17's FDR at version 8 by reference, under the same IDs

- **Drafted into the FDR:** `fdr.md` § Rules, *What tracker18 carries from tracker17's FDR*. It
  carries tracker17's rules R-1 to R-10, R-12 to R-28, R-30 to R-118 and R-124 to R-131, its product
  decisions, its exclusions and every row of its Examples, as `products/tracker17/docs/fdr.md` states
  them at version 8. It restates R-11, R-29, PD-5, PD-8, PD-9, PD-12, PD-13, OOS-1, OOS-2 and OOS-14
  under the same IDs. It does not carry R-119 to R-123. Everything tracker18 adds takes a new ID, from
  R-132, PD-17 and OOS-18. PD-5 also says a later change to tracker17's FDR reaches tracker18 only
  when this document says so.
- **Rationale:** tracker18 keeps tracker17's features and rules "exactly" (PRD § Core Features).
  tracker18's SRS and SDD already carry tracker17's SRS at version 8 and SDD at version 23 the same
  way, under the same IDs (SRS § 3.1; SDD § 4). tracker17's FDR was written from tracker17's PRD at
  version 9, SRS at version 8 and SDD at version 23, its own header says. Those are the versions
  tracker18 pins. So its rules are the behaviour of exactly what tracker18 carries, and a second copy
  here could drift from them. No input names tracker17's FDR, which is why the pin is yours to
  confirm. `fdr.md` RN-1 and RN-2 record the reasoning.
- **If overridden:** the FDR states every rule in full. The 124 carried rules, 11 product decisions,
  14 exclusions and 41 Examples rows would be copied in from tracker17's FDR, with their trace tags
  rewritten to tracker18's section numbers. The carry table and RN-1, RN-2 and RN-5 would go. The new
  rules R-132 to R-199 would keep their IDs. PD-5 would drop its sentence about tracker17's FDR.
- **Confirm or override:** confirm. The pin holds at its source: tracker17's FDR is Settled at version 8 and was written from tracker17's PRD at version 9, SRS at version 8 and SDD at version 23, the versions tracker18's SRS § 3.1 and SDD § 4 carry. The counts hold too: 124 rules, 11 product decisions, 14 exclusions and 41 Examples rows. No carried rule depends on a tracker17 SDD entry that tracker18 changed, other than R-119 to R-123, which are not carried. The owner already confirmed this way of carrying for the SRS (SRS RN-1), and a stopped tracker17 keeps its product folder where it is, so the reference does not break. Reasoning: `products/tracker18/docs/trail/fdr/self_answer-1.md` § 2.1.

### 2.2 Make "tracker18 imports no code from tracker17" a product decision

- **Drafted into the FDR:** `fdr.md` PD-20. tracker18 runs only code in its own copy, and imports
  nothing from tracker17's copy. A change to tracker17's code never changes tracker18's behaviour.
- **Rationale:** SDD § 9 TO-5 copies tracker17's code into tracker18 rather than importing it, and
  "rules out" a package both products import. Its reasons are user-visible. A reader's trace ends at
  tracker18's own code (SRS NFR-9), and tracker17 stays the finished record the instance keeps it
  as. As an SDD trade-off, the CTO could reverse it in a later SDD revision. As a product decision,
  a later change that shares code between the two would have to come back to the Principal PM
  first. That raises its standing, which is why it is drafted and not settled. `fdr.md` RN-13
  records the reasoning.
- **If overridden:** PD-20 is removed, and RN-13 keeps only PD-19. RN-15's drop-line for SDD § 9
  then lists TO-5 with TO-1, TO-3, TO-7 and TO-8, as changing nothing an operator sees. No rule,
  exclusion or example moves.
- **Confirm or override:** confirm, with one addition. PD-20 covers what tracker18 imports and runs as part of itself. It does not cover starting tracker17 as a separate program beside tracker18, which is how R-133 and R-135 are checked (SRS AC-22's owner run-through), and the fold should say so in PD-20 or RN-13, so that a later reader does not take that check as a breach. The draft's reasons hold. There is one more: PD-5 already says a change to tracker17's documents reaches tracker18 only when tracker18's own documents say so, and PD-20 is the same promise for code. Reasoning: `products/tracker18/docs/trail/fdr/self_answer-1.md` § 2.2.

### 2.3 What the FDR says about running the end-to-end tests on Linux

- **Drafted into the FDR:** `fdr.md` PD-8, restated. macOS and Linux are supported, and Windows is
  not. The tracker has been checked on macOS only, and runs on any Linux with Python 3.11 or later.
  The end-to-end tests' Safari leg runs only on a Mac. The FDR names no list of Linux systems the
  end-to-end tests run on, and tracker17's R-120, which named one, is not carried.
- **Rationale:** tracker18 carries tracker17's SDD § 4 RT-3, which says the end-to-end suite runs on
  fewer Linux systems than the tracker, "and RT-4 says which". tracker18's SDD restates RT-4 for its
  four installed browsers, and the restated RT-4 names no Linux system. So the carried sentence now
  points at nothing. That is a gap in the SDD, which is the CTO's document, and this FDR does not
  fill it with a guess. The draft states only what the SRS and SDD do say: the Safari leg runs where
  the machine is a Mac (SRS NFR-11; SDD § 4 TS-1). `fdr.md` RN-3 and RN-4 record the reasoning.
- **If overridden:** with a list of Linux systems, a new rule names them in the instructions, the way
  tracker17's R-120 did, and PD-8 says the end-to-end tests run only there. The SDD's RT-4 would then
  need the same list, through the CTO's `product-sdd` run. If Linux should not be supported at all,
  PD-8 names macOS alone, and OOS-13 widens to every system but macOS. R-139 stays either way.
- **Confirm or override:** confirm, with one addition. The FDR names no Linux list until the SDD gives one, and dropping Linux would break tracker17's carried R-10 and the PRD's "exactly tracker17's features and rules". The SDD gap the draft names now has a home: this run opened `products/tracker18/docs/SDD_open_issues.md` § 2.1 for the CTO. If that round names a list, a later `product-fdr` run adds the rule. Reasoning: `products/tracker18/docs/trail/fdr/self_answer-1.md` § 2.3.

## 3. Raised from downstream — an item raised against the FDR after it settled

None. The FDR has not settled yet.
