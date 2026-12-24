# Code integrity report — 2026-12-24_warn-where-two-adapters-continue-silently

Integrity: pass

Lane check: small

## What was reviewed

The branch's product diff against `main`, under `products/ka-desk/crates/ka-desk-app/`:

- `src/adapters/instance_core.rs`: `InstanceCoreFiles` holds the log and warns when `canonical_folder` keeps a folder as given.
- `src/adapters/login_environment/process.rs`: `read_kept` takes the log and warns when a read fails.
- `src/adapters/login_environment/process/tests.rs`: the two unit cases of `read_kept`.
- `src/main.rs`: the composition root hands `InstanceCoreFiles` the shared log.
- `tests/architecture/app-public-items.txt`: the public-item list.
- `tests/instance_core.rs`: the adapter's layer-2 cases.

## The intent it was checked against

The change is on the small lane, so its `change_request.md` **Request** is the intent. No `tl_instruction.md`, `change_design.md` or `change_spec.md` exists, and none is owed. The request is read with the documents it names: `products/ka-desk/docs/nfdr.md` QC-36 (lines 485–490), QC-20, QC-22 and QC-47, and § 9's layer-1 row. The product has no `docs/fdr.md` entry this change reaches, and a missing one would not stop the review.

## The deferrals

None. The newest closing marker, `developer: 2026-12-24_warn-where-two-adapters-continue-silently — implementation complete`, carries no `Deferred:` line.

## The tests added or fixed

- **Fixed: `kept_output_preserves_the_bound_and_drains_the_stream` and `kept_output_preserves_interrupted_and_failed_reads`** (`src/adapters/login_environment/process/tests.rs`). The developer handed `read_kept` a `RecordingLog` written inside the test file. This is a layer-1 test, and at layers 1 to 4 a test's double is the language's checked mock (`testing_doctrine.md` § *Below end-to-end, a test's double is the language's checked library mock*). The product's NFDR says the same for layer 1: "with `mockall`'s checked mocks for the ports" (`products/ka-desk/docs/nfdr.md` § 9, layer-1 row). The log port already carries `#[cfg_attr(any(test, feature = "testing"), mockall::automock)]` (`products/ka-desk/crates/ka-desk-core/src/ports/log.rs`), and the app crate's dev-dependency turns that feature on, so `MockLog` was there to use. A hand-written fake would be allowed only for a port that keeps state or drives time, and is never redefined in a test (`testing_doctrine.md` § *A fake is verified against its port's contract*). The log port does neither, so both cases now take `MockLog`. What they assert is unchanged:
  - The draining case's mock has no expectation, so any warning fails it. It replaces `assert!(log.warnings().is_empty())`.
  - The failing-read case expects exactly one `warning`, matched against the whole `Warning` value, and calls `checkpoint()`. It replaces the equality on `log.warnings()`. A second warning, a missing one or any other field fails it.
  - The local `RecordingLog` is removed.
