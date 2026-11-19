# Security report

Security: clean

## Why the run stopped
none

## Left for the PM
none

## Dependency audit
The NFDR names two audit commands (`products/tracker18/docs/nfdr.md`, QC-40, lines 309–311; § 10's QC-40 row, line 639): `uv audit --locked`, typed from the product root, over every package `uv.lock` fixes, and `uv audit --locked --project .behave`, from the same root, over every package `.behave/uv.lock` fixes. Both ran in the `code_worktree`'s product root (`products/tracker18/`), with uv 0.11.14.

- Root lock: exit 0 — "Resolved 14 packages … Found no known vulnerabilities and no adverse project statuses in 13 packages".
- `.behave/` lock: exit 0 — "Resolved 17 packages … Found no known vulnerabilities and no adverse project statuses in 16 packages".

Both outputs went through `security_bookkeeping normalise`, which returned an empty list for each. No repair was made, so no re-run was owed; the audit's reading after this run is the same as before it: no advisory.

uv prints that `uv audit` is experimental; its output was in the form `normalise` reads.

## Scanners
- osv-scanner: 2.7.0 (osv-scalibr 0.5.3) — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

osv-scanner read the product's two dependency sets, `products/tracker18/uv.lock` (13 packages) and `products/tracker18/.behave/uv.lock` (16 packages), each by `--lockfile`; exit 0, results empty, `normalise --from osv-scanner` returned an empty list. Semgrep CE ran with `p/default` over `products/tracker18/` (the change touches no file outside the product path): exit 0, 0 results, 0 errors. gitleaks ran once, over `products/tracker18/`, with redaction on: exit 0, "no leaks found".

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | — | — | — | — | — |

## Exceptions and upkeep rows
none

## Holes in the code
none.

What was looked at. The change's diff from `main` to the branch's head touches one code file, `products/tracker18/tests/integration/test_fresh_clone.py`: `_clone` now lists the product's tracked files with `git ls-files -z`, copies those that are on disk into a folder of the run's own under `products/tracker18/`, makes that folder a Git repository, commits it under a fixed test identity and clones it; `_stand_in_repository` and five new stand-in cases exercise it. The other six files the diff touches are the change's own records under `journey/tobiishi/`.

Threat lists applied. The product is code that serves and stores input (NFDR § 2, boundaries B-1 to B-5; § 3, one operator on loopback), so the OWASP Top 10:2025 list was applied, with Anthropic's five categories as its corners. The agentic list was not applied: the change holds no skill, prompt or launcher.

The trace. Data enters `_clone` from three places, all under the test's own control: the product directory the case hands it, the index listing of the repository that holds that directory, and the files on disk at the listed paths. Each `git` call is a list of arguments with no shell, so a path reaches `git` as one argument (A05, injection: not reachable). Each listed name is joined under the built folder; a tracked path cannot hold a `..` segment or be absolute, as Git refuses to track one, and the copy uses `follow_symlinks=False`, so a symlink in the product is copied as a link and never read through (A05, path traversal: not reachable). Hooks are disabled and signing turned off on every `git` call (`GIT_QUIETLY`), so building and committing the folder runs no hook from the repository that holds the product (A08, code run from data: not reachable). The README's commands still run through `/bin/sh -c`, as before the change; they are the product's own README, a file the change neither reads differently nor changes, and the run's environment is the one `commands_environment` already built. The built folder sits inside the scratch `run_fresh_clone` makes and removes in `finally`, and the new case `test_a_run_that_built_and_cloned_leaves_nothing_it_made_behind` proves it; the file is a test, so a leftover would be an exclusion in any case. No candidate reached the sceptical pass's floor; nothing was fixed and nothing is reported.

The suite was not run by this step: no bump and no hole fix was made, so nothing needed proving green.

## Not checked
none
