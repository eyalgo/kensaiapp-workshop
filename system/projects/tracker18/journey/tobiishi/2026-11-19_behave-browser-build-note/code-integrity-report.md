# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

Clean pass. No test was added or fixed, no code changed and nothing was misplaced. The change adds one
Markdown note and no code. Every review check the plan names holds on the branch, and the full card
passes at the count the plan measured. The note's main figures were checked again against the vendors'
own feeds, and they match.

## Deferrals

None. The newest closing marker, `developer: 2026-11-19_behave-browser-build-note — implementation
complete` (`2875620`), carries no `Deferred:` line and no `Failing:` line.

## What was reviewed

The branch `2026-11-19_behave-browser-build-note` against its merge base with `main`, `62cf923`.
Outside the change's own folder the branch adds one file and changes nothing else:

- `system/projects/tracker18/docs/2026-11-19_behave-browser-build.md`, added by `c118007`
  (`developer: task 1 behave-browser-build-note`), 41 lines.

No file under the product's directory, `products/tracker18/`, changes.

## The intent it was checked against

- `tl_instruction.md`: Task 1, its `#### Deliverables verified by review`, its `#### Held by review`
  and its `#### Verification gate`.
- `change_spec.md`: the Invariants (the characterization contract) and the Structural Goal.
- `docs/fdr.md` was not needed. The change is `Category: nfdr`, `Behaviour: preserving`, and it
  touches no product behaviour.

## Placement (Step 0)

**No new logic.** The change's one code commit, `c118007`, adds a Markdown note to the project's
working records, outside the product root. The note holds no logic for any part to own, and
`tl_instruction.md` § *Project layout* says the same: "No parts table places anything here". The
parts table, `products/tracker18/docs/SDD.md` § 3, was not walked against the note, because nothing
in it is code. No `… — placement` commit was made.

## The tests added or fixed

None. The one deliverable is a written note, and the plan marks it `Verified by review — no test`.
No test could assert what the note says without copying the vendors' feeds into the suite. The plan
gives the existing suite as the characterization contract, and the spec's first Invariant says the
same: "The existing test suite passes unchanged". No existing test touches the note or the files the
Invariants protect in a way this change could make wrong, so no test was wrong.

## Each review criterion, checked on the branch

Each line is a criterion from Task 1's `#### Deliverables verified by review`, with the check run in
this review and what came back.

| Criterion | Check | Result |
|---|---|---|
| The note sits directly in `system/projects/tracker18/docs/`, and the date in its name is the day it was read | listed the folder; read the note's title and its *Read on* section | `2026-11-19_behave-browser-build.md` sits directly in the folder. The title says "read 2026-11-19" and *Read on* says "Read on 2026-11-19". They agree |
| The first section gives the next station's target, or the "none" outcome | read the note's first section | It opens "No Playwright release carries both." It names the newest release checked, `playwright` 1.65.2, and its build, Chromium 159.0.8154.6 |
| The full four-part build the pin installs, with the feed's URL and quoted line | read § *What the pin installs today* | "Chromium **158.0.8127.18**", with the v1.65.1 release-notes URL and the quoted line "Chromium 158.0.8127.18", and the wheel's `browsers.json` agreeing |
| For the "none" outcome, the newest release checked and its build, and each Critical set cited by a line that names a build, never by comparing version numbers | read § *The lowest release that carries both fixes* | 1.65.2 and 159.0.8154.6 are named. The 2026-11-11 set is cited to the branch 157 post, and the 2026-11-17 set to the branch 158 post. Branch 158 and the 159 build are each read as not carrying a set where no line says they do, as the plan's rule says |
| The owner's call is present only for the "none" outcome, names the QC-40 dated exception as the owner's, gives the due date, and grants nothing | read § *The owner's call* against the answer | Present, because the answer is "none". It is due "2026-12-11" and says "This note does not grant the exception, does not take it, and records none" |
| The note names no machine | `git grep -nE '/Users/\|/home/' -- <note>`, and the same grep for the owner's login name, case-insensitive | both exited 1 with no lines. The only repository address in the note is the vendor's own, `microsoft/playwright-python`, which the spec allows |
| The pin, the lock and the scenarios are byte-identical | `git diff --exit-code "$(git merge-base main HEAD)" -- products/tracker18/.behave/` | exit 0 |
| No product file changed | `git diff --exit-code "$(git merge-base main HEAD)" -- products/tracker18/` | exit 0 |
| One note and nothing else, outside the change's own folder | `git diff --name-status "$(git merge-base main HEAD)" -- . ':!system/projects/tracker18/journey/tobiishi/2026-11-19_behave-browser-build-note/'` | one line: `A	system/projects/tracker18/docs/2026-11-19_behave-browser-build.md` |
| The product's main checkout is left as it was | `git status --porcelain` on the main checkout, after this review's suite run and feed reads | 0 lines |

