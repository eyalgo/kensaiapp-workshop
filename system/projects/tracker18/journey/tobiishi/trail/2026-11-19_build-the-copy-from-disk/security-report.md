# Security report

Security: clean

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two commands (`products/tracker18/docs/nfdr.md` § 2 QC-40, and § 10's QC-40 row):
`uv audit --locked`, typed from the product root, and `uv audit --locked --project .behave`, typed
from the same root, each over every package its lock file fixes. Both ran in the change's
`code_worktree` from `products/tracker18`, and both exited 0. The root audit resolved 14 packages and
reported "no known vulnerabilities and no adverse project statuses in 13 packages"; the `.behave`
audit resolved 17 and reported the same for 16. `normalise` read each output and returned an empty
list. No repair was made, so there is no after-repair run: the one run is both the before and the
after. (`uv audit` printed its "experimental" warning on standard error; `normalise` read the output
all the same.)

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

`osv-scanner` ran over the two files that resolve the product's own dependencies,
`products/tracker18/uv.lock` (13 packages) and `products/tracker18/.behave/uv.lock` (16 packages),
one `--lockfile` each; `normalise --from osv-scanner` returned an empty list. Semgrep ran with
`p/default` over `products/tracker18` and the two records the diff touches outside it
(`changelog-report.md` and `code-integrity-report.md` in this change's folder): 0 results, 0 errors.
`gitleaks dir` ran three times, once per path, redaction on: no leaks in any of them.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | | | | | |

## Exceptions and upkeep rows
none. The product has no exception record (the NFDR names none, and `checks/deps/` does not exist)
and the instance has no `system/upkeep.md`; neither was created, because no exception was needed.

## Holes in the code
none.

What was looked for. The change's diff (`git diff main...HEAD -- products/`) touches three files,
all in the Behave harness: `.behave/features/readme_copy.py`, the new
`.behave/features/steps/readme_copy_steps.py`, and the new
`the_readme_copy_is_built_from_the_files_on_disk.feature`. The product's NFDR § 2 and § 3 name the
boundaries B-1 (the listener), B-2 (saved data), B-3 (typed text shown back), B-4 (setup and test
dependencies) and B-5 (shipped outside content), and no authentication. The change crosses none of
them: it changes no product code under `application/`, `domain/`, `persistence/` or `web/`. The
OWASP Top 10:2025 list was applied to the harness code as code that runs commands on paths, with
A05 Injection and path traversal, A08 code run from data, and A10 exceptional conditions read most
closely; the agentic list does not apply, since the product holds no skill, prompt or launcher.

Traced: `_files_on_disk` takes `git ls-files -z` of the repository above the tracker's folder and
copies each listed, present file to `built / path` with `shutil.copy2(..., follow_symlinks=False)`,
so a symlink is copied as a link and its target is never read. Git refuses an index entry with a
`..` component, and the source is the operator's own checkout, so the listing is trusted input (the
sceptical pass's "environment variable or command-line flag" class). Every `git` call goes through
`subprocess.run` with an argument list and no shell; the copy's Git runs with `core.hooksPath=/dev/null`
and signing off, so no hook from the operator's configuration runs in it. `_directory_a_clone_makes`
(already on `main`, reached by the trace) takes the directory name from the README's own
`git clone <address>` line, a tracked file of the product, and joins it under the scratch root; a
README is the operator's, so this is trusted too. Highest candidate scored 3 of 10; nothing reached
the floor of 8.

## Not checked
none.
