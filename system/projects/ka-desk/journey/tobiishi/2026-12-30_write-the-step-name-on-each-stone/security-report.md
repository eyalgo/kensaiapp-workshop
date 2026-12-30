# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run: both commands the NFDR names ran, but `normalise` refused to read either output, so no advisory was answered from them. `cargo audit --json` was refused because its report carries a `warnings` section (chrono, an unmaintained-crate warning); `pnpm --dir web audit --audit-level critical` was refused because the tool reads only a `uv audit` summary line. The advisories were answered from `osv-scanner`'s list instead, which covers the same two lockfiles. Detail in `## Dependency audit`.
- The exception for RUSTSEC-2026-0543 (chrono) was renewed under the **default window** — raise it into the NFDR. Detail in `## Exceptions and upkeep rows`. (NFDR RN-10 and RN-30 already record that this flag recurs under QC-23 by the owner's choice.)

## Dependency audit
The NFDR names two commands (QC-23, `docs/nfdr.md` lines 327–334): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product path. Both ran in the code worktree, with `--json` added to `cargo audit` as the shared file allows.

Before the repairs: `cargo audit` exit 1, two vulnerabilities, RUSTSEC-2026-0729 and RUSTSEC-2026-0730 in tiny_http 0.12.0 (patched in >=0.12.2), plus two warnings, chrono 0.4.45 unmaintained (RUSTSEC-2026-0543) and field-offset 0.3.6 yanked. `pnpm audit` exit 0 at the critical level, saying "3 vulnerabilities found, 1 moderate, 2 high", none critical.

`normalise` refused both outputs (the two reasons are in `## Left for the PM`), so the tool's bookkeeping of the audit's list did not happen. The advisories named above are read from the raw output and answered through `osv-scanner`'s list, which `normalise` read once the tiny_http advisories were off the lockfile.

After the repairs: `cargo audit --json` exit 0, zero vulnerabilities, one warning left (chrono unmaintained, excepted). `pnpm --dir web audit --audit-level critical` exit 0, "No known vulnerabilities found". `normalise` still refuses both, for the same two reasons.

Also in the same lockfile commit: field-offset moved from the yanked 0.3.6 to 0.3.8, a lockfile bump with no code edit, so `cargo audit`'s yanked warning is gone. It is not an advisory and takes no row below.

## Scanners
- osv-scanner: 2.7.0 — 6 findings, 6 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 1 findings, 0 counted

osv-scanner's first run, on `Cargo.lock` and `web/pnpm-lock.yaml`, reported the six advisories in the table. `normalise` refused that first output because RUSTSEC-2026-0729 is rated only by a score vector that is not CVSS v3; after the lockfile bumps a second run reported only RUSTSEC-2026-0543, and `normalise` read it. The six were answered from the first run's raw ids and the second run's list together.

Semgrep's two findings are both `yaml.github-actions.security.github-actions-mutable-action-tag` in `products/ka-desk/.github/workflows/code-quality.yml` lines 9 and 46: a CI workflow the change does not touch, and a supply-chain matter with no path for untrusted input, so the sceptical pass drops both (confidence 2).

gitleaks' one finding is `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1739, rule `generic-api-key`: a compiled build artifact of a third-party crate, under the git-ignored `target/` folder, not in the product's code and not on the branch. Dropped (confidence 1). The ten files the change touches outside the product path scanned clean.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0729 | tiny_http 0.12.0 | both | fixed | `Cargo.lock` bumped to 0.12.2, the fixed release; tiny_http is an optional dependency of `ka-desk-app` behind the `test-bridge` feature | the dependencies commit |
| RUSTSEC-2026-0730 | tiny_http 0.12.0 | both | fixed | same bump | the dependencies commit |
| GHSA-rx28-c24h-x234 | ws 8.23.1 | osv-scanner (and pnpm audit, below its critical level) | fixed | `pnpm-lock.yaml` moved ws to 8.23.4 within the range `@vitest/browser` declares (fixed >=8.23.2) | the dependencies commit |
| GHSA-w7p6-25gg-jppr | ws 8.23.1 | osv-scanner (and pnpm audit, below its critical level) | fixed | same bump | the dependencies commit |
| GHSA-p9q2-3w37-w9wr | minimatch 11.0.12 | osv-scanner (and pnpm audit, below its critical level) | fixed | `pnpm-lock.yaml` moved minimatch to 11.0.31 within the range madge's chain declares (fixed >=11.0.25) | the dependencies commit |
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (cargo audit as a warning) | excepted — renewed | the existing exception had lapsed on 2026-12-30; renewed on 2026-12-31 after proving chrono is still unreached | the dependencies commit |

## Exceptions and upkeep rows
- `products/ka-desk/checks/deps/advisory_exceptions.toml`, entry RUSTSEC-2026-0543 (chrono): renewal written on 2026-12-31. Reason: `cargo tree -i chrono --target all -e normal,build,dev` prints no path to it, no file under `crates/` or the workspace `Cargo.toml` names chrono, and it sits in `Cargo.lock` only as serde_with's optional chrono-feature dependency, which no ka-desk crate enables; RUSTSEC-2026-0543 still names no fixed release. Window: **default window used**, 7 days for an unscored advisory, from 2026-12-31; lapse date 2027-01-07. Does the audit read the record: `cargo audit` reads no exception record and reports chrono as a warning on every run, which the NFDR (RN-10, RN-30) accepts as the standing arrangement, so the next security step meets the same warning and this renewal. Upkeep row: the existing row in `system/upkeep.md` for this entry was replaced (last done 2026-12-31, next due 2027-01-07).

## Holes in the code
none.

Threats applied: the product's `docs/threats.md` names both parts (trust boundaries and threat classes), and the review used them. The change's path through them: a step's name and a run's name arrive from the journey server (boundary 1), the core turns them into a stone's `words` in `crates/ka-desk-core/src/domain/scene/stone_words.rs` by a pure character transform (hyphen to space, first letter upper-cased, a fixed prefix stripped), and the page draws them in `web/src/view/scene.ts` `drawWords` through `textContent` only. No `innerHTML`, `insertAdjacentHTML`, `outerHTML`, `eval` or `new Function` exists anywhere under `web/src`. So the threat class "markup or script injected through journey text" has no path through this change. The change adds no entry point, no permission, no network destination, no environment read and no dependency; the page derives no word of its own (CP-700 to CP-702 keep the words beside the server's name, never in its place).

## Not checked
- The NFDR's two audit outputs were not read by `normalise`, so no tool-made list of the audit's advisories exists for this run; the advisories were taken from `osv-scanner` over the same two lockfiles, and from the raw audit output.
- Semgrep scanned only files tracked by git under the product path and the touched files; the ignored `target/` and `node_modules/` folders were not read by Semgrep.
