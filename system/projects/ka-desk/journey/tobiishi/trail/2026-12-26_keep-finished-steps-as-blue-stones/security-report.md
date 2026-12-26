# Security report

Security: reported

This report covers the whole branch as it stands at `a97d4ab6`, the head before this run's own commit: the change's code (a `KeptSteps` record in the Rust core that remembers which steps of the change in flight have been run past, a `LineState` the core publishes beside a done step's line, a `done` flag on a scene stone, the ledger's held-back lines, the page's chip and class that draw both, and the stylesheet's done look) and its records.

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
| `cargo audit --json` (cargo-audit 0.22.2; database of 1691 advisories, last updated 2026-12-24) | exit 0; `vulnerabilities.count: 0`; one `unmaintained` warning, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version | `normalise --from cargo-audit` exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` (pnpm 11.25.0, Node v26.10.0) | exit 0; `No known vulnerabilities found`; a warning that the package wants Node 24 | `normalise` exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both are finished commands whose output the tool would not read, not failures to run. No advisory was answered from either. No dependency fix was taken this run — the one advisory's exception holds — so the dependency set after the repairs is the set before them: `Cargo.lock`, `web/pnpm-lock.yaml` and every manifest are byte for byte as they were at `a97d4ab6`, and the audit's answer stands as the table gives it. The branch adds no dependency and removes none: its diff touches no `Cargo.toml`, no `Cargo.lock`, no `package.json` and no `pnpm-lock.yaml`, checked by `git diff main...HEAD --name-only` this run.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 1 findings, 0 counted

**osv-scanner** ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml`, exit 1, a finished scan: 473 Cargo packages and 282 pnpm packages. Those are the two files that resolve the product's own dependencies. `products/ka-desk/.behave/uv.lock` resolves the Behave test harness's Python packages, which run no part of the product, and was not scanned — `## Not checked` names it. `normalise --from osv-scanner` exit 0: one entry, RUSTSEC-2026-0543 against chrono 0.4.45, unscored, `fixed: null`, published 2026-09-14. The pnpm lockfile carried no advisory.

**Semgrep CE** ran from the worktree root as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json products/ka-desk <the ten touched files outside it>`, exit 0, 510 rules on 463 files, 0 errors. The ten files outside the product path are the change's records under `system/projects/ka-desk/journey/tobiishi/<key>/`. Its two results are both `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, WARNING, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46` (`actions/checkout@v4` and `actions/upload-artifact@v4`). Neither is counted: the workflow file is not in the change's diff and no trace from the change passes through it; the finding is a hardening measure (a mutable action tag) with no concrete attack through untrusted input, which the sceptical pass drops as a CI-workflow finding without such a path; and the product's threats file names no CI boundary. Confidence that it is exploitable through this change: 2.

**gitleaks** ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json`, once over `products/ka-desk` (exit 1, one finding) and once over each of the ten touched files outside it (exit 0, no findings, each report readable). The one finding:

| File | Line | Rule | Sceptical pass |
|---|---|---|---|
| `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta` | 1738 | `generic-api-key` | Not counted: compiler metadata of a third-party crate in the ignored, untracked build output (`git check-ignore -v` returns `products/ka-desk/.gitignore:3:/target`). Not in the change, not in the tree the seal merges. Confidence: 1. |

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

**What the change touches, traced.** The change's production code is a new core module, edits to eight core files, two TypeScript edits and one stylesheet; the rest of the diff is tests, the committed public-item list and the Behave harness. The one new place server text is held is in memory, and no byte of it enters a new sink. No file, path, process, socket or environment variable is reached:

