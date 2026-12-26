# Security report

Security: reported

This review covers the branch as it stands at `d46d4568`, the code-integrity commit, against its merge base with `main`, `0efbfac2`.

## Why the run stopped

none.

## Left for the PM

- The dependency audit did not run as a readable audit: both NFDR commands executed and exited 0, and the bookkeeping tool refused to normalise either output, for the reasons quoted in `## Dependency audit`. No advisory was answered from them; osv-scanner's list supplied the one advisory answered.
- The chrono exception that holds stands under the default window — default window used — raise it into the NFDR; see `## Exceptions and upkeep rows`.
- Neither NFDR audit command reads the exception record — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`.

## Dependency audit

The NFDR names two commands in QC-23, `products/ka-desk/docs/nfdr.md:328–334`: `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product root. Both ran in the change's `code_worktree`, at `products/ka-desk`, over the whole resolved dependency set, with standard output and standard error each captured to its own file in a scratch folder made with `mktemp -d` outside the worktree, removed once the list was read. `--json` was added to `cargo audit`, the one change the skill allows.

| Command | What it reported | Bookkeeping |
|---|---|---|
| `cargo audit --json` (cargo-audit 0.22.2) | exit 0; 473 dependencies; `vulnerabilities.count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, dated 2026-09-14, no patched version | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken and no exception was written or renewed this run, so the dependency set after the repairs is the set before them: `Cargo.lock`, `web/pnpm-lock.yaml` and every manifest are byte for byte as they were at `d46d4568`, and the audit's answer after the repairs is the table above. The branch adds no dependency and removes none: its code diff touches `web/src/style.css` and two test files only.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 1 findings, 0 counted

**osv-scanner** ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned (`## Not checked`). `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14.

**Semgrep CE** ran from the change worktree as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep-product.json products/ka-desk` (exit 0, 447 files scanned, 0 errors) and, in a second run, over the change's record folder `system/projects/ka-desk/journey/tobiishi/2026-12-25_both-panel-columns-stand-straight/`, which holds the eight files the diff touches outside the product (exit 0, 9 files scanned, 0 results, 0 errors). A first attempt naming the product and the eight record files as one list exited 2 with `Invalid scanning root` on the first record file; the two runs above cover the same set and are the ones read. Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; a mutable action tag is a hardening measure with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, one finding) and once over each of the eight touched files outside it (exit 0, no findings, each report readable). The one finding:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1740 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore` returns the path; `git ls-files products/ka-desk/target` prints nothing). Not in the change, not in the tree the seal merges. Confidence: 1. |

No matched text was printed or copied into this report.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both (the audit's raw warning and osv-scanner's normalised list; only the latter was read by the tool) | excepted — the existing exception holds | No allowed fix: an unmaintained-crate notice with no fixed release. `find-lapsed` against `products/ka-desk/checks/deps/advisory_exceptions.toml` returned the entry as **holding**, lapsing 2026-12-30, so nothing was written. Still not reached, re-checked this run: `cargo tree -i chrono --target all -e normal,build,dev --offline` from the product root prints `warning: nothing to print.`, and no file under `products/ka-desk/crates` or `Cargo.toml` names chrono. | none |

## Exceptions and upkeep rows

none written, renewed or removed this run. The one standing exception:

- **Record:** `products/ka-desk/checks/deps/advisory_exceptions.toml`, the path the NFDR's *Advisory exception record* line names (`nfdr.md:356–358`). Entry RUSTSEC-2026-0543 (chrono), written 2026-12-09, renewed 2026-12-09 and 2026-12-23. `find-lapsed` reads it as holding.
- **Window and lapse date:** the NFDR names no window (`nfdr.md:332–333`, "This document names no window of its own"), so the entry stands under the stated default, 7 days for an unscored advisory, from its last renewal: lapses **2026-12-30**. **Default window used** — for the PM to raise into the NFDR.
- **Upkeep row:** `system/upkeep.md` holds the row whose rule cell is `products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono)`, last done 2026-12-23, next due 2026-12-30. Unchanged this run. The register already existed.
- **Does the audit read the record?** No. The product has no `.cargo/audit.toml` and no `.cargo` folder, `cargo audit` still lists the excepted chrono warning, `pnpm audit` has no exception reader, and nothing under `products/ka-desk` outside the record itself names `advisory_exceptions`. The exception is honored by the bookkeeping tool only — **wire the audit to honor the exception record**, for the PM; wiring it is an edit to the product's check, outside this skill's moves.

