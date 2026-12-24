# Security report

Security: reported

This report covers the whole branch as it stands at `54d63200`, the head before this run's own commit. It is the second security run on this branch: the first, at `afc9e807`, reviewed the header's walks marks and the journey change kept through the same project opened again. After it, the owner's ruling of 2026-12-24 (the header keeps its words, marked old, while the server is lost) was built in four developer commits and passed a second code-integrity review at `54d63200`. This run reviewed the branch whole, the two audits, the three scanners and the code, and not only the delta.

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
| `cargo audit --json` (cargo-audit 0.22.2, database at 1691 advisories, updated 2026-12-24) | exit 0; 473 dependencies; `vulnerabilities.found: false`, `count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version; `settings.ignore: []` | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run — the one advisory's exception holds — so the dependency set after the repairs is the set before them, and the audit's answer stands as the table gives it. The branch adds no dependency and removes none: its diff touches no `Cargo.toml`, no `Cargo.lock`, no `package.json` and no `pnpm-lock.yaml` (`git diff --name-only main...HEAD` lists none).

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

**osv-scanner** ran from the worktree root as `osv-scanner scan source --format json --lockfile products/ka-desk/Cargo.lock --lockfile products/ka-desk/web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14. The pnpm lockfile carried no advisory.

**Semgrep CE** ran once as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over `products/ka-desk` and the 11 files the diff touches outside it (the change's records under `system/projects/ka-desk/journey/tobiishi/<key>/`): exit 0, 510 rules on 427 files, 0 errors. Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; a mutable action tag is a hardening measure with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, two findings) and once over each of the 11 touched files outside it (exit 0, no findings, each report readable). The two findings:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` | 674 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore products/ka-desk/target` returns the path). Not in the change, not in the tree the seal merges. Confidence: 1. |
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1739 | `generic-api-key` | Not counted, for the same reason: a second compiled copy of the same crate's metadata in the ignored build output. Confidence: 1. |

No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted — the existing exception holds | No allowed fix: the advisory is an unmaintained-crate notice with no fixed release. `find-lapsed`, given the record and osv-scanner's list, returned the entry as **holding**, lapsing 2026-12-30, so nothing was written. Not reached, re-checked this run: `cargo tree -i chrono --target all -e normal,build,dev` from the product root prints `warning: nothing to print.`, and `grep -rn chrono products/ka-desk/crates` finds nothing; chrono stays in `Cargo.lock` only as `serde_with`'s optional chrono-feature dependency, which no ka-desk crate enables. | none |

## Exceptions and upkeep rows

None written, renewed or removed this run.

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:354–356`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09, renewed 2026-12-09 and 2026-12-23. It holds to **2026-12-30** under the stated default window — 7 days for an unscored advisory — because the NFDR names no window (`nfdr.md:330–331`). **Default window used** on the standing entry, for the PM to raise into the NFDR.
- **Upkeep row:** `system/upkeep.md` already carries the row whose rule cell is `products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono)`, next due 2026-12-30. It stands as it was; nothing to replace.
- **Does the audit read the record?** No. `cargo audit --json` reports `settings.ignore: []` and still lists the excepted chrono warning; the product has no `.cargo` folder and so no `.cargo/audit.toml`; `pnpm audit` has no exception reader; nothing under `products/ka-desk` outside `docs/` names the record (`grep -rln advisory_exceptions`, excluding `node_modules`, `target` and `docs`, finds nothing). The exception is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none.

**Threats applied.** The product's threats file, `products/ka-desk/docs/threats.md`, names both parts on the branch. Trust boundaries: the journey server's standard output → the `journey_server` adapter; the page in the web view → the core; a chosen folder → ka-desk; an instance's `.env` → `instance_core`; the login shell's output → `login_environment`; the `PATH` folders → `tool_finder`; the settings file; ka-desk's own environment → `src/main.rs`; the two font hosts → the page; and, in the test build only, the loopback bridge and the `KA_DESK_TEST_*` variables. Threat classes: markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or an unexpected connection; a dependency with a known advisory or one added without a reason. The review read the change against those, and the OWASP Top 10:2025 list for code that processes input stood behind them.

**What the change touches, traced.** The change is domain bookkeeping and view bookkeeping, on data that already crossed the server boundary before it:

- `crates/ka-desk-core/src/domain/change_marks/header.rs` (new) keeps the header's state words as `String`s and compares them with `!=` to decide whether an `Updated` mark stands; the words it keeps are the walk-states answer's state words, already parsed by the `journey_server` adapter. They are compared, never interpreted, never used as a path, a command or a key into anything. The three mark templates come from constants in `words.rs` (`STATE_MARK`, `HEADER_MARK_WITHDRAWN`, `HEADER_MARK_BACK`), so no server text enters a mark's words.
- `crates/ka-desk-core/src/domain/project/reading_changes.rs` adds a per-reading counter (`taken: u64`, `number`) so the header never takes one change twice. It reads only the offers list, a `Reading` enum and the session's own state. No outside data.
- `crates/ka-desk-core/src/domain/desk/opening.rs` and `project.rs` keep the journey reading's change through the same project opened again: a clone of the session's own `JourneyChange`, moved from the outgoing `OpenProject` to the new one when instance and name match. No file, path or command is opened; the matching is on values the session already holds.
- `crates/ka-desk-core/src/domain/project_screen.rs` — the part built since the first security run — computes `old` as `lost || (offers.walk_states && project.walk_states.old)` and passes `state_unread` into the drawing. Two booleans from the session's own connection state; the title and the old mark are filled from `words.rs` constants. No new entry point and no outside data.
- `crates/ka-desk-core/src/domain/screen/project.rs` passes `HeaderWords` and the latest walks change into the drawing. QC-25's set is unchanged: `grep` over every added line of the diff for `env::`, `std::fs`, `Command`, `TcpListener`, `TcpStream`, `process::`, `fetch(`, `WebSocket`, `invoke(` and `__TAURI__` finds nothing.
- `web/src/view/header.ts` and `web/src/view/project-view.ts` change when a mark element is removed and remember the keys the last non-lost view drew so a line that comes back does not rise again. Every string drawn goes through `textContent` (the existing pattern; `grep -rnE 'innerHTML|outerHTML|insertAdjacentHTML|document\.write|\beval\(|new Function'` over `web/src` finds nothing), so the threats file's first class — markup through journey text — has no path here. The page sends no new command and gains no permission.
- `.behave/features/header_marks.py` and `steps/header_reading_mark_steps.py` are test code: they evaluate JavaScript in the test browser with the scenario's own values. Test-only files are excluded by the sceptical pass.

Semgrep's two candidates and gitleaks' two were each read under this scope and dropped as the `## Scanners` section says. No candidate reached the floor of 8, so nothing was fixed and nothing is reported.

## Not checked

- The two NFDR audit commands' output, as a normalised list: both ran and exited 0, and the bookkeeping tool refused to read either (`## Dependency audit`). Their raw output was read by eye for this report, and says the same as osv-scanner: no vulnerability, one unmaintained-crate warning.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner, because it resolves the test harness's packages and no part of the product.
- `products/ka-desk/target/`, the ignored build output, was read by gitleaks only; Semgrep's default rule set skips it, and nothing the seal merges is there.
