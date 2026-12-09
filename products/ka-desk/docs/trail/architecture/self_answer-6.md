# Self-answer report — adr/ and nfdr.md

## Header

- **Companion:** products/ka-desk/docs/architecture_open_issues.md
- **Document:** products/ka-desk/docs/adr/ and products/ka-desk/docs/nfdr.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-09
- **Sources re-read:** pnpm's own help for `pnpm audit`, from the pnpm on this machine (11.25.0). Its
  `--dev` and `--prod` flags each narrow the audit to one kind of dependency, so the audit with
  neither, which is how QC-23 runs it, covers dev dependencies too. Item 3.6 relies on this. No other
  answer relies on a source outside this repository. Item 3.6's claim that pnpm 11 no longer reads
  `pnpm.overrides` from `package.json` is not one this run relied on, so it was not re-read.

## Items worked

### 3.1 — QC-12 and QC-20 say `std::fs` is confined to three owners, but the test build's scripted folder chooser and recorded help service also name it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** QC-12 and QC-20 should say what the code and its architecture test already do. I take the
  item's wording and add one part to QC-12's *verified by*.

  *Seat.* The change lands in QC-12 and QC-20 of this NFDR. It binds only the NFDR's own consistency,
  and I can name no ground I cannot see, so it is mine to answer in the owner's seat. It is a
  correction, not a widening: QC-12 and QC-20 state a confinement that is no longer true as written.

  *The facts, checked on disk.* `crates/ka-desk-app/src/adapters/folder_dialog/scripted.rs` line 22
  reads the answer file with `std::fs::read_to_string`. `adapters/help/recorded.rs` lines 25 and 27
  call `std::fs::create_dir_all` and `std::fs::OpenOptions`. `folder_dialog.rs` lines 5–6 and
  `help.rs` lines 4–5 declare both modules under `#[cfg(feature = "test-bridge")]`.
  `tests/architecture.rs` names both files as the only exceptions to the three owners. Its test
  `fs_is_confined_and_the_two_test_build_exceptions_sit_behind_the_feature` asserts that each
  exception sits behind the feature, and fails with "no longer names std::fs; drop the exception"
  when one stops naming it.

  *The addition.* The item's wording states the exceptions. It does not state that the test holds them
  to the feature and drops them when they go. That second half keeps an exception from becoming a
  standing gap, so QC-12's *verified by* names it.

  *Against the settled record.* QC-28 already requires both modules behind the feature. Its test,
  `the_test_build_is_behind_its_feature_and_default_lacks_it`, checks `scripted` and `recorded` by
  name, so the new wording agrees with it. I considered whether QC-27's "persists only the settings
  file" also needs the test-build qualifier, because the recorded help service writes a record. It
  does not: QC-27's *verified by* already runs "a fake native help service … that record each … handoff
  they received". QC-1 is untouched: neither file reads inside an instance folder. No ADR states the
  confinement.

  *Failure paths.* Absent: if the test build is not made, neither exception compiles, so a release
  build's `std::fs` set is exactly the three owners. Stale: an exception left after its module stops
  using `std::fs` fails the test, as stated above. Empty, concurrent and refused do not bear on a
  statement about where a name may appear.

  *What would have tipped it.* I would have overridden this if either module were compiled into a
  release build. It is not.

