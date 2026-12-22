# Security report

Security: reported

Review at branch tip `45bf04c9434f8a049ae42c6ce97e34fe53ee5b63`, against `main...HEAD`.
This report owns this run's security findings. Report home: instance structure § 2, the change's artifacts.
Language resolution: project card `Languages:` (step 1) names Python, JavaScript and Shell;
opened their packet routers. The changed code is Python with embedded constant JavaScript;
no shell code changed.

## Why the run stopped
none

## Left for the PM
- osv-scanner did not run: automatic approval review denied the command because it would send dependency metadata from the lockfiles to the external OSV advisory service without destination-specific authorization. The denied operation was not executed or retried.
- No threats file: the product has no `docs/threats.md`, so the review read its threats off its artifact class.
- Semgrep partially parsed the two image build definitions; see Not checked.

## Dependency audit
The NFDR names `uv audit --locked` and `uv audit --locked --project .behave`
(`products/tracker18/docs/nfdr.md:407-415`). Both ran exactly as written from the
product root in the change worktree. The first resolved 32 packages and printed
"Found no known vulnerabilities and no adverse project statuses in 31 packages";
the second resolved 17 and printed the same result for 16 packages. Both commands
finished successfully; `security_bookkeeping.py normalise` returned `[]` for each
pair of captured stdout/stderr files. No repairs were made, so no after-repair audit
was needed. Neither audit output reported an advisory.

## Scanners
- osv-scanner: did not run — automatic approval review denied sending lockfile dependency metadata to OSV without destination-specific authorization.
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

The denied command was `osv-scanner scan source --format json --lockfile products/tracker18/uv.lock --lockfile products/tracker18/.behave/uv.lock`, with stdout and stderr directed to separate scratch files; its preceding version command did not execute either.
Semgrep used `p/default`, metrics off, over the product and the change's record folder:
222 targets scanned, 300 rules run, zero findings, exit 0. Its partial parsing and ignored
files are recorded below. Gitleaks ran over the product and separately over each of the ten
diff-touched files outside it; all eleven reports contain `[]` and all runs exited 0.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

The two audits reported no advisories; OSV scanner coverage is unavailable.

## Exceptions and upkeep rows
none

## Holes in the code
none.

The threat lists applied, and why. No threats file was present (`cat products/tracker18/docs/threats.md`: No such file or directory). The NFDR's § 2 *Security* and § 3 *Authentication & access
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
- OSV scanner did not run because automatic approval review denied the external metadata transfer; no scanner result or version is claimed for this run.
- Semgrep applied its default ignore policy, skipped 141 matching files and limited its scan to tracked files. The manual review read the changed code separately.
- Semgrep CE partially parsed two files under the product path that the change does not touch,
  `images/chrome/Dockerfile` (line 42) and `images/firefox/Dockerfile` (line 49): its Dockerfile
  parser stopped at a shell array in a `RUN` line, so the rest of each file was not matched against
  its rules. Both are outside the change's diff; they are named so the gap is known.
- The audit reaches neither the browser builds Playwright installs, the Chrome and Firefox in the
  images, nor the base images, as QC-40 itself says; those stay the review `development-design`
  makes at QC-40's two moments, and this run did not make it.
- No suite was run by this step: it fixed nothing and bumped nothing, so there was no change of its
  own to prove green. The code-integrity report beside this one carries the branch's last suite run.
