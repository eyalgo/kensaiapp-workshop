# Security report

Security: clean

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two commands at QC-40 (`products/tracker18/docs/nfdr.md`, § 2 *Security*, the
QC-40 entry and its *verified by*; § 10, the QC-40 row): `uv audit --locked`, typed from the product
root, and `uv audit --locked --project .behave`, because `.behave/` is present. Both ran from
`products/tracker18` in the change's worktree, on uv 0.11.14, each with its standard output and
standard error captured and given to `normalise`.

- Before the repairs: the root command exited 0 and reported "Found no known vulnerabilities and no
  adverse project statuses in 29 packages"; the `.behave` command exited 0 and reported the same for
  16 packages. `normalise` read both and returned an empty list each time. Both printed uv's warning
  that `uv audit` is experimental; the output was read all the same.
- After the repairs: no repair was made, so the audit was not run a second time. What it says once
  the repairs are in is what it said before: nothing.

The exception record the NFDR leaves to this skill's default (`checks/deps/advisory_exceptions.toml`,
NFDR RN-13) does not exist, and no advisory called for creating it.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

osv-scanner read the two lockfiles that resolve the product's own dependencies, `uv.lock` (29
packages) and `.behave/uv.lock` (16 packages), each by `--lockfile`; the instance holds no other
product under `products/tracker18/`. `normalise --from osv-scanner` read its output and returned an
empty list. Semgrep ran `p/default` over the product path and the nine journey files the diff touches
outside it: 0 results. gitleaks ran once over the product path and once over each of those nine
files, ten runs, each exit 0, "no leaks found".

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

## Exceptions and upkeep rows
none

## Holes in the code
none.

The diff from `main` to the branch's head was read through every file it touches: the two image
definitions (`images/chrome/Dockerfile`, `images/firefox/Dockerfile`), the build command
(`images/build.sh`), the two new layer-6 modules (`tests/architecture/test_image_definitions.py`,
`tests/architecture/test_selenium_imports.py`), the two deletions (`tests/e2e/fetch_drivers.py`,
`tests/architecture/test_driver_fetch.py`) and the nine journey records. The tracker's own code
under `main.py`, `domain`, `application`, `persistence` and `web` is untouched, as the station's
guardrail asks.

Threat lists applied, from NFDR § 2 (B-4, QC-39, QC-87, QC-88) and § 3: the change adds setup
tooling and tests, no serving code, no skill, prompt or launcher, so the OWASP Top 10:2025 list was
applied to the build command and the two definitions (A05 injection and path handling, A04
cryptographic failures, A08 integrity of what is fetched and run, A02/A09 secrets in output,
A06/A10 fail-open paths), and the agentic list was not: the journey files are the pipeline's own
records, written by its seats, and no file the change adds is read as instruction by a run holding
tools. The two test modules are files that only test, and are outside the bar by the lens's own
exclusion; they were read for what they plant and found to write only under a temporary folder.

Candidates read in the sceptical pass, each below the floor of 8 and so neither fixed nor reported:

- `images/build.sh:122` — the image name read from a definition's name line is placed in the
  `/build?t=` query unencoded. The name comes from a file committed in the repository, and whoever
  can write that file already runs the command. Score 2.
- `images/build.sh:87-90` — the engine's JSON reply is read with `grep` for its first `"Id"`. The
  reply comes from the local runtime over the one socket; no outside party writes it. Score 1.
- `images/chrome/Dockerfile:34-35` and `images/firefox/Dockerfile:56-58` — chromedriver and
  geckodriver are fetched over HTTPS from the vendor's release and verified by their reported
  version, not by a checksum or signature. The URL's variable parts are constrained: the platform
  by a `case` on `dpkg --print-architecture`, the Chrome version by the signed package's own
  version, the geckodriver version by an `awk` match on `^[0-9]+\.[0-9]+\.[0-9]+$` over Mozilla's
  support table. A missing hardening measure with no concrete attack short of a TLS or vendor
  compromise, which QC-87 places with the vendor. Score 3.
- `images/*/Dockerfile`, the keyring lines — each vendor's signing key is fetched over HTTPS and
  installed under `/etc/apt/keyrings/` with `signed-by`, the vendor's own instruction. Trust on
  first fetch over TLS; the same class as above. Score 3.
- `images/build.sh:52-63` — `DOCKER_HOST` decides the socket. An environment variable is trusted
  by the lens's exclusions, and the form is checked before use. Dropped.

What the change removes narrows the surface: `tests/e2e/fetch_drivers.py`, which fetched drivers
over the network at test time, no longer exists, and the layer-6 walk now fails on any `selenium`
import outside `tests/e2e/`.

## Not checked
- Semgrep's Dockerfile parser read the two definitions partially: it reported a syntax error at
  `images/chrome/Dockerfile:42` and `images/firefox/Dockerfile:49` (a `[0-9]` inside a `sed`
  pattern), so its Dockerfile rules did not read lines 42-46 of the Chrome definition and 49-64 of
  the Firefox definition. Those lines (the driver version check and the cleanup) were read by hand
  under the lens above.
- No suite run was made. The run bumped nothing and fixed nothing, and the suite runs in this step
  only to keep a bump or a fix.
