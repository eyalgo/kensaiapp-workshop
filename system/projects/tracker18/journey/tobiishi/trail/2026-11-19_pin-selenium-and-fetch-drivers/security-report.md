# Security report

Security: clean

**Change:** `2026-11-19_pin-selenium-and-fetch-drivers`, project tracker18.
**Reviewed by:** the Senior Engineer, `development-security`, 2026-11-19, on the change's branch at
`b50f2c3f` (the code-integrity pass).

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two commands (`products/tracker18/docs/nfdr.md` QC-40, § 2 *Security*, and its § 10
row: "`uv audit --locked` (the root); `uv audit --locked --project .behave` (the scenario folder,
where present)"). `.behave/` is present, so both ran, typed from the product root
`products/tracker18/` in the change's worktree, over the whole set each lock file fixes.

- `uv audit --locked` — exit 0: "Resolved 30 packages … Found no known vulnerabilities and no adverse
  project statuses in 29 packages." `normalise` read it and returned an empty list.
- `uv audit --locked --project .behave` — exit 0: "Resolved 17 packages … Found no known
  vulnerabilities and no adverse project statuses in 16 packages." `normalise` read it and returned
  an empty list.

Both runs print uv's warning that `uv audit` is experimental; the output was in the shape `normalise`
reads. No advisory was reported, so no repair was made and the dependency set did not change: the
run above is the audit's reading both before and after this step, and there was nothing to re-run
for. `selenium==4.53.0`, the one pin this change adds, is among the 29 packages the root audit read.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

`osv-scanner` ran `scan source --format json` with one `--lockfile` for each of the two files that
resolve the product's own dependencies, `uv.lock` (29 packages) and `.behave/uv.lock` (16 packages),
exit 0; `normalise --from osv-scanner` read it and returned an empty list. Semgrep ran
`scan --config p/default --metrics=off` over `products/tracker18` and the seven change records the
diff touches outside it, exit 0, 140 files scanned, no results and no errors. gitleaks ran `dir`
with `--redact` eight times, once over `products/tracker18` and once over each of those seven
records, each exit 0 with an empty report.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | — | — | — | neither the audit nor osv-scanner reported one | — |

## Exceptions and upkeep rows
none. No exception was written, so no upkeep row was written and `system/upkeep.md`, which the
instance does not yet hold, was not created. The product has no exception record and none was needed.

## Holes in the code
none.

The product is a software service (`project.md` `Type: software`), with the trust boundaries the
NFDR § 2 names, B-1 to B-5, and no skill, prompt or launcher among its artifacts, so the list applied
was the OWASP Top 10:2025 — A01/A07 access control and authentication, A05 injection and path
traversal, A04 cryptographic failures and hardcoded secrets, A08 integrity failures and code run from
data, A02/A09 misconfiguration and exposure in output, A06/A10 fail-open checks and error paths. A03
is Half 1's. The agentic list was not applied, because nothing in the product loads read content as
an instruction to a run that holds tools.

What the diff holds and what was traced (`git diff main...HEAD`, every file):

- `products/tracker18/tests/e2e/fetch_drivers.py` — the one new code path. Its inputs are the
  constant browser names and manager options it holds, and the pinned Selenium Manager's own reply to
  `binary_paths`, passed as a list and never through a shell. `one_line_reason` reads the manager's
  error text with `ast.literal_eval`, which evaluates literals only and runs no code; the text comes
  from a binary the pinned package ships, not from outside data. The script writes nothing but one
  line per browser to stdout or stderr, and its `argv` is accepted and unused. The drivers it fetches
  land where Selenium's manager puts them, over HTTPS from each vendor, which is the design's decision
  (ADR-0005; SDD § 4 RT-4; NFDR B-4), not a hole in this code: an attacker would need the vendor's
  channel, and no concrete path was found. Candidates scored 1 to 2 of 10, below the floor of 8.
- `products/tracker18/tests/architecture/test_driver_fetch.py` and
  `products/tracker18/tests/architecture/test_pins.py` — files that only test, excluded by the lens.
  Both read the tree with `os.walk`, `read_text` and `ast.parse`, and execute nothing they read.
- `products/tracker18/pyproject.toml` and `products/tracker18/uv.lock` — Half 1's, answered above.
- The seven records under `system/projects/tracker18/journey/tobiishi/<key>/` — written by the
  pipeline's own seats; nothing in them is content from outside the run placed where a tool obeys it.

No hole already on `main` lay on the paths traced: the change touches nothing under `web/`,
`application/`, `domain/` or `persistence/`.

## Not checked
- The browser build that `.behave/`'s browser-driving library installs, and the four end-to-end
  browsers themselves: QC-40 states that the audit "reaches neither the browser build `.behave/`
  installs nor the four browsers", and places them with the review at `development-design`. This
  review ran the audit the NFDR names and could not reach them by any allowed command; the dated
  exception in force is the NFDR's own RN-20 and is not an advisory this run answered.
- Nothing else: both audit commands ran, all three scanners ran, and every file the diff touches was
  read.
