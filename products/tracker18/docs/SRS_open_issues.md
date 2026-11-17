# SRS open issues — tracker18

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

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-11-17, in the
> CDO's seat, while answering `products/tracker18/docs/UXD_open_issues.md` § 2.5, to carry item
> § 2.1 below. `product-srs` has no record of writing it. It exists because that answer confirms
> that the page shown when the saved data cannot be read (the UXD's UX-S9) carries neither the pause
> control nor the theme control. The settled SRS asks for both on every screen and every page
> (FR-48, FR-57, FR-59, § 5.1, AC-25), so the two documents now disagree about one page. The UXD's
> reasoning is in `products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.5.

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

### 2.1 The pause and theme controls are on every page except the one shown when the saved data cannot be read
- **Drafted into the SRS:** nothing yet. The run that raised this writes no SRS. What it hands the
  CTO to write: FR-48, FR-57, FR-59, § 5.1 and AC-25 say "every page but the page shown when the
  saved data cannot be read" where they now say "every screen" or "every page". That page carries
  no motion that runs past five seconds. It shows the theme that follows the machine's light or dark
  setting, and it honours the machine's reduced-motion setting. One acceptance check is added, or
  AC-7 is extended: with unreadable saved data, that page shows neither control, nothing on it is
  still moving five seconds after it started, and the saved data's bytes are unchanged afterwards.
- **Rationale:** The display choices are kept in the saved data (DR-7). On that page the saved data
  cannot be read, and the tracker never writes to data it could not read (AC-7). A broken display
  choice is itself one of the ways the data becomes unreadable (DR-8). So a pick made on that page
  has nowhere to be kept, and a saved pick cannot be trusted there. The pause control is required
  only where motion runs past five seconds: WCAG 2.2 success criterion 2.2.2 asks for a way to pause
  only motion that starts on its own, lasts more than five seconds and sits beside other content
  (re-read at `https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html` on 2026-11-17).
  The instance's own limit, `motion-can-pause` in `system/experience/visual_restrictions.md`,
  reaches only "every screen with motion that runs past five seconds". RN-7's reason for putting the
  control on every screen, that a screen without it would leave its motion unpaused, does not apply
  to a page with no long motion. The SRS's own open question on which screens "every screen" covers
  already says that the UXD names the screens.
- **If overridden:** the UXD's answer moves instead. UX-S9 would show both controls, working for the
  open page only and saving nothing. Each control would then have to say in words that the choice is
  not kept, and FR-52 and FR-59, which say a choice holds across page loads, would need the same
  exception for that page. The UXD's companion item § 2.5 records this alternative.
- **Confirm or override:** confirm, with three additions. First, the same exception reaches FR-52's
  "on every screen", FR-59's "the pick holds … across page loads" and FR-63. On that page the saved
  display choices are not read or applied. The page follows the machine's light or dark setting and
  its reduced-motion setting, even when a theme pick or a pause was saved before the data became
  unreadable. Second, AC-7 is extended rather than a new criterion added. In each of its runs, one
  per kind of break, a theme pick opposite to the machine's setting and a pause are saved first. The
  page then shows neither control, shows the theme the machine's setting gives, has nothing still
  moving five seconds after it started, and leaves the saved data's bytes unchanged. AC-7's covers
  line gains FR-48, FR-57, FR-59 and FR-63. Third, RN-7 states the exception and its reason: a page
  with no long motion leaves the pause control nothing to still. FR-45, FR-62 and NFR-15 still reach
  that page, and NFR-15's both-themes check reaches it through the machine's setting. Reasoning:
  `products/tracker18/docs/trail/srs/self_answer-2.md` § 2.1.

## 3. Raised from downstream — an item from a seat that did not write the SRS

None.
