# Finding — a small change that has to edit the behaviour scenarios can never close

Found by an owner's session on 2026-12-25, when ka-desk's walk
`2026-12-25_stand-the-left-column-straight` halted at its close.

## What happened

The design language had just ruled that ka-desk's left panel column stands straight. The Behave
scenarios on `main` still said it turns, so they had to change with it.

1. `tobiishi-open` labelled the change `**Lane:** small`. Items 5 to 8 of its request name the edits
   under `products/ka-desk/.behave/`: a feature renamed and its steps replaced, another feature's
   title and description, a step file's docstring, and a step removed.
2. The walk passed QA's step, as the small lane does: `red-behaviour passed — Lane: small`.
3. The developer did what the request said, in commit `6a8fa49c`.
4. The changelog, code-integrity, code-quality and security steps all finished.
5. The close stopped the walk before any test ran:

> close-refused — the scenario folder is QA's to change, and the developer changed it in 6a8fa49

The walk took about an hour and a half from its start, and the built change could not be merged.

## The defect — two rules that cannot both be met

- `core/doctrine/flow/development_flow.md` § *The small lane* passes `red-behaviour` on a small
  change, and has the developer write the cases and the test the request gives.
- The same file's account of the close, and `close_refusal` in `core/tools/chain_development.py`,
  refuse any `Role: Developer` commit that touches the product's scenario folder. The check reads no
  lane.

So on a card reading `**Behave:** behave`, a small change whose result contradicts a committed
scenario has no way through. If the developer leaves the scenario, the close's run of every scenario
goes red. If the developer changes it, the close refuses. QA, the one seat that may change it, is
never launched.

Nothing before the close notices. None of the six clauses that decide the small lane mentions
scenarios, and `tobiishi-open`'s `SKILL.md` holds neither the word "scenario" nor "Behave".

Relabelling does not rescue a change already built: the relabel keeps the small run's commits on the
branch, and the close reads every commit of the branch. A small change that Stage 7 relabels full
after its developer touched a scenario would, by the same reading, still be refused. That case was
read from the rules and not run.

## What would close it

- **At the open, the root.** A change that must add, change or remove a scenario is not small: say it
  in the small lane's clauses, and have `tobiishi-open` check the product's scenarios for ones that
  pin what the change alters. The medium lane already runs QA's step from the request.
- **Before the developer runs.** The walk could refuse a small request that names a path under the
  scenario folder, which costs seconds, where the close's refusal comes after the whole build.
- **Not** a softer close. The check did its job: it kept the developer from rewriting the scenarios
  that judge the developer's own work.

## Recovery taken here

At the owner's word, the PM was asked on 2026-12-25 to drop the halted change and open the work again
on a lane that runs QA's step. The commit was not relabelled as QA's to get past the check.
