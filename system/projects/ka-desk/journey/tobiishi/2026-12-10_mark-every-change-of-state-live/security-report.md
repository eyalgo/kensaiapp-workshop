# Security report

Security: reported

Reviewed at the branch's head, df47451f, over the whole diff from its base on `main`, 48b12504. The change adds the change marks of the project view: a core ledger that compares what each reading's answer last drew and stamps "New", "Updated" and "no longer given" words with an age, and the page's drawing of those marks beside their lines. It adds no crate, no package, no entry point and no network, file or environment read.

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run, in the sense the bookkeeping tool gives it: both of the NFDR's audit commands ran and exited 0, but `normalise` refused each one's output, so no advisory was answered from either. `cargo audit`: "the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read." `pnpm audit`: "the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit." The one advisory `cargo audit` printed, RUSTSEC-2026-0543, was also in osv-scanner's list and was answered from there. Detailed in `## Dependency audit`.
- Exception RUSTSEC-2026-0543 (chrono): **default window used — raise it into the NFDR.** The NFDR (§ 2, QC-23 and its *Advisory exception record* line) says on purpose that it names no window; the exception holds under the 7-day default for an unscored advisory and lapses 2026-12-16. Detailed in `## Exceptions and upkeep rows`.
- Exception RUSTSEC-2026-0543 (chrono): **wire the audit to honor the exception record.** Neither `cargo audit` nor `pnpm audit` nor osv-scanner reads `checks/deps/advisory_exceptions.toml`: no file under the product names it (grep over `*.toml`, `*.rs`, `*.ts`, `*.json`, `*.yml`, `*.sh` outside `target/` and `node_modules/`), and the product has no `.cargo/audit.toml`. Each run reports the advisory again; `cargo audit` itself treats it as an allowed warning and exits 0, so the NFDR's audit stays green. Detailed in `## Exceptions and upkeep rows`.

## Dependency audit
The NFDR names two commands (`products/ka-desk/docs/nfdr.md` § 2, QC-23, *verified by*): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product's root (`nfdr.md` line 44, "Every command below runs from `products/ka-desk/`") in the code worktree on the change's branch, over the whole resolved set: 473 crates in `Cargo.lock`, 282 packages in `web/pnpm-lock.yaml`. `cargo audit` ran with `--json` added, the one change the shared rules allow.

Before the repairs:
- `cargo audit --json` exited 0 against an advisory database of 1640 entries last updated 2026-12-10: `"vulnerabilities": {"found": false, "count": 0}`, and one allowed warning, `unmaintained`: RUSTSEC-2026-0543, chrono 0.4.45, published 2026-09-14, no patched version.
- `pnpm --dir web audit --audit-level critical` exited 0: "No known vulnerabilities found" (preceded by pnpm's engine warning, Node 26 against the manifest's Node 24, which is not an advisory).

The bookkeeping tool's `normalise` refused both outputs, quoted above, so no advisory was answered from the audits' own output. osv-scanner reported the one id the audits held, on the same package, and it was answered from its list.

After the repairs: nothing was repaired, no lockfile or pin moved, and no exception was written or renewed, so the outputs above stand as the audit's state at the branch's tip. `cargo audit` reports the same allowed warning because it does not read the exception record.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner read the three files that resolve ka-desk's own dependencies: `products/ka-desk/Cargo.lock` (473 packages), `products/ka-desk/web/pnpm-lock.yaml` (282) and `products/ka-desk/.behave/uv.lock` (16, the Behave harness's). It exited 1 with RUSTSEC-2026-0543 on chrono 0.4.45 alone; the pnpm and uv sets carry no advisory.

