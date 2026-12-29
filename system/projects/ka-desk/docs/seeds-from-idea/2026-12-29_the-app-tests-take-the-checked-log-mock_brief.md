# Brief — the app's tests take the checked mock for the log port

## Owning project

`ka-desk`

## The ask

The recommendation `nemawashi-refine` is answering: `2026-12-24_warn-where-two-adapters-continue-silently #3`, written by the PM's `shukuba-refine` and addressed to the Principal PM. It is filed with `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`. Five later reviews of the same seed repeat it.

system/projects/ka-desk/journey/nemawashi/trail/2026-12-08_open-a-project-and-see-it-live/2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md:L21 "Cut a seed that replaces the hand-written log double in the app's tests"

system/projects/ka-desk/journey/nemawashi/trail/2026-12-08_open-a-project-and-see-it-live/2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md:L24 "`RecordingLog` is a hand-written double for the log port, which keeps no state, and it has no contract suite. The shared testing doctrine asks for the checked mock there, and the core crate already generates `MockLog`."

system/projects/ka-desk/journey/nemawashi/trail/2026-12-08_open-a-project-and-see-it-live/2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md:L24 "It is used 37 times across seven of the app crate's test files, which is too big for any one change on the current station."

## Evidence

system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_warn-where-two-adapters-continue-silently/code-integrity-report.md:L59 "a layer-2 double for a port that keeps no state is the checked mock, here `MockLog`"

products/ka-desk/crates/ka-desk-app/tests/common/mod.rs:L42 "pub struct RecordingLog(Arc<Mutex<Vec<Warning>>>);"

products/ka-desk/crates/ka-desk-app/tests/common/mod.rs:L54 "fn failure(&self, _failure: &Failure) {}"

products/ka-desk/crates/ka-desk-core/src/ports.rs:L24 "pub use log::MockLog;"

The app crate already takes that mock through its dev-dependency (session's, read at `products/ka-desk/crates/ka-desk-app/Cargo.toml` line 34), and two of its test files already use it:

products/ka-desk/crates/ka-desk-app/tests/responsiveness.rs:L34 "let mut log = MockLog::new();"

Counted on main, 2026-12-29 (session's): `grep -rc RecordingLog products/ka-desk/crates/ka-desk-app/tests` gives 37 lines in seven files. They are `settings_file.rs` 10, `login_environment.rs` 9, `native_fakes.rs` 6, `instance_core.rs` 4, `common/mod.rs` 3, `responsiveness.rs` 3 and `journey_server.rs` 2.

## Security source

none

## Already swept

- No candidate in `system/projects/ka-desk/journey/nemawashi/unpicked/` carries it (session's): the two there are the installer and the first seed pick, and neither names the test doubles.
- No product document should state it (session's): the shared testing doctrine already sets the rule, and the NFDR's § 9 layer-2 row, at `products/ka-desk/docs/nfdr.md` line 648, lists the hand-written fakes the product keeps and names none for the log.

## Look at

- `products/ka-desk/crates/ka-desk-app/tests/common/mod.rs` — the hand-written double.
- `products/ka-desk/crates/ka-desk-core/src/ports/log.rs` — the port and its two methods.
- `<CORE>/doctrine/engineering/testing_doctrine.md` § *Below end-to-end, a test's double is the language's checked library mock* — the rule, with the two cases where a hand-written fake is allowed.
- `<CORE>/doctrine/engineering/languages/rust/testing.md` — the Rust form of that rule.

## Out

none

## Rulings

none