## The note's facts, read again from the vendors' feeds

The plan holds by review that the note's facts come from the feeds and not from memory
(`#### Held by review`). This review read the main figures again on 2026-11-19, in a scratch folder
made with `mktemp -d` and removed from outside it. It installed no browser and wrote nothing under the
main checkout.

- `https://pypi.org/pypi/playwright/json`: the newest release is `1.65.2`, uploaded 2026-11-14. Before
  it come 1.65.1 (2026-11-11) and 1.65.0 (2026-11-09). This matches the note's "The only release newer
  than the pin on the package index is 1.65.2".
- The macOS arm64 wheel of each release, read with `zipfile` and not installed. The `chromium` entry
  of its `browsers.json` reads revision `1254`, `158.0.8127.18` for 1.65.1, and revision `1255`,
  `159.0.8154.6` for 1.65.2. Both match the note.
- The Chrome Stable post of 2026-11-11 (the note's URL) holds the quoted line "The Stable channel has
  been updated to 157.0.8103.78/.79 for Windows and Mac and 157.0.8103.78 to Linux". It lists five
  Critical fixes, CVE-2026-126885, -126895, -126879, -126846 and -126911, which matches the note's
  "five Critical fixes".
- The Chrome Stable post of 2026-11-17 (the note's URL) holds the quoted line "Chrome 158.0.8127.36
  (Linux) 158.0.8127.36/.37 Windows/Mac contains a number of fixes and improvements". It lists six
  Critical fixes, which matches the note's "six". None of the five CVEs of 2026-11-11 appears in it,
  which matches the note's "lists none of the five CVEs of the 2026-11-11 set".

**Not read again:** the two Playwright release-notes pages on GitHub, and the 2026-11-18 Early Stable
and Beta posts. The wheels and the two Stable posts carry the facts the note's answer rests on, and
the others only confirm them.

## The finding

**No issues.** Every review criterion holds, every Invariant the spec states for this step holds (the
suite, the product directory, the `.behave/` files, one note added, the main checkout as it was), and
the note's figures match the feeds. QC-40's two audits are `development-security`'s, as the spec and
the plan say, and this review did not run them.

## Calls made

None.

## The language resolution

- **Python**: step 1 of the chain, `project.md` `Languages:`. The packet
  `languages/python/README.md` was read with its seven concern files: `toolchain.md`, `layout.md`,
  `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md`, and
  `testing_python.md` outside the folder.
- **JavaScript**: step 1 of the chain, `project.md` `Languages:`. The packet
  `languages/javascript/README.md` was read with its seven concern files: `toolchain.md`, `layout.md`,
  `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md` and `environment.md`.
- `arch_defaults.md` and `testing_doctrine.md` were read beside them.

None of them applies to anything this change wrote. The change wrote no Python and no JavaScript and
added no test, so no packet rule, no dependency rule and no rule on unit tests had code to hold. The
bar was resolved and found nothing to apply. It was not skipped.

## Test evidence

- The card's `Test command:`, `uv run --locked --project products/tracker18 pytest
  products/tracker18/tests/`, run through `gate_suite.py run --gate code-integrity`. The evidence
  file was the plan's `## Gate environment inputs` after a fresh check. The CI inventory command
  returned `0` tracked CI files, `git ls-files .github` listed the three issue templates and no
  workflow, and no `` `environment: `` entry or amd64 requirement is recorded in the product's
  `docs/nfdr.md`, `docs/SDD.md` or `docs/adr/`. `KENSAIAPP_GATE_OWNERS_MAC` was unset, so the owner
  had made no ask.
- An earlier run of the test command exited 143 and printed `Environment: owners-mac — no CI`.
  It was this review's first call to the gate tool, and it was cut off by the session's 10-minute
  command limit before the suite finished. It produced no result, and nothing rests on it.
- The run the verdict rests on exited `0`: `3473 passed, 2 skipped in 469.64s (0:07:49)`, the same
  count the plan measured (`3473 passed, 2 skipped`). Its error file was empty.
