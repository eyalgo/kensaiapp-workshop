# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run, in the sense the bookkeeping tool gives it: both of the NFDR's audit commands ran and exited 0, but `normalise` refused each one's output, so no advisory was answered from either. `cargo audit`: "the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read." `pnpm audit`: "the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit." The one advisory `cargo audit` printed, RUSTSEC-2026-0543, was also in osv-scanner's list and was answered from there. Detailed in `## Dependency audit`.
- Exception RUSTSEC-2026-0543 (chrono): **default window used — raise it into the NFDR.** The NFDR (§ 2, QC-23 and its *Advisory exception record* line) says on purpose that it names no window; the exception holds under the 7-day default for an unscored advisory and lapses 2026-12-16. Detailed in `## Exceptions and upkeep rows`.
- Exception RUSTSEC-2026-0543 (chrono): **wire the audit to honor the exception record.** Neither `cargo audit` nor `pnpm audit` nor osv-scanner reads `checks/deps/advisory_exceptions.toml`: no file under the product names it, and the product has no `.cargo/audit.toml`. Each run reports the advisory again; `cargo audit` itself treats it as an allowed warning and exits 0, so the NFDR's audit stays green. Detailed in `## Exceptions and upkeep rows`.

## Dependency audit
The NFDR names two commands (`products/ka-desk/docs/nfdr.md` § 2, QC-23, *verified by*): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product's root in the code worktree (`products/ka-desk` on the change's branch) over the whole resolved set: 473 crates in `Cargo.lock`, 282 packages in `web/pnpm-lock.yaml`. `cargo audit` ran with `--json` added, the one change the shared rules allow.

Before the repairs:
- `cargo audit --json` exited 0: `"vulnerabilities": {"found": false, "count": 0}`, and one allowed warning, `unmaintained`: RUSTSEC-2026-0543, chrono 0.4.45, published 2026-09-14, no patched version.
- `pnpm --dir web audit --audit-level critical` exited 0: "No known vulnerabilities found" (preceded by pnpm's engine warning, Node 26 against the manifest's Node 24, which is not an advisory).

The bookkeeping tool's `normalise` refused both outputs, quoted above, so no advisory was answered from the audits' own output. osv-scanner reported the one id the audits held, on the same package, and it was answered from its list.

After the repairs: nothing was repaired, no lockfile or pin moved, and no exception was written or renewed, so the outputs above stand as the audit's state at the branch's tip. `cargo audit` reports the same allowed warning because it does not read the exception record.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner read `products/ka-desk/Cargo.lock` and `products/ka-desk/web/pnpm-lock.yaml`, the two files that resolve ka-desk's own dependencies (the three `Cargo.toml` and `web/package.json` are manifests those lockfiles resolve), and exited 1 with RUSTSEC-2026-0543 on chrono 0.4.45 alone.

Semgrep (ruleset `p/default`, 510 rules, 343 files scanned, 63 skipped by its ignore patterns, `target/` and `node_modules/` among them) flagged `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46, rule `github-actions-mutable-action-tag` (`actions/checkout@v4`, `actions/upload-artifact@v4`). Both lines are already on `main`, the change does not touch the file (its diff names no path under `.github/`), and a CI-workflow finding with no path for untrusted input is an exclusion of the sceptical pass (confidence 3). Not counted.

gitleaks ran once on the product path and once on each of the ten change records outside it. Its two findings are `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1738 and `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 673, rule `generic-api-key`: compiled metadata of the third-party `muda` crate under `target/`, which `products/ka-desk/.gitignore` ignores, outside the change's diff and not product code (confidence 1). Not counted. The ten records: nothing found.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | osv-scanner (and printed by `cargo audit`, whose output the tool refused) | excepted — the existing exception holds | `find-lapsed` returned the entry as holding, lapsing 2026-12-16; no fixed release exists (unmaintained), and the record's reason stands: chrono is in `Cargo.lock` only as an optional dependency of serde_with, which no ka-desk crate enables, and this change adds no crate (`crates/*/Cargo.toml` and `Cargo.lock` are not in its diff). Nothing written | none |

## Exceptions and upkeep rows
none written, renewed or removed. The one entry in `products/ka-desk/checks/deps/advisory_exceptions.toml`, RUSTSEC-2026-0543 (chrono), holds until 2026-12-16 under the **default window** (7 days, unscored; the NFDR names none), and its row in `system/upkeep.md` stands as the last security review wrote it, next due 2026-12-16. The audit does **not** read the record (see `## Left for the PM`).

## Holes in the code
none.

Lists applied: the product is code that stores and processes input (a desktop app, NFDR § 2 and § 3), so the OWASP Top 10:2025 list was read over the diff from `main` to the branch head. The threats file, `products/ka-desk/docs/threats.md`, names both parts, and the review looked at its trust boundaries and for its threat classes. The agentic list was not applied: the change ships no skill, prompt or launcher.

What the change adds, and what was traced:

- **The web page's motion** (`web/src/motion/*`, `web/src/view/pause-control.ts`, `scene.ts`, `header.ts`, `renderer.ts`, `project-view.ts`). The only journey text that reaches the new code is `SceneObject.name`, written into a `data-scene-for` attribute through `dataset` (`scene.ts` `drawMarks`), never parsed as markup; every other value the motion reads is a constant from `timings.ts`, a number from the pointer's position, or a boolean from the view. The `querySelectorAll` selectors are built from the constant `KINDS` list, and the control's words come from `view.controls` through `textContent` (QC-18). The new code adds no bridge command and sends nothing to the core: the pause toggle is page state alone (`state.ts`: "Neither is saved or sent anywhere"), so the page's reach is unchanged (QC-26). The grep for `innerHTML`, `insertAdjacentHTML`, `document.write`, `eval` and `new Function` over `web/src` finds nothing. Transforms are set through the Web Animations API, not a `style` attribute, so the CSP stands (QC-19).
- **The reduced-motion port** (`crates/ka-desk-core/src/ports/native.rs` `MotionSetting`, `domain/desk/motion.rs`, `session.rs`, `screen.rs`, `view.rs`). A boolean read on each follow tick with the lock released, carried into the view as `reduced_motion`. No path, no text, no new entry point.
- **The release adapter** (`crates/ka-desk-app/src/adapters/reduced_motion.rs`) asks `NSWorkspace` and takes no input.
- **The test-build adapter** (`adapters/reduced_motion/scripted.rs`, behind the `test-bridge` feature) reads a file named by `KA_DESK_TEST_REDUCED_MOTION`, resolved in `src/main.rs` through the same `test_variable` the other two test variables use (QC-25). An environment variable is trusted input under the sceptical pass, the adapter is compiled out of a release build, and its warning logs the path and the error's kind, never the file's content (QC-22).
- **The change line's key and mark** (`domain/project_screen/changed.rs`, `view/project.rs`): constant keys and a boolean, serialised through serde.

## Not checked
- The two NFDR audits' own output was not read by the bookkeeping tool (refused by `normalise`, quoted in `## Left for the PM`); the one advisory they held was answered through osv-scanner's list.
- The `.behave/features/*.py` harness files and the test modules under `crates/*/tests/` and `web/tests/` were not reviewed as code: files that only test, or only run tests, are outside Half 2's scope.
- The two Semgrep findings sit in a CI workflow the change does not touch; whether to pin the two actions to a commit SHA is a hardening question outside this review's floor, not a hole.
