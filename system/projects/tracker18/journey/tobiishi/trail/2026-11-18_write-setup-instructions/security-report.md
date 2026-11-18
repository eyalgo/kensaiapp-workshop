# Security report

Security: clean

**Change:** `tracker18 · tobiishi · 2026-11-18_write-setup-instructions`. tracker18's README gets its
setup instructions, and a new integration test and three Behave scenarios prove them from a fresh
clone. No product code changed: the diff touches the README, two test modules under `tests/`, the
scenario folder `.behave/`, and the change's own records.
**Reviewed by:** the Senior Engineer, `development-security`, 2026-11-18, on the change's branch at
its code-integrity green commit (`afd9b2a`).

## Why the run stopped

none

## Left for the PM

none

## Dependency audit

The NFDR names two commands, `docs/nfdr.md` QC-40 (§ 2 *Security*, "an audit command exists for this
product"): `uv audit --locked`, typed from the product root, over every package `uv.lock` fixes; and
`uv audit --locked --project .behave`, over every package `.behave/uv.lock` fixes. Both ran from the
product root `products/tracker18` in the code worktree, on uv 0.11.14, each with its standard output
and standard error captured and read by `normalise`.

- `uv audit --locked`: "Resolved 14 packages", "Found no known vulnerabilities and no adverse project
  statuses in 13 packages". `normalise` printed an empty list.
- `uv audit --locked --project .behave`: "Resolved 17 packages", "Found no known vulnerabilities and
  no adverse project statuses in 16 packages". `normalise` printed an empty list.

No repair was made, so there was nothing to re-run against: the output above is the audit's reading
of the branch as it goes to the seal. uv printed its standing warning that `uv audit` is experimental;
it is not a finding.

The product has no exception record: the NFDR names no *Advisory exception record* line (its RN-13
says so), and nothing stands at the default path `checks/deps/advisory_exceptions.toml` under the
product root. With no advisory reported, none was created and `find-lapsed` had nothing to sort.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

How each ran:

- `osv-scanner scan source --format json`, with one `--lockfile` for each file that resolves the
  product's own dependencies: `products/tracker18/uv.lock` (13 packages) and
  `products/tracker18/.behave/uv.lock` (16 packages). The lock files of tracker17, of the instance
  root and of the Behave starter template belong to other sets and were not passed. Exit 0;
  `results` empty; `normalise --from osv-scanner` printed an empty list.
- `semgrep scan --config p/default --metrics=off --json`, over `products/tracker18` and the eight
  files the diff touches outside it (the change's records under its tobiishi folder). 291 rules on
  118 git-tracked files, 0 findings, 0 errors. `.behave/.venv` is untracked and was not read.
- `gitleaks dir --redact --no-banner --report-format json`, once over `products/tracker18` and once
  over each of the same eight files: nine runs, each exit 0, each "no leaks found".

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | — | — | — | neither the audit nor osv-scanner reported one | — |

## Exceptions and upkeep rows

none

## Holes in the code

none.

**Threat lists applied.** The product serves and stores input on a loopback listener, so the OWASP
Top 10:2025 was the list (A01, A02, A04, A05, A06, A07, A08, A09, A10, with A03 answered by the
dependency half). The product holds no skill, prompt or launcher, so the agentic list did not apply.
Phase 1 read the NFDR's boundaries B-1 to B-5 and § 3 (one operator, loopback only, no sign-in),
QC-34 (the page policy), QC-75 (surface files served only from inside `web/surface/`) and QC-76
(no test fetches). Phase 2 compared the change against them: it adds no entry point, no place where
outside data arrives at the tracker, and no departure from a pattern the code keeps, because it
changes no product code. Phase 3 traced each touched file.

**Candidates read in the sceptical pass, none kept** (each scored below the floor of 8):

1. `tests/integration/test_fresh_clone.py:433` and `.behave/features/readme_copy.py:237` — the
   README's fenced command blocks are run word for word through `/bin/sh`. The README is a tracked
   file of the same repository, on the same trust footing as the test modules that run it; no data
   from outside the checkout reaches those blocks. Test-only code, and no concrete path for
   untrusted input. Score 2.
2. `.behave/features/readme_copy.py:200` — a scenario's terminal inherits the scenario process's
   environment less four variables. An attack that needs control of an environment variable is
   excluded, and the file only runs scenarios. Score 1.
3. `tests/integration/test_fresh_clone.py:426`–`453` — a `git clone` of the checkout's own
   repository into a `mkdtemp` directory, removed with `rmtree`. The path is the test's own and no
   outside value reaches it. Score 1.
4. `README.md:57` — the clone command names the repository's public address over HTTPS, and the
   README asks for no account, key or payment (held by `test_the_readme_asks_for_no_account_key_or_payment`).
   Documentation that nothing loads as instructions to a run with tools. Not a hole.

No hole already on `main` lay on the change's trace: the trace reaches the tracker only as a
client, through `GET /` on the loopback address, which QC-7, QC-34 and QC-75 already hold.

## Not checked

none. The suite was not run by this step because it made no fix and took no bump; a suite run is
owed only after one of those, and the code-integrity report carries the last green run.
