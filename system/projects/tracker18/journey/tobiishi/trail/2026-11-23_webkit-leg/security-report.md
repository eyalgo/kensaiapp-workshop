# Security report

Security: clean

**Change:** `tracker18 · tobiishi · 2026-11-23_webkit-leg`. The end-to-end harness's third leg now drives headless WebKit through Playwright instead of Safari.
**Worktrees:** one. The product sits inside the instance, so the code and the records share the change's worktree on branch `2026-11-23_webkit-leg`.

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names the audit at § 2 *Security*, QC-40 (`products/tracker18/docs/nfdr.md:342-345`), projected as § 10's QC-40 row (`:869`): `uv audit --locked`, typed from the product root, and `uv audit --locked --project .behave` for the scenario folder. Both ran in the change's worktree at `products/tracker18/`, before any repair, and both exited 0:

- the root: "Found no known vulnerabilities and no adverse project statuses in 31 packages" (32 resolved; `playwright==1.65.2` and its two dependencies, `greenlet` and `pyee`, are the three the change added to `uv.lock`);
- `.behave/`: "Found no known vulnerabilities and no adverse project statuses in 16 packages".

`normalise` read both outputs and returned an empty list for each. No repair was made, so there was no run after repairs; the audit's word on the branch as it stands is the one above. `uv audit` prints that it is experimental; its output was read without trouble this run.

## Scanners
- osv-scanner: 2.7.0 — found nothing. It read the two lockfiles that resolve the product's own dependencies, `products/tracker18/uv.lock` (31 packages) and `products/tracker18/.behave/uv.lock` (16 packages), each passed as `--lockfile`; exit 0; `normalise --from osv-scanner` returned an empty list.
- Semgrep CE: 1.182.0 — found nothing. `semgrep scan --config p/default --metrics=off` over the product path and the nine journey files the diff touches outside it; exit 0; 201 paths scanned; 0 results. Its error list carried four entries, none a finding: two rule timeouts and two partial parses, each on a file the change does not touch (§ *Not checked*).
- gitleaks: 8.30.1 — found nothing. Ten runs with `--redact`, one over the product path and one over each of the nine touched journey files; every run exited 0 with "no leaks found" and an empty report.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | — | — | — | neither the audit nor osv-scanner reported one | — |

## Exceptions and upkeep rows
none. The product has no exception record (`products/tracker18/checks/deps/` does not exist) and the instance has no `system/upkeep.md`; neither was needed, so neither was created.

## Holes in the code
none.

**Threat classes applied.** The product is code that serves, stores and processes input (NFDR § 2 *Security*, boundaries B-1 to B-5; § 3 *Authentication & access control*, loopback only, no identity), so the OWASP Top 10:2025 list was applied. The change touches no artifact of the skills-prompts-launchers kind, so the agentic list was not applied. The tracker's own code (`main.py`, `errors.py`, `domain`, `application`, `persistence`, `web`) is outside the diff; the change is the end-to-end harness under `tests/e2e/`, its architecture walks and its tests, one pin in `pyproject.toml` with its `uv.lock`, and one ADR consequences bullet.

**Phase 1, context.** The harness's existing patterns: every collaborator handed in at the composition root (`tests/e2e/conftest.py`), the only settings read there (`DOCKER_HOST`, now `PLAYWRIGHT_BROWSERS_PATH`), the page verdict read by a fixed probe (`tests/e2e/pages.py` `PROBE`), the run's own tracker started as a child process on a free loopback port (`tests/e2e/tracker.py`), and QC-76's rule that nothing under `tests/e2e/` fetches, builds or installs.

**Phase 2, comparison.** New entry points: the `playwright` import in `tests/e2e/webkit.py` (the one module that holds it, kept so by the layer-6 walk in `tests/architecture/test_selenium_imports.py`); the WebKit build launched as a local headless process from the folder Playwright names; the `PLAYWRIGHT_BROWSERS_PATH` read in `conftest.py`, taken only as a boolean; a new failure message in `tests/e2e/failures.py` carrying a folder path; and the no-fetch walk's new rule against a Playwright install call. No new listener, no new place where outside data arrives, no departure from the handed-in pattern.

**Phase 3, assessment — candidates traced and scored, none kept at the floor of 8:**

| Candidate | Where | Trace | Score |
|---|---|---|---|
| Script run in the page by `page.evaluate` | `tests/e2e/webkit.py:43`, `:86` | `PROBE_FUNCTION` is built once from the constant `PROBE`; no run-time value enters it. A05 does not apply | 1 |
| Address opened by `page.goto` | `tests/e2e/webkit.py:79`; built in `tests/e2e/legs.py` from `127.0.0.1` and the run's tracker port | Both values are the harness's own; no outside input | 1 |
| Folder path placed in the `WebKitNotInstalled` message | `tests/e2e/failures.py:95-129`, from `library.webkit.executable_path` | The folder follows `PLAYWRIGHT_BROWSERS_PATH`, an environment variable, which the lens treats as trusted; the message is pytest output on the operator's machine, not a response. Excluded | 1 |
| Executable launched from a folder an environment variable chooses | `tests/e2e/webkit.py:137` | Same variable, same trust; the build is installed only by the owner's setup command with the network on, pinned through `playwright==1.65.2` (NFDR B-4, QC-39). Supply chain is Half 1's, and the audit and osv-scanner read the pin | 1 |
| Errors swallowed on close and stop | `tests/e2e/webkit.py:59-64`, `:98-100`, `:147-150` | `_quietly` catches only the library's errors and `OSError` on a close or stop that may find its target already gone; no guard is skipped on an error path, and `start` re-raises every failure after cleanup. A10 does not apply | 1 |
| Subprocess run of the suite under `pytester` | `tests/integration/test_e2e_webkit_absent.py:38-48`, `test_e2e_collection.py`, `test_e2e_release_lines.py` | Fixed argument lists with `sys.executable`; a file that only runs tests. Excluded | 1 |
| Browser version printed in the run summary | `tests/e2e/webkit.py:139-141`, `tests/e2e/releases.py` | `browser.version` from the local build and the installed library's release; nothing sensitive | 1 |

Each is below 8, so none is a hole, none was fixed and none is reported. The two hole-shaped things Semgrep and gitleaks could have handed in came to nothing: both returned no findings.

## Not checked
- Semgrep CE reported two rule timeouts, `python.django.security.injection.raw-html-format.raw-html-format` on `products/tracker18/web/pages.py` and `python.flask.security.injection.raw-html-concat.raw-html-format` on `products/tracker18/web/routes.py`, and two partial parses of `products/tracker18/images/chrome/Dockerfile` (line 42) and `products/tracker18/images/firefox/Dockerfile` (line 49). None of the four files is in the change's diff, so each is outside this review's scope; every other rule ran over them, and every rule ran over the files the change touches.
- The suite was not run by this step: it makes a suite run only to keep a bump or a hole fix, and there was neither. The code-integrity step's green run (`code-integrity-report.md`, `Environment: owners-mac — no CI`) is the branch's standing proof.
- The WebKit build itself was not driven: this machine holds none (the integrity report's one deferral). The review read the adapter's code paths; it did not observe a WebKit process.
