# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit ran, but its output could not be read by the bookkeeping tool: `normalise` reads uv's audit and osv-scanner only, and refused both `cargo audit`'s and `pnpm audit`'s output ("no summary line"). The one advisory `cargo audit` printed was also in osv-scanner's list under the same id, and was answered from that list; `pnpm audit` printed none. Detailed in `## Dependency audit`.
- Exception RUSTSEC-2026-0543 (chrono): **default window used — raise it into the NFDR.** The NFDR (§ 2, QC-23 and its *Advisory exception record* line, RN-30) states on purpose that it names no window and that this flag recurs under it; the exception holds until 2026-12-16 and nothing was written this run. Detailed in `## Exceptions and upkeep rows`.
- Exception RUSTSEC-2026-0543 (chrono): **wire the audit to honor the exception record.** Neither `cargo audit` nor `pnpm audit` nor osv-scanner reads `checks/deps/advisory_exceptions.toml`, so each run reports the advisory again; `cargo audit` itself treats it as an allowed warning and exits 0. Unchanged from the previous change's report. Detailed in `## Exceptions and upkeep rows`.

## Dependency audit
The NFDR names two commands (`products/ka-desk/docs/nfdr.md` § 2, QC-23, *verified by*; § 10, the QC-23 row): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product's root in the code worktree over the whole resolved set (473 crates, 153 packages).

Before the repairs:
- `cargo audit` exited 0 with one allowed warning: RUSTSEC-2026-0543, chrono 0.4.45, unmaintained, published 2026-09-14, no fixed release.
- `pnpm audit --audit-level critical` exited 0: "No known vulnerabilities found".

The bookkeeping tool's `normalise` refused both outputs (it reads uv's audit and osv-scanner only), so no advisory was answered from the audits' own output; osv-scanner reported the same id on the same package, and it was answered from its list.

After the repairs: no repair was made, so the two runs above stand as the audit's state at the branch's tip. `Cargo.lock` changed on this branch by one line only (the crate `ka-desk-app` listing itself as a dev dependency, for its `testing` feature); no package version moved.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner read `products/ka-desk/Cargo.lock` and `products/ka-desk/web/pnpm-lock.yaml`, the two files that resolve ka-desk's own dependencies and no other product's; it reports RUSTSEC-2026-0543 alone.

Semgrep (ruleset `p/default`, 510 rules, 301 files, `target/` and `node_modules/` excluded by its ignore patterns) scanned the product path and the ten change records outside it. It flagged `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46, rule `github-actions-mutable-action-tag` (`actions/checkout@v4`, `actions/upload-artifact@v4`). Both lines are already on `main`, the change does not touch the file, and a CI-workflow finding with no path for untrusted input is outside the sceptical pass's floor (confidence 3). Not counted.

gitleaks ran once on the product path and once on each of the ten change records outside it. Its two findings are `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1740 and `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 673, rule `generic-api-key`: compiled metadata of the third-party `muda` crate under `target/`, which `products/ka-desk/.gitignore` ignores, outside the change's diff and not product code (confidence 1). Not counted. The ten records: nothing found.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both | excepted | the existing exception holds (`find-lapsed`: holding, lapses 2026-12-16). Re-proved not reached: `cargo tree -i chrono --target all -e normal,build,dev` prints no path, and no file under `crates/` names chrono | none |

## Exceptions and upkeep rows
- Nothing written, renewed or removed this run. The record `products/ka-desk/checks/deps/advisory_exceptions.toml` holds one entry, RUSTSEC-2026-0543 (chrono), published 2026-09-14, renewed 2026-12-09; `find-lapsed` reports it holding, lapse date **2026-12-16**, under the **default window** (7 days, unscored; the NFDR names none). The audit does **not** read the record (see `## Left for the PM`). Its upkeep row in `system/upkeep.md` stands unchanged, next due 2026-12-16.

## Holes in the code
none.

Lists applied: the product is code that stores and processes input (a desktop app, NFDR § 2 and § 3), so the OWASP Top 10:2025 list was read over the diff from `main` to the branch head (128 files; the production code among them, every test and harness file set aside). The agentic list was not applied: the change ships no skill, prompt or launcher.

