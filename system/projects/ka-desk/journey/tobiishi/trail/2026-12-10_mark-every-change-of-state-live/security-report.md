# Security report

Security: reported

## Why the run stopped
none.

## Left for the PM
- The dependency audit outputs could not be read by `normalise`: Cargo contains warnings and pnpm has no supported summary line. Both commands exited 0; their execution and the bookkeeping refusals are distinct. See Dependency audit.
- osv-scanner did not run: automatic approval review rejected the exact lockfile scan because it could send dependency data to the external OSV service. No retry or alternate execution was attempted. See Scanners and Not checked.
- The existing chrono exception uses the default window — raise it into the NFDR; the NFDR explicitly names no window of its own (`products/ka-desk/docs/nfdr.md:L308-L314`, `L336-L338`). No current normalized advisory list was available to run `find-lapsed`; the existing entry and upkeep row were retained. See Exceptions and upkeep rows.
- Wire the audit to honor the exception record: Cargo still emits the chrono warning with `settings.ignore: []`; QC-23 names bare audit commands with no exception reader (`products/ka-desk/docs/nfdr.md:L308-L314`). See Exceptions and upkeep rows.

## Dependency audit
QC-23 names `cargo audit` and `pnpm --dir web audit --audit-level critical`, both run from `products/ka-desk` on the resolved change worktree at `d82f218224b64cb4a102642a5aa049a153b2972a` (`products/ka-desk/docs/nfdr.md:L308-L314`). Separate stdout and stderr files were captured outside both worktrees. Inputs: NFDR Settled (13), threats file with both parts stated, project card, and the change's code-integrity report (`Integrity: pass`). This report owns this invocation's results and replaces the previous invocation's scan results.

- `cargo audit --json` exited 0. Its JSON reports 473 dependencies, `vulnerabilities.found: false`, `count: 0`, and one unmaintained warning: RUSTSEC-2026-0543, chrono 0.4.45, published 2026-09-14, all versions affected, no patched version. Database commit: `9af89d8dc6de67777f9d58b78106c8add835ea2b`. Stderr was empty. `normalise --from cargo-audit` exited 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.`
- `pnpm --dir web audit --audit-level critical` exited 0: `No known vulnerabilities found`. Its engine warning says wanted Node 24, current Node v26.10.0 and pnpm 11.25.0. `normalise` exited 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.`

Neither refusal was converted into an advisory list by hand; no advisory was answered from refused output. No dependency repair was made, so no after-repair audit or dependency commit was required. These are completed audit commands with unreadable bookkeeping output, not test assertion failures, fixture refusals or audit approval denials.

## Scanners
- osv-scanner: 2.7.0 — did not run — automatic approval review rejected the lockfile scan because it could send dependency data to OSV's external advisory service
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

The installed OSV version was read independently after denial; reading the version did not run a scan. The denied operation, from the change worktree root, was:

```sh
osv-scanner scan source --format json --lockfile products/ka-desk/Cargo.lock --lockfile products/ka-desk/web/pnpm-lock.yaml --lockfile products/ka-desk/.behave/uv.lock > <scratch>/osv.out 2> <scratch>/osv.err
```

Automatic approval review returned: `This action was rejected due to unacceptable risk.` Its stated reason was: `The scanner may send dependency-lockfile data to OSV’s external advisory service; the task authorizes security scanning generally but does not specifically authorize exporting these files to that untrusted destination.` The command did not execute and produced no scan or advisory list. Approval for that external dependency-data transfer is needed before a future run of this operation.

