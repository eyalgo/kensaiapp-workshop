# Security report

Security: reported

## Why the run stopped

none.

## Left for the PM

- The dependency audit output could not be read by the bookkeeping tool. Both NFDR commands ran and exited 0; their normalization was refused for the distinct reasons quoted in `## Dependency audit`. No advisory was answered from either refused output.
- The existing chrono exception holds under the default window — default window used — raise it into the NFDR; see `## Advisories`. No exception or upkeep row was changed by this run.
- The direct audit commands do not honor the existing exception record — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`.

## Dependency audit

The commands are `cargo audit` and `pnpm --dir web audit --audit-level critical`, named by `products/ka-desk/docs/nfdr.md:308–315`; the execution directory is the product root, as required by `products/ka-desk/docs/nfdr.md:48–49`. This run used the resolved change worktree, never the main checkout. The reviewed branch tip was `64568d08da6a308202eb6f7ff519df49060c2a97` (`git rev-parse HEAD`). The report belongs beside the integrity report for `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § 2, Per-project, `journey/tobiishi/<key>/`.

| Command and actual result | Bookkeeping result |
|---|---|
| `cargo audit --json` → exit 0; `vulnerabilities.found: false`, `count: 0`; `warnings.unmaintained` contains RUSTSEC-2026-0543 against chrono 0.4.45, with no patched version. `cargo audit --version` → `cargo-audit-audit 0.22.2`. Only the skill-required JSON option was added. | `normalise --from cargo-audit` → exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` → exit 0; `No known vulnerabilities found`. Its warning states wanted Node 24, current v26.10.0 and pnpm 11.25.0. | `normalise` → exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

These are completed audit commands with unreadable bookkeeping results, not permission denials, assertion failures or a claim that either command never executed. Their standard output and standard error were captured separately in disposable scratch files. The skill requires a normalization refusal to be reported without creating a list by hand; no advisory was answered from these two outputs. The independent, successfully normalized OSV list supplies the advisory below. No dependency repair was made, so there is no changed dependency set or after-repair audit result.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

OSV ran from the change worktree with `osv-scanner scan source --format json --lockfile products/ka-desk/Cargo.lock --lockfile products/ka-desk/web/pnpm-lock.yaml` → exit 1, a finished scan. Its output names 473 Cargo packages and 282 pnpm packages. Those are the product's two resolved dependency sets (`git ls-files products/ka-desk/Cargo.lock products/ka-desk/web/pnpm-lock.yaml`). Its only advisory/package pair is chrono/RUSTSEC-2026-0543. The first normalization attempt failed while fetching publication data (`nodename nor servname provided, or not known`); the same read-only normalization was approved with network access and exited 0, yielding the one-entry list. The scan itself was not repeated.

Semgrep ran `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json` over the product root and each of the 11 touched files outside it → exit 0. Its JSON has two results and no errors; its summary states 384 files scanned, 510 rules run and 83 files skipped by ignore patterns. Both results are `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. The workflow uses checkout/upload-artifact tags at those locations, but is outside the changed files and the traced runtime paths (`git diff main...HEAD --name-only`; workflow lines 9 and 46). Neither candidate is counted under the change-scoped lens; no whole-tree CI security conclusion is claimed.

Gitleaks ran `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json` separately for all 12 paths. The product scan exited 1 and the other 11 scans exited 0; all 12 JSON reports were readable. Its two candidates are:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1739 | `generic-api-key` | Not counted: ignored build output outside the changed source and traced code. |
| `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` | 674 | `generic-api-key` | Not counted: ignored build output outside the changed source and traced code. |

For both files, `git ls-files --error-unmatch <files>` reports no matching tracked file, and `git check-ignore <files>` returns both paths. This establishes their exclusion from the reviewed committed change; it does not assert what their matched bytes are. No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both | excepted | Existing exception holds; `find-lapsed` returns `holding`, lapse 2026-12-16, with empty `lapsed` and `unreported` lists. No fixed version is named by the normalized OSV entry. Rechecked reachability: `cargo tree --manifest-path products/ka-desk/Cargo.toml -i chrono --target all -e normal,build,dev --offline` exits 0 with `warning: nothing to print.`; `rg -n chrono products/ka-desk/crates` finds no use. No renewal or dependency edit was needed. | Existing record retained; no dependency commit this run. |

The Cargo audit's raw warning and OSV both name this pair; only OSV's normalized list was used to answer it. The advisory describes chrono as unmaintained, all versions affected, with jiff/time suggested as alternatives (raw Cargo audit advisory description; OSV-normalized entry: `fixed: null`). It is not treated as an exploitable code hole.

## Exceptions and upkeep rows

none written, renewed or removed.

