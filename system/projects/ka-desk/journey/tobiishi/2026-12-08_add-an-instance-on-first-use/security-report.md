# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit ran, but its output could not be read by the bookkeeping tool: `normalise` reads uv's audit and osv-scanner only, and refused both `cargo audit`'s and `pnpm audit`'s output ("no summary line"). Every advisory the two audits printed was also in osv-scanner's list under the same ids, and was answered from that list. Detailed in `## Dependency audit`.
- Exception RUSTSEC-2026-0543 (chrono): **default window used — raise it into the NFDR.** The NFDR (§ 2, QC-23 and its *Advisory exception record* line) states on purpose that it names no window; the 7-day default for an unscored advisory, measured from publication, had already closed when the exception was first written, so it was renewed the same day and lapses 2026-12-16. Detailed in `## Exceptions and upkeep rows`.
- Exception RUSTSEC-2026-0543 (chrono): **wire the audit to honor the exception record.** Neither `cargo audit` (which takes `--ignore <ADVISORY_ID>`) nor `pnpm audit` (`--ignore <GHSA id>`) nor osv-scanner reads `checks/deps/advisory_exceptions.toml`; each run will report the advisory again. `cargo audit` itself treats it as an allowed warning and exits 0, so the NFDR's audit stays green. Detailed in `## Exceptions and upkeep rows`.
- The tinypool pin lives in a new file, `products/ka-desk/web/pnpm-workspace.yaml`, because pnpm 11 no longer reads `pnpm.overrides` from `package.json`. It is not an added package, so QC-24's design gate did not fire; the PM may want the SDD or NFDR to name the file. Detailed in `## Advisories`.

## Dependency audit
The NFDR names two commands (`products/ka-desk/docs/nfdr.md` § 2, QC-23, *verified by*): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product's root in the code worktree over the whole resolved set (473 crates, 153 packages).

Before the repairs:
- `cargo audit` exited 0 with one allowed warning: RUSTSEC-2026-0543, chrono 0.4.45, unmaintained, published 2026-09-14, no fixed release.
- `pnpm audit --audit-level critical` exited 1 with two critical advisories on tinypool 2.1.0, path `.>oxfmt>tinypool`: GHSA-5gmw-xhrv-c9v3 (patched >=2.1.1) and GHSA-85c8-ppgw-ccpr (patched >=2.1.2).

The bookkeeping tool's `normalise` refused both outputs (it reads uv's audit and osv-scanner only), so no advisory was answered from the audits' own output; osv-scanner reported the same three ids on the same packages, and each was answered from its list.

