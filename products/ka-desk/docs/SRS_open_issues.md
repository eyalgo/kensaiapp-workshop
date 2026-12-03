# SRS open issues — ka-desk

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-12-03, while
> it answered the UXD's open-issues file (`products/ka-desk/docs/UXD_open_issues.md`). The UXD is the
> experience document the CDO writes from the PRD. Item 2.1 here carries that file's item 2.4: the
> UXD gives the header two more state words, and the SRS's FR-32 says "Resting" in both cases. The
> item is not the CTO's own draft, and the SRS carries no text for it yet. The run's reasoning is
> `products/ka-desk/docs/trail/uxd/self_answer-1.md`.

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

### 2.1 The header reads "No journey yet" or "Not read yet" when none of its three states is true
- **Drafted into the SRS:** nothing yet. This run wrote no SRS text. It proposes that FR-32 gains two
  sentences. For a project with no journey (FR-31), the header reads "No journey yet". For a project
  whose journey the journey server has not given since the project opened, it reads "Not read yet".
  Neither reads "Resting". AC-21 then tests all five words, not three.
- **Rationale:** FR-32 makes the header read "Resting" whenever nothing waits and no walk runs. Two
  projects meet that test and are not resting. A project with no journey is the first: the PRD has the
  screen say the project has no journey yet, rather than show an empty one (PRD § UX Notes, *A project
  with no journey*; this SRS, FR-31). A project ka-desk has never read is the second. ka-desk cannot know
  its state, and "Resting" would claim that nothing waits and nothing runs. FR-29 already bars a part
  from reading as empty when the server cannot give it, and the header is held to the same truth (PRD
  § Goals, "The screen tells the truth about the disk"). The UXD states these two words
  (`products/ka-desk/docs/UXD.md` UX-I17 and UX-S2). A stand-in confirmed them in the owner's seat
  (`products/ka-desk/docs/UXD_open_issues.md` § 2.4). The FDR's R-26 carries the same "else Resting"
  rule, and it is raised on `products/ka-desk/docs/fdr_open_issues.md` § 2.1. One case neither word
  covers: before the server gives what waits, which is on the PRD's gate list, "Resting" claims that
  nothing waits when ka-desk cannot know. The first release that meets the PRD comes after that gate
  (PRD § Success Metrics, its opening paragraph), so the case reaches only builds made before it. This
  round may state it or leave it.
- **If overridden:** the header reads "Resting" in both cases. FR-32 and AC-21 stay as they are, and
  the UXD's UX-I17 and UX-S2 change back to "Resting".
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the SRS

None.
