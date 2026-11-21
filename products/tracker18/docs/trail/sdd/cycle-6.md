# SDD open issues — tracker18

> Companion to `SDD.md`. The CTO wrote the SDD; this file holds what that run could not settle from
> its inputs (the PRD, the SRS, the UXD, and any context or constraints), and the calls that are the
> CPO's or the CDO's to make. An item whose call is the CPO's or the CDO's carries that seat's
> `Seat:`; an item whose call is the CTO's carries `cto` or no `Seat:` field.
>
> **Answer inline** — fill each **Answer** / **Confirm or override** / **Keep or re-cut** /
> **Your call** slot — **commit this file**, then re-run `product-sdd`. It folds your answers into
> the SDD and drops the resolved items. When nothing is left open, `product-sdd` **deletes this
> file**: no file = the SDD is done.
>
> Your answers are never thrown away. Each time `product-sdd` folds them in, it first copies this
> file whole to `docs/trail/sdd/` — so what you decided, and why, stays readable and citable for good.
>
> **An item may name the seat that answers it.** Any item in any section carries an optional
> `- **Seat:** <seat>` field beside its other fields. Its value is the name of the agent whose posture
> answers the item — `cto`, `cpo` or `cdo`. An item with no usable value is answered in the seat of
> the skill that produced this file.
>
> **§ 5 names a raiser from outside the SDD's lanes entirely.** It is a seat that never held a lane
> in the SDD, reading it after it settled and finding something only the SDD can fix.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-21, to carry item 5.1, because the SDD is Settled and nothing else beside it would
> bring it back to the CTO. The SDD itself was not edited.

---

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 § 3's units frame does not place `images/`, and the card's `Languages:` line names no shell
- **Raised by:** PM — 2026-11-21
- **Seat:** cto
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. § 3's paragraph under *The units* places `main.py`,
  `errors.py`, `pyproject.toml`, `uv.lock` and `tests/` in the root unit's frame, and says the card's
  `Languages:` line reads `Python, JavaScript` for the units table and the card to agree. The product
  now also holds `images/`, with the two image build definitions and one bash file, `images/build.sh`
  (`ls products/tracker18/images` → `build.sh chrome firefox`). Neither the frame nor the `Languages:`
  line names them, so a reader resolving a language for `images/build.sh` finds none on the card and
  has to resolve it from the file's extension.
- **Where it shows:** `SDD.md` § 3, *The units* (lines 236 to 252). The folder is what § 4 RT-4 and
  § 6 `first-board` *Artifact* ask for: the build definition for each of the two browser images and
  the one command that builds them.
- **If a document has to be written:** none. The fold is `product-sdd`'s: § 3 places `images/` in
  the root unit's frame, or says where it sits outside both units, and says whether its bash command
  makes the card's `Languages:` line name `Shell`. Writing the card itself is `product-card`'s.
- **Answer:** `images/` sits at the product root outside both units, as `.behave/` does: setup
  tooling for the end-to-end suite, no part of the tracker, and no unit row. The root unit's frame
  does not place it. The frame places what the Python packet's layout gives a package root,
  `main.py`, `errors.py`, `pyproject.toml`, `uv.lock` and `tests/`, and a folder holding two image
  build definitions and one bash command is not in that layout. It holds no Python module, so QC-1's
  root listing test passes as it stands. No part lives in `images/`, so the units table keeps its two
  rows. Yes, the bash command makes the card's `Languages:` line name `Shell`: § 3 should say the
  line reads `Python, JavaScript, Shell`, with `Shell` for `images/build.sh`, which the shell packet
  governs, and with no unit row for it, and that a `product-card` run writes the card, as it did for
  the first two. The reasoning is in `products/tracker18/docs/trail/sdd/self_answer-6.md` § 5.1.

**How it closes.** `product-sdd` folds it on its next run like every other item in this file, and
the trail copy and the delete-when-empty behaviour are unchanged.
