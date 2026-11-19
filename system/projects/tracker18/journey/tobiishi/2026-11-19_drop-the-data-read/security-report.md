# Security report

Security: clean

**Change:** `2026-11-19_drop-the-data-read` (project tracker18). **Branch head reviewed:** `5e60fdd`,
the code-integrity commit. **Diff reviewed:** `main...HEAD`, one product file,
`products/tracker18/tests/integration/test_fresh_clone.py` (14 lines removed, three docstrings
rewrapped), and two journey records outside the product path, `changelog-report.md` and
`code-integrity-report.md` in this change's folder. The product sits inside the instance, so the
code worktree and the pipeline worktree are one.

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two commands (`products/tracker18/docs/nfdr.md` § 2, QC-40, and its § 10 row for
QC-40): `uv audit --locked` from the product root, and `uv audit --locked --project .behave` from the
same root, since `.behave/` is present. Both ran in the code worktree at `products/tracker18/`, over
the whole set each lock file fixes.

- Root: exit 0 — "Resolved 14 packages … Found no known vulnerabilities and no adverse project
  statuses in 13 packages". `normalise` read it and returned an empty list.
- `.behave/`: exit 0 — "Resolved 17 packages … Found no known vulnerabilities and no adverse project
  statuses in 16 packages". `normalise` read it and returned an empty list.

No repair was made, so there is no after-repair run: the before state is the final state.

## Scanners
- osv-scanner: 2.7.0 — found nothing (two lockfiles scanned, `uv.lock` with 13 packages and
  `.behave/uv.lock` with 16; `normalise --from osv-scanner` returned an empty list for each)
- Semgrep CE: 1.182.0 — found nothing (`p/default`, exit 0, 0 results and 0 errors over
  `products/tracker18` and over the two touched journey records)
- gitleaks: 8.30.1 — found nothing (three runs, exit 0 each: the product path, ~12.45 MB scanned,
  and each of the two touched journey records)

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

## Exceptions and upkeep rows
none. The product has no exception record (`checks/deps/` is absent) and the instance has no
`system/upkeep.md`; neither was needed, since no advisory was reported.

## Holes in the code
none.

Threat lists applied, per `prompts/rich.md` § *First, decide which threats this product has*: the
product is code that serves and stores input (a loopback web tracker), so the OWASP Top 10:2025 list
was applied. The NFDR's boundaries were read first: § 2 *Security* (B-1 the listener, B-2 the saved
data at start, B-3 typed text shown back, B-4 setup, B-5) and § 3 *Authentication & access control*
(not applicable: one operator, loopback `127.0.0.1:8018`, no sign-in). The agentic list does not
apply: the change touches no skill, prompt or launcher.

The three phases over the diff:

1. *Context* — the file is a layer-2 integration test (NFDR § 9, the fresh-clone bullet) that
   clones a copy of the repository into a temporary folder, starts the tracker there and reads its
   first line and first page. It is test code; the rest of the product's validation and path
   patterns are untouched.
2. *Comparison* — the change adds no entry point, no place where outside data arrives, and no tool
   grant. It removes `_data_state`, the two lines that captured the operator's `data/` before the
   run, and the closing assertion that compared it after; and it rewraps three docstrings without
   changing their words.
3. *Assessment* — no data path changes. What was removed was a read of the operator's saved tasks by
   a test; its removal narrows what the test touches and opens nothing. The product code the test
   exercises (`main.py`, `persistence/`, `web/`) is not in the diff.

Sceptical pass: every candidate is in a file that only tests, which `prompts/rich.md` § *The
sceptical pass* drops. No candidate reached the floor of 8. Nothing on `main` that the trace passes
through was found: the trace stays inside the test file.

## Not checked
none. Both audits, all three scanners and the diff review ran to completion. The suite was not run by
this step because nothing was fixed or bumped to prove; the code-integrity step's green run
(3482 passed, 2 skipped, exit 0, `code-integrity-report.md`) is the last suite run on this head.