- **Added: a worked example on `InstanceCoreFiles::new`** (`src/adapters/instance_core.rs`, a doc test). The Rust packet asks that a `///` on a public item carry a worked example that runs as a test (`languages/rust/conventions.md` § *Documentation comments, and the floor's one comment exception*). `new` is the public item this change adds. The example builds the adapter on a `MockLog` that expects exactly one `find_the_real_folder` warning. It then asks for the real folder of the empty path, which names no folder, and gets the path back as given. It reads no file and no folder of the machine.
- **Left as they are: the two new layer-2 cases** in `tests/instance_core.rs` (`a_folder_that_cannot_be_resolved_is_returned_as_given_and_warned_of_once`, `a_folder_that_resolves_writes_no_warning`) and the `quiet()` call sites. Each already matches the request's cases word for word: the folder returned unchanged, exactly one warning with the three names, `path` equal to the folder and `category` equal to `"entity not found"`, and no warning for a folder that exists. No assertion of the file's earlier cases changed. See **Calls made** 2 for the double they use.

**Each new test goes red when the code is wrong.** The two new warnings were removed by a temporary edit, the code otherwise unchanged, and the tests were run again. `kept_output_preserves_interrupted_and_failed_reads` failed, the doc test on `InstanceCoreFiles::new` failed, and `a_folder_that_cannot_be_resolved_is_returned_as_given_and_warned_of_once` failed. The edit was then undone, and `git diff` showed the production code as the developer left it, plus the worked example.

## The finding

**No bug in the code.** Both adapters write the warning the request names, with the names, fields and field order it gives. They return what they returned before, write nothing on success, and write once per failure. `Interrupted` is still retried with no warning. The composition root hands `InstanceCoreFiles` `Arc::clone(&log)` from `shared_ports`, and the public-item list carries the new struct line and the constructor's line.

- **One wrong test double, corrected:** the hand-written log in the layer-1 file, above.
- **One missing worked example, added:** on the new public constructor, above.
- **No misplacement:** nothing was moved (Placement, below).
- **No file over its budget:** nothing was split (Split, below).

**Runs, from `products/ka-desk`:**

| Command | Before this review | After |
|---|---|---|
| `cargo test --locked -p ka-desk-app --lib adapters::login_environment::process` | 2 passed, 0 failed | 2 passed, 0 failed |
| `cargo test --locked -p ka-desk-app --test instance_core` | 17 passed, 0 failed | 17 passed, 0 failed |
| `cargo test --locked -p ka-desk-app --test architecture` | not run | 16 passed, 0 failed |
| `cargo test --locked -p ka-desk-app --doc` | no doc test existed | 1 passed, 0 failed |
| `cargo fmt --all --check` | not run | clean |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | not run | clean |

Following the workflow's rule, the card's whole `Test command:` was not run. The close runs it once, with every Behave scenario.

**Found while walking, judged too big to fix in place, for the PM.** `tests/common/mod.rs` defines a hand-written `RecordingLog` for the log port, and seven of the app crate's layer-2 test files use it (37 uses). Six of those files are outside this change: `settings_file.rs`, `journey_server.rs`, `login_environment.rs`, `native_fakes.rs`, `responsiveness.rs` and `common/mod.rs`. By `testing_doctrine.md` § *Below end-to-end, a test's double is the language's checked library mock*, a layer-2 double for a port that keeps no state is the checked mock, here `MockLog`. And by § *A fake is verified against its port's contract*, a hand-written fake lives in a test-support module owned with the port and is checked by a contract suite. `RecordingLog` lives in the app crate's `tests/` and has no contract suite. Replacing it across those files is more than this change's request, and the request itself names `RecordingLog` for the new cases (**Calls made** 2). Under `found_while_walking.md` clause 2 a defect this big is cut as a seed before the merge, unless someone decides not to walk it. Cutting seeds is not this seat's work, so the defect is named here and left to the PM: cut the seed, or decide not to walk it. The alternative is for the Principal Architect to record in `docs/nfdr.md` why the log port's layer-2 double may be hand-written.

## Calls made

1. **Question:** In `process/tests.rs`, should the unit cases keep the `RecordingLog` the developer wrote there, or take `MockLog`?
   - **Readings weighed:** (a) keep it, on the developer's note that `tests/common/mod.rs` cannot be reached from a unit test in `src/`; (b) use the checked mock the core crate already generates for the port.
   - **Taken:** (b). The doctrine and the product's NFDR § 9 both ask for the checked mock at layer 1. The note's premise is true but beside the point, because a unit test reaches `ka_desk_core::MockLog` through the dev-dependency's `testing` feature. Each case asserts what it asserted before.
   - **Whose document:** the testing doctrine's (core), and the NFDR's (the Principal Architect's).
   - **If ruled the other way:** the local recording double comes back, and the two cases go back to asserting on its list.
2. **Question:** In `tests/instance_core.rs`, should the new layer-2 cases and `quiet()` keep `tests/common/mod.rs`'s `RecordingLog`, as the request says, or move to `MockLog`, as the doctrine's double rule reads for a stateless port?
   - **Readings weighed:** (a) follow the request as written; (b) switch this one file to `MockLog`.
   - **Taken:** (a). The request names the double in so many words: "using `tests/common/mod.rs`'s `RecordingLog`". It is also the product's established layer-2 double for this port in six other files. Switching one file would make it disagree with the rest, while the defect stands everywhere else. `tests/common/mod.rs` is not edited by this change. The wider defect is handed on above.
   - **Whose document:** the request (the PM's), and the NFDR § 9 (the Principal Architect's).
   - **If ruled the other way:** this file's cases move to `MockLog` with the rest when the defect above is walked, with no change to what they assert.
3. **Question:** Does the struct `InstanceCoreFiles` need a worked example of its own, beside its constructor's?
   - **Readings weighed:** (a) an example on each of the two public items; (b) one example on `new`.
   - **Taken:** (b). `new` is the only way to make the struct, so its example also shows the struct at work. A second example would repeat it.
   - **Whose document:** the Rust packet's `conventions.md` (core).
   - **If ruled the other way:** the struct's `///` takes a short construction example.

## Placement

The parts table is `products/ka-desk/docs/SDD.md` § 3.

| Logic | Owning part | Where it is |
|---|---|---|
| The `find_the_real_folder` warning in `InstanceCoreFiles::canonical_folder` | `local-environment` ("Core discovery") | already there: `crates/ka-desk-app/src/adapters/instance_core.rs` |
| The `read_the_output` warning in `read_kept` | `local-environment` ("bounded login-PATH extraction") | already there: `crates/ka-desk-app/src/adapters/login_environment/process.rs` |
| Handing `InstanceCoreFiles` the shared log | `app-entry` ("Composition root") | already there: `crates/ka-desk-app/src/main.rs` |

Nothing was moved, so there is no placement commit.

## Split

**None.** The budgets are a production file at 400 counted lines and a test file at 800, from `languages/rust/conventions.md` § *File and function budget*. Every touched file is within its budget:

| File | Lines at the base | Lines after |
|---|---|---|
| `src/adapters/instance_core.rs` | 87 | 129 |
| `src/adapters/login_environment/process.rs` | 152 | 163 |
| `src/adapters/login_environment/process/tests.rs` (test) | 36 | 51 |
| `src/main.rs` | 219 | 219 |
| `tests/instance_core.rs` (test) | 263 | 297 |

`tests/architecture/app-public-items.txt` is of no registered language and has no budget.

## Lane check

All six clauses of `development_flow.md` § *The small lane* hold of the request and the branch's diff.

1. **The result is settled.** The request gives each warning's three names and its fields, in order, the constructor's shape, the wiring, the inventory lines and the cases that show it done.
2. **Nothing is left open about what is built.** The diff changes production files, so no allowance for a how applies, and the request hands on none. The developer's choices are ones the request is silent on:
   - Dropping the struct's derives. An `Arc<dyn Log>` field allows no `Copy`, `Default` or `Debug`.
   - The `quiet()` helper.
   - The unit-test double, corrected above under the doctrine. It does not move the lane.
3. **Its premises hold.** Each line the request cites was read on `main`:
   - `instance_core.rs` line 59;
   - `process.rs` lines 52–59, 120–132 and 135–148;
   - `main.rs` line 75;
   - `app-public-items.txt` lines 32 and 79–80;
   - `settings_file.rs` lines 64–67;
   - `environment.rs` line 152 and `instances.rs` line 73;
   - the `InterruptedThenFailed` stream in `process/tests.rs`.

   Each stands as the request describes it.
4. **It builds nothing new.** No new module, package or layer. Two adapters, the composition root, the public-item list and two test files are changed.
5. **It touches no risky ground.** No saved data or format. The one new log call on the worker thread sits beside the warning that thread already writes. `Logger::warning` formats a line and writes it to its two sinks, and takes no lock this change adds. Nothing of security, sign-in or credentials.
6. **The documents ask nothing more.** The request carries each requirement that governs these places:
   - QC-36's sink, level, adapter-names and safe-field rules. The product tests an adapter's warning on the log port, as `settings_file`'s tests do, and the line in both sinks in `tests/logger.rs`.
   - QC-20's three `std::fs` owners.
   - QC-22's excluded values.
   - QC-47's public-item list.

## The language resolution

- **Languages:** Rust and TypeScript, declared in `project.md` `Languages:`, so step 1 of the chain answered. No TypeScript file is touched, so only the Rust packet bears on this diff.
- **Packet read:** `languages/rust/README.md`, which routes seven concerns. The review read these against the diff:
  - `conventions.md`: the constructor `new`, a collaborator given through a trait, the worked example on a public item, the file budget.
  - `errors_logging.md`: "Where continuing really is correct, the error is logged at `warn` and the line says why continuing is correct", and the `warn!` row of the ladder.
  - `testing.md`: layer 1 in `<module>/tests.rs`, and the double is `mockall`'s checked mock reached as `Mock<Trait>`.
  - `quality_gates.md`: the fmt and clippy commands, run as written.
- **The other three concerns:** `layout.md`, `toolchain.md` and `environment.md` bear on nothing this change or this review wrote. No file was added and no manifest edited.
- **Read beside the packet:** `arch_defaults.md`, for the composition root and the dependency rules, and `testing_doctrine.md`, for the double rule, the unit-test rule and the fake contract.
- **Collaborators:** no unit in the diff builds its own collaborator. `InstanceCoreFiles` is now handed its log by the composition root.
- **Real resources:** no unit test touches one. `read_kept`'s cases read in-memory streams.