### 3.2 — QC-25 says ka-desk reads nothing from its start, but it reads `PATH` and `HOME` from its own environment, and the test build reads three more variables

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** QC-25's set of entry points should gain the item's proposed entry. QC-25's sentence about
  arguments should stay, and its *verified by* should name the structural check that already exists.

  *Seat.* This is a correction to this NFDR's own list. I can name no unseen ground, so it is mine
  to answer.

  *A narrowing in the item's heading.* QC-25 does not say ka-desk "reads nothing from its start". It
  says ka-desk "reads no argument from its start, and has no other entry point". The first half is
  still true. The second half is the false one: the set leaves out ka-desk's own environment. I
  answered the item as the NFDR needs it, not as its heading puts it.

  *The facts, checked on disk.* `src/main.rs` line 76 reads `HOME` (`env::var_os`) and line 77 reads
  `PATH` (`env::var`), in `opened_with`. Line 120 reads the test variables, in `test_variable`, which
  sits under `#[cfg(feature = "test-bridge")]`. The calls at lines 133, 139 and 143 name
  `KA_DESK_TEST_LOGIN_SHELL`, `KA_DESK_TEST_FOLDER_CHOICE` and `KA_DESK_TEST_HELP_RECORD`.
  `tests/architecture.rs`'s `env_var_is_named_only_in_main` asserts that `env::var`, `env::vars`,
  `env::var_os` and `env::args` appear in `main.rs` and nowhere else.

  *The addition.* QC-25's only check is a review gate. That fits a new trust assumption, which no
  scan can find. But the environment half of QC-25 does have a command that fails: the test above.
  Naming it in QC-25 means a new environment read outside the composition root fails the build, so it
  does not depend on the review gate alone.

  *Against the settled record.* QC-22 says ka-desk "takes no secret from its own environment" and
  that `std::env::var` is named only in `src/main.rs`. Both stay true. `HOME` and `PATH` are not
  secrets, and the test variables exist only in the test build. QC-29's per-user folder and QC-43's
  fallback `PATH` are the two reasons ka-desk reads them, and the new entry names both. QC-38's
  withdrawn text cites QC-25 for "reads no argument from its start", which stays true.

  *Failure paths.* Absent: if `HOME` is unset, `opened_with` fails and ka-desk does not open. That is
  how the code behaves now. The entry does not change it, and no item asks it to. Refused and
  concurrent do not bear on a list of entry points.

### 3.3 — § 9's layer 5 says the end-to-end run reaches the Tauri command handlers, but the loopback bridge reaches the core's command dispatch instead

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The item's wording for layer 5's scope is right. I add one change to § 9's own list of
  what no automated layer reaches, so the table and the bullet below it agree.

  *Seat.* The change is to § 9 of this NFDR. It is mine.

  *The facts, checked on disk.* `adapters/test_bridge.rs` lines 1–3 say it "carries each command to
  `Desk::handle` and never to the Tauri handlers (QC-6)". QC-6 forbids an adapter to import
  `src/entrypoints/`, so the bridge cannot reach the handlers. `src/entrypoints/commands.rs` shows
  each of the six handlers calling `delegate`, which only runs `desk.handle(command)` on a blocking
  worker. So the table claims coverage that no automated layer gives.

  *The addition.* § 9's bullet "The bridge's Tauri adapter, the window and the installer are reached
  by no automated layer" must name the handlers too. Otherwise the table and the bullet disagree. The
  gap is small, for two reasons. QC-7 keeps each handler to delegation, with no branching. QC-26's
  layer-2 test checks the registered command list. What is left, a handler that is wired wrongly, is
  caught by the owner's release check that the window's controls work.

  *Against the settled record.* Layer 3 is omitted "because the command handlers carry no logic
  (QC-7)", which still holds and is now the reason the uncovered handlers are acceptable. ADR-0009
  says the bridge reaches "the real core", which the new wording keeps. No ADR moves.

  *What would have tipped it.* If a handler held more than delegation, I would have answered that a
  layer must reach it. QC-7 forbids that, and the code agrees.