- `crates/ka-desk-core/src/domain/project/kept_steps.rs` (new) holds `KeptSteps`: the step names and run names of a change-step answer, kept in memory only and written nowhere. It is fed only from `OpenProject::apply_change_step` (`project.rs:227–230`), and only after `apply` returned `Landed::Valid`, so an answer the project refused as malformed never reaches it — the second threat class, a hostile server answer, gains no path past the existing validation. `take` reads `answer.status`, `answer.change` and each run's `step` and `run` as owned strings, compares them for equality and stores them; it parses nothing and derives no path or command. Keys are built from `place` and `run_index`, both integers the core counts (`running_step`, `shown`), never from server text, so a step name can neither collide with nor forge a line key. `shown` draws kept steps only when `held.change == self.change`, so steps of one change are never shown under another's name.
- `project_screen/running.rs` turns each shown step into a `Line` through `words::fill(words::STEP, …)` and `plain(...)`, the same two functions the step lines went through before, and sets `line.state` to the fixed word `words::STEP_DONE` with `LineStateKind::Done`. The state word is a constant the core owns, not server text, and the kind is a one-variant enum serialised as `"done"`. `held_back_keys` builds `step-{suffix}` from integer suffixes.
- `change_marks/snapshot.rs` and `compare.rs` carry `HeldBack`, a set of earlier `Drawn` records matched by key, text and state kind. It compares and clones strings already in the ledger; it adds no entry point and no sink.
- `scene.rs` and `scene/moves.rs` build stones with `key: format!("stone-{suffix}")`, `name: step.name.into()`, `running` and `done`. `moves_of` returns `None` for a done stone, so a done stone takes no movement key. The name reaches the page through `dataset["sceneFor"]` as before.
- `web/src/view/project-view.ts:63–71` draws the state chip with `state.textContent = next.state.text` and `state.dataset["stateKind"] = next.state.kind`. A `textContent` write and a `dataset` write set text and an attribute value; neither parses HTML nor runs script, so the first threat class — markup or script through journey text — gains no sink. Even a bridge message carrying an arbitrary string as `kind` would only produce a `data-state-kind` attribute that no stylesheet rule but `[data-state-kind="done"]` matches. `web/src/view/scene.ts:103` adds one `classList.toggle` on a boolean the core sent. QC-18's set stays empty: no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` anywhere under `web/src/`, checked by search this run.
- `web/src/style.css` adds `.scene-stone-done` and `.line-state` rules with colour, border, padding and type. It adds no `url()`, so the seventh threat class — a connection to any destination but the two font hosts — gains no new fetch, and QC-30's two-host rule is untouched.
- `web/src/bridge/port.ts` and `bridge/index.ts` add the `LineState`, `LineStateKind` and `done` types only. The adapters, `src/main.rs`, the Tauri capabilities and the entry-point set of QC-25 are not touched; QC-26's command set is unchanged; the committed public-item list gains `KeptSteps`, `LineState`, `LineStateKind`, the `state` field and the `done` field. The Behave harness additions (`.behave/features/kept_step_page.py`, `steps/kept_step_steps.py`, `steps/kept_stone_steps.py`) import Playwright, Behave, `time` and the harness's own modules, and no `subprocess`, `os.system`, `eval` or `exec`; their one `page.evaluate` runs a script constant the harness owns against the page under test. They are test code, excluded by the sceptical pass, and were read only to confirm that.

Semgrep's two candidates and gitleaks' one were each read under this scope and dropped as the `## Scanners` section says. No candidate reached the floor of 8, so nothing was fixed and nothing is reported.

## Not checked

- The two NFDR audit commands' output, as a normalised list: both ran and exited 0, and the bookkeeping tool refused to read either (`## Dependency audit`). Their raw output was read by eye for this report, and says the same as osv-scanner: no vulnerability, one unmaintained-crate warning.
- `products/ka-desk/.behave/uv.lock`, the Behave harness's Python lockfile, was not given to osv-scanner, because it resolves the test harness's packages and no part of the product.
- `products/ka-desk/target/`, the ignored build output, was read by gitleaks only; Semgrep's default run skips ignored files, and nothing the seal merges is there.
- Whether a done stone turns blue, holds its contrast and keeps its place as the spec says is the close's whole-suite run's to prove, not this review's; this review made no suite run.