## Holes in the code

none — no candidate at or above the confidence floor of 8.

**Threats applied.** `products/ka-desk/docs/threats.md` on the branch names both parts. Trust boundaries (`:7–16`): a journey server's standard output into the `journey_server` adapter; the page into the core; a chosen folder; an instance's `.env`; the login shell's output into `login_environment`; the folders on that `PATH`; the settings file; ka-desk's own environment in `src/main.rs`; the two font hosts; the test build's loopback bridge and `KA_DESK_TEST_*` variables. Threat classes (`:20–27`): markup or script injected through journey text; a malformed or hostile server answer; a secret leaking; opening a path ka-desk was handed; running code from an unchecked folder; the page exceeding its reach; a listening socket or unexpected connection; a dependency advisory. The last is Half 1's and answered above. The product is a native app with a web view and holds no agent prompt or launcher, so the agentic list was not applied.

**Scope read.** `git diff main...HEAD` in the `code_worktree`: 17 files. The production code is one file, `products/ka-desk/web/src/style.css`: inside `@container (min-width: 60rem)` the rule for `.part[data-part="waits"]`, `running` and `next` loses its `transform: perspective(1400px) rotateY(5deg)` and `transform-origin: left center` lines, and the comment above `.project-view` is reworded. The rest is tests — `web/tests/ui/frame.test.ts`, `web/tests/e2e/look-and-read.spec.ts`, two Behave feature files and three step modules under `products/ka-desk/.behave/` — and the change's eight records.

**Phase 1 — context.** The code's existing patterns at each boundary are unchanged on this branch: typed `serde_json` field checks in `journey_server/shapes.rs`; `textContent` and a shared element builder in the view, never HTML insertion (`rg 'innerHTML|outerHTML|insertAdjacentHTML|eval\(|new Function|document\.write|srcdoc' products/ka-desk/web/src` finds nothing); environment reads confined to `src/main.rs` by the layer-6 test.

**Phase 2 — comparison.** The change adds no entry point, no place where outside data arrives, no network destination, no permission, no tool grant and no dependency. It touches no Rust source and no TypeScript under `web/src/` other than a stylesheet.

**Phase 3 — assessment, the traces:**

| Trace | Evidence and result |
|---|---|
| Journey text → page → layout | The stylesheet change removes a 3D transform from three grid cells. CSS here is static, shipped with the page, and takes no value from journey text, the server or the owner's folders; no selector or property is built from data. Nothing an attacker controls reaches it. Not a hole. |
| Test support | `frame.test.ts` and `look-and-read.spec.ts` tighten the facing assertions from "turned" to "straight"; the Behave steps (`panel_column_steps.py`) read element boxes through the existing `run_js` helper against the test build. All are files that only test or run tests, which the sceptical pass excludes; none ships. |

Semgrep's two candidates and gitleaks' one were each read under this scope and dropped as `## Scanners` says. No candidate reached the floor of 8, so nothing was fixed and nothing is reported.

## Not checked

- The two NFDR audit commands' output, as a normalised list: both ran and exited 0, and the bookkeeping tool refused to read either (`## Dependency audit`). Their raw output was read by eye for this report, and says the same as osv-scanner: no vulnerability, one unmaintained-crate warning.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner, because it resolves the test harness's packages and no part of the product. If the PM reads the harness as part of the product's dependency set, a later run should add it.
- `products/ka-desk/target/`, the ignored build output, was read by gitleaks only; Semgrep's default run skips ignored files, and nothing the seal merges is there.
- The review covers the diff from `main` and the paths traced from it, not every pre-existing file of the product or its CI workflow. No suite run, no exploit attempt and no native permission exercise was made; the close's whole-suite run follows this step.
