# Self-answer report — CONTENT.md

## Header

- **Companion:** `products/ka-desk/docs/CONTENT_open_issues.md`
- **Document:** `products/ka-desk/docs/CONTENT.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** Two sources in the shared core, which sits outside this repository, were re-read on 2026-12-25. Item 3.1 rests on both.
  - `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, the description at the top of the file. It says `read_change_step` returns "the steps the project's change walk is waiting on", and gives no steps already finished. That matches the item's claim.
  - `<CORE>/doctrine/flow/step_outcome_contract.md` § The halts. A step that ends with `status: "halt"` makes the walk halt at that step and "launch nothing after it". So a walk that runs a later step has not halted at an earlier one.

This report records one stand-in decision on the wording standard's one open item. Read the reason alongside the answer before the producing skill, `product-content`, folds it into the standard.

## Items worked

### 3.1 — A step ka-desk saw running, once the walk has moved on, has no word this language allows

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Answered: the standard states when a kept step may be called `done`, and the rule is narrow. The item sat in no draft, so it was answered from scratch.
  *Seat.* The change lands in `products/ka-desk/docs/CONTENT.md`, the document being answered, and the question is what a step may be called. That is wording, which this document owns (`products/ka-desk/docs/CONTENT.md:13-14`). Whether a finished step has a word at all is already settled: `products/ka-desk/docs/UXD.md` UX-F2 step 3 gives each step a state word, "done" among them. The answer commits no outside party and no risk. I could name no ground I cannot see. The owner's trial remark of 2026-12-25 that settled things are not asked again points the same way.
  *The item does not widen the document without an occurrence.* It cites one. `running_stones` in `products/ka-desk/crates/ka-desk-core/src/domain/scene.rs:29-36` draws only the steps of the answer held now, so a finished step's stone goes when the walk moves on. The owner saw that in the trial. The station's own note records that the finished step's word waits on this item (`system/projects/ka-desk/journey/shukuba/2026-12-08_look-and-read.md`, refine note of 2026-12-25). The item is also a clash between two settled documents, `UXD.md` UX-F2 and `CONTENT.md` lines 116, 119 and 213. That is a ground for a change on its own.
  *Is the draft's reading sound? The item carries no draft, so check 2 read the question.* The question holds a second one: what the word is when the answer gives less. Both halves have the same seat, so they are answered together in the one slot.
  *The claim the word makes.* `done` is kept only for what ka-desk can know. It saw the step running, and a later answer for the same change gives a step not given beside it and no entry for the first. A halt launches nothing after it, so the walk went on past the step. The word claims that and no outcome. That is why it never says passed, approved, succeeded or merged. `completed` stays rejected for a bare withdrawal, and § Item updates keeps its ban, narrowed to a withdrawal alone.
  *Age.* A `done` word that carries an age follows `CONTENT.md` line 82: the age counts from when ka-desk first showed it. It does not count from when the step ended. This keeps the answer consistent with the stand-in answers of `products/ka-desk/docs/trail/content/self_answer-2.md`, decided earlier.
  *Failure paths, checked one by one.*
  - Empty: a step ka-desk was never given, from before the project was opened or still to come, gets no word. The product cannot name a step it was not given.
  - Absent: an old reading kept after the server is lost never turns a step done. A lost connection does not advance a mark (`products/ka-desk/docs/CONTENT.md` § Item updates).
  - Stale and halted: if the walk halted or ended and no step takes its place, the later answer gives less. The step is not called done, and the existing `no longer given` wording applies.
  - Concurrent: if one of several runs of a step leaves while another is still given, the step stays running. If a step is given again, it is called running.
  - Refused: a refused move does not bear on a step's word.
  - Uncovered, and named: the last step of a change is never called done by this rule, because no later step follows it. The change's merge reaches the trail through another reading, so the smaller true thing is kept.
  *Near misses.* I weighed "left for the owner", because a word that says a step finished is a claim the product makes to the owner. It stayed an answer because the claim is limited to what the chain's own halt rule guarantees. What would have tipped it: if the standard had to say that a step passed, that would be product meaning, and it would go to the owner. I also weighed "not until it occurs". The occurrence above removed it.
  *What this answer does not decide.* Whether a stone stays blue after a halt, and how a step's stone looks, are the experience's and the design language's. The answer sets only the words.

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot and no item addressed to another actor was met.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/CONTENT.md** — `<CORE>/launchers/skill/launcher.sh product-content ka-desk`
