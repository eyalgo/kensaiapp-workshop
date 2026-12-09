# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit ran, but its output could not be read by the bookkeeping tool: `normalise` refused `cargo audit --json`'s report ("lists warnings in its `warnings` section, and a report with warnings is not read") and `pnpm audit`'s plain text (no uv-style summary line). The one advisory `cargo audit` printed was also in osv-scanner's list under the same id and was answered from there; `pnpm audit` printed none. Detailed in `## Dependency audit`.
- No threats file: the product has no `docs/threats.md`, so the review read its threats off its artifact class.
- Exception RUSTSEC-2026-0543 (chrono): **default window used — raise it into the NFDR.** The NFDR (§ 2, QC-23 and its *Advisory exception record* line, RN-10, RN-30) states on purpose that it names no window and that this flag recurs under it; the exception holds until 2026-12-16 and nothing was written this run. Detailed in `## Exceptions and upkeep rows`.
- Exception RUSTSEC-2026-0543 (chrono): **wire the audit to honor the exception record.** Neither `cargo audit` nor `pnpm audit` nor osv-scanner reads `checks/deps/advisory_exceptions.toml` (the product has no `.cargo/audit.toml` and no file under it names the record), so each run reports the advisory again; `cargo audit` itself treats it as an allowed warning and exits 0. Unchanged from the previous reports. Detailed in `## Exceptions and upkeep rows`.

## Dependency audit
The NFDR names two commands (`products/ka-desk/docs/nfdr.md` § 2, QC-23, *verified by*; § 10, the QC-23 row): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product's root in the code worktree over the whole resolved set (473 crates, 153 packages). `--json` was added to `cargo audit`, the one change the shared rules allow.

Before the repairs:
- `cargo audit --json` exited 0: `vulnerabilities.count` 0; one warning, RUSTSEC-2026-0543, chrono 0.4.45, unmaintained, published 2026-09-14, no patched version (advisory database 1630 entries, updated 2026-12-09).
- `pnpm audit --audit-level critical` exited 0: "No known vulnerabilities found" (one engine warning on standard error: the lockfile wants Node 24 and the machine runs 26, which is not an advisory).

`normalise` refused both outputs, so no advisory was answered from the audits' own output; osv-scanner reported the same id on the same package and it was answered from that list (`## Advisories`).

After the repairs: no repair was made, so the two runs above stand as the audit's state at the branch's tip. The change touches no `Cargo.lock`, no `Cargo.toml`, no `web/package.json` and no `web/pnpm-lock.yaml`.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner read `products/ka-desk/Cargo.lock` (473 packages) and `products/ka-desk/web/pnpm-lock.yaml` (153 packages), the two files that resolve ka-desk's own dependencies and no other product's; it reports RUSTSEC-2026-0543 alone (exit 1, a finished scan with a finding).

Semgrep (ruleset `p/default`, 510 rules run, 307 files tracked by git, 56 files under its ignore patterns) scanned the product path and the nine change records outside it. It flagged `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46, rule `github-actions-mutable-action-tag`. Both lines are already on `main`, the change does not touch the file, and a CI-workflow finding with no path for untrusted input is outside the sceptical pass's floor (confidence 3). Not counted.

gitleaks ran once on the product path and once on each of the nine change records outside it. Its two findings are `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1738 and `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 673, rule `generic-api-key`: compiled metadata of the third-party `muda` crate under `target/`, which `products/ka-desk/.gitignore` ignores, outside the change's diff and not product code (confidence 1). Not counted. The nine records: nothing found.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both | excepted | the existing exception holds (`find-lapsed`: holding, lapses 2026-12-16). Re-proved not reached: `cargo tree -i chrono --target all -e normal,build,dev` prints "nothing to print", and no file under `crates/` names chrono | none |

## Exceptions and upkeep rows
- Nothing written, renewed or removed this run. The record `products/ka-desk/checks/deps/advisory_exceptions.toml` holds one entry, RUSTSEC-2026-0543 (chrono), published 2026-09-14, renewed 2026-12-09; `find-lapsed` reports it holding, lapse date **2026-12-16**, under the **default window** (7 days, unscored; the NFDR names none). The audit does **not** read the record (see `## Left for the PM`). Its upkeep row in `system/upkeep.md` stands unchanged, next due 2026-12-16.

