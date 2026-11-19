# Security report

Security: clean

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two audit commands: `uv audit --locked`, typed from the product root, and `uv audit --locked --project .behave` where `.behave/` is present (`products/tracker18/docs/nfdr.md` § 2 *Security*, QC-40's *verified by:* tail, and § 10's QC-40 row). `.behave/` is present on the branch, so both ran, in the change's worktree at `products/tracker18/`, on uv 0.11.14, before any repair. Neither found anything, so no repair was made and there was nothing to re-run after.

- The root audit resolved 14 packages and printed `Found no known vulnerabilities and no adverse project statuses in 13 packages`.
- The `.behave/` audit resolved 17 packages and printed `Found no known vulnerabilities and no adverse project statuses in 16 packages`.
- `normalise` read each pair of output files and returned an empty list for both.

uv prints a warning that `uv audit` is experimental and may change without warning. That is the tool's own notice, not a failure; both commands exited 0.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

osv-scanner read the two files that resolve the product's own dependencies, `products/tracker18/uv.lock` (13 packages) and `products/tracker18/.behave/uv.lock` (16 packages), as two `--lockfile` arguments in one call; `normalise --from osv-scanner` returned an empty list. Semgrep scanned 126 git-tracked files under `products/tracker18/` and the six files the diff touches outside it, with 291 rules run, 0 findings and 0 errors. gitleaks ran once on `products/tracker18/` and once on each of the six touched files, seven runs, each exiting 0 with an empty report.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

## Exceptions and upkeep rows
none. The product has no exception record and the instance has no `system/upkeep.md`; neither was needed, so neither was created.

## Holes in the code
none.

The diff from `main` to the branch's head adds six files and changes no other: one dated note, `system/projects/tracker18/docs/2026-11-19_behave-browser-build.md`, and five records in the change's own folder (`change_spec.md`, `change_design.md`, `tl_instruction.md`, `changelog-report.md`, `code-integrity-report.md`). No file under `products/tracker18/` changes, so no path from the change reaches the product's code, and no hole already on `main` lies on a trace from it.

Threat lists applied:

- The product is code that serves, stores and processes input (NFDR § 2 boundaries B-1 to B-5, § 3 loopback-only), so the OWASP Top 10:2025 list is the product's. It was applied to the change's trace into the product, which is empty: the change adds no entry point, no place where outside data arrives, no file operation, no query, no command and no configuration.
- The six touched files are Markdown. Each was read to decide whether anything loads it as instructions. The five change-folder records are pipeline records already consumed by the steps that read them. The dated note is a record the next station reads to take its target from, so it was read under the agentic list (ASI01 goal hijack, ASI07 trusting another run's file as authority). It carries version numbers, dates, vendor URLs and short quoted release-note lines, and names no command, no path to write, and no instruction. Its one request is addressed to the owner and recorded as the owner's call, and its "lowest release" answer is "none carries both", so nothing in it steers the next station to move a pin to any value. Confidence that an attacker can reach harm through it: 2 of 10, below the floor of 8, so it is not counted.

## Not checked
- The browser build `.behave/`'s pinned `playwright` installs (Chromium 158.0.8127.18, per the change's own note). The NFDR says the audit reaches neither that build nor the four end-to-end browsers (QC-40's *verified by:* tail), and osv-scanner reads lockfiles, not browser builds, so no scanner in this run covers it. This is the subject of the change itself: the note records the two Chrome Critical sets, finds no Playwright release that carries both, and puts the QC-40 dated exception to the owner, due 2026-12-11. That question is the note's, not this review's, and it is already on the branch.
- The suite was not run in this step. It runs here only to keep a dependency bump or a hole fix, and the run made neither. The code-integrity step before this one ran the full card through the gate tool on the same head (`code-integrity-report.md`).
