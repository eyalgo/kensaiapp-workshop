# Code integrity — keyboard reading starts on the leading line
Integrity: pass

## Review boundary and intent

Reviewed `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`, at developer/changelog head `babacc62ffef345d0bfe9e41fe2e617d96cb077a`, plus this review's test changes. The path contract resolves both code and pipeline work to the change worktree; the product is `products/ka-desk`. This report's home is the change folder, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § 2, Per-project.

Primary intent: that change's `tl_instruction.md`, tasks 1–11; then `change_spec.md`, CP-526–CP-539 and its examples/out-of-scope boundary. `change_design.md` § 2 supplies placement and screen-order constraints; `products/ka-desk/docs/fdr.md` R-126 and related reading requirements supply context. Placement is checked against `products/ka-desk/docs/SDD.md:101–117`; architecture proof against `products/ka-desk/docs/nfdr.md:138–155` (QC-47), with QC-48 for the logger. This is a full-lane review.

The reviewed production diff covers the leading-line target, successful-opening focus token, project document order, static focus treatment, private Rust presentation/process relocations and the empty core error's dependency repair. Tests cover opening, preserved input/focus/scroll, announcements, independent change ages, offline behavior and architecture boundaries. The exact executed selections and their results are below.

## Deferrals

Newest implementation marker: `0e30f8d9`. Both lines are accepted as real under the skill's four checks, without deciding whether deferral was the right product decision. Their code and tests are unchanged by this review.

> Deferred: task 5 — required cargo-modules command rejects type/method ownership as an import cycle — products/ka-desk/docs/nfdr.md § QC-47

| Check | Result and evidence |
|---|---|
| Task exists | Pass — `tl_instruction.md:206–226`, Task 5, names the exact core cycle/public-inventory requirements. |
| No delivered task is deferred | Pass — task history has `d2936e7c` (red) and `b804a687` (in-progress), no landing commit under the landing contract. The active cycle assertion still fails in this run. |
| Blocked case remains in the tree | Pass — `products/ka-desk/crates/ka-desk-core/tests/architecture.rs:51–70` runs the prescribed command and asserts successful exit, with no ignore/expected-failure annotation or filtered graph. This run collected it and failed it. |
| Record exists | Pass — `products/ka-desk/docs/nfdr.md:138–155` contains QC-47. |

> Deferred: task 8 — required cargo-modules command rejects type/method ownership as an import cycle — products/ka-desk/docs/nfdr.md § QC-47

| Check | Result and evidence |
|---|---|
| Task exists | Pass — `tl_instruction.md:270–290`, Task 8, names the exact app library cycle/public-inventory requirements. |
| No delivered task is deferred | Pass — task history has `7e0e739e` (red), no landing commit under the landing contract. The active cycle assertion still fails in this run. |
| Blocked case remains in the tree | Pass — `products/ka-desk/crates/ka-desk-app/tests/architecture.rs:446–465` invokes the exact required command and asserts successful exit. It remains enabled and failed in this run. |
| Record exists | Pass — `products/ka-desk/docs/nfdr.md:138–155` contains QC-47. |

Observed tool version: `cargo modules --version` → `cargo-modules 0.27.0`; `rustc --version` → `rustc 1.98.0 (88d9e12ae 2026-08-18)`. The core diagnostic names `Mark` → `Mark::serialize` → `Mark`; the app diagnostic names `NativeClipboard` → `NativeClipboard::new` → `NativeClipboard`. These are failed required checks, not passing architecture proof. They belong to the two real deferrals, so the skill excludes them from findings and requires no red commit for them. This review makes no independent claim to have reproduced the marker's separate zero-import diagnostic.

## Placement

The table walks the added/relocated production logic against the SDD parts table; no placement move is needed.

| Logic walked | Owning part | Result |
|---|---|---|
| Leading top-level reading target and the `BodyPanel.firstControl` contract; successful identity/serial opening recognition; focus before entrance; project-only document order; immediate ring/static layout | `view-renderer` | Already in `web/src/view/{project-view,renderer,panel}.ts` and `web/src/style.css`. Motion remains handed in through the existing seam. |
| Held-reading availability, old-read marks and shared presentation primitives; caller changes in project-screen children and scene | `project-view` | Already in core `domain/reading_view.rs` and its presentation callers. |
| Instance-row/removal/field representation and display-path conversion; composing screen callers | `project-view` | Already in core `domain/screen/{instance_rows,display_path}.rs` and screen composition. No selection policy or I/O is added. |
| Journey tool-name constants and parser references | `journey-connection` | Already in app `adapters/journey_server/shapes.rs`, consumed by the parent adapter. |
| Bounded subprocess execution, output retention, group termination and warning helpers | `local-environment` | Already in app `adapters/login_environment/process.rs`, consumed within the same adapter. Logging is injected; OS process access remains at the adapter boundary. |
| Empty core `Error` standard trait implementations, replacing the disallowed production derive dependency | No owning part in the SDD application-parts table | Remains the existing crate error boundary, expressly listed by `change_design.md` § 2. No new application responsibility. |

