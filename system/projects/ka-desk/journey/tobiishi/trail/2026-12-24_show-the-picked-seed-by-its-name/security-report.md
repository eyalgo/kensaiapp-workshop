# Security report

Security: reported

This report covers the whole branch as it stands at `a3470a62`, the head before this run's own commit: the change's code (one function and its tests in the Rust core) and its records.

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
| `cargo audit --json` (cargo-audit 0.22.2) | exit 0; `vulnerabilities.found: false`, `count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run — the one advisory's exception holds — so the dependency set after the repairs is the set before them: `Cargo.lock`, `web/pnpm-lock.yaml` and every manifest are byte for byte as they were at `a3470a62`, and the audit's answer stands as the table gives it. The branch adds no dependency and removes none: its diff touches no `Cargo.toml`, no `Cargo.lock`, no `package.json` and no `pnpm-lock.yaml`.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

**osv-scanner** ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14. The pnpm lockfile carried no advisory.

**Semgrep CE** ran as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json`, once over `products/ka-desk` (exit 0, 510 rules on 420 files, 0 errors) and once over the four files the diff touches outside it, the change's records under `system/projects/ka-desk/journey/tobiishi/<key>/` (exit 0, 0 results, 0 errors). Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; the finding is a hardening measure (a mutable action tag) with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, two findings) and once over each of the four touched files outside it (exit 0, no findings, each report readable). The two findings:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1738 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore -v` returns `products/ka-desk/.gitignore:3:/target`). Not in the change, not in the tree the seal merges. Confidence: 1. |
| `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` | 673 | `generic-api-key` | Not counted, for the same reason. Confidence: 1. |

No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted — the existing exception holds | No allowed fix: the advisory is an unmaintained-crate notice with no fixed release. `find-lapsed`, given the record and osv-scanner's list, returned the entry as **holding**, lapsing 2026-12-30, so nothing was written. Not reached, re-checked this run: `cargo tree -i chrono --target all -e normal,build,dev` from the product root prints `warning: nothing to print.`, and a search of `products/ka-desk/crates` for `chrono` finds nothing; chrono stays in `Cargo.lock` only as `serde_with`'s optional chrono-feature dependency, which no ka-desk crate enables. | none |

## Exceptions and upkeep rows

None written, renewed or removed this run.

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:354–356`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09, renewed 2026-12-09 and 2026-12-23. It holds to **2026-12-30** under the stated default window — 7 days for an unscored advisory — because the NFDR names no window (`nfdr.md:330–331`). **Default window used** on the standing entry, for the PM to raise into the NFDR.
- **Upkeep row:** `system/upkeep.md` already carries the row whose rule cell is `products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono)`, next due 2026-12-30. It stands as it was; nothing to replace.
- **Does the audit read the record?** No. `cargo audit --json` still lists the excepted chrono warning; the product has no `.cargo/audit.toml` and no `.cargo` folder; `pnpm audit` has no exception reader. The exception is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none.

**Threats applied.** The product's threats file, `products/ka-desk/docs/threats.md`, names both parts on the branch. Trust boundaries: the journey server's standard output → the `journey_server` adapter; the page in the web view → the core; a chosen folder → ka-desk; an instance's `.env` → `instance_core`; the login shell's output → `login_environment`; the `PATH` folders → `tool_finder`; the settings file; ka-desk's own environment → `src/main.rs`; the two font hosts → the page; and, in the test build only, the loopback bridge and the `KA_DESK_TEST_*` variables. Threat classes: markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or an unexpected connection; a dependency with a known advisory or one added without a reason. The review read the change against those, and the OWASP Top 10:2025 list for code that processes input stood behind them.

**What the change touches, traced.** The change is one pure function in the domain of `ka-desk-core` and its tests; no byte of server text enters a new use, and no file, path, process or environment is reached:

- `crates/ka-desk-core/src/domain/project_screen/stands.rs` replaces `file_name` with `seed_name`, which `seed_line` calls on the picked seed's path. The path arrives across the first trust boundary — the journey server's standard output, already parsed into the `Journey` the session holds — and `seed_name` only slices that string: it splits on `/`, compares the last part to the constant `seed.md`, and strips a `.md` ending with `strip_suffix`. The result is placed in the line's text through `words::fill`, the same constant-template fill the old code used, and the line's `path` stays the full string as before. Nothing opens the path (the fourth threat class — opening a path ka-desk was handed — gains no path: the function reads a string and touches no `std::fs`, which the layer-6 architecture test of QC-12 would catch), nothing evaluates it, and the text reaches the page through the same `Line.text` the view already draws as text, so the first threat class — markup through journey text — gains no new path either. Rust's borrowed `&str` slicing is safe by construction, so a malformed path (empty, all slashes, a lone `.md`, a trailing slash) yields a plain name or the path itself, never a panic: the tests cover each of those shapes.
- `crates/ka-desk-core/src/domain/project_screen/tests/stands.rs` is test code, excluded by the sceptical pass.

The web view, the adapters and `main.rs` are not touched; QC-25's entry-point set and QC-26's command set are unchanged; the committed public-item list does not move. Semgrep's two candidates and gitleaks' two were each read under this scope and dropped as the `## Scanners` section says. No candidate reached the floor of 8, so nothing was fixed and nothing is reported.

## Not checked

- The two NFDR audit commands' output, as a normalised list: both ran and exited 0, and the bookkeeping tool refused to read either (`## Dependency audit`). Their raw output was read by eye for this report, and says the same as osv-scanner: no vulnerability, one unmaintained-crate warning.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner, because it resolves the test harness's packages and no part of the product.
- `products/ka-desk/target/`, the ignored build output, was read by gitleaks only; Semgrep's default run skips ignored files, and nothing the seal merges is there.
