# Security report

Security: reported

This is the second security review of the branch. The first (commit 74b21dea) ran at commit dc9e2e98; since then the branch gained three commits, 19b7da25, 64bad96d and ba9d1444, which split three Rust test modules into smaller files and add a Behave scenario for the missing-tools screen's pause control. This review was made over the whole diff from the branch's base, e38729aa, to its head, ba9d1444, not over those three commits alone, and it did not take the first report's findings as given.

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run, in the sense the bookkeeping tool gives it: both of the NFDR's audit commands ran and exited 0, but `normalise` refused each one's output, so no advisory was answered from either. `cargo audit`: "the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read." `pnpm audit`: "the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit." The one advisory `cargo audit` printed, RUSTSEC-2026-0543, was also in osv-scanner's list and was answered from there. Detailed in `## Dependency audit`.
- Exception RUSTSEC-2026-0543 (chrono): **default window used — raise it into the NFDR.** The NFDR (§ 2, QC-23 and its *Advisory exception record* line) says on purpose that it names no window; the exception holds under the 7-day default for an unscored advisory and lapses 2026-12-16. Detailed in `## Exceptions and upkeep rows`.
- Exception RUSTSEC-2026-0543 (chrono): **wire the audit to honor the exception record.** Neither `cargo audit` nor `pnpm audit` nor osv-scanner reads `checks/deps/advisory_exceptions.toml`: no file under the product names it (grep over `*.toml`, `*.rs`, `*.ts`, `*.json`, `*.yml`, `*.sh` outside `target/` and `node_modules/`), and the product has no `.cargo/audit.toml`. Each run reports the advisory again; `cargo audit` itself treats it as an allowed warning and exits 0, so the NFDR's audit stays green. Detailed in `## Exceptions and upkeep rows`.

## Dependency audit
The NFDR names two commands (`products/ka-desk/docs/nfdr.md` § 2, QC-23, *verified by*): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product's root (`nfdr.md` line 44, "Every command below runs from `products/ka-desk/`") in the code worktree on the change's branch, over the whole resolved set: 473 crates in `Cargo.lock`, 282 packages in `web/pnpm-lock.yaml`. `cargo audit` ran with `--json` added, the one change the shared rules allow.

Before the repairs:
- `cargo audit --json` exited 0 against an advisory database of 1631 entries last updated 2026-12-10: `"vulnerabilities": {"found": false, "count": 0}`, and one allowed warning, `unmaintained`: RUSTSEC-2026-0543, chrono 0.4.45, published 2026-09-14, no patched version.
- `pnpm --dir web audit --audit-level critical` exited 0: "No known vulnerabilities found" (preceded by pnpm's engine warning, Node 26 against the manifest's Node 24, which is not an advisory).

The bookkeeping tool's `normalise` refused both outputs, quoted above, so no advisory was answered from the audits' own output. osv-scanner reported the one id the audits held, on the same package, and it was answered from its list.

After the repairs: nothing was repaired, no lockfile or pin moved, and no exception was written or renewed, so the outputs above stand as the audit's state at the branch's tip. `cargo audit` reports the same allowed warning because it does not read the exception record.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner read the three files that resolve ka-desk's own dependencies: `products/ka-desk/Cargo.lock` (473 packages), `products/ka-desk/web/pnpm-lock.yaml` (282) and `products/ka-desk/.behave/uv.lock` (16, the Behave harness's: behave, httpx, playwright and what they pull in). The three `Cargo.toml`, `web/package.json` and `.behave/pyproject.toml` are the manifests those lockfiles resolve. It exited 1 with RUSTSEC-2026-0543 on chrono 0.4.45 alone; the pnpm and uv sets carry no advisory. The first review did not scan `.behave/uv.lock`; this one did, and it adds nothing.

Semgrep (ruleset `p/default`, 510 rules, 345 files scanned, limited to files tracked by git, so `target/` and `node_modules/` were not read) flagged `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46, rule `github-actions-mutable-action-tag` (`actions/checkout@v4`, `actions/upload-artifact@v4`). Both lines are already on `main`, the change does not touch the file (its diff names no path under `.github/`), and a CI-workflow finding with no path for untrusted input is an exclusion of the sceptical pass (confidence 3). Not counted.

gitleaks ran once on the product path and once on each of the eleven change records outside it (the ten of the first review, and `security-report.md` itself, which is now on the branch). Its two findings are `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 673 and `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1738, rule `generic-api-key`: compiled metadata of the third-party `muda` crate under `target/`, which `products/ka-desk/.gitignore` ignores (`/target`), outside the change's diff and not product code (confidence 1). Not counted. The eleven records: nothing found.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | osv-scanner (and printed by `cargo audit`, whose output the tool refused) | excepted — the existing exception holds | `find-lapsed` returned the entry as holding, lapsing 2026-12-16. No fixed release exists (unmaintained, `fixed: null`). The record's reason was re-checked on this branch: `cargo tree -i chrono --target all -e normal,build,dev` prints "nothing to print", no file under `crates/` names chrono, and this change adds no crate or package (`Cargo.toml`, `Cargo.lock`, `package.json`, `pnpm-lock.yaml`, `uv.lock` and `pyproject.toml` are not in its diff). Nothing written | none |

## Exceptions and upkeep rows
none written, renewed or removed. The one entry in `products/ka-desk/checks/deps/advisory_exceptions.toml`, RUSTSEC-2026-0543 (chrono), with its renewal of 2026-12-09, holds until 2026-12-16 under the **default window** (7 days, unscored; the NFDR names none), and its row in `system/upkeep.md` stands as the security review of 2026-12-08_add-an-instance-on-first-use wrote it, next due 2026-12-16. The audit does **not** read the record (see `## Left for the PM`).

