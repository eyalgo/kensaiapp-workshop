# Finding — the structure map describes the writing-bar companion wrongly

The structure map's entry for the writing-bar templates says two things the template and the
authoring prompt contradict. This finding names both, so whoever updates the shared rules can fix the
entry.

**Where:** `core/doctrine/setup/kensaiapp_structure.md` § *Templates layer*, the paragraph headed "The
instance's **writing bar**". The same text is in this instance's `core/` and in the pinned copy the
run read through `<CORE>`. Checked 2026-11-16.

**Found by:** the Content Manager, during the first run of the `kensaiapp-writing-bar` skill here.

## What is wrong

1. **The entry says the companion's first section carries the whole bar for the owner to confirm.**
   The companion template, `core/templates/writing-bar-templates/writing_bar_open_issues_template.md`
   at version 4.4.0, has § 1 *Open issues* and § 2 *Choices to confirm*, numbered like every sibling
   companion. The authoring prompt, `kensaiapp-writing-bar/prompts/rich.md` at version 4.2.5, says in
   § *What goes to the owner instead of being settled* that the bar is not itself a question. The
   skill's own § *Step 2* says the bar is never an item in the companion.
2. **The entry says "Two shapes, and a run lands both".** The skill writes the companion only where
   something is unresolved, and a first run with nothing unresolved writes none (`SKILL.md`
   § *Step 2*). So a run lands the bar every time and the companion only some of the time.

A run that took the entry at its word would put the whole bar into the companion, and the owner would
be asked to confirm what the bar already states.

## Not repaired here

This instance's `core/` is a copy of the public KensaiApp release, and a local edit to it would be
overwritten by the next release. The fix belongs in the public KensaiApp's `core/`. This run filed the
finding and changed nothing under `core/`.
