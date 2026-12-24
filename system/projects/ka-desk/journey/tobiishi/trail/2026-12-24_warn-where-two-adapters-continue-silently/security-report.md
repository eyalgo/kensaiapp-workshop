# Security report

Security: reported

This review covers the branch as it stands at `3cf71be0`, the head before this run's own commit, against its merge base with `main`, `1b13f6e3`.

## Why the run stopped

none.

## Left for the PM

- The dependency audit did not run as a readable audit: both NFDR commands executed and exited 0, and the bookkeeping tool refused to normalise either output, for the reasons quoted in `## Dependency audit`. No advisory was answered from them; osv-scanner's list supplied the one advisory considered.
- Neither NFDR audit command reads the exception record, so the standing chrono exception is honored by the bookkeeping tool only — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`. Nothing was written to the record or the register this run, and the item stands from the reviews before it.

## Dependency audit

The NFDR names two commands in QC-23, `products/ka-desk/docs/nfdr.md:326–333`: `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product root. Both ran in the change's `code_worktree`, at the product root, over the whole resolved dependency set, with standard output and standard error captured to their own files in a scratch folder made with `mktemp -d` outside the worktree. `--json` was added to `cargo audit`, the one change the skill allows.

| Command | What it reported | Bookkeeping |
|---|---|---|
| `cargo audit --json` (cargo-audit 0.22.2, database at 1691 advisories, updated 2026-12-24) | exit 0; 473 dependencies; `vulnerabilities.count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version; `settings.ignore: []` | `normalise --from cargo-audit` refused: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` refused: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run, so the dependency set after the repairs is the set before them: `Cargo.lock`, `web/pnpm-lock.yaml` and every manifest are byte for byte as they were at `3cf71be0`, and the audit's answer stands as the table gives it. The branch adds no dependency and removes none.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

**osv-scanner** ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14.

**Semgrep CE** ran as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over `products/ka-desk` and the four files the diff touches outside the product — this folder's `changelog-report.md`, `code-integrity-report.md`, `gate_inputs.md` and `review_result.md` — in one run (exit 0, 510 rules on 424 files tracked by git, 0 errors). Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46` (`actions/checkout@v4`, `actions/upload-artifact@v4`). Neither is counted: the workflow file is not in the change's diff (`git diff --quiet main...HEAD -- products/ka-desk/.github` is silent) and no trace from the change passes through it; the finding is a hardening measure (a mutable action tag) with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, two findings) and once over each of the four touched files outside it (exit 0, no findings, each report readable). The two findings:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` | 675 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore -v` matches it to `products/ka-desk/.gitignore:3`, `/target`). Not in the change, not in the tree the seal merges. Confidence: 1. |
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1738 | `generic-api-key` | Not counted: the same crate's metadata from a second build, under the same ignored path. Confidence: 1. |

No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted — the existing exception holds | No allowed fix: the advisory is an unmaintained-crate notice with no fixed release. `find-lapsed` against `products/ka-desk/checks/deps/advisory_exceptions.toml` returned the entry as **holding**, lapsing 2026-12-30, so nothing was written. Not reached, re-checked this run: `cargo tree -i chrono --target all -e normal,build,dev --offline` from the product root prints `warning: nothing to print.`; no file under `products/ka-desk/crates` or `Cargo.toml` names chrono; chrono is in `Cargo.lock` only as a dependency of `serde_with` (`Cargo.lock:3144`) through its optional chrono feature, which no ka-desk crate enables. | none |

## Exceptions and upkeep rows