## Holes in the code
none.

Lists applied: the product is code that stores and processes input (a desktop app, NFDR § 2 and § 3), so the OWASP Top 10:2025 list was read over the diff from `main` to the branch head. The threats file, `products/ka-desk/docs/threats.md`, names both parts (ten trust boundaries, eight threat classes), and the review looked at its trust boundaries and for its threat classes. The agentic list was not applied: the change ships no skill, prompt or launcher.

What the change adds, and what was traced:

- **The web page's motion** (`web/src/motion/ambient.ts`, `effects.ts`, `entrance.ts`, `index.ts`, `rise.ts`, `state.ts`, `timings.ts`, `turn.ts`; `web/src/view/pause-control.ts`, `scene.ts`, `header.ts`, `renderer.ts`, `project-view.ts`, `project-list.ts`, `setup-screens.ts`, `panel.ts`, `shared-controls.ts`, `list-layer.ts`). Journey text reaches the new code at one point: `SceneObject.name`, written by `scene.ts` `drawMarks` into a `data-scene-for` attribute through `dataset`, an attribute value the browser never parses as markup (threat class "markup or script injected through journey text", QC-18). Every other value the motion reads is a constant from `timings.ts`, a number from the pointer's position (`turn.ts`, clamped to −1..1), the element's own computed `transform`, or a boolean from the view. `ambient.ts` builds its `querySelectorAll` selectors from the constant `KINDS` list, and `pause-control.ts` writes the control's words from `view.controls` through `textContent`. The grep for `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval`, `new Function`, `setAttribute("style"`, `cssText`, `srcdoc` and `javascript:` over `web/src` finds nothing. Transforms and translations are set through the Web Animations API (`element.animate`), and the two custom properties in `scene.ts` through `style.setProperty`, so the content security policy stands unchanged (`tauri.conf.json` is not in the diff; QC-19). The new code adds no bridge command and sends nothing to the core: the pause toggle is page state alone (`state.ts`: "Neither is saved or sent anywhere"), `capabilities/default.json` is not in the diff and still grants the seven commands, so the page's reach is unchanged (threat class "the page exceeding its reach", QC-26, QC-27).
- **The reduced-motion port** (`crates/ka-desk-core/src/ports/native.rs` `MotionSetting`, `domain/desk/motion.rs`, `desk.rs`, `following.rs`, `session.rs`, `screen.rs`, `view.rs`). A boolean read on each follow tick with the lock released (`motion.rs` `follow_reduced_motion`), and once at `Desk::open` before the first view, carried into the view as `reduced_motion`. No path, no text, no new entry point.
- **The release adapter** (`crates/ka-desk-app/src/adapters/reduced_motion.rs` `WorkspaceReducedMotion`) asks `NSWorkspace::accessibilityDisplayShouldReduceMotion` and takes no input.
- **The test-build adapter** (`adapters/reduced_motion/scripted.rs`, declared behind `#[cfg(feature = "test-bridge")]` in `reduced_motion.rs`) reads a file named by `KA_DESK_TEST_REDUCED_MOTION`, resolved in `src/main.rs` through the same `test_variable` the other three test variables use and only in the `test-bridge` build of `main` (QC-25). An environment variable is trusted input under the sceptical pass, the adapter is compiled out of a release build, and its warning logs the path and the error's kind (`error.kind().to_string()`), never the file's content (threat class "a secret leaking", QC-22). The file's text is compared to the constant `"on"` and discarded.
- **The change line's key and mark** (`domain/project_screen/changed.rs`, `view/project.rs`): two constant keys and a boolean `marks_change`, serialised through serde; `scene.rs` adds a boolean `running`. Neither carries text.
- **The three commits since the first review** (19b7da25, 64bad96d, ba9d1444) touch `crates/ka-desk-core/src/domain/{desk,project_screen,desk/following}/tests.rs` and the files split out of them under `tests/`, `.behave/features/*`, and no module a release build compiles. They add no path for input and were not reviewed as code (files that only test are outside Half 2's scope).

## Not checked
- The two NFDR audits' own output was not read by the bookkeeping tool (refused by `normalise`, quoted in `## Left for the PM`); the one advisory they held was answered through osv-scanner's list.
- The `.behave/features/*.py` harness files and the test modules under `crates/*/tests/`, `crates/*/src/**/tests.rs`, `crates/*/src/**/tests/` and `web/tests/` were not reviewed as code: files that only test, or only run tests, are outside Half 2's scope.
- The two Semgrep findings sit in a CI workflow the change does not touch; whether to pin the two actions to a commit SHA is a hardening question outside this review's floor, not a hole.
- `style.css` was read for `url(` and `@import` of a host other than the two font hosts and for `expression(`: none. Its 101 changed lines otherwise set keyframe-free resting poses and were not reviewed further.
