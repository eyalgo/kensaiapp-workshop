# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run: both commands the NFDR names ran to completion, but `normalise` refused to read either output, so no advisory was answered from them by the tool. `cargo audit --json` was refused because its report carries a `warnings` section (chrono, an unmaintained-crate warning); `pnpm --dir web audit --audit-level critical` was refused because the tool reads only a `uv audit` summary line. The one advisory on the branch's lockfiles was answered from `osv-scanner`'s list, which covers the same two lockfiles. Detail in `## Dependency audit`.
- The exception for RUSTSEC-2026-0543 (chrono) holds under the **default window** — raise it into the NFDR. No exception was written by this run; the renewal of 2026-12-31, written by this change's first security run, stands until 2027-01-07. Detail in `## Exceptions and upkeep rows`. (NFDR RN-10 and RN-30 already record that this flag recurs under QC-23 by the owner's choice.)

## Dependency audit
This is the second security run on this branch. The first (its report committed as `a217c43a`, its lockfile bumps as `2a662cbd`) fixed five advisories and renewed the chrono exception. Since then one commit landed, the `close-suite-red` fix (`96ac77de`), which touched three test files and no dependency. This run re-reads the whole branch at its new tip.

The NFDR names two commands (QC-23, `docs/nfdr.md` lines 327–334): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product path. Both ran in the code worktree, with `--json` added to `cargo audit` as the shared file allows.

`cargo audit --json`: exit 0, zero vulnerabilities, one warning, chrono 0.4.45 unmaintained (RUSTSEC-2026-0543), which is excepted. `pnpm --dir web audit --audit-level critical`: exit 0, "No known vulnerabilities found".

`normalise` refused both outputs (the two reasons are in `## Left for the PM`), so the tool made no list from the audit. The advisory above was answered through `osv-scanner`'s list, which `normalise` read.

No repair was needed, so nothing changed in the code worktree and no dependencies commit was made. The audit's answer after the run is the one before it.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 1 findings, 0 counted

osv-scanner ran on `Cargo.lock` (473 packages) and `web/pnpm-lock.yaml` (282 packages) and reported one advisory, RUSTSEC-2026-0543 in chrono 0.4.45, unscored, no fixed release, published 2026-09-14. `normalise` read it.

Semgrep's two findings are both `yaml.github-actions.security.github-actions-mutable-action-tag` in `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46: a CI workflow the change does not touch, and a supply-chain matter in a workflow with no path for untrusted input, so the sceptical pass drops both (confidence 2). Semgrep scanned 475 files: the product path and the twelve files the change touches outside it.

gitleaks' one finding is `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1739, rule `generic-api-key`: a compiled build artifact of a third-party crate under the `target/` folder, which `products/ka-desk/.gitignore` ignores, so it is not in the product's code and not on the branch. Dropped (confidence 1). The twelve files the change touches outside the product path each scanned clean.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (cargo audit as a warning) | excepted — holding | `find-lapsed` lists the entry as holding, lapsing 2027-01-07; nothing to do | none |

## Exceptions and upkeep rows
none written by this run. The existing entry for RUSTSEC-2026-0543 in `products/ka-desk/checks/deps/advisory_exceptions.toml`, renewed on 2026-12-31 by this change's first security run, holds under the default window (7 days for an unscored advisory), lapse date 2027-01-07; its row in `system/upkeep.md` already names that date. `cargo audit` reads no exception record and reports chrono as a warning on every run, which the NFDR (RN-10, RN-30) accepts as the standing arrangement.

## Holes in the code
none.

Threats applied: the product's `docs/threats.md` names both parts (trust boundaries and threat classes), and the review used them. The change's path through them: a step's name and a run's name arrive from the journey server (boundary 1, "a journey server's standard output → the `journey_server` adapter"), the core turns them into a stone's `words` in `crates/ka-desk-core/src/domain/scene/stone_words.rs` by a pure character transform (hyphen or space to space, the first character of each word upper-cased, the fixed prefix `audit-development-` stripped for an audit), and `project_screen/running.rs` reads the same name and run to decide whether a lone audit's panel line names its run. The words cross to the page as a JSON string field (`web/src/bridge/port.ts` `words?: string`) and are drawn in `web/src/view/scene.ts` `drawWords` through `textContent` only, into a `div` with no attribute set from the words. No `innerHTML`, `insertAdjacentHTML`, `outerHTML`, `eval` or `new Function` exists anywhere under `web/src` (searched this run). So the threat class "markup or script injected through journey text" has no path through this change, and the core's own test `nothing_else_in_the_name_changes` asserts a name holding `<b>` tags passes through as text. The change adds no entry point, no permission, no network destination, no environment read and no dependency; the page derives no word of its own (CP-700 to CP-702 keep the words beside the server's name, never in its place). The `close-suite-red` commit touched only `web/tests/ui/frame.test.ts`, `web/tests/ui/scene-words.test.ts` and `web/vitest.config.ts`: test files and the test runner's browser settings (a fixed viewport, a fixed device scale and a fixed Chromium flag), which run no product code with untrusted input and are outside the review's scope.

## Not checked
- The NFDR's two audit outputs were not read by `normalise`, so no tool-made list of the audit's advisories exists for this run; the one advisory was taken from `osv-scanner` over the same two lockfiles, and the raw audit output was read by eye to confirm it reports the same one.
- Semgrep scanned only files tracked by git under the product path and the touched files; the ignored `target/` and `node_modules/` folders were not read by Semgrep.
