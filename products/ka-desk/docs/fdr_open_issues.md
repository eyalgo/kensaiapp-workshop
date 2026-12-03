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
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