Semgrep ran `scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over the product and each of the eleven changed records outside it, exit 0. Its JSON has two findings and zero errors; its summary says 369 scanned targets, 510 rules run and 80 files skipped by ignore patterns. Both candidates are in `products/ka-desk/.github/workflows/code-quality.yml:L9-L9` and `L46-L46`, rule `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`. The workflow is unchanged in `git diff main...HEAD --name-only`, outside the traced mark-rendering path, and neither candidate supplies a concrete untrusted-input exploit in this change. Neither was retained by the scoped sceptical pass.

`gitleaks dir` ran separately on the product and each of those eleven records with `--redact --no-banner --report-format json`. The product scan exited 1 and returned two findings; each record scan exited 0 with an empty JSON array. Findings: `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta:L672-L672` and `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta:L1738-L1738`, rule `generic-api-key`. These compiled third-party metadata files are outside the diff and traced code; confidence 1, neither counted. No matched text was printed or copied.

## Advisories
none from accepted normalized lists: both audit normalizations were refused and OSV was denied before execution. Cargo's raw chrono warning and the unchanged existing exception are recorded below; this does not assert that a current OSV scan found nothing.

## Exceptions and upkeep rows
None written, renewed or removed. `security_bookkeeping read-record` exited 0 and read the existing RUSTSEC-2026-0543 entry for chrono, published 2026-09-14, with its 2026-12-09 renewal (`products/ka-desk/checks/deps/advisory_exceptions.toml:L1-L9`). The existing upkeep row schedules 2026-12-16 (`system/upkeep.md:L7-L7`). No current `find-lapsed` or `lapse-date` result is claimed: no accepted normalized list was available. No record or register was created.

The existing reason was checked against the current branch: `cargo tree --locked --offline -i chrono --target all -e normal,build,dev`, run from the product root, exited 0, with empty stdout and `warning: nothing to print.`; `rg -n chrono products/ka-desk/crates products/ka-desk/Cargo.toml` found no match (exit 1). The raw warning has no patched release. The existing exception's default window and the audit's failure to honor it remain items for the PM; no exception renewal or dependency change was inferred from the refused audit output.

## Holes in the code
none meeting the lens's confidence floor of 8; no hole fix or code commit was made.

Context used the product's named trust boundaries and threat classes (`products/ka-desk/docs/threats.md:L5-L27`): server output, page commands, chosen folders, instance environment file, login shell output, executable search path, settings, process environment, font hosts and test bridge; markup injection, malformed server answers, secret disclosure, path access, unchecked code execution, page reach, unexpected connections and dependency advisories. Both parts are stated; no artifact-class fallback was needed.

Comparison and assessment traced typed readings through project-screen grouping, the ledger, serialized view and DOM, then independently reconsidered the scanner candidates. The ledger compares text and keys and keeps numeric stamps; it neither executes text nor opens a server-provided path (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:L155-L254`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/compare.rs:L15-L84`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/place.rs:L12-L69`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/snapshot.rs:L52-L101`). Marks stay in session memory and are published under the existing lock (`products/ka-desk/crates/ka-desk-core/src/domain/session.rs:L99-L102`; `products/ka-desk/crates/ka-desk-core/src/domain/desk.rs:L124-L144`).

Mark text uses `textContent` (`products/ka-desk/web/src/view/change-mark.ts:L14-L26`); header and line text use the same sink (`products/ka-desk/web/src/view/header.ts:L86-L101`; `products/ka-desk/web/src/view/project-view.ts:L39-L80`). `rg -n` for `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `eval(` and `document.write` in `products/ka-desk/web/src` found no match (exit 1). The reopening serial only dismisses the layer and moves focus (`products/ka-desk/web/src/view/list-layer.ts:L87-L104`). Copy commands recheck that the published view shows the requested path and hand its text to the clipboard (`products/ka-desk/crates/ka-desk-core/src/domain/desk/requests.rs:L45-L80`).

The build-script edit uses a repository-derived working directory and fixed executable and argument arrays, with no shell (`products/ka-desk/crates/ka-desk-app/build.rs:L19-L61`). The production diff adds domain values, bridge types, DOM and styles, with no manifest, capability, runtime adapter or command-handler changes (`git diff main...HEAD --name-only`). No concrete path from the new marks to code execution, a log, persistent settings, a socket or an environment read was retained. Test-only findings, resource exhaustion and hardening proposals without a concrete exploit were excluded by the supplied lens.

Language resolution: Rust and TypeScript through step 1, the project card's Languages field (`system/projects/ka-desk/project.md:L14-L14`); both packet routers and their errors/logging guidance were read. No test command was run in this step; suite proof belongs to the close.

## Not checked
- OSV scanning of all three product lockfiles was denied before execution, as quoted in Scanners. No scan result, advisory normalization or fresh exception classification is claimed from it. The denied operation was stopped, not retried or moved elsewhere.
- Both completed NFDR audits' outputs were refused by bookkeeping, as quoted in Dependency audit. No manual replacement list was produced.
- Semgrep's scan was limited to git-tracked files and skipped 80 files by ignore patterns; manual review covered the changed production paths. Test-only files were excluded from hole findings under the lens. No whole-suite or focused test was run.
