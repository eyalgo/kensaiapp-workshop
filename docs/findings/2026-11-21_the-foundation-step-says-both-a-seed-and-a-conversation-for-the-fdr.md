# Finding — the foundation step says both "a seed of its own" and "in conversation" for the FDR, 2026-11-21

*Found while the Principal PM read what the first step for ka-desk's FDR is. ka-desk's card reads
`Definition: prd-and-finish-line`. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/setup/setting_up_a_project.md` § *The foundation step — the FDR, the ADR and the
  NFDR*.
- `skills/principal-pm/.claude/skills/product-fdr/SKILL.md`, the FDR's producer.

## What is wrong

1. **The section gives two ways to start the FDR, and doesn't say which one applies.** Its
   paragraph on placement says the three records are "a seed of its own, one per product, when the
   sequence above has settled", and that "the Principal PM seeds it". Its paragraph *Why it waits
   for the SDD* then says that where the card's `Definition:` is not `full`, "the three records are
   written after project setup, in conversation". That paragraph doesn't say whether this replaces
   the seed for such a product or adds to it.
2. **"In conversation" doesn't fit the skill it names.** `product-fdr` says it is non-interactive. It
   drafts the whole FDR and leaves what it can't settle in an open-questions file for the owner to
   answer later. A reader can't tell whether "in conversation" means an interactive Principal PM
   session that runs the skill, or a way of writing the FDR that the skill doesn't support.
3. **What we did doesn't match either reading for sure.** tracker18 (`Definition: full`) had no FDR
   seed. Its setup seed was ticked by hand and retired (commit `31c120bd`), and the FDR was then
   run directly (commit `d1521f77`). A `full` product falls under the "seed of its own" sentence
   with no exception, so either that run diverged from the rule without recording it, or the rule
   isn't the practice.
4. **The setup seed's ticks have no owning move.** The definition launchers write the PRD, the
   finish line and the rest without opening stations, so `shukuba-retire` never runs and never
   ticks the setup seed. On tracker18, and now on ka-desk, the ticks were made by hand at the
   owner's direction before `nemawashi-retire` could run. The foundation section depends on the
   setup seed being retired ("when the sequence above has settled"), but no skill does that step.

## Why it matters

The Principal PM can't tell from the doctrine whether its first move for an FDR is to cut a seed
or to run `product-fdr`. Each product that reaches the foundation step makes this call again, and
the doctrine says nothing about it. A cut seed and a direct run leave different journey records,
so the instances' histories won't match.

## Not repaired here

The machinery owner's call. Some ways to repair it:

- say once, for each `Definition:`, whether the foundation records get a seed, and make the
  "in conversation" sentence agree with it, or remove it;
- if the direct run is the practice, say that the setup seed's retire is the gate and no
  foundation seed is cut;
- give the setup seed's ticks an owner, for example have the definition launchers tick the item
  they finish, or have `nemawashi-retire` accept a setup seed whose documents are settled.

For ka-desk, the owner ruled on 2026-11-21 to run `product-fdr` directly, as on tracker18, after
the Scrum Master ticks and retires the setup seed. The owner also said the FDR's design comes from
the source material the card names.
