# Security report

Security: reported

This report covers the whole branch as it stands at `c2efb971`, the head before this run's own commit: the change's code (the Rust core, two Behave features and their steps) and its records.

## Why the run stopped

none.

## Left for the PM

- The dependency audit did not run: both NFDR commands executed and exited 0, and the bookkeeping tool refused to normalise either output, for the reasons quoted in `## Dependency audit`. No advisory was answered from them; osv-scanner's list supplied the one advisory answered.
- The one standing exception, RUSTSEC-2026-0543 (chrono), holds under the default window — default window used — raise it into the NFDR; see `## Exceptions and upkeep rows`.
- Neither NFDR audit command reads the exception record — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`.

## Dependency audit

The NFDR names two commands in QC-23, `products/ka-desk/docs/nfdr.md:326–333`: `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product root. Both ran in the change's `code_worktree`, at the product root, over the whole resolved dependency set, with standard output and standard error captured to their own files in a scratch folder made with `mktemp -d` outside the worktree. `--json` was added to `cargo audit`, the one change the skill allows.

| Command | What it reported | Bookkeeping |
|---|---|---|
| `cargo audit --json` (cargo-audit 0.22.2, database at 1691 advisories, updated 2026-12-24) | exit 0; 473 dependencies; `vulnerabilities.count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version; `settings.ignore: []` | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run — the one advisory's exception holds — so the dependency set after the repairs is the set before them: `Cargo.lock`, `web/pnpm-lock.yaml` and every manifest are byte for byte as they were at `c2efb971`, and the audit's answer stands as the table gives it. The branch adds no dependency and removes none: its diff touches no `Cargo.toml`, no `Cargo.lock`, no `package.json` and no `pnpm-lock.yaml`.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

**osv-scanner** ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14. The pnpm lockfile carried no advisory.

**Semgrep CE** ran as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over `products/ka-desk` and the 9 files the diff touches outside it (the change's records under `system/projects/ka-desk/journey/tobiishi/<key>/`): exit 0, 510 rules on 428 files, 0 errors. (A first invocation exited 2 because the shell handed it the nine paths as one argument; it was run again with the paths split, and that run is the one reported.) Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; the finding is a hardening measure (a mutable action tag) with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, two findings) and once over each of the 9 touched files outside it (exit 0, no findings, each report readable). The two findings:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` | 674 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore -v` returns `products/ka-desk/.gitignore:3:/target`). Not in the change, not in the tree the seal merges. Confidence: 1. |
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1738 | `generic-api-key` | Not counted, for the same reason. Confidence: 1. |

No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted — the existing exception holds | No allowed fix: the advisory is an unmaintained-crate notice with no fixed release. `find-lapsed`, given the record and osv-scanner's list, returned the entry as **holding**, lapsing 2026-12-30, so nothing was written. Not reached, re-checked this run: `cargo tree -i chrono --target all -e normal,build,dev` from the product root prints `warning: nothing to print.`, and `grep -rn chrono products/ka-desk/crates` finds nothing; chrono stays in `Cargo.lock` only as `serde_with`'s optional chrono-feature dependency, which no ka-desk crate enables. | none |

## Exceptions and upkeep rows

None written, renewed or removed this run.

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:354–356`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09, renewed 2026-12-09 and 2026-12-23. It holds to **2026-12-30** under the stated default window — 7 days for an unscored advisory — because the NFDR names no window (`nfdr.md:330–331`). **Default window used** on the standing entry, for the PM to raise into the NFDR.
- **Upkeep row:** `system/upkeep.md` already carries the row whose rule cell is `products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono)`, next due 2026-12-30. It stands as it was; nothing to replace.
- **Does the audit read the record?** No. `cargo audit --json` reports `settings.ignore: []` and still lists the excepted chrono warning; the product has no `.cargo/audit.toml` and no `.cargo` folder; `pnpm audit` has no exception reader. The exception is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none.

