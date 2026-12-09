# Deferred Decisions — add-an-instance-on-first-use

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry below is a record gap handed on by `development-specs`. Paths are relative to the product's folder, which `system/projects/ka-desk/project.md` `Product path:` names.

---

## The "Project name" field and opening a named project — record gap, handed on by development-specs (2026-12-09)
**Record:** UXD UX-F5 (*While the journey server cannot list an instance's projects*), UX-S9; SDD § 6 S-1, *Reached when*; FDR R-7
**Product today:** no screen at all: `web/src/main.ts` lines 14–16 only log "web started"
**Why not this change:** the request rules it out: "Not in this change … the "Project name" field, opening a project on `read_journey`"
**Owner:** none — for shukuba-refine
**Status:** open

## The journey server, its three readings, and its word on whether a folder is an instance — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-10, R-11 (a folder that is not an instance marked missing); UXD UX-F6 step 7, UX-S10 (Error: "The folder is not an instance, as the journey server says"); SDD § 3, *Reading, switching and recovery*
**Product today:** no server is started: `crates/ka-desk-app/src/main.rs` lines 3–5 return at once
**Why not this change:** the request rules it out: "the journey server connection and its three readings"
**Owner:** none — for shukuba-refine
**Status:** open

## The project view, the header's project and state words, live updates and the timing proof — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-15 to R-26, R-48; UXD UX-S1 to UX-S7, UX-S14, UX-I11, UX-I17; NFDR QC-32
**Product today:** no view is drawn: `web/src/main.ts` lines 14–16
**Why not this change:** the request rules it out: "the project view in the approved look with its scene, panels and trail band, live updates and the timing proof"
**Owner:** none — for shukuba-refine
**Status:** open

## Motion and the pause control — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-57, R-58, R-59, R-61, R-126, R-127; UXD UX-I7, UX-I8, UX-I16 (the header's "Pause motion", "reachable on every screen"), UX-I19; NFDR QC-13's motion tests
**Product today:** nothing is drawn or moves: `web/src/main.ts` lines 14–16
**Why not this change:** the request rules it out: "motion and its pause". FDR R-60 is kept by this change (CP-41), and QC-13's structural half binds it (CP-47).
**Owner:** none — for shukuba-refine
**Status:** open

## Reopening on the last-open project — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-2, R-3; SDD § 6 S-1, *Reached when* ("On reopening, ka-desk returns to the same project from its one setting")
**Product today:** no setting is read: `crates/ka-desk-app/src/main.rs` lines 3–5
**Why not this change:** the request rules it out: "reopening on the last-open project … restoring a project from it is the next unit's". This change keeps the saved selection as read (CP-34).
**Owner:** none — for shukuba-refine
**Status:** open

## "Add an instance…" on the project list — record gap, handed on by development-specs (2026-12-09)
**Record:** UXD UX-S9, Success ("and "Add an instance…""); UXD UX-F5, Decision points ("The owner adds an instance from the same list"); FDR R-5
**Product today:** no list exists: `web/src/main.ts` lines 14–16
**Why not this change:** the request asks for this change to "let the owner get one KensaiApp instance onto its list", and SDD § 6 S-1, *Not in this slice*, gives several instances to `switch-and-continue`. Adding a second instance therefore waits for the unit that takes on several instances. The first-use screen adds the first one (CP-13), and every instance in a valid setting is listed (CP-25).
**Owner:** none — for shukuba-refine
**Status:** open

## CP-45's QC-12 and QC-20 confinement of `std::fs` — reading set aside by development-design (2026-12-09)
**Spec lines:** CP-45, where it asserts QC-20 and QC-12 "each as that entry's *verified by* states it": QC-20's "QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`"
**Conflict:** CP-50 and CP-52 run the test build with a fake folder chooser and a fake native help service, and the scenarios QA committed as the red hand their answers through files: `.behave/features/ka_desk.py`, item 2 (`KA_DESK_TEST_FOLDER_CHOICE`, re-read each time the chooser opens; `KA_DESK_TEST_HELP_RECORD`, appended to on each handoff). Those services read and write files, so they name `std::fs` outside the three owners.
**Reading taken:** the architecture test asserts the confinement over every module, with the scripted chooser (`src/adapters/folder_dialog/scripted.rs`) and the recorded help service (`src/adapters/help/recorded.rs`) the only other places that name `std::fs`, and asserts that both sit behind `#[cfg(feature = "test-bridge")]` (QC-28), so a release build still holds the confinement whole. It delivers the request and keeps QA's red as committed. `change_design.md` lists the QC-12 and QC-20 sentences under *Records this change makes false*.
**Owner:** none — for shukuba-refine
**Status:** open

## Errors the app's adapters drop without a log line — packet departure, handed on by development-code-integrity (2026-12-09)
**Packet line:** the Rust packet's `errors_logging.md`: "An error is never discarded. `let _ = fallible();` and a `match` arm that returns `Ok(())` on the error path both turn a failure into behaviour nobody can find. Where continuing really is correct, the error is logged at `warn` and the line says why continuing is correct."
**Product today:** the app crate drops these errors with `.ok()` or `let _`, and logs none of them:
- `crates/ka-desk-app/src/adapters/settings_file.rs` lines 63, 82 and 98: removing the second name or the temporary file after an earlier failure. That earlier failure is the one returned and logged.
- `crates/ka-desk-app/src/adapters/login_environment.rs` lines 100, 103, 115 and 117: the two event sends, the kill of the timed-out shell's group, and the join of its waiter. The time-out itself is returned and logged.
- `crates/ka-desk-app/src/adapters/folder_dialog.rs` line 37: a picked item that is not a file path is read as a cancel.
- `crates/ka-desk-app/src/adapters/test_bridge.rs` line 45: a request the test build could not answer. This is test build only.
- `crates/ka-desk-app/src/adapters/window_title.rs` line 24 and `logger.rs` line 46 also drop an error, each with a comment saying why continuing is correct, but neither writes a log line.
**Why not this change:** the app has one log. It is the core's `Log` port, which takes only a core `Failure`, so these adapters have no log to write to. Logging them needs a changed interface: a new `Failure` variant, a `Log` handed to each adapter's constructor, or a log line format NFDR § 7 (QC-36) does not list. The code-integrity step does not redesign the change.
**Owner:** none — for shukuba-refine (the Architect holds NFDR § 7)
**Status:** open