Unit leaf tests use supplied data/in-memory inputs; the real shell/server/browser work is in integration or browser fixtures. Renderer construction accepts bridge and motion collaborators. No collaborator-construction or real-resource unit-test repair was found in the reviewed logic (`reading_view/tests.rs`, `screen/{instance_rows,display_path}/tests.rs`, `error/tests.rs`, `login_environment/process/tests.rs`, `web/src/view/renderer.ts:85–105`).

## Split

None. The branch size and moved-test checks both exited 0 with no findings, using `<CORE>/tools/kensai/entrypoints/check_size_guard.py` and `check_moved_tests.py`, each with `--branch 2026-12-14_start-keyboard-reading-on-the-leading-line --repo <change-worktree>`. Rust and TypeScript budgets are 400 counted production lines and 800 counted test lines. This review's edited files have 660 raw lines (`renderer.test.ts`), 397 (`test-build.ts`) and 13 (`playwright.config.ts`), already below the applicable ceilings even before excluding blank/comment lines. Commit hooks check the staged additions too.

## Tests added or fixed; finding

1. Added `leaving_a_project_restores_setup_order_and_returning_focuses_the_leading_line` in `web/tests/ui/renderer.test.ts:593–612`. It checks project → first-use → project: header/body order changes back, first-use focus remains correct, then project order and leading-line focus return. Its source is `change_design.md:101–107`, especially “Other screens retain their current document order.” Existing opening tests did not make this complete transition in one renderer lifetime. The added test passed against the delivered production code.
2. Set `expect: { timeout: 0 }` in `web/playwright.config.ts`, retaining the suite's 180-second per-test hang limit. Ordinary browser assertions now share that limit rather than introducing a separate expectation deadline.
3. Removed the fixture's independent 90-second address timer from `web/tests/e2e/support/test-build.ts`; startup waits for the address event or process exit, bounded by the suite's hang limit. This follows `<CORE>/doctrine/engineering/testing_doctrine.md:228–242`.

Finding: one missing transition regression and two test-wait corrections; no production defect outside the real deferrals, no placement move and no split. No production code is changed by this review. All executed cases outside the accepted deferrals passed after runner setup was permitted. No new red state is claimed: the added assertion was green, and the wait corrections repair the harness policy without weakening any behavioral assertion.

## Calls made

