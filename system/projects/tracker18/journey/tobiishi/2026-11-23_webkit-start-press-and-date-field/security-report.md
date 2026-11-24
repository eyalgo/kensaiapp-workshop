# Security report

Security: clean

**Change:** `2026-11-23_webkit-start-press-and-date-field` (tracker18), on the change's branch at `7d9fd1f1`, reviewed 2026-11-24 after its code-integrity pass.

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two audit commands in QC-40 (`products/tracker18/docs/nfdr.md`, § 2 *Security*, lines 358–360, projected as § 10's QC-40 row at line 933): `uv audit --locked` from the product root, and `uv audit --locked --project .behave` where `.behave/` is present, which it is. Both ran in the `code_worktree` at `products/tracker18`, over the whole set each lock file fixes.

- `uv audit --locked` — exit 0; "Resolved 32 packages … Found no known vulnerabilities and no adverse project statuses in 31 packages". `normalise` returned an empty list.
- `uv audit --locked --project .behave` — exit 0; "Resolved 17 packages … Found no known vulnerabilities and no adverse project statuses in 16 packages". `normalise` returned an empty list.

No repair was made, so there is no after-repair run: the output above is the audit's state of the branch as it stands. `uv audit` prints that it is experimental; its output was read by `normalise` without refusal. `pyproject.toml`, `uv.lock` and `.behave/uv.lock` are unchanged by this change.

## Scanners
- osv-scanner: 2.7.0 — found nothing (two dependency sets scanned: `products/tracker18/uv.lock`, 31 packages, and `products/tracker18/.behave/uv.lock`, 16 packages; exit 0 each; `normalise --from osv-scanner` returned an empty list for each)
- Semgrep CE: 1.182.0 — found nothing (`p/default`, metrics off, over `products/tracker18` and the nine journey records the change touches under `system/projects/tracker18/journey/tobiishi/2026-11-23_webkit-start-press-and-date-field/`; 0 results; exit 0)
- gitleaks: 8.30.1 — found nothing (one run over `products/tracker18`, ~15.37 MB scanned, "no leaks found", and one run per touched record outside it, nine runs, each with an empty report; exit 0 each)

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

Neither audit command nor osv-scanner reported an advisory against either lock file. No exception record exists for the product (`products/tracker18/checks/deps/` is absent) and none was needed, so `find-lapsed` had nothing to read.

## Exceptions and upkeep rows
none

## Holes in the code
none.

**Scope read.** The whole diff `main...HEAD` under `products/tracker18/`: `tests/e2e/pages.py`, `starting.py` (new), `legs.py`, `drivers.py`, `webkit.py`, `releases.py`, `failures.py`, `test_tasks.py`, `tests/conftest.py`; `tests/architecture/test_e2e_no_skip.py`, `test_e2e_pointer_press.py` (new), `test_e2e_walk_reader.py`; `tests/integration/test_e2e_start_press.py` (new), `test_e2e_release_lines.py`, `test_fresh_clone.py`; and the unit tests. Nothing under `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` or `images/` changed, so the tracker's own trust boundaries B-1 (the listener), B-2 (saved data) and B-3 (typed text shown back) are not touched by this change.

**Threat lists applied.** The product is code that serves and processes input, so the OWASP Top 10:2025 list was applied over the diff and the paths traced from it, with the NFDR's § 2 *Security* (B-4, setup; B-5) and § 3 *Authentication & access control* (loopback only, no identity) as the boundaries. The product holds no skills, prompts or launchers, so the agentic list does not apply. Checked in particular:

- **A05 Injection — scripts run in the browser.** `BARE_PAGE_SCRIPT`, `START_PRESS_SCRIPT` and the `setCustomValidity('')` line added to `FILL_SCRIPT` (`tests/e2e/pages.py`) are constant strings; the only values spliced in at module load are the harness's own constants `START_BUTTON_ID` and `START_PRESS_PROPERTY`. The scripts run only in the harness's own browser against the bare page or the tracker on loopback, and no test or outside data reaches their text. The WebKit adapter's `fill` passes the value as an argument through `_evaluated` (`tests/e2e/webkit.py`), not by splicing it into the script. Not a hole.
- **A05 Injection — command assembly.** `test_fresh_clone.py` adds `-c maintenance.auto=false` to a `git` argument list that is already a list of fixed strings, with no shell. Not a hole.
- **A05 Path traversal — planted files.** The two layer-6 walks write their planted module only under pytest's `tmp_path` (`planted()` in each walk), with a fixed relative name. Not a hole.
- **A06 / A10 — a check that fails open.** `start_pressed` (`tests/e2e/starting.py`) closes every session whose press missed, propagates every `LegDidNotStart`, and after `LAUNCH_LIMIT` misses raises `StartPressMissed`; the no-skip walk gains a rerun rule so no test is run again. Nothing fails open.
- **A02 / A09 — secrets or personal data in output.** The new failure lines and the release line's launch count print a browser name, a count and a release string; gitleaks found no secret in the product or the records. Not a hole.
- **B-4 supply chain and QC-88's one socket.** The change adds no dependency, no image edit, and a container leg relaunches inside the container it already has (`drive_in_container`), so nothing new reaches the runtime, an image or the network. That is Half 1's domain, answered above.

Every file the change touches is under `tests/`, which the sceptical pass's exclusion for a file that only tests, or only runs tests, would drop on its own; the trace above was made anyway because `tests/e2e/` is the harness that drives real browsers and a container runtime. No candidate reached the floor of 8. Semgrep and gitleaks supplied no candidates.

## Not checked
- Semgrep reported a partial parse of two files the change does not touch, `products/tracker18/images/chrome/Dockerfile` (line 42) and `products/tracker18/images/firefox/Dockerfile` (line 49), on a shell array expression its Dockerfile grammar does not read. The lines it skipped in those two files were not matched by its rules. The change's diff and the paths traced from it do not pass through either file, so the code review's scope is unaffected.
- No suite was run by this step: no dependency bump and no hole fix was made, and the suite proves only a change this step makes. The code-integrity report beside this one carries the branch's green run.
- The browser builds Playwright installs, the Chrome and Firefox in the images, and the base images are outside `uv audit`'s and osv-scanner's reach, as QC-40 itself states; they stay with the vendor-release comparison the NFDR assigns them.
