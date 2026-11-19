# Finding — a change to a product's Behave harness has no seat that can land it, 2026-11-19

*Found while checking why tracker18's walk halted at the close on a change that had passed every
earlier step. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/flow/development_flow.md`, the close: "A commit carrying `Role: Developer` that
  changed anything under the product's `.behave` stops the walk `close-refused`".
- The same file, Stage 1a: "QA's step never applies to a small change", and where it applies, QA
  writes the change's red scenarios.
- `core/tools/chain_development.py`, `close_verdict`, which carries out the close's rule.
- `core/doctrine/flow/step_outcome_contract.md` § *The halts*, the `close-refused` row.

## What is wrong

1. **The pipeline routes all harness work to the one seat the close refuses.** The scenario folder
   holds scenarios, and it also holds the support code they run on. tracker18's station was a
   change to that support code: the helper that gives the README scenarios their copy of the
   repository. The station handed it to the developer, the only seat that builds code. The close
   then refused the change because the developer had committed under `.behave`.
2. **QA has no way in.** On a small change QA's step doesn't run at all. Where it does run, it
   writes the change's red scenarios, not a fix to the harness that turns them green. So neither
   seat can land the change, whoever does the work.
3. **The cost showed only at the end.** The walk ran the station, the intake, the implementation,
   the changelog, the code-integrity review and the security review before the close refused the
   result. That is about three hours of walking. The PM's re-read called it "one only the owner can
   land", and it reached `main` through a seal launched by hand on the owner's word.

## Why it matters

Every project whose card reads `**Behave:** behave` hits this the first time its harness needs a
change, and a harness always needs one eventually. The rule exists to stop the developer from
weakening a scenario so that it passes. It also stops the developer from mending the harness the
scenarios run on.

## Not repaired here

The machinery owner's call. Some possible repairs:
- split the folder in two, so the close guards the `.feature` files and their steps but not the
  support code beside them;
- give QA a lane for harness changes;
- have the station cut name the seat when its bars point only at the scenario folder, so the walk
  halts before it builds, not after.

The PM's recommendation to the Principal PM in tracker18's seed folder carries the same question
(`2026-11-19_build-the-copy-from-disk_recommendations.md`, item 1).
