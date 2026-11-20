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

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write the SRS

### 3.1 NFR-11 and NFR-13 still name Edge and the machine's installed browsers
- **Raised by:** Principal Architect — 2026-11-20
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** The owner ruled on 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) that the end-to-end layer's Chrome, Edge and Firefox come from a container image, not from the machine's own installs, that Safari stays the Mac's own, and that Edge is dropped from the suite and from the supported browsers if its image does not set up without trouble on Apple-silicon Macs. Measured on 2026-11-20, it does not: Edge's image is published for amd64 only, and under emulation on an Apple-silicon Mac Edge opened a session only in an unsupported single-process mode. ADR-0008 records it and supersedes ADR-0005 (`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`). The supported browsers are now Chrome, Firefox and, on a Mac, Safari. Two points of the new design still wait on the owner, on the architecture companion: how the images are named and kept current (§ 1.1, which may move SRS NFR-11's reading of "current"), and how the suite reaches the container runtime (§ 1.2). Edge's removal does not wait on either.
- **Where it shows:** `SRS.md` § 4.6 NFR-11 ("each of the four browsers NFR-13 names"), § 4.7 NFR-13 (the supported browsers), § 8's first and third rules and AC-2 ("each of the four browsers"), FR-44 where it names what the test setup fetches, and § Open Questions, the first item, which ADR-0008 now answers for Edge on a Mac. Also § 5.3's *At setup* line, which says "The four browsers the end-to-end layer drives are installed on the machine". Under ADR-0008 and the SDD at version 4 (§ 4 RT-4), nobody installs Chrome or Firefox on the machine. A setup command builds their images, fetching a base image and the vendors' current browser packages and drivers, and the browsers and drivers are not declared dependencies. What the machine needs instead is a container runtime. And § 8's second rule, AC-32 and RN-11, which each say "any one of the four" or "each of the four". *(This field was extended on 2026-11-20 by the companion-self-answer run on the FDR companion, `products/tracker18/docs/trail/fdr/self_answer-2.md`; until then it ended at the Open Questions item.)*
- **If a document has to be written:** None. These requirements narrow to three browsers, through `product-srs`. The PRD narrows first, on its own companion.
- **Answer:** Narrow the SRS to Chrome, Firefox and, on a Mac, Safari, in this round, on the owner's
  ruling of 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) and the
  measurement ADR-0008 records. Do not wait for the PRD's own item (`PRD_open_issues.md` § 4.1) to
  fold: the ruling already decided it, and the SRS can be worded correctly from the ruling alone. The
  fold:
  1. **NFR-13.** The supported browsers are the current release of Chrome, Firefox and Safari on a
     desktop computer, with Safari where the machine is a Mac. Its trace names PRD § UX Notes, *Where
     people use it*, as the owner's ruling narrows it, and names the ruling.
  2. **The count, everywhere it appears.** NFR-11, § 8's three rules, AC-2, AC-32 and RN-11 say "the
     browsers NFR-13 names" or "any one of them" where they now say "the four". NFR-11's reading of
     "current" stays as the owner confirmed it (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6).
     The architecture companion's § 1.1 is now answered and moves no SRS line: a run on a browser
     older than the vendor's current release does not meet NFR-11, and its release line shows it. The
     trace tags that call the PRD's paragraph "the four-browser paragraph" (NFR-11, NFR-13, NFR-16,
     § 8) name it "the supported-browsers paragraph".
  3. **§ 5.3, *At setup*.** Replace the sentence saying the four browsers are installed on the machine.
     Nobody installs a browser on the machine for the end-to-end layer. A setup step, run with the
     network on, fetches the current Chrome and Firefox releases and their drivers from the vendors'
     public sources, which need no account, key or sign-up (C-2). Safari is the Mac's own. The
     browsers and their drivers are not declared dependencies, so C-8 does not fix them: NFR-11 asks
     for the current release. How they are fetched and run is the SDD's (§ 4 RT-4).
  4. **FR-44.** Its second line keeps its words and adds one more thing the instructions state: how
     to bring the end-to-end browsers up to their current release before a run.
  5. **§ Open Questions.** Remove the first item. The SDD has settled how the released browsers are
     driven (§ 4 RT-4, TS-1), and Edge is no longer among them.
  6. **A review note** records the narrowing and its grounds: the ruling; the measurement (Edge's
     image is published for amd64 only, and Microsoft publishes no Edge for arm64 Linux, both re-read
     on 2026-11-20); and that Edge returns only through a new change that starts at the PRD.

  Reasoning: `products/tracker18/docs/trail/srs/self_answer-3.md` § 3.1.