**Threats applied.** The product's threats file, `products/ka-desk/docs/threats.md`, names both parts on the branch. Trust boundaries: the journey server's standard output → the `journey_server` adapter; the page in the web view → the core; a chosen folder → ka-desk; an instance's `.env` → `instance_core`; the login shell's output → `login_environment`; the `PATH` folders → `tool_finder`; the settings file; ka-desk's own environment → `src/main.rs`; the two font hosts → the page; and, in the test build only, the loopback bridge and the `KA_DESK_TEST_*` variables. Threat classes: markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or an unexpected connection; a dependency with a known advisory or one added without a reason. The review read the change against those, and the OWASP Top 10:2025 list for code that processes input stood behind them.

**What the change touches, traced.** The change is domain bookkeeping inside `ka-desk-core`, on state the session already holds; no byte of server text, no path and no environment value enters a new use:

- `crates/ka-desk-core/src/domain/project.rs` and `project/reading_changes.rs` add one boolean to `OpenProject`, `walks_listed_at_loss`, copied once per loss from the listing in force (`ReadingChanges::listing`, three booleans the session already keeps), and read only while `lost_since` is `Some`. A boolean copied from booleans: no outside data, no sink.
- `crates/ka-desk-core/src/domain/project_screen.rs` replaces `offers.walk_states || lost` with `header_walks`, which picks which listing the header reads (the one at the loss, or the current offers) and otherwise draws the same held `WalkStates` through the same `status` helper and the same constant words. The server's answer is compared and matched on its enum (`WalkCase::Running`), never interpreted as markup, a path or a command. A reading not listed draws `Status::CannotBeShown` and never the withdrawn value, which closes the behaviour the request named rather than opening a path.
- `crates/ka-desk-core/src/domain/desk/opening.rs` records the core's connection generation when an opening asks (`Asked`), and on `Answer::Lost` marks the open project lost in the same hold unless the answer is late — the generation moved on since the ask. The generation comparison is on the session's own counter, so a reply from a replaced server process cannot mark the project in force lost (the existing CP-65/CP-78 guard, extended). `lose` still calls `connections.lose` as before; it adds `project.lose(now)`, a mark on in-memory state. No file, socket, process or environment read is added; QC-25's entry-point set is unchanged, and `core-public-items.txt` moves by one line for the new field.
- `crates/ka-desk-core/src/domain/desk.rs` and `desk/following.rs` move `project_on` up one module so both `opening` and `following` share it. The function compares folder paths the session already holds for equality and opens nothing. A move, not a change.
- `crates/ka-desk-core/src/domain/screen/project.rs` lets `offers_of` fall back to the project's own kept listing while the connection is `Unreachable` and the project is not yet marked lost, so a late loss changes nothing it shows. It reads the connection state and the project's booleans; nothing new crosses a boundary.
- `.behave/features/*.feature` and `steps/header_words_at_a_loss_steps.py` are test code: the step file evaluates a fixed JavaScript string of its own (a title watcher) in the test browser and reads the page by role. Test-only files are excluded by the sceptical pass; the string is a constant, not built from a scenario value.

The web view is not touched by this change, so the first threat class — markup through journey text — has no new path; the view still draws through `textContent` as the previous review found. Semgrep's two candidates and gitleaks' two were each read under this scope and dropped as the `## Scanners` section says. No candidate reached the floor of 8, so nothing was fixed and nothing is reported.

## Not checked

- The two NFDR audit commands' output, as a normalised list: both ran and exited 0, and the bookkeeping tool refused to read either (`## Dependency audit`). Their raw output was read by eye for this report, and says the same as osv-scanner: no vulnerability, one unmaintained-crate warning.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner, because it resolves the test harness's packages and no part of the product.
- `products/ka-desk/target/`, the ignored build output, was read by gitleaks only; Semgrep's default run skips ignored files, and nothing the seal merges is there.
