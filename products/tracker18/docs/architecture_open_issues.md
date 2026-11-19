# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the SRS, the SDD
> and the FDR.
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

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-62's three rows are gated at "suite", and the suite runs none of their commands
- **Raised by:** PM — 2026-11-19
- **Which record:** NFDR § 10, the verification map's three QC-62 rows (formatting, lint, types)
- **Tracked by:** none — no seed in the pool carries it
- **What it blocks:** QC-62 itself. A green suite says nothing about formatting, lint or types, so a
  tree that fails `ruff format --check .` passes every gate § 10 names for it.
- **Where it shows:** § 10's preamble defines "Suite" as the green suite run with the project card's
  `Test command:`, which runs `pytest tests/` and `pytest tests/e2e/` (`docs/nfdr.md`, the
  verification map's preamble). The three QC-62 rows give `ruff format --check .`, `ruff check .` and
  `mypy main.py errors.py domain application persistence web` and are gated at "suite"
  (`docs/nfdr.md:689-691`). No test under `tests/` runs any of the three: `grep -rn "ruff\|mypy"
  tests` finds only the dev-group pin check in `tests/architecture/test_pins.py` (lines 63 and 66).
  It failed in practice: `ruff format --check .` reported a file the formatter would change while the
  suite passed, 3482 passed and 2 skipped. Either the rows name a gate that does run the commands, or
  the suite gains a test that runs them; which one is the record's call.
- **If a document has to be written:** none — the change is to § 10's rows, or to what the suite holds.
- **Answer:** point the records. The owner, 2026-11-19: "point the records." The three QC-62 rows name a gate that really runs `ruff format --check .`, `ruff check .` and the `mypy` line; the suite gains no test for them. Which gate that is stays this record's to say when it folds the item.

### 3.2 § 9 says the Behave README scenarios still clone the commit, and they no longer do
- **Raised by:** PM — 2026-11-19
- **Which record:** NFDR § 9, the bullet *The Behave README scenarios' copy is held to the same rule*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-19_behave-readme-scenarios-build-their-own-copy`
- **What it blocks:** nothing is built on it; the record is false as it stands. A reader of § 9 is
  told the scenarios check the last commit's README, when they check the edit in hand.
- **Where it shows:** the bullet's sentences "**The scenario still clones the commit.**
  `clone_repository` reads `git rev-parse --show-toplevel` and `git rev-parse HEAD`, clones that
  repository and checks that commit out, so a scenario checks the last commit's README, not the edit
  in hand." (`docs/nfdr.md:578-581`), and the bullet's own "When that change lands, this bullet drops
  this sentence." `.behave/features/readme_copy.py` now builds the copy from the index's listing less
  the listed files missing on disk, makes it a repository in the scratch folder and clones that:
  `grep -n "rev-parse" .behave/features/readme_copy.py` prints nothing, and from `.behave`,
  `uv run --locked behave` passes 11 features and 17 scenarios, among them
  `the_readme_copy_is_built_from_the_files_on_disk.feature` and the tracker17 scenario. The
  bullet's last sentences, that no commit-time check catches a read here because
  `check_test_isolation.py` does not match `readme_copy.py`, still hold. The module docstring now
  says a scenario never runs in, writes to or changes the checkout; building the copy reads the
  checkout's index and files, which the bullet's rule asks for.
- **If a document has to be written:** none — the bullet drops the sentences above, as it says it will.
- **Answer:** drop them, and put the rule in the present tense. The bullet drops the four sentences from "**The scenario still clones the commit.**" to "When that change lands, this bullet drops this sentence.", the one naming who changes `readme_copy.py` among them, because it named the owner of a change that has now landed. "So the copy is to be built from the files on disk" becomes "So the copy is built from the files on disk". The rest stays: the one difference from the fresh-clone test's copy, the scenario failing with no `git` or no repository, the commit-time check that does not match `readme_copy.py`, and no § 10 row. The Review Notes and the header lines that record the old read stay as history. Checked against `.behave/features/readme_copy.py` on 2026-11-19: no `rev-parse` and no `HEAD` read; `clone_repository` copies `git ls-files` less the files missing on disk into a repository of its own and clones that. Reasoning in `docs/trail/architecture/self_answer-19.md`.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
