# Security report

Security: clean

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two audit commands in QC-40 (`products/tracker18/docs/nfdr.md` line 327, projected
as the § 10 row at line 816): `uv audit --locked`, typed from the product root, over every package
`uv.lock` fixes; and `uv audit --locked --project .behave`, over every package `.behave/uv.lock`
fixes, since `.behave/` is present. Both ran on 2026-11-21 in the change's worktree, from
`products/tracker18`, with uv 0.11.14 (the uv B-4 already names; nothing was installed).

Before the repairs: the root audit resolved 30 packages and reported "Found no known vulnerabilities
and no adverse project statuses in 29 packages"; the `.behave/` audit resolved 17 and reported the
same for 16. The bookkeeping tool's `normalise` read each output and returned an empty list. uv prints
that `uv audit` is experimental; its output was read all the same.

After the repairs: there were none, so the audit was not run a second time, and the tree the audit
read is the tree this report describes.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

osv-scanner read the two files that resolve the product's own dependencies, `products/tracker18/uv.lock`
(29 packages) and `products/tracker18/.behave/uv.lock` (16 packages), each by `--lockfile`, and exited
0 with an empty result set; `normalise --from osv-scanner` returned an empty list. No lockfile or
manifest of another product was read. Semgrep CE ran with `p/default` over the product path (175 files
scanned) and over each of the seven files the change's diff touches outside it (the change's records
under `journey/tobiishi/`), and reported no finding. gitleaks ran once over the product path (13.96 MB
scanned, exit 0) and once over each of those seven files, with redaction on, and reported no finding.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

Neither the audit nor osv-scanner reported an advisory. The product has no exception record
(`checks/deps/` does not exist), so `find-lapsed` had nothing to read and no entry can have lapsed.

## Exceptions and upkeep rows
none

## Holes in the code
none

The change's code is three test files under `products/tracker18/tests/` (the diff from the merge base
with `main` to the branch's head touches nothing under `products/tracker18/` else): the new layer-6
walk `tests/architecture/test_harness_timers.py`, four calls in `tests/integration/test_timed_run.py`
that now hand the harness a timer, and `tests/integration/test_fresh_clone.py`, where
`STAND_IN_DEADLINE_SECONDS` rises from 4 to 30 and one stand-in test is added. No part of the tracker
(`main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/`) changed.

The threat classes applied were the OWASP Top 10:2025, read against the NFDR's § 2 boundaries B-1 to
B-5 and its § 3 (one operator, loopback only, no identity): the product serves, stores and processes
input, and it ships no skill, prompt or launcher, so the agentic list did not apply. The three phases
were walked: the product's patterns (QC-34's page policy, QC-75's path confinement under `/surface/`,
QC-30's loopback listener) were read first; the change was then compared against them, and it adds no
entry point, no place where outside data arrives and no departure from a pattern; each touched file
was then traced from where data enters to where it is used. The walk reads Python files under the
committed `tests/` folder as syntax trees and starts nothing; the planted-folder tests write only under
pytest's `tmp_path`; the stand-in test runs a script the test itself wrote, in its own temporary
folder. No path carries an attacker's data to a query, a command, a path, a decision or an instruction.
Under the sceptical pass every candidate was a file that only tests, which is an exclusion, and none
reached the floor of 8.

## Not checked
- Semgrep refused one call that named the product path and the seven records together ("Invalid
  scanning root" on the first record, exit 2), and the same when the seven were named together without
  the product path. Each root was then scanned in a call of its own, eight calls in all, every one
  exiting 0; the coverage is the same set of paths, read one call at a time rather than in one.
- Semgrep's product scan reported partial parses of two files, `images/chrome/Dockerfile` (lines
  42 to 46) and `images/firefox/Dockerfile` (lines 49 to 64), so its Dockerfile rules did not read
  those lines in full. Neither file is touched by the change, and QC-87's layer-6 test reads both.
- The suite was not run by this step: it made no dependency bump and no hole fix, and a run proves
  only a change made. The code-integrity report beside this one carries the last full run.
- As QC-40 itself states, neither audit reaches the browser build `.behave/` installs, the end-to-end
  browsers, or the two base images; those stay with the review QC-40 names, and the dated exception
  in force for the `.behave/` Chromium build is RN-20, a Review Note, not an entry a tool reads.
- The NFDR names no *Advisory exception record* (line 1010), so the default record path would apply,
  and `uv audit` reads no record. Nothing was written there on this run, so nothing is owed yet; the
  first exception will be one the audit does not read, as the NFDR already says.
