# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. A decision none of those inputs states, which
> the run wrote into the decisions document, `architecture_decisions.md`, is still a choice to confirm
> here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-21, to carry item 3.1, because both records are Settled and nothing else beside them
> would bring them back to the Principal Architect. Neither record was edited.

---

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-1 does not name `images/`, which the product root now holds
- **Raised by:** PM — 2026-11-21
- **Which record:** `nfdr.md` § 1.1, QC-1
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. QC-1 lists what the product root holds, names `.behave/` as
  test code outside both units, and says "No other top-level code part exists". The root now also
  holds `images/`: `images/chrome/Dockerfile`, `images/firefox/Dockerfile` and the bash command
  `images/build.sh` that builds both (`ls products/tracker18/images` → `build.sh chrome firefox`). A
  reader checking the root against QC-1 finds a folder the record does not place, and holding a
  shell file, which no unit's language names.
- **Where it shows:** `nfdr.md` QC-1 (lines 57 to 67). The images and their command are what SDD
  § 4 RT-4, § 6 `first-board` *Artifact*, ADR-0008 and QC-87 ask for, so the folder is there by
  design; only QC-1's list has not caught up. The draft for the fold: QC-1 also says the root holds
  `images/`, the two image build definitions and the bash command that builds them, setup tooling
  for the end-to-end suite, outside both units and no part of the tracker, as it says of `.behave/`.
  Whether QC-1's root listing test should then name `images/` is the fold's call.
- **If a document has to be written:** none. The fold is `product-architecture`'s.
- **Answer:** Confirmed, with three additions. Restate QC-1 as drafted: the product root may also hold `images/`, the two image build definitions `images/chrome/Dockerfile` and `images/firefox/Dockerfile` and the bash command `images/build.sh` that builds both, setup tooling for the end-to-end suite, outside both units and no part of the tracker, as it says of `.behave/`. (1) QC-1's trace gains SDD § 3's units paragraph, which at version 7 places `images/` the same way (`products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1), so the two records agree. (2) The root listing test does not name `images/`, and no new test is written. The test already fails on a Python module under `images/`, because the source walk in `tests/conftest.py` skips only `tests/`, `.behave/` and `.venv/` at the root, so such a module would show up as a seventh part. And the build definitions are read by `tests/architecture/test_image_definitions.py`, which fails when the tree holds other than exactly two. QC-1's *verified by* says both, in place of a test of its own. A file in `images/` that is neither Python nor a build definition is caught by no test, and stays a review at `development-design`. (3) The shell file needs a gate named. The project card's `Languages:` now reads `Python, JavaScript, Shell`, so the shell packet applies to `images/build.sh`. § 9's *Outside the layers* bullet names only the Python packet's gates. It gains one sentence: the shell packet's parse gate, `bash -n images/build.sh`, applies, the way the Python compile gate does, with no § 10 row. No record moves. Reasoning: `products/tracker18/docs/trail/architecture/self_answer-28.md` § 3.1.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