The change's new trust boundary is a journey server's standard output, NFDR § 2 (a), read for the first time here. What was traced and why nothing reached the floor:

- **Starting the server** (`crates/ka-desk-app/src/adapters/journey_server/launcher.rs`): the program and its one argument are built from the core's folder and two constants (`tools/locked_python.sh`, `mcp/kensaiapp_server.py`), through `Command::new` with `args`, no shell; the core's folder comes only from a listed instance's `.env` `CORE=` line or a chosen core, checked by `instance_core` (QC-21, QC-41). The child's environment is the caller's with `PATH` set from the login shell (QC-43); its standard error is dropped; it runs in its own process group and is ended with SIGKILL and reaped.
- **Reading its answers** (`transport.rs`, `shapes.rs`): one request in flight, lines capped at 8 MiB (a longer line ends the process), a deadline on every wait, and every reply parsed whole against the tool's declared shape before any part reaches the domain, closed sets as enums (QC-17). A reply that is not JSON, lacks a field, or has the wrong type is a typed `Unusable` and the reading is not used. Nothing in an answer is used as a path, a command or a decision beyond the view's words; ka-desk opens no path a server returns (QC-20).
- **What the page may ask** (`entrypoints/commands.rs`, `domain/desk/opening.rs`): the seventh command, `open_project`, carries an instance path and a project name. The core refuses an instance that is not in the listed set (`core_that_can_read` matches `listed.entry.folder == instance`) before any server is touched, and the name goes to the server only as a JSON argument of `tools/call`, never built into a path or a command by ka-desk. The capability file and `build.rs` name exactly the seven commands and grant no `shell`, `fs`, `http`, `process`, `opener` or `updater` permission (QC-26). The new `shown_path` copy target is refused unless the open body shows that path (`requests.rs` line 58, CP-87).
- **What reaches the page** (`web/src/view/header.ts`, `project-view.ts`, `project-field.ts`, `list-layer.ts`, `element.ts`): every server word is written through `textContent`; a grep of `web/src/` for `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval`, `new Function` and `srcdoc` finds nothing (QC-18). The CSP is unchanged (QC-19).
- **What reaches the log** (`domain/failure.rs`, `adapters/logger.rs`, `login_environment.rs`, `settings_file.rs`): the new failures carry a core folder, an instance folder, the project name the owner typed, a reading's name and a category word. A server's refusal text is shown on the page and never logged (`Failure::ProjectRefused`, CP-93). The new `warn` lines carry an adapter name, what failed, why continuing is correct, an error kind and, for the settings file, the temporary file's path under the owner's config folder. No `.env` value, shell output or server text reaches a log line (QC-22).
- **Build features**: the scripted fakes sit behind the new `testing` feature, which `default` does not name; the crate's self dev-dependency enables it for tests only, under resolver 3 (`Cargo.toml` line 9), so a release build holds no fake. The fakes name no process, socket or file. The loopback bridge stays behind `test-bridge` (QC-28).

Candidates read a second time and dropped below the floor: a reply whose `id` is not a number is taken as the reply to the request in flight (`transport.rs`, `reply_in`) — the server is the owner's own core, the result is at worst a typed `Unusable`, and no data from it is used (confidence 2); a project name with path characters reaches the server as typed — the server runs as the owner, on the owner's machine, with no privilege boundary crossed (NFDR § 3, identity not applicable; confidence 2).

## Not checked
- The two NFDR audits' own output was not read by the bookkeeping tool (refused by `normalise`); the one advisory was answered through osv-scanner's list, which held the same id.
- The `.behave/features/*.py` harness files, the test modules under `tests/` of both crates and `web/tests/`, and the `testing`-feature fakes were not reviewed as code: files that only run tests are outside Half 2's scope.
- The server side of the `open_project` argument — how KensaiApp's own journey server treats the project name it is handed — is that server's code, not this product's.
- The Tauri handlers, the window and the installer are reached by no automated layer (NFDR § 9); the release signing identity and the help handoff on a real browser are the owner's release checks, not this review's.