After the repairs:
- `cargo audit` exited 0 with the same allowed warning (nothing in `Cargo.lock` changed; the advisory is excepted, and the audit does not read the record).
- `pnpm audit --audit-level critical` exited 0: "No known vulnerabilities found".
- `pnpm install --frozen-lockfile` (the card's Dependencies command) still passes on the new lockfile.

## Scanners
- osv-scanner: 2.7.0 — 3 findings, 3 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner read `products/ka-desk/Cargo.lock` and `products/ka-desk/web/pnpm-lock.yaml`, the two files that resolve ka-desk's own dependencies; after the repairs it reports RUSTSEC-2026-0543 alone.

Semgrep (ruleset `p/default`, 257 files, `target/` and `node_modules/` excluded) flagged `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46, rule `github-actions-mutable-action-tag` (`actions/checkout@v4`, `actions/upload-artifact@v4`). Both lines are already on `main`, the change does not touch the file, and a CI-workflow finding with no path for untrusted input is outside the sceptical pass's floor (confidence 3). Not counted.

gitleaks ran once on the product path and once on each of the nine change records outside it. Its two findings are `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 672 and `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1737, rule `generic-api-key`: compiled metadata of the third-party `muda` crate under `target/`, which `products/ka-desk/.gitignore` ignores, outside the change's diff and not product code (confidence 1). Not counted. The nine records: nothing found.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| GHSA-5gmw-xhrv-c9v3 | tinypool 2.1.0 (via oxfmt 0.66.0, a dev dependency) | both | fixed | oxfmt names tinypool 2.1.0 exactly, so `pnpm update tinypool` changed nothing; pinned at 2.1.2 by `overrides` in `web/pnpm-workspace.yaml` (pnpm 11 ignores `pnpm.overrides` in `package.json`); lockfile re-resolved | d32b2cee |
| GHSA-85c8-ppgw-ccpr | tinypool 2.1.0 (via oxfmt 0.66.0, a dev dependency) | both | fixed | the same pin, 2.1.2 being this advisory's fixed release | d32b2cee |
| RUSTSEC-2026-0543 | chrono 0.4.45 | both | excepted | no fixed release (unmaintained). Not reached: chrono is in `Cargo.lock` only as an optional dependency of serde_with (its `chrono` feature), which no ka-desk crate enables; `cargo tree -i chrono --target all -e normal,build,dev` prints no path, and no file under `crates/` names chrono | d32b2cee |

## Exceptions and upkeep rows
- **record created**: `products/ka-desk/checks/deps/advisory_exceptions.toml`, the NFDR's named path. Entry RUSTSEC-2026-0543, distribution chrono, published 2026-09-14, reason as in the table above. **default window used** (7 days, unscored): the first lapse date computed was 2026-09-21, already past, so `find-lapsed` returned the entry as lapsed and a renewal dated 2026-12-09 was written with the reason unchanged; the lapse date is now **2026-12-16**. The audit does **not** read the record (see `## Left for the PM`).
- **register created**: `system/upkeep.md`, one row — task: take chrono off the lockfile when a maintained release or a serde_with without its chrono feature lands, or renew; rule: the record's RUSTSEC-2026-0543 entry; cadence every 7 days while the exception stands; last done 2026-12-09; next due 2026-12-16; reminder: the next change's security step, whose osv-scanner run and `find-lapsed` call flag it.

## Holes in the code
none.

Lists applied: the product is code that stores and processes input (a desktop app, NFDR § 2 and § 3), so the OWASP Top 10:2025 list was read over the diff from `main` to the branch head — every Rust adapter at a trust boundary (`instance_core`, `login_environment` and its developer-tools check, `tool_finder`, `settings_file` with its disk and format modules, `test_bridge`, `help`, `folder_dialog`, `logger`, `clipboard`, `window_title`), the composition root and build script, the six Tauri commands, the capability and CSP configuration, and every web bridge and view module. The agentic list was not applied: the change ships no skill, prompt or launcher.

What was traced and why nothing reached the floor: the `.env` reader keeps only the first `CORE=` value and drops every other line (QC-22); the login shell runs a constant script with stdin closed and stderr dropped, and only the text between two constant markers is kept, never logged (QC-43); the tool finder reads metadata and runs nothing (QC-44); the settings reader refuses any key outside its shape and any relative path, and the writer uses create-new plus rename (QC-29); every page command that names an instance is checked against the listed set before any path is used (`choose_instance_core`, `remove_instance`, `copy_path`), so the page cannot make the core read a path of its own (QC-20); the help adapter opens a constant address and the page's link routes every activation to it (QC-26); the page writes text only through `textContent` (QC-18); the loopback bridge sits behind the `test-bridge` feature, off by default (QC-28); the CSP is `default-src 'none'`, scripts self only, `connect-src 'none'` (QC-19). Failures are logged with a folder, a tool or a category and never a `.env` value or shell output.

## Not checked
- The two NFDR audits' own output was not read by the bookkeeping tool (refused by `normalise`); their advisories were answered through osv-scanner's list, which held the same ids.
- The `.behave/features/*.py` harness files and the test modules under `tests/` were not reviewed as code: files that only run tests are outside Half 2's scope.
- The release signing identity (`"signingIdentity": "-"`, ad-hoc) and the help handoff on a real browser are the owner's release checks (NFDR § 9), not this review's.
