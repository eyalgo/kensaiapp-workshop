# Security report

Security: clean

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two audit commands (`products/tracker18/docs/nfdr.md` § 2 *Security*, the supply-chain
paragraph QC-39/QC-40 carry, and § 10's QC-40 row): `uv audit --locked`, typed from the product root,
over every package `uv.lock` fixes, and `uv audit --locked --project .behave`, over every package
`.behave/uv.lock` fixes. Both ran in the change's code worktree at the product root, at the branch's
head. Before repairs: the root audit resolved 32 packages and reported "Found no known vulnerabilities
and no adverse project statuses in 31 packages"; the `.behave` audit resolved 17 packages and reported
the same over 16. `normalise` read each output as an empty list. No repair was made, so there was no
after-repair run to differ from it: the audit reports no advisory on this branch. (`uv audit` prints a
warning that it is experimental; its output was read without trouble.)

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

osv-scanner scanned the two dependency sets that resolve the product's own dependencies, `uv.lock`
(31 packages) and `.behave/uv.lock` (16 packages), each by `--lockfile`; `normalise --from osv-scanner`
read its output as an empty list. Semgrep's `p/default` rule set ran over the product path and the nine
change records the diff touches outside it, with 0 results; it warned that it only partially parsed the
two browser image definitions under `products/tracker18/images/chrome` and `images/firefox` (a parser
warning, not a failed run; neither file is in the change's diff). gitleaks ran once over the product path
and once over each of the nine touched files outside it, 0 findings in each run.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

## Exceptions and upkeep rows
none

## Holes in the code
none.

What was applied. The product is code that serves, stores and processes input (a loopback web
service, NFDR § 3), so the OWASP Top 10:2025 list was the lens: A01/A07 access control and
authentication, A05 injection and path traversal, A04 cryptographic failures, A08 code run from data,
A02/A09 secrets and sensitive data in output, A06/A10 checks that fail open. The change holds no
skill, prompt or launcher, so the agentic list did not apply.

What the diff is. Every file the change touches under the product is in `tests/e2e/`, `tests/unit/`
or `tests/integration/`: the end-to-end harness (the browser port and its two adapters, the target,
matching and waiting helpers, the per-test tracker and its port registry, the loopback proxy) and the
tests that drive it. No file under `main.py`, `errors.py`, `domain`, `application`, `persistence` or
`web` changed, and the trace from the harness into the product reaches only `main.start`, which the
change did not touch, so no hole already on `main` lies on the change's path.

Candidates read and dropped in the sceptical pass, each scored below the floor of 8:
- `tests/e2e/way_across.py` — the proxy listens on the machine's loopback at an ephemeral port for
  the length of a container leg and forwards only to a port the registry holds open, which is a
  tracker the run itself started on the loopback. A local process that reached it gains nothing it
  could not reach by connecting to that tracker's loopback port directly. Test-only file, loopback
  trust boundary; score 2.
- `tests/e2e/tracker_ports.py` `split_address` and `way_across.py` `_origin_form` — the forwarded
  path is taken from the request line as the browser wrote it and sent to the tracker in origin form.
  The request line has already been split on CRLF and on spaces, so no header line can be smuggled
  in through it, and the only receiver is the run's own tracker. Score 2.
- `tests/e2e/tracker_child.py` — the port is read from a command-line argument. Command-line
  arguments are trusted (an exclusion); the caller is `Trackers.start`, which hands a port it probed.
  Score 1.
- `tests/e2e/pages.py` in-page scripts and `webkit.py`'s `.format(script=…)` wrappers — the scripts
  are constants; every value a test hands them travels as a script argument, never spliced into the
  source. Score 1.
- `tests/e2e/test_start_command.py` — copies the product's code to a temporary folder and runs it
  with the test's own interpreter, binding 127.0.0.1:8018 to hold the address. Test-only file, no
  untrusted input. Score 1.
- `tests/e2e/legs.py` `DrivenBrowser.go` — a guard, not a hole: a test can open only an address whose
  port the registry holds open, which keeps a run from driving a browser anywhere but its own trackers.

## Not checked
none. Both audit commands ran, all three scanners ran and finished, and every file the diff touches
was read. No suite run was needed: the run took no dependency fix and made no hole fix, and the
suite is run only to keep one of those.
