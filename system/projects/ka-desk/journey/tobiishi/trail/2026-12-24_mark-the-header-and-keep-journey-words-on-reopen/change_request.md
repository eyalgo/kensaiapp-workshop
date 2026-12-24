# Change request — 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain
(`core/launchers/change/launcher.sh <project>` → `core/tools/chain_development.py`) carries
through the pipeline. Lives at `system/projects/<name>/journey/tobiishi/<key>/change_request.md` (`<key>` =
`<YYYY-MM-DD>_<slug>`). The PM writes this when opening the Tobiishi, through `tobiishi-open`; `development-specs`
reads it as the pipeline's first input — it does **not** coin the key or scan a queue. **No `Project:`
field** — the project is implied by which project's `journey/tobiishi/` this sits in.*

---

**Request:** Close the two parts of UXD UX-I8 ("every change is a movement and a word") that the last unit handed on, so no change of state on the project view is a silent redraw and no word ends before its item changes again or the owner switches project.

1. **The header's state change when `read_walk_states` goes or comes back.** Today the header and window title switch between "Walk running" and "State cannot be shown yet" with no mark when the server stops giving `read_walk_states` or gives it again, because the header is marked only from one answer to the next (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs` lines 185–188, `record_header` at line 268). That switch must carry a word with its age beside the header, as the header's answer-to-answer change already does, and with motion on a movement; with pause or macOS reduced motion on, the word and no movement (FDR R-57, R-61). The word says the state cannot be shown or is shown again; it never claims the walk itself started or stopped, because the server did not say so.
2. **The journey reading's lines through the same project opened again.** Today "No longer given" and "shown again" for `read_journey` end when the owner opens the same project again, because every opening makes a new open project (`products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs` line 225) and only the two newer readings' changes are carried across (`reading_changes_at_opening`, same file, lines 236–248). The journey reading's change must be kept through an opening of the same project in the same instance, with its age unchanged, exactly as `read_change_step` and `read_walk_states` already are, and must end when another project opens.

What must not be weakened: the standing mark keys and their independent ages (the 2026-12-14 refine note on the station) stay as they are; nothing on the screen asks for a move or sends an answer, and the app writes no journey file; what the server does not give is never shown as empty or as a guess; the change appears within 2 seconds with no reload and no focus moved. The words are the content seat's, against `products/ka-desk/docs/CONTENT.md`.

Out of this change, and still the station's own: item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules, QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule tests, the owner's panel remarks and the real-Mac sign-off.

Station: `ka-desk · shukuba · 2026-12-08_look-and-read` (its 2026-12-24 refine note, and Reached when items 5–7). FDR fit: in-scope (R-57, R-61; UX-I8, which S-1 traces).

**Category:** feature
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's 2026-12-24 note asks for a mark the header does not give today and for words that outlive a reopening, which adds to what the project view shows (R-57, R-61, UX-I8); new behaviour is `changing`, so `feature`. Full lane: it touches the core's change ledger and the opening's carried state (timing of marks, clause 5), the header word is the content seat's to write (clause 1), and the view must draw the new mark (clause 4).
**Size:** not shown — no plan exists yet, so there are no tasks to set against a run's room. The largest piece that must land whole is the header's withdraw/return mark: the core's ledger record, its word in `words.rs`, its drawing in the web view, and the unit, Behave and e2e cases that read it. Estimated about 15–25 files, 2–4 new, mostly added lines, set beside the last sealed like change `2026-12-23_mark-step-and-reading-changes-live` (46 files, 15 new, +4064 −46), which it is not clearly bigger than, so it stays whole. The acceptance boundary is UX-I8 for the two remaining kinds of change, from the station's 2026-12-24 note; both parts are one capability (marking a reading's going and coming back), so they are not split. No case is red when it opens.

**Sealed:** 2026-12-24 — accepted; merged to `main` via `--no-ff`.
