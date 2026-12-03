# FDR open issues — ka-desk

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively. This file holds what the
> run could not settle from its inputs: the PRD, the project's finish line and the documents the
> project card's `Source material:` line names, with the SRS and the SDD where the product has them.
> A choice that none of those inputs states stays here for you to confirm, even when the run has
> written it into the decisions document, `fdr_decisions.md`.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-fdr`. It folds your answers into the FDR and drops the resolved items. When nothing is
> left open, `product-fdr` **deletes this file**: no file = the FDR is done.
>
> Your answers are never thrown away. Each time the Principal PM folds them in, it first copies this
> file whole to `docs/trail/fdr/` — so what you decided, and why, stays readable and citable for good.
>
> **§ 3 is the odd one, and worth reading twice.** The Principal PM writes the FDR *and* is the seat
> most likely to raise an item against it later, cutting the same product's documents into seeds. The
> two are different acts at different times, and § 3 keeps the later one visible instead of letting
> it be quietly folded back into § 1 as though the authoring run had asked it.

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-12-03, while
> it answered the UXD's open-issues file (`products/ka-desk/docs/UXD_open_issues.md`). The UXD is the
> experience document the CDO writes from the PRD. Item 2.1 here carries that file's item 2.4: the
> UXD gives the header two more state words, and the FDR's R-26 says "Resting" in both cases. The item
> is not the Principal PM's own draft, and the FDR carries no text for it yet. The run's reasoning is
> `products/ka-desk/docs/trail/uxd/self_answer-1.md`.

---

## 1. Open issues — behavioural questions with no answer yet

None.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 The header reads "No journey yet" or "Not read yet" when none of its three states is true
- **Drafted into the FDR:** nothing yet. This run wrote no FDR text. It proposes that R-26 gains two
  sentences. For a project with no journey (R-24), the header reads "No journey yet". For a project
  whose journey the journey server has not given since the project opened, it reads "Not read yet".
  Neither reads "Resting". With an old reading, the header keeps that reading's word, marked old; it
  does not fall back to "Not read yet". And while the journey server does not give what waits on the
  owner, the header never reads "Resting": it reads "Walk running" when a walk runs, and otherwise
  says the project's state cannot be shown yet. `fdr_decisions.md` D-2 would record these cases beside
  the three words it derives, and the Examples table would gain a row for each.
- **Rationale:** R-26 makes the header read "Resting" whenever nothing waits and no walk runs. D-2
  derives that from the PRD's three words and the project view's order. Two projects meet R-26's test
  and are not resting. A project with no journey is the first: the PRD has the screen say the project
  has no journey yet, rather than show an empty one (PRD § UX Notes, *A project with no journey*; this
  FDR, R-24). A project ka-desk has never read is the second. ka-desk cannot know its state, and
  "Resting" would claim that nothing waits and nothing runs. R-21 already bars a part from reading as
  empty when the server cannot give it, and the header is held to the same truth (PRD § Goals, "The
  screen tells the truth about the disk"). The UXD states these two words (`products/ka-desk/docs/UXD.md`
  UX-I17 and UX-S2). A stand-in confirmed them in the owner's seat
  (`products/ka-desk/docs/UXD_open_issues.md` § 2.4). The SRS's FR-32 carries the same rule, and it is
  raised on `products/ka-desk/docs/SRS_open_issues.md` § 2.1. A stand-in answered that item on
  2026-12-03 and added the last case above: while the server does not give what waits, which is on
  the PRD's gate list, "Resting" claims that nothing waits when ka-desk cannot know, above a part that
  says what waits cannot be shown yet (R-21). That case is not only in builds made before the gate.
  ka-desk follows what each instance's running server gives (SRS NFR-16), each instance's KensaiApp
  core runs its own server, and the SRS's AC-18 tests ka-desk against a server lacking each gated
  capability. The UXD is asked for the same case (`products/ka-desk/docs/UXD_open_issues.md` § 2.7).
  The reasoning is `products/ka-desk/docs/trail/srs/self_answer-2.md`.
- **If overridden:** the header reads "Resting" in all three cases. R-26 and D-2 stay as they are,
  and the UXD's UX-I17 and UX-S2 change back to "Resting".
- **Confirm or override:** confirm, with three additions. First, R-26 states where the two new words
  sit, as the SRS's FR-32 does: "Not read yet" comes before every other word, and "No journey yet"
  comes before "<n> waiting on you", because R-24 puts the no-journey statement in place of the five
  parts, so no waiting part is on screen; then R-26's three words in their order. Second, "what waits
  on the owner" means every kind R-27 counts. When the journey server gives some kinds and not others,
  "<n> waiting on you" counts the items of the kinds it gives. With none of those waiting, the header
  reads "Walk running" when a walk runs, and otherwise says the project's state cannot be shown yet. It
  never reads "Resting" while any kind is not given, as the SRS's RN-23 and the UXD's UX-I17 already
  read it (`products/ka-desk/docs/UXD_open_issues.md` § 2.10). Third, the new sentences rest on R-21,
  R-24 and the PRD's goal "What waits on the owner is never missed" (PRD § Goals), and D-2 records
  them as the stand-in's answer, not the owner's, as the SRS's RN-23 does. The PRD's goal "The screen
  tells the truth about the disk" is about a change showing up live and carries little of this. The
  reasoning is in `products/ka-desk/docs/trail/fdr/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.2 The FDR has not read the PRD's version 6: PD-7 and R-44 fall short of it
> **No producing run wrote this item.** A `companion-self-answer` run raised it on 2026-12-03, while it
> answered item 2.1 of this file. The FDR's `Inputs read:` line names the PRD's version 5, and the PRD
> is now at version 6. The item is not the Principal PM's own draft, and the FDR carries no text for
> it yet. The run's reasoning is `products/ka-desk/docs/trail/fdr/self_answer-1.md`.

- **Drafted into the FDR:** nothing yet. This run wrote no FDR text. It proposes three changes. (a)
  PD-7 reads: the approved look of 2026-11-19 and its three reference screens are the owner's
  approved input to ka-desk's experience. The UXD states the experience and the design language
  records the visual call, both written from the approved look, and neither departs from it without
  the owner's word. Whether the running app matches it stays the owner's sign-off. (b) R-44 also
  bars the move between the press and the journey server first reporting its run, as the PRD now
  states. RN-20's "meeting that is the architecture's" then covers only how that is met. (c) The
  `Inputs read:` line names the PRD's version 6.
- **Rationale:** the PRD's version 6 replaced its sentence that the approved look is the
  experience's statement, with no separate experience document (PRD § UX Notes, *The look is the
  approved look*; `trail/prd/cycle-6.md` § 2.1, the stand-in's answer). PD-7 still says the approved
  look "is the statement of ka-desk's experience" and that this document does not restate it. The
  project card's `Definition:` is now `full`, and the UXD exists. The same version states, under
  *A move was asked for*, that the move is not offered again "nor between the press and the server
  first reporting that run" (`trail/prd/cycle-6.md` § 2.2). R-44's text offers the move again as
  soon as the server says no run is going, which in that window it does; only RN-20 says the gap must
  not open. The rest of the PRD's version 6, a dead move offered again and no separate state for
  KensaiApp being missing, the FDR already holds (R-44, RN-20; R-101, OOS-15), because the PRD took
  both from this FDR's own answers.
- **If overridden:** PD-7 and R-44 stay as they are. The FDR then says the approved look is the
  experience's statement where the PRD says the UXD states it, and R-44 says less than the PRD on a
  second press.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
