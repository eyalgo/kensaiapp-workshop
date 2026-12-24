# Security report

Security: reported

This report covers the branch as it stands at `9131fcc9`, the code-integrity commit that is the head before this run's own. The change moves `createMotion` and its two types out of `web/src/motion/index.ts` into a new `web/src/motion/controller.ts`, unchanged, and adds two motion-rule tests. It touches three product files and four pipeline records, and no manifest or lockfile.

## Why the run stopped

none.

## Left for the PM

- The dependency audit did not run as a readable audit: both NFDR commands executed and exited 0, and the bookkeeping tool refused to normalise either output, for the reasons quoted in `## Dependency audit`. No advisory was answered from them; osv-scanner's list supplied the one advisory answered.
- The one standing exception, RUSTSEC-2026-0543 (chrono), holds under the default window — default window used — raise it into the NFDR; see `## Exceptions and upkeep rows`.
- Neither NFDR audit command reads the exception record — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`.

## Dependency audit

The NFDR names two commands in QC-23, `products/ka-desk/docs/nfdr.md:326–333`: `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product root. Both ran in the change's `code_worktree`, at the product root, over the whole resolved dependency set, with standard output and standard error captured to their own files in a scratch folder made with `mktemp -d` outside the worktree. `--json` was added to `cargo audit`, the one change the skill allows.

| Command | What it reported | Bookkeeping |
|---|---|---|
| `cargo audit --json` (cargo-audit 0.22.2) | exit 0; 473 dependencies; `vulnerabilities.count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run — the one advisory's exception holds — so the dependency set after the repairs is the set before them, and the audit's answer stands as the table gives it. The branch adds no dependency and removes none: `git diff --name-only main...HEAD` lists no `Cargo.toml`, `Cargo.lock`, `package.json` or `pnpm-lock.yaml`.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — found nothing

**osv-scanner** ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14. The pnpm lockfile carried no advisory.

**Semgrep CE** ran once as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over `products/ka-desk` and the four files the diff touches outside it (`changelog-report.md`, `code-integrity-report.md`, `gate_inputs.md` and `review_result.md` in this folder): exit 0, 510 rules on 424 files, 0 errors. Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; a mutable action tag is a hardening measure with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` and once over each of the four touched files outside it: five runs, each exit 0, each report readable and empty. No leaks found.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted — the existing exception holds | No allowed fix: the advisory is an unmaintained-crate notice with no fixed release. `find-lapsed`, given the record and osv-scanner's list, returned the entry as **holding**, lapsing 2026-12-30, so nothing was written. Not reached, re-checked this run: `cargo tree -i chrono --target all -e normal,build,dev` from the product root prints `warning: nothing to print.`, and `grep -rn chrono products/ka-desk/crates` finds nothing; chrono stays in `Cargo.lock` only as `serde_with`'s optional chrono-feature dependency, which no ka-desk crate enables. | none |

## Exceptions and upkeep rows

None written, renewed or removed this run.

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:354–356`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09, renewed 2026-12-09 and 2026-12-23. It holds to **2026-12-30** under the stated default window — 7 days for an unscored advisory — because the NFDR names no window (`nfdr.md:330–331`). **Default window used** on the standing entry, for the PM to raise into the NFDR.
- **Upkeep row:** `system/upkeep.md` already carries the row whose rule cell is `products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono)`, next due 2026-12-30. It stands as it was; nothing to replace.
- **Does the audit read the record?** No. `cargo audit` still lists the excepted chrono warning; the product has no `.cargo` folder and so no `.cargo/audit.toml`; `pnpm audit` has no exception reader; nothing under `products/ka-desk` outside `docs/` names the record. The exception is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none.

**Threats applied.** The product's threats file, `products/ka-desk/docs/threats.md`, names both parts on the branch. Trust boundaries: the journey server's standard output → the `journey_server` adapter; the page in the web view → the core; a chosen folder → ka-desk; an instance's `.env` → `instance_core`; the login shell's output → `login_environment`; the `PATH` folders → `tool_finder`; the settings file; ka-desk's own environment → `src/main.rs`; the two font hosts → the page; and, in the test build only, the loopback bridge and the `KA_DESK_TEST_*` variables. Threat classes: markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or an unexpected connection; a dependency with a known advisory or one added without a reason. The review read the change against those, and the OWASP Top 10:2025 list for code that processes input stood behind them.

**What the change touches, traced.**

- `web/src/motion/controller.ts` (new, 68 lines) is the former body of `index.ts`, moved without a changed line: `git diff main...HEAD` shows the 63 removed lines of `index.ts` reappearing as the new file's content. It wires the motion state, the effects, the ambient motions, the turn, the entrance, the rise and the move, and stops them all when the state stops running. Its inputs are `HTMLElement`s the view hands it (a scene, panels, a line, a stone) and a movement `key` string the view already holds; it reads no journey text, builds no markup, and names no HTML sink — `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `eval`, `new Function` and `document.write` appear nowhere under `web/src/motion/`. Every import is a sibling module of the motion area, so QC-9's boundary (motion imports nothing of the product but the logger) is unchanged, and the `animate(` calls stay inside `web/src/motion/` (QC-13). No boundary in the threats file is crossed by what moved, and no new entry point appears.
- `web/src/motion/index.ts` (now 5 lines) only re-exports `createMotion`, `Motion`, `MotionPage` and `MotionState`, so `web/src/main.ts:12` and the five view importers keep their paths. Re-exports carry no data.
- `web/tests/ui/motion.test.ts` adds two cases that drive the existing `effects.ts` fill guard and `ambient.ts` `forgetRemoved`. A file that only tests is outside the sceptical pass; the two rules they prove were already on `main` and are untouched.

Nothing in the change holds a path, a command, a secret, a server answer or a permission. Confidence that any candidate here is exploitable: 1. No hole was found, so no fix was made and no forbidden move arose.

## Not checked

- The two NFDR audits' own readings: both ran, but the bookkeeping tool refused their outputs (`## Dependency audit`), so the advisories they would have listed were taken from osv-scanner's list alone. The raw `cargo audit` report, read by hand only to describe it here, held the same one advisory and no vulnerability.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile: not given to osv-scanner, because its packages run no part of the product and the NFDR's audit names neither it nor a Python audit.
- `products/ka-desk/web/node_modules/`: installed packages, untracked and ignored, walked by gitleaks only and read by no phase of the code review. This worktree holds no `products/ka-desk/target/` build output.
