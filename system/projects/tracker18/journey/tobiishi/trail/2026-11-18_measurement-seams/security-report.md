# Security report

Security: clean

**Change:** 2026-11-18_measurement-seams (tracker18) — the timed-run harness takes its measurements
handed in. **Branch head reviewed:** `f7ed103` (the code-integrity commit), against its merge base
with `main`, `fe5c8cf`. Every product path below is relative to the product root,
`products/tracker18/`. No dependency was bumped and no hole was fixed, so no suite run was owed and
the gate tool was not called: the report carries no `Environment:` bullet of its own.

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two commands (QC-40, `docs/nfdr.md` lines 305–330, *verified by:* "the two audit
commands, over the whole set each lock file fixes, run by `development-security` on every change"):
`uv audit --locked` from the product root, and `uv audit --locked --project .behave` where `.behave/`
is present, which it is. Both ran in the `code_worktree`, at uv 0.11.14, before the review and over
the whole resolved set each lock file fixes:

- `uv audit --locked` — exit 0; "Found no known vulnerabilities and no adverse project statuses in
  13 packages". `normalise` read it as an empty list.
- `uv audit --locked --project .behave` — exit 0; "Found no known vulnerabilities and no adverse
  project statuses in 16 packages". `normalise` read it as an empty list.

No repair was made, so there is no after-repair run to report: the audit's state at the branch head
is the one above. uv prints that `uv audit` is experimental (the NFDR's RN-13 says this and says what
to do when its output cannot be read); this run's output was read without trouble.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

osv-scanner read the two files that resolve the product's own dependencies, `uv.lock` (13 packages)
and `.behave/uv.lock` (16 packages), each by `--lockfile`; exit 0, and `normalise --from osv-scanner`
read it as an empty list. tracker17's lockfiles beside it in the repository were not given to it.
Semgrep CE ran with `p/default` over the product path and the seven files the diff touches outside
it (the change's own records under the journey), scanned 127 paths, exit 0, 0 results, 0 errors.
gitleaks ran once over the product path and once over each of those seven files, redaction on;
every run exit 0 with 0 findings.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | — | — | — | neither the audit nor osv-scanner reported one | — |

## Exceptions and upkeep rows
none. The product has no exception record and the instance has no upkeep register, and this run
created neither, because no advisory needed an exception. For the PM's foresight only, not as an
item: the NFDR names no *Advisory exception record* line (its RN-13 says so, and that `uv audit`
reads no record), so the first exception a later run writes will land at the default path and be
reported as one the audit does not read.

## Holes in the code
none.

What was read: the branch diff against `main` through both files it touches in the product,
`tests/timed_run.py` and `tests/integration/test_timed_run.py`, and the paths traced from it. The
change gives `main` sixteen keyword-only inputs, one per timed action, each defaulting to the
harness's own measurement, threads them through the eight `_run_*` block runners, and replaces the
four `monkeypatch.setattr(harness, …)` sites with those inputs. Its one entry point is
`if __name__ == "__main__": sys.exit(main())` (`tests/timed_run.py:2085`), which passes nothing and
reads no `sys.argv`; the only other callers are the tests. The `directory` the run writes under is
either the caller's or a `tempfile.TemporaryDirectory`, now held by a `contextlib.ExitStack` and
removed the same way the former `with` block removed it. No outside data — no request, no file the
operator did not write, no argument — reaches the new inputs or the paths built from `directory`,
so no trace ends at a use an attacker's data could reach.

Threat lists applied: the OWASP Top 10:2025 (the product serves and stores input, NFDR § 2
boundaries B-1 to B-5), read against the touched files — none of the ten has a path here, because
the change touches no serving, storing or parsing code; the loopback-only boundary of NFDR § 3 is
untouched. The agentic list (ASI01–ASI10) was considered and does not apply: the product holds no
skill, prompt or launcher, and the change adds none. Candidates from the scanners: none. Candidates
from the reading: none scored; the two files are a test module and a harness that only runs tests,
which the lens's exclusions drop, and the reading above found no path for them to hide.

## Not checked
none. Both audits ran, all three scanners ran, every touched file was read, and no suite run was owed
(no bump, no fix).
