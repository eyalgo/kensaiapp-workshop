# Finding — the definition chain settles documents and leaves the setup seed's stations unwalked, 2026-11-17

*Found while setting up tracker18, and pointed out by the owner from the instance panel. A finding is
never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/chain.py`, the engine both definition launchers hand their walk to, at `259c9d1`.
- `core/launchers/prd-and-finish-line/launcher.sh` (version 1.6.0) and
  `core/launchers/product-docs/launcher.sh` (version 2.9.0).
- The seed `project-stamp` plants: tracker18 · nemawashi · `2026-11-17_define-the-product`.

## What is wrong

1. **The chain settled two documents, and the seed that routes them did not move.** The PRD
   settled at 08:03 (`494ec1b`) and the finish line was declared at 08:05 (`259c9d1`). After both,
   the seed still reads `- [ ] 1. **product-prd**` and `- [ ] 2. **project-finish-line**`. No
   station was ever opened, and tracker18's shukuba root and `shukuba/trail/` are both empty.
2. **The panel shows a journey that is not happening.** The owner's panel screenshot, taken while
   the PRD was being written, shows the seed with "next station — not opened yet", every station
   empty, and under it a separate line: "PRD · prd-and-finish-line · running". The work and the
   route are drawn as two unrelated things, and once both documents settled the route still showed
   none of it.
3. **`product-docs` does the same, by the same cause.** Neither launcher, and nothing in
   `core/tools/chain.py`, names a seed, a station or a tick: a search for `shukuba`, `nemawashi`,
   `seed` and `[x]` across the three files finds nothing but two unrelated uses of "retired" in the
   engine. Every station from SRS to SDD will settle its document and stay `[ ]`.
4. **The doctrine leaves the gap open.** `core/doctrine/setup/setting_up_a_project.md` § *Then the
   journey — walk the setup seed's stations* (`:173`) says walking a station "is a separate act".
   `project-setup` starts the chain and makes no journey move. Nothing joins the two, so the
   station work is done and the station is never walked. tracker17 shows what that costs: its
   eight setup stations all sit in `shukuba/trail/` dated 2026-10-07, closed by hand after the
   documents had already settled.

## A smaller note on the same panel

The seed writes the EXPERIENCE sub-items as `4↳.`, and the panel shows them as `44.`. Either the
glyph renders as a second `4` in the panel's font, or the panel prints the number twice. It was
not checked which.

## Why it matters

The seed is the route the PM, the Scrum Master and the panel all read. A route that stays at
station 1 while the chain has walked past it tells every reader the project has not started. It
also leaves the seed's retire waiting on ticks nobody will make, so the next seed is never picked.

## Not repaired here

Who ticks a definition station when the chain settles its document is the open question: the
chain itself after each settle, a journey move the launcher triggers through the Scrum Master's
`shukuba-retire`, or a step `project-setup` owns. That is a call for whoever owns the journey's
moves (`core/docs/michi_agari.md` § *Who owns each step*).