none written, renewed or removed this run. The one standing exception:

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:354–356`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09, last renewed 2026-12-23 by the security review of `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`. `find-lapsed` reports it holding to 2026-12-30.
- **Upkeep row:** `system/upkeep.md` already carries the row whose rule cell is that record and entry, next due 2026-12-30. It was not touched.
- **Does the audit read the record?** No. `cargo audit --json` reports `settings.ignore: []` and still lists the excepted chrono warning; the product has no `.cargo/audit.toml` and no `.cargo` folder; `pnpm audit` has no exception reader; nothing under `products/ka-desk/checks` or `.github/workflows` names the record. The exception is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none — no candidate at or above the confidence floor of 8.

**Threats applied.** `products/ka-desk/docs/threats.md` on the branch names both parts. Trust boundaries (`:7–16`): a journey server's standard output into the `journey_server` adapter; the page into the core; a chosen folder; an instance's `.env` into the `instance_core` adapter; the login shell's output into the `login_environment` adapter; the folders on that `PATH`; the settings file; ka-desk's own environment in `src/main.rs`; the two font hosts; the test build's loopback bridge and `KA_DESK_TEST_*` variables. Threat classes (`:20–27`): markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or unexpected connection; a dependency advisory. The last is Half 1's and answered above. The product is a native app with a web view and holds no agent prompt or launcher, so the agentic list was not applied.

**Scope read.** `git diff main...HEAD` in the `code_worktree`: 10 files, +371 −44. Six are product files under `products/ka-desk/crates/ka-desk-app/`: `src/adapters/instance_core.rs`, `src/adapters/login_environment/process.rs`, `src/adapters/login_environment/process/tests.rs`, `src/main.rs`, `tests/architecture/app-public-items.txt` and `tests/instance_core.rs`. The other four are this change's pipeline records and hold no code. The change touches two adapters that sit on two of the threats file's boundaries, an instance's `.env` and the login shell's output, so both were traced.

**Phase 1 — context.** Every adapter that continues past a failure writes one `Warning` through the core's `Log` port (`ka-desk-core/src/ports/log.rs:7–11`). The `Warning` value (`ports/warning.rs`) holds three `&'static str` names declared by the adapter and a `context` of safe values, a path or an error category, by its own doc. The one `Log` implementation (`ka-desk-app/src/adapters/logger.rs:84–87`) writes the line to the system log and to standard error, the two sinks QC-36 names, and no view, settings file or journey file reads it. `settings_file.rs:64–67` already writes a path and an error category in the same two fields, so this is the pattern the rest of the code keeps.

**Phase 2 — comparison.** The change adds no entry point, no place where outside data arrives, no network destination, no permission, no tool grant and no environment read. `std::fs` stays in the three files QC-20 names; `instance_core.rs` already named it. `InstanceCoreFiles` gains a constructor that takes the shared log the composition root already holds (`main.rs:75`), the shape `SettingsFile::new` has. `read_kept` gains a `&dyn Log` and warns from the worker thread that already warns on `run_limited`'s send failure. Both adapters follow the pattern phase 1 found.

**Phase 3 — assessment.** `canonical_folder` (`instance_core.rs:89–101`) is called only from the core's `domain/desk/instances.rs:73` and `domain/desk/environment.rs:152`, on a core folder ka-desk has found or the owner has chosen and checked. On a `canonicalize` failure the warning carries that folder's path and the io error's `kind()`, both to the owner's own log and standard error, and returns the folder unchanged, as before. The path is the `CORE=` line's value or the instance's own `core/` folder, which QC-22 and QC-41 already allow across the `.env` boundary; no other `.env` value, no raw payload and no body reaches the line. A secret written into a `CORE=` value by the owner would reach the owner's own system log, which is the owner's file, not an attacker's: confidence that this is exploitable, 2. `read_kept` (`process.rs:134–160`) warns with the error's `kind()` only, never a byte of the shell's output, so no `PATH` content and no exported value from a shell file reaches the log; `Interrupted` is still retried silently, and the bytes kept are returned as before. Confidence: 1. The doc test on `InstanceCoreFiles::new` canonicalizes the empty path, reads no file of the machine, and is a test. The public-item list and the two test files are tests and fixtures, which the sceptical pass drops outright. No data path from an attacker reaches a use that matters.

## Not checked

- The NFDR's two dependency audits as a readable list: both ran, and the bookkeeping tool refused both outputs, so no advisory was answered from them (`## Dependency audit`). osv-scanner's list stood in for the dependency half.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner: it resolves test tooling, not the product's own dependencies.
- The ignored, untracked `products/ka-desk/target/` build output was read by gitleaks because it sits under the product path, and its two findings were dropped as third-party compiler metadata outside the tree; it was not read further.
