# Security report

Security: reported

This is the second security review of the unit. The first was written at `64568d08`; the branch then took five more commits (the architect's Rust import-graph repair, its red checks and green moves, a second implementation marker and a second integrity review). This report covers the whole branch as it stands at `6481e52a`, the head before this run's own commits, and replaces the first.

## Why the run stopped

none.

## Left for the PM

- The dependency audit did not run as a readable audit: both NFDR commands executed and exited 0, and the bookkeeping tool refused to normalise either output, for the reasons quoted in `## Dependency audit`. No advisory was answered from them; osv-scanner's list supplied the one advisory answered.
- The chrono exception was renewed under the default window — default window used — raise it into the NFDR; see `## Exceptions and upkeep rows`.
- Neither NFDR audit command reads the exception record — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`.

## Dependency audit

The NFDR names two commands in QC-23, `products/ka-desk/docs/nfdr.md:326–333`: `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product root. Both ran in the change's `code_worktree`, at the product root, over the whole resolved dependency set, with standard output and standard error captured to their own files in a scratch folder made with `mktemp -d` outside the worktree. `--json` was added to `cargo audit`, the one change the skill allows.

| Command | What it reported | Bookkeeping |
|---|---|---|
| `cargo audit --json` (cargo-audit 0.22.2, database at 1689 advisories, updated 2026-12-23) | exit 0; 473 dependencies; `vulnerabilities.found: false`, `count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version; `settings.ignore: []` | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run — the one advisory is excepted, not fixed — so the dependency set after the repairs is the set before them: `Cargo.lock`, `web/pnpm-lock.yaml` and every manifest are byte for byte as they were at `6481e52a`, and the audit's answer stands as the table gives it. The branch itself removes one dependency, `thiserror`, from `ka-desk-core` (`products/ka-desk/crates/ka-desk-core/Cargo.toml`, `Cargo.lock`), and adds none.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

**osv-scanner** ran from the change worktree as `osv-scanner scan source --format json --lockfile products/ka-desk/Cargo.lock --lockfile products/ka-desk/web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` is tracked too; it resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14.

**Semgrep CE** ran as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over `products/ka-desk` (exit 0, 380 files scanned, 0 skipped, 0 errors) and, in a second run, over the 11 files the diff touches outside the product (exit 0, 11 files scanned, 0 results, 0 errors). Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; the finding is a hardening measure (a mutable action tag) with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, two findings) and once over each of the 11 touched files outside it (exit 0, no findings, each report readable). The two findings:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` | 674 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore` returns the path; `git ls-files` does not). Not in the change, not in the tree the seal merges. Confidence: 1. |
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1739 | `generic-api-key` | Same. Confidence: 1. |

No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted | No allowed fix: the advisory is an unmaintained-crate notice with no fixed release. Not reached, re-proved this run: `cargo tree -i chrono --target all -e normal,build,dev --offline` from the product root prints `warning: nothing to print.`; `rg chrono` over `products/ka-desk/crates` and `Cargo.toml` finds nothing; chrono is in `Cargo.lock` only as a dependency of `serde_with 3.25.0` (`Cargo.lock:3136–3156`) through its optional chrono feature, which no ka-desk crate enables. `find-lapsed` returned the existing exception as **lapsed** on 2026-12-16, so it was renewed. | `1619593c` |

## Exceptions and upkeep rows

One renewal, no new entry, no removal.

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:354–356`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09; this run added a second `[[exception.renewal]]`, `on = 2026-12-23`, with the reason above in the product's terms. Written with `write-record renewal` (`renewal written: RUSTSEC-2026-0543 on 2026-12-23`).
- **Window and lapse date:** the NFDR names no window (`nfdr.md:330–331`, "This document names no window of its own"), so `lapse-date` used the stated default — 7 days for an unscored advisory — from the renewal's date: **lapses 2026-12-30**, `"window": "default"`. **Default window used** — for the PM to raise into the NFDR. After the renewal `find-lapsed` returns the entry as holding to 2026-12-30.
- **Upkeep row:** `system/upkeep.md`, the row whose rule cell is `products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono)`, replaced in place by `write-upkeep` (`row replaced`): last done 2026-12-23 by this review, next due 2026-12-30. The register already existed.
- **Does the audit read the record?** No. `cargo audit --json` reports `settings.ignore: []` and still lists the excepted chrono warning; the product has no `.cargo/audit.toml` and no `.cargo` folder; `pnpm audit` has no exception reader; nothing under `products/ka-desk/checks` or `.github/workflows` names the record. The exception stands written and is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none — no candidate at or above the confidence floor of 8.

**Threats applied.** `products/ka-desk/docs/threats.md` on the branch names both parts. Trust boundaries (`:7–16`): a journey server's standard output into the `journey_server` adapter; the page into the core; a chosen folder; an instance's `.env`; the login shell's output into `login_environment`; the folders on that `PATH`; the settings file; ka-desk's own environment in `src/main.rs`; the two font hosts; the test build's loopback bridge and `KA_DESK_TEST_*` variables. Threat classes (`:20–27`): markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or unexpected connection; a dependency advisory. The last is Half 1's and answered above. The product is a native app with a web view and holds no agent prompt or launcher, so the agentic list was not applied.

**Scope read.** `git diff main...HEAD` in the `code_worktree`: 105 files, of which the production code is the `ka-desk-core` and `ka-desk-app` sources, `web/src/style.css`, `web/src/view/{panel,project-view,renderer}.ts`, two `crawk.toml` files and the manifests; the rest is tests, test support, Behave features and steps, architecture fixtures and the change's records. The commits since the first review (`ad3649cc..6481e52a`) are the Rust import-graph repair: moves of `failure.rs`, `readings.rs`, `warning.rs`, the `Log` trait, `Setting`/`InstanceEntry`/`LastOpen`, `Revision`, `BrowserService`, `Action`/`Script`, the three tool-name constants, and the `run_limited` process helper, each into another module with its body unchanged; two new architecture tests; `thiserror` removed.

**Phase 1 — context.** The code's existing patterns at each boundary: typed `serde_json` field checks in `journey_server/shapes.rs`; `textContent` and a shared element builder in the view (`web/src/view/element.ts`), never HTML insertion; the core permitting a `CopyTarget::ShownPath` only when the current view shows it (`domain/desk/requests.rs`); `Command::new(program).args(args)` with null stdin and stderr and a separate process group for the one process the app starts; `Failure::fields()` carrying only paths, names and categories, never `.env` values or shell output; environment reads confined to `src/main.rs` by the layer-6 test.

**Phase 2 — comparison.** The change adds no entry point, no place where outside data arrives, no network destination, no permission and no tool grant. `rg 'innerHTML|outerHTML|insertAdjacentHTML|eval\(|new Function|document\.write|srcdoc' products/ka-desk/web/src` finds nothing. No `std::env`, `std::fs` or `std::net` use is added outside its existing owner, and the core's and app's architecture tests (`tests/architecture.rs` in each crate) assert the confinement the NFDR names.

**Phase 3 — assessment, the traces:**

| Trace | Evidence and result |
|---|---|
| Server text → `reading_view.rs` → page | `domain/reading_view.rs` builds typed `Line` values from `Held<T>` readings and the words table; it interprets no string as markup or a path. `project-view.ts` assigns text through `textContent`; its new `firstControl` selector is a constant (`project-view.ts:207–208`). Server text becomes neither a selector nor HTML. |
| Opening → focus and document order | `renderer.ts:118–124` reorders existing nodes (`insertBefore`/`prepend`) and toggles a class; `:145–151` builds a focus token with `JSON.stringify([identityOf(view.body), view.body.open_serial])` and compares it as a string — serialisation, not evaluation; `identityOf` is the existing helper in `list-layer.ts:32`. No command to the core, no new bridge call. |
| Shown path → copy control → core | Unchanged by the branch beyond an import path: `requests.rs` permits a `ShownPath` copy only when the view shows that path; nothing reads a file at a returned path. |
| Login shell → `login_environment/process.rs` | The helper moved whole: `Command::new(program).args(args)`, `Stdio::null()` input and error, `process_group(0)`, a 1 MiB output cap, `SIGKILL` of the group on timeout. `program` is the owner's shell from the trusted environment; `args` are the adapter's fixed marker script. The warnings it logs carry an operation name and a category (`process.rs:120–132`), never captured output. Already on `main` in `login_environment.rs`; its move changes no line. |
| Server tool names and answer shapes | `shapes.rs:13–15` holds the three constant tool names as `pub(super)`; `offers_of` and the typed parsers are unchanged. No capability added, no read content dispatched as a command. |
| Failures → log | `ports/failure.rs` moved from `domain/failure.rs` with `use` lines changed only; `fields()` still names "never a `.env` value other than the `CORE=` folder, never shell output" and its arms carry paths, names and categories. `ports/log.rs` holds the `Log` trait unchanged. |
| Settings types | `Setting`, `InstanceEntry`, `LastOpen` moved into `ports/settings.rs` with the same derives and fields; the settings-file boundary's reader and its `Unreadable` handling are untouched. |
| Error type | `thiserror` removed; `Error` is an empty enum with a hand-written `Display` over `match *self {}`. No behaviour and no attack surface. |
| Test support | `web/tests/e2e/support/test-build.ts` builds with `cargo build --locked` and copies the executable to a `mkdtemp` folder removed at teardown; the Behave steps and the two architecture tests run `crawk`, `cargo` and read source files. All are files that only test or run tests, which the sceptical pass excludes; none ships. |

## Not checked

- The two NFDR audit outputs could not be normalised (`## Dependency audit`), so no advisory was answered from them; osv-scanner's list was the one read.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner: it resolves the test harness, not the product. If the PM reads the harness as part of the product's dependency set, a later run should add it.
- Semgrep ran with its default rule set and default ignores; its summary reports 0 skipped under the product and 0 under the touched records.
- The review covers the diff from `main` and the paths traced from it, not every pre-existing file of the product or its CI workflow. No suite run, no exploit attempt and no native permission exercise was made; the close's whole-suite run follows this step.
