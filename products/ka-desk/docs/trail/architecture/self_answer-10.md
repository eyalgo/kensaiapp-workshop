# Self-answer report — adr/ and nfdr.md

## Header

- **Companion:** products/ka-desk/docs/architecture_open_issues.md
- **Document:** products/ka-desk/docs/adr/ and products/ka-desk/docs/nfdr.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-10
- **Sources re-read:** None. Both answers rest on the NFDR, the SDD, the FDR, the SRS, the
  `product-architecture` skill and prompt, and the product's code and architecture test, all read at
  their own files this run. No source outside this repository is leaned on.

## Items worked

### 3.1 — The adapter list, the `std::fs` exceptions and the entry points leave out macOS's reduced-motion setting

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** Fold it into `nfdr.md` as a correction. QC-12, its § 10 row, QC-20 and QC-25 each state
  a set the code no longer matches, and each is corrected to the set the code and its own
  architecture test already hold.

  *Whose it is.* The change lands in `nfdr.md`, the document this companion belongs to. It corrects
  structural facts this document owns. It commits nothing to a person and no ground is out of sight,
  so it is not the owner's. It is a correction, not a widening: QC-12 calls its list "the current set
  of `ka-desk-app`'s adapters", and QC-25 ends "has no other entry point", and both are now false.
  The item also cites its occurrences. The item carries no draft, so the verdict is *answered*.

  *What I checked, against the item's citations.* All re-read this run:
  - `crates/ka-desk-app/src/adapters/reduced_motion.rs` holds `WorkspaceReducedMotion`, which calls
    `NSWorkspace`'s `accessibilityDisplayShouldReduceMotion`. It declares `mod scripted` behind
    `#[cfg(feature = "test-bridge")]`.
  - `reduced_motion/scripted.rs` reads a file with `std::fs::read_to_string`. An absent file reads as
    off. A file it cannot read also reads as off, with a `warn` line through the `Log` port, which
    QC-36 already requires.
  - `src/main.rs` wires `WorkspaceReducedMotion` into the release build and
    `ScriptedReducedMotion` into the test build, from `KA_DESK_TEST_REDUCED_MOTION`. The test build
    now reads four `KA_DESK_TEST_*` variables: login shell, folder choice, help record and reduced
    motion.
  - `crates/ka-desk-app/tests/architecture.rs` already holds
    `fs_is_confined_and_the_three_test_build_exceptions_sit_behind_the_feature`, which names all
    three scripted files, and `the_reduced_motion_call_is_named_only_in_reduced_motion`. The NFDR
    lags its own checks.
  - The port is `MotionSetting` in `ka-desk-core/src/ports/native.rs`. SDD § 3's
    `native-services` row already lists "reduced motion", so the new owner has an upstream source
    and the trace is not invented.

  *What the fold changes.*
  - QC-12 adds `reduced_motion` as the owner of reading macOS's reduced-motion setting, and its
    *verified by* adds that call to what the layer-6 test asserts.
  - QC-12's test-build `std::fs` exceptions become three, and its § 10 row says three.
  - QC-20 names the same three test-build files.
  - QC-25 adds macOS's reduced-motion setting, read by the `reduced_motion` adapter, and the test
    build's fourth variable.

  No ADR moves. RN-27 already settled that ADR-0008's port list is historical and that QC-12 is
  where the current set is read.

  *The threats file is not this fold's.* The item says `product-architecture` revises
  `threats.md`, because that run wrote it (NFDR RN-32). That supporting text is wrong.
  `product-architecture` writes the threats file once, and a run that finds it "leaves it byte for
  byte as it found it" (`product-architecture` SKILL.md, the `threats.md` row of its outputs table,
  and its prompt § *The threats file — written once, beside the constraint set*). The fold will not
  correct it. Line 16's "the three `KA_DESK_TEST_*` variables" is now false: there are four. No
  companion template names `threats.md`, so this run had nowhere to open an item for it and wrote
  nothing there. It needs a change that edits `docs/threats.md`, routed like any other change. On
  membership: I would not add the release reader as a trust boundary. It reads one yes-or-no value
  from macOS itself and carries no text, path or command that ka-desk must distrust. Whoever keeps
  the threats file makes that call (shukuba-refine's prompt, § *The threats file's trust
  boundaries and threat classes*). What I am sure of is that the count is wrong.

  *Check 4.* **Absent:** the scripted file missing reads as off, and that is the ordinary state, so
  nothing is logged. **Refused:** a scripted file ka-desk cannot read also reads as off, with QC-36's
  `warn` line. The release call cannot fail, so it has no failure path. **Stale:** the setting is
  asked again on each follow, so a change while ka-desk runs takes effect (FDR R-126). **Concurrent:**
  the release call runs on the follow thread inside its own autorelease pool. Nothing here changes
  an obligation, so none of these moves the answer.

  *Check 3, and decided together with 3.2.* QC-13 still says `web/src/motion/` "owns" the
  reduced-motion setting. I read it against the code and it still holds: the page no longer queries
  `prefers-reduced-motion`, but the motion module still holds the setting's state, which the view
  hands it from the core (`web/src/view/renderer.ts` line 128, `web/src/motion/state.ts`). So QC-13
  takes no change. Item 3.2 names the same adapter's release reader, and the two answers agree on
  its name and place.

### 3.2 — § 9 does not name the release reader of macOS's reduced-motion setting among what no automated layer reaches

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** § 9's paragraph on what no automated layer reaches names the release reduced-motion
  reader, says why it is acceptable there, and states the owner's release check that reaches it.

  *Whose it is.* The change lands in `nfdr.md` § 9. It is a statement about this product's test
  realization, owned here and not the owner's. The item cites its occurrence, so the "not until it
  occurs" rule does not bite.

  *Why the reader is unreached.* Every automated layer runs the test build, and the test build wires
  `ScriptedReducedMotion` in its place (`src/main.rs`). § 9 forbids a test to read the machine it
  runs on, so no test may ask the real `NSWorkspace`. Those two facts together mean no layer can
  reach it, and nothing should be added to reach it.

  *Why that is acceptable.* The reader is one call, with no branch and no failure to handle, and the
  layer-6 test confines the call to the adapter. The paragraph argues the same way for the bridge's
  Tauri adapter, and this is a thinner case than that one.

  *What reaches it.* The owner's release check. § 9 already lists "motion" among what the owner
  checks, but that word can be read as the pause control alone, which needs no native reader. The
  fold says it in so many words. With ka-desk running and pause off, turn macOS's reduced-motion
  setting on and see all motion stop with each state's word kept. Turn it off and see motion resume.
  That is FDR R-60 and R-126, and SRS AC-12, which is verified "by a test and by the owner". SDD § 6
  S-1's bar already has the owner stop the motion on a real Mac.

  *What I was close to, and left alone.* The test build swaps other native services the same way:
  the folder chooser, the clipboard, the help browser and the window title (`src/main.rs`). The
  paragraph does not list their release adapters either. I did not widen this answer to them, and
  raised no item for them. The owner's release check already names the clipboard and the help
  handoff, the window's controls cover the chooser, and nothing the paragraph states about them is
  false. A cycle on that would be for neatness, which the prompt's bar does not allow. If one of
  them ever gains logic the release check cannot see, that change is where it is raised.

  *Check 4.* **Stale:** the release check reads the setting live, which R-126 requires, so a check
  made only at start would not pass it. **Empty:** a Mac with the setting never touched is the off
  case, and pause alone already covers it.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