The existing entry and renewal are `products/ka-desk/checks/deps/advisory_exceptions.toml:1–9`; the current upkeep row is `system/upkeep.md:7`. The NFDR names this exception record and names no window of its own (`products/ka-desk/docs/nfdr.md:308–315,336–338`). `find-lapsed --record products/ka-desk/checks/deps/advisory_exceptions.toml --list <normalized-osv-list>` returned a holding exception lapsing 2026-12-16. The shared dependency method's default unscored window is seven days; no new window was chosen here.

The direct commands prescribed by QC-23 contain no exception-record reader, and this run's Cargo audit still reports the excepted chrono warning. A search for `advisory_exceptions` under the product's checks and workflow folders finds no audit reader, and `git ls-files 'products/ka-desk/*audit*' 'products/ka-desk/**/audit*' 'products/ka-desk/.cargo/*'` returns no audit configuration. The bookkeeping tool reads the record separately; the audits do not honor it. No audit wiring was changed.

## Holes in the code

none — no candidate in the changed production code or its traced paths survives the confidence floor of 8.

Applied the named trust boundaries and threat classes in `products/ka-desk/docs/threats.md:5–28`: server output entering the adapter, web view commands crossing into the core, chosen folders, instance `.env`, login-shell output and PATH, settings, composition-root environment reads, font hosts and the test-only bridge. The named classes cover markup/script injection, malformed server answers, secret leakage, returned-path access, unchecked code execution, page privilege expansion, sockets/network and dependency advisories. Dependency advisories are answered above; the other classes guided context, comparison, data tracing and the sceptical pass. This is native application/web-view code, with no changed agent prompt or launcher; the agentic threat list was not substituted for the product's named classes.

The principal traces were:

| Trace | Review evidence and result |
|---|---|
| Server strings → held-reading presentation → page | The relocated reading helpers build typed `Line` values rather than interpret their strings (`crates/ka-desk-core/src/domain/reading_view.rs:1–98`, relative to the product). The page assigns line text and old text through `textContent` (`products/ka-desk/web/src/view/project-view.ts:42–52`), and the shared element builder uses `textContent` (`products/ka-desk/web/src/view/element.ts:1–11`). The changed focus selector is constant (`project-view.ts:204–210`); server text does not become a selector, HTML or script. |
| Successful opening → focus and document order | `products/ka-desk/web/src/view/renderer.ts:109–151` reorders existing nodes, clears or compares an in-memory focus token and calls `focus()`. The token uses JSON serialization, not evaluation; this path adds no core command or tool grant. `list-layer.ts:100–109` dismisses the layer and clears covering before the focus callback. |
| Shown path → copy control → core | `products/ka-desk/web/src/view/project-view.ts:54–62` carries the shown path to the existing control; `shared-controls.ts:46–55` calls the bridge. The core permits a `ShownPath` only when the current view shows it, then copies text to the clipboard (`products/ka-desk/crates/ka-desk-core/src/domain/desk/requests.rs:48–74`). This trace reads no returned-path file. |
| Login environment → relocated process helper | `products/ka-desk/crates/ka-desk-app/src/adapters/login_environment/process.rs:33–75` retains `Command::new(program).args(args)`, null input/error streams and a separate process group; it does not assemble a shell command from journey data. The caller's fixed marker script takes only PATH from the owner's trusted shell (`products/ka-desk/crates/ka-desk-app/src/adapters/login_environment.rs:59–78,87–92`). The helper's warning fields contain operation/category data, not captured shell output (`products/ka-desk/crates/ka-desk-app/src/adapters/login_environment/process.rs:119–132`). |
| Server tool names and answer parsing | `products/ka-desk/crates/ka-desk-app/src/adapters/journey_server/shapes.rs:12–15,21–75` relocates constant tool names and retains typed field checks. The change does not add a server capability or dispatch read content as a command (`git diff main...HEAD --` the adapter and shapes files). |

The remaining production edits relocate instance-row/path presentation, import the relocated helpers, remove an unused core error derive dependency and add static focus/order CSS (`git diff main...HEAD -- products/ka-desk/crates/ka-desk-core products/ka-desk/web/src/style.css`). No additional security-sensitive sink was found in those edits. Test-only files were screened for scope and scanner candidates; test behavior and the required architecture checks are not a security finding under this lens.

Language resolution: Rust and TypeScript, step 1 via the change branch's project card (`system/projects/ka-desk/project.md:14`); opened both `<CORE>/doctrine/engineering/languages/rust/README.md` and `typescript/README.md`, their errors/logging guidance and the shared developer standards. No production edit or targeted test was needed in this run. The skill makes no whole-suite run; the close owns that proof.

## Not checked

- The two NFDR audit outputs could not be normalized for the exact reasons in `## Dependency audit`. Their raw results are recorded without a fabricated normalized list; OSV independently supplied the only advisory answered.
- Semgrep's default ignore patterns skipped 83 files and its run was limited to tracked files (scanner summary). Gitleaks separately scanned the product directory, including the two ignored outputs named above.
- This review covers the change against `main` and the paths traced from it, not every pre-existing implementation or CI action. No exploitation test, suite run, installer verification or native permission exercise was performed by this security step.