Semgrep (ruleset `p/default`, 510 rules, 361 files scanned, limited to files tracked by git, so `target/` and `node_modules/` were not read) ran over the product path and the ten change records outside it. It flagged `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46, rule `github-actions-mutable-action-tag`. Both lines are already on `main`, the change does not touch the file (its diff names no path under `.github/`), and a CI-workflow finding with no path for untrusted input is an exclusion of the sceptical pass (confidence 3). Not counted.

gitleaks ran once on the product path and once on each of the ten change records outside it. Its two findings are `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 672 and `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1738, rule `generic-api-key`: compiled metadata of the third-party `muda` crate under `target/`, which `products/ka-desk/.gitignore` ignores (`/target`), outside the change's diff and not product code (confidence 1). Not counted. The ten records: nothing found.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | osv-scanner (and printed by `cargo audit`, whose output the tool refused) | excepted — the existing exception holds | `find-lapsed` returned the entry as holding, lapsing 2026-12-16. No fixed release exists (unmaintained, `fixed: null`). The record's reason was re-checked on this branch: `cargo tree -i chrono --target all -e normal,build,dev` prints "nothing to print", no file under `crates/` names chrono, and this change adds no crate or package (`Cargo.toml`, `Cargo.lock`, `package.json`, `pnpm-lock.yaml`, `uv.lock` and `pyproject.toml` are not in its diff). Nothing written | none |

## Exceptions and upkeep rows
none written, renewed or removed. The one entry in `products/ka-desk/checks/deps/advisory_exceptions.toml`, RUSTSEC-2026-0543 (chrono), with its renewal of 2026-12-09, holds until 2026-12-16 under the **default window** (7 days, unscored; the NFDR names none), and its row in `system/upkeep.md` stands as the security review of 2026-12-08_add-an-instance-on-first-use wrote it, next due 2026-12-16. The audit does **not** read the record (see `## Left for the PM`).

## Holes in the code
none.

The threats file, `products/ka-desk/docs/threats.md`, names both parts on this branch: ten trust boundaries and eight threat classes. The review read the change's diff against them, and against the OWASP Top 10:2025 list for code that serves, stores or processes input (the Rust core and the page), with Semgrep's and gitleaks' findings as candidates. What was traced:

- **Markup or script injected through journey text (QC-18, QC-19).** The new ledger (`crates/ka-desk-core/src/domain/change_marks.rs`, `compare.rs`, `place.rs`, `snapshot.rs`) copies each drawn line's `text` into memory and compares it by equality; it never parses it, and the words it writes onto the view (`MARK_NEW`, `MARK_CHANGED`, `STATE_MARK`, `PART_GONE`) are fixed templates filled only with an age computed from a `Duration`. Mark and gone-line keys are `mark-<n>` and `changed-gone-<n>` from an integer counter. On the page, `web/src/view/change-mark.ts` writes the mark with `textContent`, and `header.ts` and `project-view.ts` place the element with `after`, `append` and `arrange`; grep over `web/src` finds no `innerHTML`, `insertAdjacentHTML`, `document.write` or `eval`. No path inserts journey text as HTML.
- **A malformed or hostile server answer (QC-17).** The change reads nothing new from a server. Its inputs are the `Part` and `Line` values the project screen already built from typed readings, and the `Answered` groups `project_screen.rs`, `running.rs` and `stands.rs` derive from the same lines.
- **A secret leaking (QC-22) · opening a path ka-desk was handed (QC-20).** The ledger keeps the open project's instance folder and name only to tell one project from another (`for_project`); it opens, lists or writes no path, and `Session.marks` is in memory only and never saved (CP-522). No log line is added.
- **New entry points (QC-25) · the page exceeding its reach (QC-26, QC-27) · a listening socket (QC-28).** No `std::env`, `std::fs`, network or socket use is added; the page sends no new command and asks for no permission; `tauri.conf.json` and the capabilities are untouched.
- **A dependency added without a reason (QC-24).** No manifest or lockfile is in the diff.
- **The Behave steps and the page tests** (`.behave/features/change_marks.py`, `steps/*.py`, `web/tests/**`) run fixed JavaScript through Playwright's `evaluate` with the scenario's own arguments. They are files that only test, an exclusion of the sceptical pass, and they are not shipped.

No candidate reached the floor of 8.

## Not checked
- The two NFDR audit outputs were not read by `normalise`, so their advisories were answered from osv-scanner's list alone; `cargo audit` printed the same one id, `pnpm audit` printed none, so nothing the audits reported went unanswered.
- Semgrep read only files tracked by git, so the generated folders `target/`, `node_modules/` and `web/dist-test-bridge/` were not read by it; gitleaks did read `target/` and found only the two compiled-metadata hits above.
