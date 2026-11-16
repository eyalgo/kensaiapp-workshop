# Finding — the structure map describes the writing-bar companion wrongly, 2026-11-16

*Found by this instance's first `kensaiapp-writing-bar` run. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

`core/doctrine/setup/kensaiapp_structure.md` § *Templates layer*, the paragraph headed "The
instance's **writing bar**" (`:1848-1855` at `6b5e395`).

## What is wrong

1. **The entry says the companion's first section "carries the whole bar for the owner to confirm in
   one place".** The companion template,
   `core/templates/writing-bar-templates/writing_bar_open_issues_template.md` at version 4.4.0, has
   § 1 *Open issues* and § 2 *Choices to confirm*, numbered like every sibling companion. The
   authoring prompt, `skills/content-manager/.claude/skills/kensaiapp-writing-bar/prompts/rich.md` at
   version 4.2.5, says "The bar you wrote is not itself a question" (`:250`). The skill says the bar
   "is never an item in it" (`SKILL.md:188-190`).
2. **The entry says "Two shapes, and a run lands both".** The skill writes the companion "only where
   something is unresolved", and a first round with nothing unresolved writes none
   (`SKILL.md:188-190`). A run lands the bar every time and the companion only some of the time.

## Why it matters

A run that took the entry at its word would put the whole bar into the companion, and the owner would
be asked to confirm what the bar already states. The entry is also the one place that justifies the
companion having its own template, and the reason it gives is no longer true.

## Not repaired here

The repair is the entry's two sentences: what the companion carries, and when a run lands it. Whether
the companion still needs its own template once that reason goes is the structure map's call.
