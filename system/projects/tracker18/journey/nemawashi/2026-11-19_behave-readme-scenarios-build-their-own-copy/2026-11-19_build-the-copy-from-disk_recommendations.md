# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-19_build-the-copy-from-disk`

*From the review of unit `2026-11-19_build-the-copy-from-disk`, 2026-11-19. The report beside this file
carries what the run did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Settle how a change whose subject is a product's Behave harness gets landed

- **Kind:** a route across projects
- **Why:** The chain's close stops any walk where a developer commit changed the product's `.behave`
  folder, and QA's step writes only the red scenarios, never on a small change. So a change to the
  harness itself (here `readme_copy.py`, the helper that builds the README scenarios' copy) can be
  built and verified but never sealed by any seat the chain launches. That holds for every project
  whose card reads `**Behave:** behave`, not tracker18 alone. Until it is settled, such work reaches
  `main` only by the owner's hand.
- **Source:** the walk's `ended_reason` in `system/logs/chain-walk-tracker18-state.json` ("close-refused
  — the scenario folder is QA's to change, and the developer changed it in 5acc529 …"); `<CORE>/doctrine/flow/development_flow.md`
  line 67 (the close) and line 51 (Stage 1a never runs on a small change);
  `skills/qa/.claude/skills/red-behaviour/SKILL.md` line 37; the unit
  `tracker18 · tobiishi · 2026-11-19_build-the-copy-from-disk`, green suite and clean security review
  on its branch (0cfa7074, 5845612e).
- **Why no companion carries it:** it is a rule of the shared pipeline, binding every project with
  Behave scenarios, not something a tracker18 document should state.
