# Security report

Security: reported

This report covers the whole branch as it stands at `669e73eb`, the head before this run's own commit: the change's code (a `StateKind` the Rust core publishes beside the header's state words, the page's data attribute that carries it, and the stylesheet that draws the header on plates, straightens the right column and bleeds the scene past the window) and its records.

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
| `cargo audit --json` (cargo-audit 0.22.2; database of 1691 advisories, last updated 2026-12-24) | exit 0; `vulnerabilities.found: false`, `count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run — the one advisory's exception holds — so the dependency set after the repairs is the set before them: `Cargo.lock`, `web/pnpm-lock.yaml` and every manifest are byte for byte as they were at `669e73eb`, and the audit's answer stands as the table gives it. The branch adds no dependency and removes none: its diff touches no `Cargo.toml`, no `Cargo.lock`, no `package.json` and no `pnpm-lock.yaml`.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

**osv-scanner** ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14. The pnpm lockfile carried no advisory.

**Semgrep CE** ran from the worktree root as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json products/ka-desk <the nine touched files outside it>`, exit 0, 510 rules on 451 files, 0 errors. The nine files outside the product path are the change's records under `system/projects/ka-desk/journey/tobiishi/<key>/`. Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46` (`actions/checkout@v4` and `actions/upload-artifact@v4`). Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; the finding is a hardening measure (a mutable action tag) with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, two findings) and once over each of the nine touched files outside it (exit 0, no findings, each report readable). The two findings:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` | 673 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore -v` returns `products/ka-desk/.gitignore:3:/target`). Not in the change, not in the tree the seal merges. Confidence: 1. |
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1737 | `generic-api-key` | Not counted, for the same reason. Confidence: 1. |

No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted — the existing exception holds | No allowed fix: the advisory is an unmaintained-crate notice with no fixed release. `find-lapsed`, given the record and osv-scanner's list, returned the entry as **holding**, lapsing 2026-12-30, so nothing was written. Not reached, re-checked this run: `cargo tree -i chrono --target all -e normal,build,dev` from the product root prints `warning: nothing to print.`, and a search of `products/ka-desk/crates` and the root `Cargo.toml` for `chrono` finds nothing; chrono stays in `Cargo.lock` only as `serde_with`'s optional chrono-feature dependency, which no ka-desk crate enables. | none |

## Exceptions and upkeep rows

None written, renewed or removed this run.

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:354–356`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09, renewed 2026-12-09 and 2026-12-23. It holds to **2026-12-30** under the stated default window — 7 days for an unscored advisory — because the NFDR names no window (`nfdr.md:330–331`). **Default window used** on the standing entry, for the PM to raise into the NFDR.
- **Upkeep row:** `system/upkeep.md` already carries the row whose rule cell is `products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono)`, next due 2026-12-30. It stands as it was; nothing to replace.
- **Does the audit read the record?** No. `cargo audit --json` still lists the excepted chrono warning; the product has no `.cargo/audit.toml` and no `.cargo` folder; `pnpm audit` has no exception reader. The exception is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none.

**Threats applied.** The product's threats file, `products/ka-desk/docs/threats.md`, names both parts on the branch. Trust boundaries: the journey server's standard output → the `journey_server` adapter; the page in the web view → the core; a chosen folder → ka-desk; an instance's `.env` → `instance_core`; the login shell's output → `login_environment`; the `PATH` folders → `tool_finder`; the settings file; ka-desk's own environment → `src/main.rs`; the two font hosts → the page; and, in the test build only, the loopback bridge and the `KA_DESK_TEST_*` variables. Threat classes: markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or an unexpected connection; a dependency with a known advisory or one added without a reason. The review read the change against those, and the OWASP Top 10:2025 list for code that processes input stood behind them.

**What the change touches, traced.** The change's production code is four small Rust edits, two TypeScript edits and one stylesheet; the rest of the diff is tests and the Behave harness. No byte of server text enters a new use, and no file, path, process, socket or environment variable is reached:

- `crates/ka-desk-core/src/domain/view/project.rs` adds `StateKind`, a three-variant enum serialised in `snake_case`, and `view.rs`, `domain.rs` and `screen/project.rs` carry it onto `Body::ProjectView` as `state_kind`. `project_screen.rs` picks it with `state_kind(running)`, a pure function of the same `running` bool that already picks the state words. The value is chosen by the core from a fact it computed, not read from the server's text, so the second threat class — a malformed or hostile server answer — gains no new path into the domain, and the kind can only ever be one of three fixed strings on the wire.
- `web/src/bridge/port.ts` adds the matching union type, and `web/src/view/header.ts:94` writes it with `controls.state.dataset.kind = body.state_kind`. A `dataset` write sets an attribute value; it parses no HTML and runs no script, so the first threat class — markup or script through journey text — gains no sink. Even a bridge message carrying an arbitrary string there would only produce a `data-kind` attribute no stylesheet rule matches, and the words would draw on the base ink chip. The state words themselves still reach the page through `textContent`, as before. QC-18's set stays empty: no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` anywhere under `web/src/`, checked by search this run.
- `web/src/style.css` moves grounds and outlines onto plates, adds the `--waiting` token the spec allows (CP-635), removes the right column's `rotateY`, and bleeds the sky, water and horizon past the window with a `--bleed` and a `::before` backstop. It adds no `url()`, so the seventh threat class — a connection to any destination but the two font hosts — gains no new fetch, and QC-30's two-host rule is untouched. The scene element loses `overflow: hidden` and keeps `pointer-events: none`, so nothing under it gains a click target.
- `web/src/motion/`, the adapters, `src/main.rs`, the Tauri capabilities and the entry-point set of QC-25 are not touched; QC-26's command set is unchanged; the committed public-item list gains only `StateKind` and its variants. The Behave harness additions (`.behave/features/*.py`, `steps/*.py`) import Playwright, `struct`, `zlib`, `re` and `time` to read pixels off screenshots, and no `subprocess`, `os.system`, `eval` or `exec`; they are test code, excluded by the sceptical pass, and were read only to confirm that.

Semgrep's two candidates and gitleaks' two were each read under this scope and dropped as the `## Scanners` section says. No candidate reached the floor of 8, so nothing was fixed and nothing is reported.

## Not checked

- The two NFDR audit commands' output, as a normalised list: both ran and exited 0, and the bookkeeping tool refused to read either (`## Dependency audit`). Their raw output was read by eye for this report, and says the same as osv-scanner: no vulnerability, one unmaintained-crate warning.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner, because it resolves the test harness's packages and no part of the product.
- `products/ka-desk/target/`, the ignored build output, was read by gitleaks only; Semgrep's default run skips ignored files, and nothing the seal merges is there.
- Whether the plates, the straight column and the bled scene render as the spec says is the close's whole-suite run's to prove, not this review's; this review made no suite run.
