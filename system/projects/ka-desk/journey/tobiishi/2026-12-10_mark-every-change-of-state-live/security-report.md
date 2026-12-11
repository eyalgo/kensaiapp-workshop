# Security report

Security: reported

**Inputs read:** NFDR Settled (12) · threats no Status line · project card no Status line · code-integrity report no Status line (`Integrity: pass`).

## Why the run stopped
none.

## Left for the PM
- The dependency audit outputs could not be read by `normalise`: the cargo report contains warnings, and the pnpm output has no supported summary line; both audit commands themselves completed successfully. Exact refusals and results are in Dependency audit.
- The existing chrono exception uses the default window — raise it into the NFDR; the NFDR names no window of its own (`products/ka-desk/docs/nfdr.md:L306-L312`, `L334-L336`). See Exceptions and upkeep rows.
- Wire the audit to honor the exception record: the cargo report's `settings.ignore` is empty and it still reports chrono; the NFDR's bare audit commands name no exception reader (`products/ka-desk/docs/nfdr.md:L306-L312`; `cargo audit --json` output detailed below). See Exceptions and upkeep rows.

## Dependency audit
NFDR QC-23 names `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product root (`products/ka-desk/docs/nfdr.md:L46-L47`, `L306-L312`). This invocation ran both there on the resolved change branch at `f97162a00e0e24c0812e4a9227fac32c6dcc091d`, with separate stdout/stderr captures. These results replace the earlier report's failed attempts.

- `cargo audit --json` (cargo-audit 0.22.2) exited 0: 473 dependencies, `vulnerabilities.found: false`, `count: 0`; one unmaintained warning for chrono 0.4.45, RUSTSEC-2026-0543, published 2026-09-14, all versions affected, no patched version. Database commit: `9af89d8dc6de67777f9d58b78106c8add835ea2b`. Stderr was empty. `normalise --from cargo-audit` exited 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` No advisory was answered from this refused normalization.
- `pnpm --dir web audit --audit-level critical` exited 0: `No known vulnerabilities found`. Its engine warning reported wanted Node 24, current Node v26.10.0 and pnpm 11.25.0. `normalise` exited 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` No advisory was answered from this refused normalization.

There were no dependency edits, so no after-repair audit was required or run. The audits' successful execution and their bookkeeping refusals are separate results; neither refusal is a test assertion failure or an approval denial.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

`osv-scanner scan source --format json` received exactly three explicit lockfiles: `products/ka-desk/Cargo.lock`, `products/ka-desk/web/pnpm-lock.yaml` and `products/ka-desk/.behave/uv.lock`; its output recorded 473, 282 and 16 packages respectively and exited 1 with the chrono advisory. Normalization initially failed fetching publication data (`nodename nor servname provided, or not known`); that read-only operation was safely repeated with network approval and returned one object: RUSTSEC-2026-0543, chrono 0.4.45, unscored, fixed null, published 2026-09-14. No refused output was converted by hand.

Semgrep ran `scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over the product and eleven touched records outside it, exit 0. Its JSON contained two results and zero errors; its summary recorded 366 scanned targets, 510 rules run and 80 files skipped by ignore patterns. Both results were mutable-action-tag candidates at `products/ka-desk/.github/workflows/code-quality.yml:L9-L9` and `L46-L46`, rule `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`. The workflow is unchanged by `git diff main...HEAD --name-only`, outside the traced mark-rendering path, and neither candidate supplies a concrete untrusted-input exploit in this change; neither meets the scoped lens's floor.

`gitleaks dir` ran separately on those twelve paths with `--redact --no-banner --report-format json`. The product scan exited 1 with two results; each record scan exited 0 with an empty array. Findings: `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta:L672-L672` and `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta:L1738-L1738`, rule `generic-api-key`. These compiled third-party metadata files are outside the diff and traced code; confidence 1, neither counted. No matched text was copied.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | osv-scanner | excepted | Existing exception holds until 2026-12-16; no fixed release; current all-target dependency trace found no enabled path. Cargo also printed this warning, but its normalization was refused. | unchanged existing exception; no repair commit |

## Exceptions and upkeep rows
None written, renewed or removed. The existing entry and its 2026-12-09 renewal remain at `products/ka-desk/checks/deps/advisory_exceptions.toml:L1-L9`; its existing upkeep row remains at `system/upkeep.md:L7-L7`.

