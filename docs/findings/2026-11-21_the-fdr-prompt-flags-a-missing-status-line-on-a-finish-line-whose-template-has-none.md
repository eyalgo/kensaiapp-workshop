# Finding — the FDR prompt flags a missing status line on a finish line, whose template has none, 2026-11-21

*Found while the owner answered ka-desk's FDR open questions, item 1.1. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- `skills/principal-pm/.claude/skills/product-fdr/prompts/rich.md` § *Inputs you work from*, the
  paragraph that opens "Read each input's status line".
- `core/templates/project-templates/finish_line_template.md`, which carries no `Status:` line.

## What is wrong

1. **The prompt reads a status line on every input, and the finish line has none by design.** The
   paragraph says to judge each status value against that document's own template. The finish-line
   template has no status line, so there is nothing to judge. The paragraph does not say what a run
   does then.
2. **The run read the absence as a warning.** ka-desk's first FDR run raised an open question
   because "the finish line has no `Status:` line, so the run cannot read from it whether it is
   settled". No finish line stamped from the template carries one: ka-desk's, tracker17's and
   tracker18's have none. Only swe-benchmark-poc's has one, and it was written by hand.
3. **The owner had to answer a question that wasn't real.** The owner ruled on 2026-11-21: treat the
   finish line as settled, because its absence says nothing.

## Why it matters

Every FDR run on a product with a finish line will raise the same question, and every owner will
answer it the same way. A question the owner always answers the same way is a rule the prompt
should hold.

## Not repaired here

The machinery owner's call. Some ways to repair it:

- say in the prompt that an input whose template has no status line is read as settled, unless a
  companion open-issues file sits beside it;
- or give the finish-line template a `Status:` line, so the prompt's rule has a value to read.
