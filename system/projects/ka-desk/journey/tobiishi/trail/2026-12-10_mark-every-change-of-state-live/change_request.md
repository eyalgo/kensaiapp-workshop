# Change request — 2026-12-10_mark-every-change-of-state-live

*The PM-minted intake for one **飛び石 Tobiishi**, opened by `tobiishi-open` toward the open station
`ka-desk · shukuba · 2026-12-08_look-and-read` (SDD § 6 S-1). The sixth unit on that station.*

---

**Request:** Make every change of state on ka-desk's project view show up live, with a word and, while motion is on, a movement, and prove it lands on screen within 2 seconds. Today the core gives a change line only when the journey reading is withdrawn or comes back (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 27–31). Any other change, such as a step appearing in *Running now*, a station opening, a station ticked on the seed, or the header and window title changing between "Walk running" and "State cannot be shown yet", is redrawn with no word and no movement. That breaks FDR R-57 (with motion on, a change of state is shown as a movement, never a silent redraw), R-61 (with motion stopped, the change is still marked, with its word beside it) and UXD UX-I8 (the changed thing carries a word saying it changed and when). S-1 traces all three. This change gives each change of state the three readings report a mark with its word and age in the part that changed, and the existing live-change rise from `web/src/motion/` while motion is on. Under pause or macOS reduced motion, the mark and its word stay with no movement. The words are the content seat's. That includes the fix the station's 2026-12-10 note leaves for it: "Open stations and picked seed shown again · {age}" (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 254) is drawn in the same part as "No station is open." and "No seed is picked.", so it reads as saying a seed is picked when none is. Its new wording must not claim a station or a seed the reading does not give.

It also adds the station's timing proof, which does not exist today. The committed scripted servers answer the three readings at tracker18's size and with 79 trail stations. Today `web/tests/e2e/support/scripted-journey-server.mjs` has no size setting. A committed timing test changes the scripted answer at each size and shows the changed answer on screen within 2 seconds, with no reload and focus left where it was (station item 6).

What must not be weakened: nothing on the screen asks for a move or sends an answer, and the app writes no journey file. No project list is worked out from folders, and no state is judged from a folder's files. What the server does not give is never shown as empty or as a guess, so no change line names a station, seed, step or waiting item the readings do not give, and a part that cannot be shown yet gets no change line saying it changed. A lost server still leaves every reading marked old, with no change line drawn while it is lost (`changed.rs` line 22). Motion still never carries journey state or decides completion, and the renderer still draws without animating (SDD § 3, RN-23). Focus never moves on a change. Every committed Behave scenario still passes through the test build at the close.

Sizing (`<CORE>/prompts/pm_right_size.md`): the unit of acceptance is S-1's live reading, as station item 6 and R-57, R-61 and UX-I8 state it. A change on disk appears within 2 seconds, with no reload and no focus moved, and it is marked as a change, moved while motion is on and worded either way. The change lines, the "shown again" wording and the timing proof are obligations of that one capability, so they stay together. The change lines without the wording fix would draw a new misleading line beside the old one, and the timing proof is how the 2-second clause is accepted. Out of this unit, as separate capabilities of the same station:
- focus starting on the leading line, narrow and 200% reflow, and offline fallback typefaces (item 8);
- QC-36's warn lines (item 10);
- moving the motion controller's assembly out of `web/src/motion/index.ts`, a layout rule of the TypeScript packet;
- tests for the two motion rules that stayed green with the rule removed (`web/src/motion/effects.ts` line 29, `web/src/motion/ambient.ts` lines 79–92). They belong to motion's stopping, not to marking a change;
- the owner's sign-off.

Also out:
- waiting items and their announcement, because nothing waits that ka-desk can show in this slice;
- `ka-desk-core`'s QC-47 architecture test and RN-31's three cycles, which wait on the card's `Setup command:` and `Dependencies command:` installing `cargo-modules`. They do not yet.

Red at open that this change turns green: none. The machine bar is green today, and the change-line, wording and timing tests it adds are new.

**Category:** feature
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's 2026-12-10 note (1) and FDR R-57, R-61 and UXD UX-I8 add behaviour ka-desk does not have today: a word and a movement for each change of state the readings report. The change also adds a committed timing test with sized scripted servers, and how the core detects a change between two readings is open to the spec and the design.

---

> One change = one `change_request.md`. The chain finds the single active `journey/tobiishi/<key>/` and carries it on the full lane: specs → spec-review → spec-fold → red-behaviour → design → plan (only when the design's `Needs a plan:` line reads `yes`) → content → implementation → changelog → code-integrity → security → close → audit → seal, sealed to `journey/tobiishi/trail/` on merge.

**Sealed:** 2026-12-14 — accepted; merged to `main` via `--no-ff`.