`find-lapsed --record products/ka-desk/checks/deps/advisory_exceptions.toml --list <normalized-osv-list>` returned `lapsed: []`, `holding: [{advisory: RUSTSEC-2026-0543, distribution: chrono, lapses: 2026-12-16}]`, `unreported: []`. `lapse-date` returned `from: 2026-12-09`, `days: 7`, `lapses: 2026-12-16`, `window: default`. Default window used; the NFDR deliberately supplies none (`products/ka-desk/docs/nfdr.md:L306-L312`, `L334-L336`). No renewal is due in this run.

Reachability was checked afresh: `cargo tree --locked --offline -i chrono --target all -e normal,build,dev` exited 0 with empty stdout and `warning: nothing to print.`; `rg -n chrono products/ka-desk/crates products/ka-desk/Cargo.toml` found no use. The reported advisory affects all chrono versions, but none is enabled on that all-target normal/build/dev dependency trace. The bare audit still reports it and has `settings.ignore: []`; the exception is recorded but not honored by that command. Wiring the audit is left for the PM, as the repair rules require.

## Holes in the code
none meeting the lens's confidence floor of 8; no code repair was made.

The review applied the product's named trust boundaries and threat classes (`products/ka-desk/docs/threats.md:L5-L27`): journey-server output, page commands, chosen folders, instance environment file, login shell output, executable search path, settings, process environment, font hosts and test bridge; markup injection, malformed server answers, secret disclosure, path access, unchecked code execution, page reach, unexpected connections and dependency advisories. Both parts are stated, so neither required an artifact-class fallback.

Context, comparison and assessment traced typed readings into `project_screen`, the new ledger, serialized view and DOM, followed by a sceptical pass. The group comparisons use string equality and numeric stamps, not executable text or filesystem reads (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:L155-L254`, `change_marks/compare.rs:L15-L84`, `change_marks/place.rs:L12-L69`, `change_marks/snapshot.rs:L52-L101`, child paths relative to the preceding domain folder). The ledger is kept on the session in memory and published under the existing lock (`products/ka-desk/crates/ka-desk-core/src/domain/session.rs:L99-L102`; `domain/desk.rs:L124-L144`, relative to the same crate's src folder).

Server-supplied names and lines remain text: the mark sink uses `textContent` (`products/ka-desk/web/src/view/change-mark.ts:L14-L26`), as do the header and project lines (`header.ts:L86-L101`, `project-view.ts:L39-L80`, relative to the same view folder). `rg` for `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `eval(` and `document.write` in `web/src` found no match. The opening serial only dismisses the layer and moves focus (`products/ka-desk/web/src/view/list-layer.ts:L87-L104`); it grants no command permission. The traced copy handler rechecks whether the published view shows the requested path and sends only text to the clipboard (`products/ka-desk/crates/ka-desk-core/src/domain/desk/requests.rs:L45-L80`). No file is opened along that path.

The build-script edit changes pnpm's working directory to the repository's web folder; the executable and argument arrays remain fixed and no shell is used (`products/ka-desk/crates/ka-desk-app/build.rs:L19-L33`, `L36-L61`). The remaining production diff is domain values, bridge types, DOM and styles (`git diff main...HEAD --name-only`); no capability, runtime adapter, command handler or dependency manifest is changed. The new mark data does not flow to an environment read, process, socket, log sink or persistent setting along the traced paths. Test-only files, resource-exhaustion candidates and absent hardening without a concrete exploit are excluded by the supplied lens. The scanner candidates above were independently assessed and none retained.

Language resolution: Rust and TypeScript through the project card's Languages field (`system/projects/ka-desk/project.md:L14-L14`); their packet routers and errors/logging guidance were read. No test command was run in this security step.

## Not checked
The bookkeeping tool refused both NFDR audit formats, as quoted in Dependency audit; OSV supplied the usable advisory list instead. Semgrep's ignored files and its rule coverage are limited as its scan summary states above; the manual code review covers the changed production paths. Test-only code was excluded from hole findings under the lens, and no whole-suite or focused test was run; this review leaves suite proof to the close. No current audit/scan is reported as unavailable: every scanner completed and each audit command returned a result.
