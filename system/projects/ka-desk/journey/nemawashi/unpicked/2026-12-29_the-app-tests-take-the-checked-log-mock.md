# 根回し Nemawashi seed — the app's tests take the checked mock for the log port

## What it is

The tests of ka-desk's app crate stand in for the log port with `RecordingLog`, a double written by hand (`products/ka-desk/crates/ka-desk-app/tests/common/mod.rs` lines 40–62). The shared testing doctrine allows a hand-written fake only where a language has no mock library, or for a port that keeps state or drives time. The log port is neither, and the core crate already generates `MockLog` for it. `RecordingLog` also takes every `failure` call and keeps nothing (line 54), so a test holding it cannot notice a failure it did not expect.

Done means `RecordingLog` is gone, and every test that used it takes `MockLog` and still checks what it checked before.

Serves the Way `show-it-real`: the public repository's tests hold the app to the rule KensaiApp states. It moves toward the PRD bars Finds KensaiApp by itself and Says what is missing (`system/projects/ka-desk/finish_line.md`; `products/ka-desk/docs/PRD.md` § Success Metrics), because the tests of finding a core and of reading the owner's login shell are among those that use the double.

## Source

Cut from `system/projects/ka-desk/docs/seeds-from-idea/2026-12-29_the-app-tests-take-the-checked-log-mock_brief.md`. The ask is recommendation 3 of `2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md`, filed with `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`:

- line 21: "Cut a seed that replaces the hand-written log double in the app's tests"
- line 24: "`RecordingLog` is a hand-written double for the log port, which keeps no state, and it has no contract suite. The shared testing doctrine asks for the checked mock there, and the core crate already generates `MockLog`."
- line 24: "It is used 37 times across seven of the app crate's test files, which is too big for any one change on the current station."

Measured again on 2026-12-29: `grep -rc RecordingLog products/ka-desk/crates/ka-desk-app/tests` still gives 37 lines in the same seven files: `settings_file.rs` 10, `login_environment.rs` 9, `native_fakes.rs` 6, `instance_core.rs` 4, `common/mod.rs` 3, `responsiveness.rs` 3, `journey_server.rs` 2. The rule is `<CORE>/doctrine/engineering/testing_doctrine.md` § *Below end-to-end, a test's double is the language's checked library mock*.

## Stations — dynamic checklist

- [ ] the-app-tests-take-the-checked-mock — `grep -rn RecordingLog products/ka-desk/crates` prints nothing; the six test files that used it take `MockLog`; each case that read the recorded warnings still checks the same warnings, and no test case is lost; from `products/ka-desk`, `cargo test -p ka-desk-app` and `cargo clippy --workspace --all-targets -- -D warnings` pass

## Relation to existing work

Depends on nothing still to be built, and nothing in the pool waits on it. `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` runs these same tests in CI, whichever double they use.

## Out (later / elsewhere)

- Any change to what the app logs, or to the log port.
- The app's other hand-written fakes. The NFDR's § 9 lists the ones it keeps: the clock, the settings store, native services and the journey server's process.