1. **Ordinary waits versus the specified update deadline.** Considered removing every per-expect deadline versus removing only harness deadlines. Kept the two-second assertions and elapsed-time check in `web/tests/e2e/project.spec.ts:22–47`: the product explicitly requires changes to appear within two seconds (SDD § 6 and the change's retained behavior). The 90-second startup and default ordinary-expect deadlines express no product requirement, so they yield to the suite hang limit. Owners: the Tech Lead for task 11's proof and the product definition's timing owner for the two-second contract. An opposite ruling would require changing the timing requirement/proof, not silently loosening it in this review.
2. **No fresh red for already-working behavior.** The added leave/reopen assertion is a regression derived from the design, not a bug fix. It passes without changing production. The clean-pass commit form therefore applies; inherited developer red/green commits remain their own evidence, not a red reproduced by this review. Owner: Senior Engineer's skill contract.
3. **Verification scope and environment.** The skill expressly calls for selected tests from the product change worktree and reserves the complete card suite for close. This run reports local selected-test results and local format/lint/type diagnostics only. The language environment packets prescribe guest gates for this macOS CI product, and NFDR QC-49 names the complete suite's macOS guest requirement; these local results do not discharge that requirement or authorize a host fallback for close. No guest readiness, complete-suite, Behave, security or native owner sign-off is claimed. Owner: the close/gate contract and NFDR QC-49; a requirement for additional isolated proof must be run there, not inferred from these local results.

## Executed evidence

Cargo commands ran from `products/ka-desk`; pnpm commands from its `web/` directory. These are selected tests, not the card's complete suite.

| Command / selection | Actual result |
|---|---|
| `cargo test --locked -p ka-desk-core --lib domain::reading_view::tests` | 2 passed, exit 0 |
| `cargo test --locked -p ka-desk-core --lib domain::project_screen::tests` | 77 passed, exit 0 |
| `cargo test --locked -p ka-desk-core --lib domain::scene::tests` | 16 passed, exit 0 |
| `cargo test --locked -p ka-desk-core --lib domain::screen::` | 31 passed, exit 0 |
| `cargo test --locked -p ka-desk-core --lib error::tests` | 2 passed, exit 0 |
| `cargo test --locked -p ka-desk-app --lib adapters::login_environment::process::tests` | 2 passed, exit 0 |
| `cargo test --locked -p ka-desk-app --test journey_server` | 17 passed, exit 0 |
| `cargo test --locked -p ka-desk-app --test journey_withdrawal` | 1 passed, exit 0 |
| `cargo test --locked -p ka-desk-app --test login_environment` | 15 passed, exit 0 |
| `cargo test --locked -p ka-desk-core --test architecture` | 4 passed, 1 failed, exit 101; only `core_modules_form_no_import_cycle` failed, accepted task 5 deferral |
| `cargo test --locked -p ka-desk-app --test architecture` | 13 passed, 1 failed, exit 101; only `app_library_modules_form_no_import_cycle` failed, accepted task 8 deferral |
| `pnpm exec vitest run tests/ui/project-view.test.ts tests/ui/renderer.test.ts tests/ui/list-layer.test.ts tests/ui/project-field.test.ts tests/ui/change-marks.test.ts tests/ui/motion.test.ts tests/ui/header.test.ts tests/ui/scene.test.ts tests/unit/motion-state.test.ts tests/architecture` | 12 files, 197 tests passed, exit 0; before adding the leave/reopen case |
| `pnpm exec vitest run tests/ui/renderer.test.ts -t leaving_a_project_restores_setup_order_and_returning_focuses_the_leading_line` | 1 passed, 31 excluded by the name filter, exit 0 |
| `pnpm exec playwright test tests/e2e/look-and-read.spec.ts tests/e2e/project.spec.ts tests/e2e/no-network.spec.ts` | 24 passed, exit 0; both real one-minute ages, pointer/Enter opening, narrow/200% text, pause/reduced motion, both two-second sizes and offline cases |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `pnpm exec oxfmt --check` | 84 files matched formatting, exit 0 |
| `pnpm exec oxlint --type-aware --deny-warnings` and `pnpm exec tsc --noEmit` | exit 0 |
| `git diff --check` | exit 0, no output |

Execution exceptions are separate from assertion results: one renderer-check attempt stopped at `listen EPERM` before collecting tests; the same bounded command was approved and passed after the fixture's socket permission was supplied. Earlier renderer/login completion output was lost in tool-response truncation; those results are not counted as evidence, and output-capture repeats supply the results above. No known assertion failure was retried to obtain a pass. Two guard launches initially named absent wrapper files and exited 2 before a check ran; the discovered entrypoint paths named in **Split** supplied the successful checks. No approval was denied.

## Language resolution

Step 1 answered: `system/projects/ka-desk/project.md:14` declares Rust and TypeScript. Read both routers under `<CORE>/doctrine/engineering/languages/{rust,typescript}/README.md` and each packet's seven routed concerns: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md`, `environment.md`. Read `developer_standards.md`, `arch_defaults.md` and `testing_doctrine.md` alongside them; neither language fell back for a missing packet.

| Concern | Application to this review |
|---|---|
| Toolchain | Locked Cargo commands; pnpm commands use the project's installed toolchain. The card's cargo-modules pin is present and the observed executable reports 0.27.0. No dependency added. |
| Layout | Private Rust leaves remain in their owning parts with mirror tests. The new renderer assertion stays in the design-named UI test file; the address-wait correction stays in existing browser support. |
| Quality gates | Local format, lint and type diagnostics ran in the packets' order and exited 0. Their environment limitation is explicit in Calls made. |
| Conventions | Touched-file size and moved-test guards passed; no production surface, public signature or extra module is introduced by this review. |
| Errors and logging | Existing process warnings use injected `Log`; the new test fails explicitly when its required DOM nodes are absent; browser promises remain awaited. No production error vocabulary changes. |
| Testing | Added an intent-derived layer-4 transition regression. Layer-5 proof uses the built test-bridge binary and real core with isolated fixtures. Kept required cycle failures active and unweakened; corrected ordinary waits to use the suite hang limit. |
| Environment | Read both environment packets and NFDR QC-49. Reported host diagnostics precisely; the required complete macOS guest gate remains a separate proof obligation. |

The integrity verdict is bounded by the skill's accepted-deferral rule. It does not declare either deferred architecture requirement satisfied.