## Holes in the code
none.

Lists applied: the product is code that stores and processes input (a desktop app, NFDR § 2 and § 3), so the OWASP Top 10:2025 list was read over the diff from `main` to the branch head (18 files under `products/ka-desk/`; the eight production files among them, every test, feature and step file set aside). The agentic list was not applied: the change ships no skill, prompt or launcher. The product has no `docs/threats.md`, so both parts were read off the artifact class.

What the change is, and why nothing reached the floor:

- **Scope of the production diff**: `ka-desk-core/src/domain/project.rs` (the open project now records whether `read_journey` is offered, whether it is returning, the last withdrawal or return, and the latest moment it was seen), `domain/desk/following.rs` (the offers ask hands that listing to the open project in the same hold that records the connection), `domain/project_screen.rs`, `project_screen/stands.rs`, `project_screen/running.rs`, the new `project_screen/changed.rs` (the words beside a part saying the reading was withdrawn or came back, with an age), `domain/words.rs` (the new strings and `STEP_RUN` reworded) and `domain.rs` (one re-export). All of it is the core crate's domain, behind the ports; no adapter, command, capability, config, CSP, web view or workflow file changes.
- **New data reaching the domain**: one boolean, `offers.journey`, which the adapter already derives on `main` from the server's `tools/list` answer parsed against its declared shape (`journey_server/shapes.rs`, QC-17), and the injected clock's `Moment`. Neither is a string from outside. The age words are built from integer division of elapsed seconds (`changed.rs`), and `saturating_sub` keeps a clock that moved backwards from underflowing.
- **New text and how it is placed**: every new string in `words.rs` is a constant; `fill` is a single left-to-right pass that copies a value verbatim and never re-scans it for placeholders, so a value holding `{age}` or another token is not expanded. The one server-sourced string in touched text, `{run name}` in `STEP_RUN`, was already placed on `main`; the change only rewords the template around it. The web view draws every line with `textContent` (`web/src/view/element.ts`), and a grep of `web/src/` for `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval`, `new Function` and `srcdoc` finds nothing (QC-18).
- **No new entry point, I/O or process**: the diff adds no `Command`, `std::fs`, `std::env`, socket, path or shell use, and touches no file under `ka-desk-app/src/`. QC-25's structural test on environment reads and QC-26's capability set are unaffected.
- **Fail-safe direction**: a withdrawn reading hides what was held (CP-73) and a returning one waits for the first answer before showing (CP-110, CP-112), so a stale value is never drawn as current; the change removes information from the view rather than exposing any.

Candidates read a second time and dropped below the floor: a `Moment` whose `since_start` runs backwards gives an age of zero rather than an error (`elapsed_since`), which is a display matter with no attacker (confidence 1); the `see` method keeps the latest moment by comparison, so an out-of-order answer cannot move it backwards (confidence 1); Semgrep's two mutable-action-tag lines and gitleaks' two `target/` lines are above.

## Not checked
- The two NFDR audits' own output was not read by the bookkeeping tool (refused by `normalise`); the one advisory was answered through osv-scanner's list, which held the same id.
- The three `.behave/features/*.feature` files, `.behave/features/steps/journey_reading_steps.py`, `ka-desk-app/tests/journey_withdrawal.rs` and the five `tests.rs` modules under `ka-desk-core/src/domain/` were not reviewed as code: files that only run tests are outside Half 2's scope.
- The server side — how KensaiApp's own journey server decides what it offers and when — is that server's code, not this product's.
- The Tauri handlers, the window and the installer are reached by no automated layer (NFDR § 9) and are the owner's release checks, not this review's.
