# Flow Findings — development-implementation  (audited 2026-12-23)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Audited: the newest closing marker `dfd7c741` (a later run's, not the reviewing run's: the earlier closing marker `0e30f8d9` stands between the saved review `12729231` and it), the code at `0ed03ea8`, `review_result.md`, `code-integrity-report.md`, `tl_instruction.md`, `change_design.md`, `docs/SDD.md` § 3.

- **[non-blocking · change-local · contract-realized]** The card's `Test command:` sets no cargo feature, so `ka-desk-app`'s `tests/native_fakes.rs` (8 cases) and `tests/reduced_motion.rs` (4 cases) compile to nothing there. The moved `RecordedHelp` import is proved only by `native_fakes.rs`. The closing marker's "526 passed" does not include them. Where: `project.md` `Test command:`; marker `dfd7c741` § Verification. Code-integrity found this independently (note 3) and ran them with `test-bridge`; the marker does not state it. Direction: a route re-read by the PM, not a fix here.

Lenses walked, no finding:

- **Language resolution:** `Rust, TypeScript` equals the card's `Languages:`. A resolution of `none` or an undeclared language does not occur.
- **Kind of run and what the block owes:** a later run. Its block holds no `no saved clause` line, and every TypeScript concern is accounted for by the "clause in superseded marker" form, which a later run may use. Marker `0e30f8d9` does carry a quoted line for each of the seven.
- **Quotes against the packet:** the seven Rust clauses (`toolchain.md:90`, `layout.md:76`, `quality_gates.md:19`, `conventions.md:120`, `errors_logging.md:24`, `testing.md:197` and `:200`, `environment.md:16`) match the packet verbatim. The concern count equals the README's seven. The cited sites exist: `architecture.rs:57`/`:97` in the core, `:448`/`:488` in the app. The verdicts are supported. Each cited site is code this change wrote. The `environment.md` line is honestly marked "diverged".
- **Step 1b block:** present. Both counts are present, with `7` added, named, and `0` not delivered. The 6 added cases reconcile with rows T18 and T19 (two per crate, plus two in the core).
- **Divergence record:** the replacement of the `cargo-modules` command by crawk, the dropped deferrals, the fixture-budget change, the no-red lanes and the missing `Run:` line are each recorded with a reason.
- **Rule discrimination (task 10):** named per rule. It is inherited from `50c71534` and the run did not repeat the mutations. It says so.
- **Lens 9 (SDD § 3 present):** the placements in the marker and in code-integrity's Placement section agree with design § 2. `Setting`/`InstanceEntry`/`LastOpen` moved to `ports/settings.rs`, `Revision` to the project-view view module, `BrowserService` to native-services, and `Action`/`Script` to journey-connection. No misplacement is contradicted by the code.
- **Coverage / altitude / classification:** the change adds no new spec rule beyond `tl_instruction.md`, and no re-classification was found.
