# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run: `cargo audit --json` ran to its end (exit 0), but `normalise` refused its output because the report carries a `warnings` section (chrono, an unmaintained-crate warning), so the tool made no list from it and no advisory was answered from it. The one advisory on the branch's lockfiles was answered from `osv-scanner`'s list, which covers the same two lockfiles. Detail in `## Dependency audit`.
- The exception for RUSTSEC-2026-0543 (chrono) holds under the **default window** — raise it into the NFDR. No exception was written by this run; the renewal of 2026-12-31, written by the security review of `2026-12-30_write-the-step-name-on-each-stone`, stands until 2027-01-07. Detail in `## Exceptions and upkeep rows`. (NFDR RN-10 and RN-30 already record that this flag recurs under QC-23 by the owner's choice.)

## Dependency audit
This is the second security review of this branch. The first (commit 49cf2354) was followed by three developer commits (9f4521bc, 7608ad6d, 3db634bc), a QA re-run and a second integrity pass (85fd618f), so the review ran again over the branch's tip, 85fd618f, on 2027-01-02.

The NFDR names two commands (QC-23, `docs/nfdr.md` lines 356–363): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product path. Both ran in the code worktree, `products/ka-desk` on the change's branch, with `--json` added to `cargo audit` as the shared file allows. The change touches no lockfile and no manifest (`Cargo.lock`, `web/pnpm-lock.yaml`, `web/package.json` and every `Cargo.toml` are as on `main`).

`cargo audit --json`: ran to its end, exit 0, zero vulnerabilities, one warning, chrono 0.4.45 unmaintained (RUSTSEC-2026-0543), which is excepted. `normalise --from cargo-audit` refused the output: "the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read." That is a list that could not be read (cargo audit is one of the two audits whose list the tool reads), reported above.

Passed and gave no list: `pnpm --dir web audit --audit-level critical` (QC-23, `docs/nfdr.md` line 357) ran in `products/ka-desk`, exited 0 and printed: "No known vulnerabilities found". A pass is not a finding of no vulnerabilities. All four conditions of the shared file's § *An audit that gives only a pass or a fail* hold: the command is neither uv's audit nor `cargo audit`; it ran to its end with the exit status recorded by this run; `normalise` with no `--from` refused it with the one refusal naming the missing summary line `Found ... known vulnerabilities`; and neither output file holds an advisory id.

The advisories this report answers come from osv-scanner.

No repair was needed, so nothing changed in the code worktree and no dependencies commit was made. After the repairs: there were none, so the audit's reading at the end of the run is the one above.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner ran in `products/ka-desk` with `--lockfile Cargo.lock` (473 packages) and `--lockfile web/pnpm-lock.yaml` (282 packages), exit 1 (a finished scan with a finding), and reported one advisory, RUSTSEC-2026-0543 in chrono 0.4.45, unscored, no fixed release, published 2026-09-14, no aliases. `normalise --from osv-scanner` read it.

Semgrep CE ran 510 rules on 489 files: the product path and the six files the change touches outside it (this change's `changelog-report.md`, `code-integrity-report.md`, `gate_inputs.md`, `qa_record.md`, `review_result.md` and the earlier `security-report.md`). Its two findings are both `yaml.github-actions.security.github-actions-mutable-action-tag` in `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46: a CI workflow the change does not touch, and a supply-chain matter in a workflow with no path for untrusted input, so the sceptical pass drops both (confidence 2).

gitleaks ran once on the product path and once on each of the six touched files outside it. Its two findings are both rule `generic-api-key`, in `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1737 and `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 673: compiled build artifacts of a third-party crate under the `target/` folder, which `products/ka-desk/.gitignore` ignores, so they are not in the product's code and not on the branch. Dropped (confidence 1). The six touched files outside the product path each scanned clean.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (cargo audit as a warning, in output the tool did not read; osv-scanner in the list it read) | excepted — holding | `find-lapsed` lists the entry as holding, lapsing 2027-01-07; nothing to do | none |

## Exceptions and upkeep rows
none written by this run. The existing entry for RUSTSEC-2026-0543 in `products/ka-desk/checks/deps/advisory_exceptions.toml`, last renewed on 2026-12-31, holds under the default window (7 days for an unscored advisory), lapse date 2027-01-07; its row in `system/upkeep.md` already names that date. `cargo audit` reads no exception record and reports chrono as a warning on every run, which the NFDR (RN-10, RN-30) accepts as the standing arrangement.

## Holes in the code
none.

Threats applied: the product's `docs/threats.md` on the branch names both parts (trust boundaries and threat classes), and the review used them. The whole diff `main...85fd618f` was read, with the three developer commits since the first review read on their own. The change moves the change in flight from the removed *Running now* part into *Where the project stands*, adds the drawn word beside the change's name, and gives a screen reader the step lines that the panel no longer draws. Its data path through the boundaries: the change key, each step's name, each run's name and the change's state-file path arrive from the journey server (boundary 1) as the `ChangeStep` reading; the core turns them into `Line` text in `crates/ka-desk-core/src/domain/project_screen/change_place.rs` through `words::fill` into fixed templates, into a line `path` through `reading_view.rs` `state_file_line`, and into the drawn word in `change_marks/step_word.rs`, which reads each step's and each run's name back out of its own line's text (`filled_in`, a prefix/suffix strip against the fixed template) and joins the age on rather than filling it, so a name shaped like a placeholder reads as typed; the names so read are only compared as strings and composed into the word's text, never used as a key, a path or a command. The line keys are `change`, `step-{suffix}`, `run`, the fixed keys of `change_place.rs` and, since the later commits, `not-given-{name}` built from the core's own constant `NOT_GIVEN_LINE_KEY_PREFIX` and fixed names; the step suffix is built by the core's `kept_steps` from a step's place and run index, never from server text, and `compare.rs` reads the `not-given-` prefix only to withhold a mark. Everything crosses to the page as JSON string fields (`web/src/bridge/port.ts` `Line`, with the `unseen` boolean and `running` state kind). The page, `web/src/view/project-view.ts`, writes the text through `textContent` only, the key and state kind through `dataset` (which sets a data attribute, never parses markup), the path through the existing `createPathLine` control, and the unseen flag through `classList` and `tabindex` removal; the one attribute set from a view value is `data-line-key`, used by `style.css` for the ink rule on the key `change` alone, and a key is the core's constant, not server text. No `innerHTML`, `insertAdjacentHTML`, `outerHTML`, `eval`, `new Function`, `document.write` or `srcdoc` exists anywhere under `web/src` (searched this run; every `setAttribute` there sets a fixed ARIA or marker attribute). So the threat class "markup or script injected through journey text" has no path through this change, and the change request's item 8 has a test for it on the branch (`web/tests/ui/change-place.test.ts`). The change adds no command to the page's capability (`capabilities/default.json` unchanged against `main`), changes no CSP (`tauri.conf.json` unchanged), adds no entry point, no environment read, no network destination and no dependency; the page still derives no word of its own and asks for no move. The step lines marked `unseen` are hidden with the existing `.announcer` visually-hidden rule and keep their text, so nothing is hidden from a screen reader that is shown on screen or the other way round. The two walk-state lines and their state-file paths that the old part drew are gone with it, which narrows what the page shows of the server's text.

## Not checked
- The NFDR's `cargo audit` output was not read by `normalise`, so no tool-made list of that audit's advisories exists for this run; the one advisory was taken from `osv-scanner` over the same two lockfiles, and the raw `cargo audit` output was read by eye to confirm it reports the same one and no vulnerability.
- `pnpm audit` gives only a pass or a fail and was read as a pass that gave no list; the web lockfile's advisories come from `osv-scanner`'s scan of `web/pnpm-lock.yaml`.
- Semgrep scanned only files tracked by git under the product path and the touched files; the ignored `target/` and `node_modules/` folders were not read by Semgrep.