### 3.4 — ADR-0008's closed lists of ports and adapters leave out the help and window-title ports, and QC-12 names no owner for the window's title

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** overridden
- **Why:** QC-12 should gain `window_title`, as the item proposes. The item's other proposal, a
  later record beside ADR-0008, is overridden. The current list of ports and adapters belongs in the
  NFDR, and the log records why the code is split as it is.

  *Seat.* Both halves land in records I own. Whether a fact earns a decision record is the
  Principal Architect's significance call. Nothing here binds a person. Mine.

  *The facts, checked on disk.* `crates/ka-desk-core/src/ports/native.rs` declares `KensaiAppHelp`
  (line 31) and `WindowTitle` (line 37). `crates/ka-desk-app/src/adapters/` holds `help.rs` and
  `window_title.rs`. ADR-0008's Decision lists neither port nor either adapter. QC-12 names `help`,
  added in NFDR version 3 (RN-17), but no owner for setting the window's title. The window title is
  something the product must set (SDD § 6 S-1: "The header and the window title read 'Walk running' or
  …").

  *Why no later record.* The posture draws the line between a record and a constraint by lifecycle.
  A record holds a sentence that stays true after the architecture moves on. A constraint holds a
  sentence a later change could violate. "The ports are one trait each for …" is a list the next port
  makes untrue, so its lifecycle is a constraint's. The decision ADR-0008 records is the split into
  two crates and one web package, and that still holds. Its own consequence foresaw this case: "A new
  kind of machine access is a new port and a new adapter, never a call inside the domain". The ADR
  template allows only Proposed, Accepted or Superseded as a status. So correcting the list in the
  log would mean superseding ADR-0008 whole, for a list that will move again with the next port. A log
  that does that each time is one nobody reads.

  *What replaces it.* QC-12 says that its owner list is the current set of `ka-desk-app`'s adapters,
  each behind one port. A review note records three things. ADR-0008's lists are the set at its
  acceptance. The help port (SDD RN-4) and the window-title port came after it. QC-12 is where the
  current set is read. A reader who starts at ADR-0008 reaches QC-12 through its `Binds` line, which
  already names QC-12.

  *Against the settled record.* QC-6 and QC-7 govern both new adapters as they govern the rest.
  `window_title.rs` imports only `ka_desk_core::WindowTitle` and `tauri`, and the page cannot set
  the title (QC-26), so no capability changes. Item 3.7's answer, below, also adds nothing to
  ADR-0008, and I decided the two together for that reason.

  *What would have tipped it.* I would have taken a later record if adding a port had changed the
  split itself, for example by adding a crate or moving a layer. It does not.

### 3.6 — The pin that keeps tinypool at a fixed release lives in a file no record names, `web/pnpm-workspace.yaml`

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** overridden
- **Why:** No record changes. The item proposes that a record name the file. I override that, because
  the item's premise, that removing the file would bring the advisories back with no gate noticing,
  does not hold.

  *Seat.* The proposal lands in the NFDR or in SDD § 3. I judged neither is owed the change, so no
  companion on the SDD is opened.

  *Why the premise fails.* The pin, `overrides: tinypool: 2.1.2` in `web/pnpm-workspace.yaml`, is a
  fix of two critical advisories made under QC-23. Removing it puts tinypool 2.1.0 back in
  `web/pnpm-lock.yaml`. QC-23 runs `pnpm --dir web audit --audit-level critical` in every change's
  security step, and § 10's QC-23 row runs it in CI before the installer. That audit covers dev
  dependencies by default: the `--dev` and `--prod` flags each narrow it, and QC-23 passes neither
  (pnpm 11.25.0's own help, re-read this run). So both advisories would be reported. QC-23 then
  requires them fixed, or recorded as an exception with a reason. Either way the change is seen and
  decided. QC-24 does not notice, because it watches only added packages, but it is the wrong gate to
  read here.

  *Why naming the file buys nothing.* The file explains itself: its comment says why the pin is there
  and which advisories it closes. The NFDR states obligations with a check behind them. "This file
  exists" would add a sentence whose check is QC-23's audit, which already exists. The SDD's § 3
  places the units, and no part of it or of the NFDR lists configuration files. Listing one fix's file
  would start a list nobody keeps.

  *Failure paths.* Stale: if a later tinypool or oxfmt release makes the pin unneeded, removing it
  passes the audit, which is correct. Absent: if the audit cannot run, the security step reports that
  as `reported`, so a missed check is visible.

  *What would have tipped it.* If QC-23's audit ran with `--prod`, or not at all in CI, the pin would
  be unguarded, and I would have confirmed a new line in QC-23.

### 3.7 — Several of the app's adapters drop an error with no log line, because the one log takes only a core failure

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** QC-36 gains a second kind of line, for a failure an adapter continues past. The item
  offered three ways and chose none, so there was no draft to confirm and I answered from scratch.
  The records already allow the change, so it needs no new interface.

  *Seat.* The rule lands in QC-36, which is mine. How each line is shaped is a technical choice the
  change's design owns. The NFDR states what must happen, not how.

  *The facts, checked on disk.* Each cited line drops an error:
  - `settings_file.rs` lines 63, 82 and 98 drop the result of removing a temporary or set-aside file
    on an error path, with `.ok()`.
  - `login_environment.rs` lines 100 and 103 drop a channel send, and lines 115 and 117 drop
    `killpg` and `join` on timeout.
  - `folder_dialog.rs` line 37 turns a chosen folder that is not a path into a cancel.
  - `test_bridge.rs` line 45 discards `answer`'s error with `let _ =`.
  - `window_title.rs` line 24 and `logger.rs` line 46 each drop one, with a comment.

  The Rust packet says "An error is never discarded… Where continuing really is correct, the error is
  logged at `warn` and the line says why continuing is correct"
  (`languages/rust/errors_logging.md` line 73).

  *Why the records already allow it.* QC-6 lets an adapter import `ka-desk-core`'s ports, and `Log`
  is a port (`ports/native.rs` line 43). So the composition root can hand an adapter the one log,
  and QC-7 already keeps that wiring in `src/main.rs`. The `Log` port takes a domain `Failure`, and a
  change may extend that type. No port is added, and ADR-0008's list of ports does not change, which
  agrees with item 3.4's answer. What was missing is the obligation, not the interface: QC-36 lists
  only failures the core meets.

  *The one exception.* A log sink that cannot write its own line has nowhere left to report it.
  `logger.rs` says so in a comment, and QC-36 names that as the only allowed drop. A sink failing
  cannot be logged through itself.

  *Against the settled record.* QC-36's safe-field rule applies to the new lines unchanged. No secret,
  question body or answer body reaches either sink, which matters for `login_environment`, whose output
  carries the shell's text. D-10's system log and QC-29's "no log file" stand. The test build's
  bridge has the same shared log (`main.rs`'s `shared_ports`), so it is held to the same rule.

  *Failure paths.* Concurrent: the `Log` port is `Send + Sync`, and threads in `login_environment` and
  the bridge may write at once, which the port already allows. Refused: a drop on a refusal the
  adapter already reports to the core, such as the settings cleanup that returns the first error, logs
  the second failure, not the first twice. Absent: covered by the sink exception. Not covered: a drop
  that no test can inject. For that case QC-36 adds a review gate at `development-implementation`
  beside its layer-2 tests.

  *What would have tipped it.* If the `Log` port could not carry a line from outside the domain
  without breaking QC-5, the answer would have needed a new port and a later record. It can.

  No field of the project's card is owed anything by any answer this run wrote.

## Left for the owner

### 3.5 — The NFDR names no window for an advisory exception, so the security step's 7-day default decides it, and it had lapsed by the time the first exception was written

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** left for the owner
- **Why:** The item asks whether the NFDR should name its own window for an advisory exception. You
  ruled on exactly that, in your own words: "The NFDR names no deadline of its own"
  (`trail/architecture/cycle-1.md` § 2.10, recorded as `architecture_decisions.md` D-8 and QC-23).
  Changing it trades how often someone re-checks an excepted advisory against how long one goes
  unchecked, and the weekly upkeep falls on you. So only you can reopen it.
- **The answer I would have given:** Keep it as you ruled: no change to QC-23. Here is what I found.
  - The "had lapsed by the time it was written" part happens once and will not recur. The security
    step's tool measures the window from the advisory's publication date, or from its last renewal
    if it has one (`<CORE>/tools/security_bookkeeping.py` line 431). Its default for an unscored
    advisory, as RUSTSEC-2026-0543 is, is 7 days (line 45). The advisory was published on 2026-09-14,
    long before the exception was written. Since its renewal on 2026-12-09, it runs 7 days at a time,
    next lapsing 2026-12-16, as `checks/deps/advisory_exceptions.toml` records.
  - The weekly cost is one check that chrono is still reached by no ka-desk crate. That check has value:
    a dependency change could turn on `serde_with`'s chrono feature, and the 7-day rhythm would catch
    that within a week.
  - The security step will go on flagging "default window used — raise it into the NFDR" and marking
    the run `reported`. NFDR RN-10 already records that you accepted that.

  If you want less upkeep, the form I would suggest is a window for one case only: an advisory with no
  fixed release that ka-desk does not reach, for example 90 days, with QC-23 still requiring a fix for
  anything ka-desk reaches. That would also end the flag. Tell me and it becomes a change to QC-23 and
  D-8 on the next run.

## Skipped

None this run. No filled answer slot was skipped.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
