# Security report

Security: clean

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names the audit at QC-40 (`products/tracker18/docs/nfdr.md` § 2, the QC-40 entry, and the
QC-40 row of § 10): `uv audit --locked`, typed from the product root, and `uv audit --locked --project
.behave` for the scenario folder, which is present. Both ran in the change's code worktree from
`products/tracker18`, over the whole set each lock file fixes, before any repair. The root audit
resolved 30 packages and reported "Found no known vulnerabilities and no adverse project statuses in 29
packages"; the `.behave` audit resolved 17 and reported the same for 16. `normalise` read both outputs
and returned an empty list each time. No repair was made, so there was no after-repairs run to make;
what the audit says of the branch is the result above. `uv audit` printed its own warning that it is
experimental; its output was read without trouble.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

osv-scanner read the two lockfiles that resolve the product's own dependencies, `uv.lock` (29
packages) and `.behave/uv.lock` (16 packages), named one by one with `--lockfile`; `normalise` read
its output as a scan and returned an empty list. Semgrep ran with `p/default` over the product path
and every file the diff touches outside it (the project card and the change folder), scanned 188
paths, exited 0 with no result, and printed two partial-parse warnings on `images/chrome/Dockerfile`
and `images/firefox/Dockerfile`, which the change does not touch, at shell lines its Dockerfile
grammar does not read; the scan finished and the warnings are not a scanner that did not run.
gitleaks ran once over the product path and once for each touched file outside it (twelve runs), all
with redaction on, and every run exited 0 with "no leaks found".

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

## Exceptions and upkeep rows
none

## Holes in the code
none.

The product's artifact class is code that serves and processes input: a loopback web tracker, and
this change's end-to-end harness, which opens sockets, starts a child process and a forwarding proxy,
and speaks to a container runtime. The OWASP Top 10:2025 list was applied, with Anthropic's five
categories as its corners, over every file the diff touches and the paths traced from them: the
runtime adapter (`tests/e2e/runtime.py`), the container start (`tests/e2e/containers.py`), the
Selenium adapter and its driver options (`tests/e2e/drivers.py`), the tracker child and its launcher
(`tests/e2e/tracker.py`, `tests/e2e/tracker_child.py`), the forwarding proxy
(`tests/e2e/way_across.py`), the legs and the composition root (`tests/e2e/legs.py`,
`tests/e2e/conftest.py`), the page verdict and release lines, the failures module, the walk reader
added to `tests/conftest.py`, and the new unit, integration and architecture tests. The product holds
no skill, prompt or launcher, so the agentic list has nothing to read here. The NFDR's boundaries
read first were B-1 (the listener), B-4 (setup, the images and the runtime socket, QC-76, QC-86,
QC-87, QC-88) and § 3 (one operator, loopback only).

Candidates read in the sceptical pass and scored below the floor of 8, so neither fixed nor reported:

- The in-container drivers listen on every interface of the container (`chromedriver
  --allowed-ips= --allowed-origins=*`; `geckodriver --host 0.0.0.0 --allow-hosts 127.0.0.1
  localhost`), while the runtime publishes the port on the host's `127.0.0.1` only. Reaching the
  driver needs a process already on the machine or a container on the same runtime network, and it
  can drive only a headless browser whose proxy refuses every target but the run's own tracker. No
  concrete attack beyond the local boundary the NFDR § 3 already accepts (score 3).
- The forwarding proxy listens on the host loopback at a random port with no authentication. It
  forwards only to the run's own tracker, which any local process can already reach directly, and
  answers every other target, and `CONNECT`, with an empty 403. No new exposure (score 2).
- Chrome runs with `--no-sandbox` in its container. A missing hardening measure in a test browser that
  opens only the run's own pages; no concrete attack (score 2; excluded as hardening with no attack).
- The proxy's head read and relay have byte and idle bounds; the remainder is resource exhaustion,
  which is excluded.
- `DOCKER_HOST`, `sys.platform` and the child's command-line argument are the only outside values the
  harness reads, and each is an environment variable or a flag, which are trusted. The image name is
  read from a build definition committed in the repository. The runtime's answers are parsed as JSON
  and used as a container ID and a port number only; nothing is executed from them.

## Not checked
none
