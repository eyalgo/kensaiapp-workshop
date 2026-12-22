# Self-answer report — CONTENT.md

## Header

- **Companion:** `products/ka-desk/docs/CONTENT_open_issues.md`
- **Document:** `products/ka-desk/docs/CONTENT.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-14
- **Sources re-read:** None. No answer rests on a source outside this repository.

This report records stand-in decisions on the wording standard's open items. Read each reason alongside its answer before the producing skill, `product-content`, folds it into the standard.

## Items worked

### 3.1 — The verbal language has no pattern for an item being new, updated or no longer given

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Answered with a standing pattern for item updates, because the item cites three existing marks and a header mark (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs:275-279`, checked 2026-12-14). This is an occurring form, rather than a speculative extension of the document. The edit belongs in the wording standard: `products/ka-desk/docs/CONTENT.md:13-14` assigns it wording, while the experience document owns the states. No product promise or reserved owner preference has to move.
  The existing five patterns address failure, absence, reading, partial information and recovery (`products/ka-desk/docs/CONTENT.md:134-199`). Because none names an individual item's update, a separate pattern makes the lasting words required by `products/ka-desk/docs/UXD.md:442` applicable without redefining those states.
  Keep "change" for a unit of work, because that is its established meaning (`products/ka-desk/docs/CONTENT.md:99`; `products/ka-desk/docs/PRD.md:43-46`). "New" and "Updated" describe what the view observed; neither establishes when something was created or completed.
  For disappearance, name only the withdrawal of previously given information, because the current line establishes no deletion or reason (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs:279`). Empty and unavailable information stay distinct under `products/ka-desk/docs/CONTENT.md:156-158,178-188`.
  First use is a baseline, and a lost connection does not advance the marks (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:146-159,190-206`, checked 2026-12-14). Unchanged lines retain their mark, including when another line moves their position (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks/compare.rs:12-49`, checked 2026-12-14). Therefore repeated readings, concurrent item arrivals and recovery need no invented event claim or extra action. Existing movement, focus and announcement rules remain the experience document's (`products/ka-desk/docs/UXD.md:442-445,473`).

### 3.2 — A mark's age needs a stated meaning distinct from the time of an event on disk

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Answered by defining the age as time since ka-desk first showed the marked difference. The cited occurrence uses the drawing's moment for the stamp and subtracts that stamp to form the displayed age (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:156-166,205-215`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/place.rs:66-68`, checked 2026-12-14). That measurement cannot establish when the underlying disk event happened, so the wording must name the smaller observation. This is the wording standard's question, with no calculation or new experience state to decide (`products/ka-desk/docs/CONTENT.md:13-14`).
  The existing grammar separates relative age, last-read time and run-start time, but does not define the origin of an item mark's age (`products/ka-desk/docs/CONTENT.md:80-84`). Qualifying it as when the update was first shown fills that gap. The example is illustrative, because the standard distinguishes its examples from final screen copy (`products/ka-desk/docs/CONTENT.md:14`). This also preserves item 3.1's distinction between an observed update and the unit of work called a change.
  On recovery, the first display can follow an unseen disk event, so "happened just now" would overstate what was observed. On repeated readings, the existing stamp stays with unchanged words (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks/compare.rs:43-49`, checked 2026-12-14). A later difference receives its own stamp, including a changed header (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks/compare.rs:46-49`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:241-252`, checked 2026-12-14). Therefore simultaneous updates need no invented ordering of disk events, and rereading does not justify a fresh age.
  First use supplies no prior comparison (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:190-203`). Missing time must not become "just now", and old readings must retain their separate qualification (`products/ka-desk/docs/CONTENT.md:81-83,183-188`). If a reading or action is refused, describe that observed outcome under the existing error rule; a mark's clock cannot prove an action succeeded (`products/ka-desk/docs/CONTENT.md:141-143,201-210`). The mark's lifetime stays the experience document's (`products/ka-desk/docs/UXD.md:442`).

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slots or items addressed to another actor were skipped.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/CONTENT.md** — `<CORE>/launchers/skill/launcher.sh product-content ka-desk`
