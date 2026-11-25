# Security report

Security: clean

**Change:** `2026-11-24_chrome-steps-wait-for-their-page`, tracker18. A step that loads a page waits
until the page the press loads is the one in the browser. Reviewed on the change's branch at
`e271d16d`, after its code-integrity pass. The product's code and the change's records are in the one
instance worktree, so the `code_worktree` and the `pipeline_worktree` are the same checkout.

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two commands (`products/tracker18/docs/nfdr.md` QC-40, § 2 *Security*, its
*verified by*): `uv audit --locked`, typed from the product root, over every package `uv.lock` fixes,
and `uv audit --locked --project .behave` over every package `.behave/uv.lock` fixes. Both ran in the
`code_worktree` from the product root (the second as `uv audit --locked` inside `.behave/`, the same
project). Before the repairs: the first resolved 32 packages and found no known vulnerabilities and no
adverse project statuses in 31 packages; the second resolved 17 and found none in 16. `normalise` read
each output as an empty list. No repair was made, so there was no run "after": the audit's reading
stands as the branch's. The NFDR names no *Advisory exception record* line of its own, and the product
has no `checks/deps/advisory_exceptions.toml`; nothing needed one, so none was created.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

`osv-scanner` read the two lockfiles that resolve the product's own dependencies, `uv.lock` (31
packages) and `.behave/uv.lock` (16 packages), one `--lockfile` each, and `normalise` read its report
as an empty list. Semgrep CE, with `p/default`, read the product path and the nine record files the
change's diff touches under the change's folder: 0 findings. `gitleaks` read the product path (one
run, ~15 MB, no leaks) and each of those nine record files (one run each, no leaks).

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

Neither the audit nor `osv-scanner` reported an advisory against either lockfile.

## Exceptions and upkeep rows
none

## Holes in the code
none.

The threat lists applied, and why. The NFDR's § 2 *Security* and § 3 *Authentication & access
control* draw the boundary: one operator, the tracker answering only its loopback address, no login.
The change touches no code that serves (`main.py`, `domain/`, `application/`, `persistence/`, `web/`
are unchanged on the diff), only the end-to-end harness under `tests/e2e/`, the import walk under
`tests/architecture/`, and unit tests. The OWASP Top 10:2025 list was read over the harness all the
same, since it runs scripts in a browser and reads what the browser answers, and the agentic list was
not applied: the product holds no skill, prompt or launcher.

What was traced:

- `tests/e2e/pages.py`: `MARK_SCRIPT` and `READING_SCRIPT` are built from constants at import time
  and splice no runtime value; the mark is passed to the browser as a script argument, not formatted
  into the script. `DocumentReading.from_probe` reads what the browser answers as plain values
  (`str`, `float`, `bool`) and uses them only in comparisons; `_origin` hands the address to
  `urlsplit` and compares scheme and network location. No path, command, query or model instruction
  is built from them (A05, A08: none).
- `tests/e2e/drivers.py` and `tests/e2e/webkit.py`: the kept `_marked` reading is per session and
  compared by the mark the harness handed; a library error on a poll is "not yet", never a pass, and
  an error while marking propagates, so neither adapter fails open (A10: none). WebKit's
  `_PAGE_FUNCTION.format(script=...)` formats a constant script, as before the change.
- `tests/architecture/test_selenium_imports.py`: the two allowances are exact file paths, and the
  planted case shows a longer name that begins the same way is still a finding, so the walk is not
  widened past the two modules QC-90 names.
- No secret, credential or personal value is read, written or logged by the diff (A02, A04, A09:
  none).

Semgrep CE and `gitleaks` handed the sceptical pass no candidate. Nothing on `main` that the change's
trace passes through was found to be a hole.

## Not checked
- Semgrep CE partially parsed two files under the product path that the change does not touch,
  `images/chrome/Dockerfile` (line 42) and `images/firefox/Dockerfile` (line 49): its Dockerfile
  parser stopped at a shell array in a `RUN` line, so the rest of each file was not matched against
  its rules. Both are outside the change's diff; they are named so the gap is known.
- The audit reaches neither the browser builds Playwright installs, the Chrome and Firefox in the
  images, nor the base images, as QC-40 itself says; those stay the review `development-design`
  makes at QC-40's two moments, and this run did not make it.
- No suite was run by this step: it fixed nothing and bumped nothing, so there was no change of its
  own to prove green. The code-integrity report beside this one carries the branch's last suite run.
