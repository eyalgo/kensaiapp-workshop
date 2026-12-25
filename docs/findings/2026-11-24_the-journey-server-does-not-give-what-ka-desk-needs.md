# Finding — the journey server does not give what ka-desk needs, 2026-11-24

*Found by the Principal PM while authoring ka-desk's FDR (`products/ka-desk/docs/fdr.md`) and walking
its open questions with the owner. ka-desk is the app an owner runs KensaiApp from, and it reaches
KensaiApp only through KensaiApp's journey server (`products/ka-desk/docs/PRD.md` § Dependencies /
Integrations). A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/kensaiapp_journey/server.py`, its module description and its list of tools, read
  2026-11-24. It lists three reading tools (`read_journey`, `read_change_step`, `read_walk_states`),
  twelve move tools, five launcher start tools, `stop_launcher` and `preview_launcher`.
- `products/ka-desk/docs/PRD.md` § Gates & External Dependencies, which lists what the server did not
  give on 2026-11-21.

## What the server gives now that the PRD's gate says it does not

1. **Starting and stopping a walk.** `start_walk` starts the walk launcher, and `stop_launcher` runs a
   launcher's stop. Both landed on 2026-11-23 (`git log` of `core/tools/kensaiapp_journey/`, commit
   `ad603f8ec` and the commits before it). The PRD's gate still lists "a way to start or stop a walk"
   as missing.

## What the server still does not give

Each item names the ka-desk rule that waits on it. Until the server gives an item, that part of the
screen is not offered (`fdr.md` R-21, R-68).

1. **The seeds not yet picked.** `read_journey` returns the picked seed, its stations, the trail and
   the open stations, and no unpicked seed. Waits: R-18.
2. **The project's finish line.** No tool returns it. Waits: R-17.
3. **A stopped step's question.** `read_change_step` returns the steps a change walk waits on and a
   status, not the question the step asked. Waits: R-27, R-34.
4. **A choice only the owner makes.** `read_walk_states` returns the rows of the latest refine
   report's next-moves table as the report writes them. Nothing marks which of them wait on the owner.
   Waits: R-27, R-33.
5. **The definition documents whose open questions wait on the owner.** No tool reports an
   open-questions file or how many of its items are unanswered. Waits: R-27 to R-30.
6. **A way to carry an answer to the step that asked.** No tool takes an answer. Waits: R-34 to R-38.
7. **Whether each move can be taken now.** No move tool says this before it is called.
   `preview_launcher` runs a launcher's dry run, which answers it for the five launcher starts only.
   Waits: R-41. Until it lands, ka-desk offers no move at all (`fdr.md` RN-9).
8. **The list of an instance's projects.** Every tool takes a project name, and no tool lists them.
   KensaiApp already lists them: `core/tools/journey_status.py` `scan()` keeps each folder under
   `system/projects/` that holds a `journey/` folder. The owner ruled that the list comes through
   the server (`products/ka-desk/docs/fdr_open_issues.md` § 2.6). Waits: R-6.
9. **Whether a walk that reads as running still has a live launch.** `read_walk_states` reads the
   state files and, in its reader's own words, "does not check"
   (`core/tools/kensaiapp_journey/walk_states_reading.py:41`). KensaiApp already checks:
   `core/tools/chain_board.py` lists such a walk as `gone`, by `walk_stop.launch_state`, and the
   panel shows what that board prints. The owner ruled that ka-desk shows a dead walk the same way,
   through the server (`products/ka-desk/docs/fdr_open_issues.md` § 2.4). Waits: R-52.

10. **Whether a run a move started is still going.** A move tool returns `started` and does not
    follow the run. After ka-desk restarts it has no record of the press, so it cannot keep a move
    from being offered twice. KensaiApp already knows: `core/tools/chain_board.py` lists a running
    skill run, which is what a move starts. The owner ruled that the server says so
    (`products/ka-desk/docs/fdr_open_issues.md` § 3.1, added 2026-11-25). Waits: R-44.

11. **When a run started.** No tool returns a run's start time, so after a restart ka-desk cannot
    show how long a still-running move has been going. KensaiApp already records it: the panel shows a
    running row's "running total" (`core/tools/kensaiapp-panel/hooks/register.tsx`), from the walk
    board. The owner ruled that the server gives it (`products/ka-desk/docs/fdr_open_issues.md` § 2.1,
    added 2026-11-25). Waits: R-93.

12. **The role each step of a running walk runs under.** Added 2026-12-03. The two readings of a
    running walk give each step only its name and its run: the server's description of
    `read_walk_states` says "A step of the walk or the change walk has a name and a run", and the
    `PendingStep` record holds `step` and `run` and nothing else
    (`mcp/kensai_mcp/entrypoints/kensaiapp/server.py` and
    `mcp/kensai_mcp/domain/journey/change_step_reading.py` in the shared core, where the server's
    code now lives; read 2026-12-03). ka-desk cannot work the role out from a step's name without a
    second copy of the journey's rules, which its PRD rules out. The owner confirmed that the role of
    a running step goes on the PRD's gate list and is not shown until the server gives it
    (`products/ka-desk/docs/PRD_open_issues.md` § 2.3). Waits: the FDR's R-16, the UXD's UX-I1 and
    UX-S4, and the SRS's FR-44, as each folds that item.

13. **Every step of a running change's chain.** Added 2026-12-25, from the owner's trial of ka-desk:
    "There is only one blue ball. Where is the path of previous steps?" `read_change_step` and
    `read_walk_states` return only the steps a walk waits on now. For the walk of the development
    instance's `mcp` project, each returned one step, `code-integrity`, and none of the finished ones.
    The approved look draws every step as a stone: finished, running and still to come. KensaiApp
    already knows both halves. The walk's state file keeps a `history` list, such as "specs landed"
    and "plan landed", and the engine holds the order in `CHANGE_STEPS` and `WALK_STEPS`
    (`<CORE>/tools/chain_development.py`). What is needed is this walk's own steps, in order, each
    marked finished, passed over, running or still to come. A walk can pass over steps, as the small
    lane does, so ka-desk cannot use a fixed list, and it may not work the chain out itself. Waits:
    R-105, and SRS FR-25.

14. **The seeds and the changes already walked.** Added 2026-12-25. `read_journey` returns the
    trail's stations and nothing for the trail's seeds or changes, so ka-desk says of each that it
    can't be shown yet. Waits: R-19.

15. **A walk that is still starting.** Added 2026-12-25. A walk that is started again writes its state
    file only after its opening checks. On 2026-12-24 a ka-desk walk started at 13:44 and its file
    changed at 14:39. For those 55 minutes the file held the previous stop, and `read_walk_states`
    reads that file alone. The owner asked four times why ka-desk was not running while it was. The
    panel has the same gap, because it reads the same file. No numbered ka-desk rule waits on this.

16. **The plain name of a station and of a seed.** Added 2026-12-25. `read_journey` gives a station's
    file name, such as `2026-12-25_the-server-entrypoint-within-budget.md`, so that is what the screen
    and the gate's name plate show. KensaiApp already has the plain name: `<CORE>/tools/chain_board.py`
    prints one for each station and seed. No numbered ka-desk rule waits on this. The approved look
    shows plain names.

## Checked again, 2026-12-25

The current server was started from the shared core and asked for its tools, and its three reading
tools were called for the `mcp` project in the development instance. Items 1 to 6 and 8 to 12 still
stand. Item 7 stands on the list of tools alone: none of them says whether a move can be taken now,
and no move tool was called. Items 13, 14 and 16 rest on the same calls. Item 15 rests on the
walk of 2026-12-24.

The path of finished steps, item 13, is the one the owner asked for by name.

## KensaiApp itself may not run on Windows

Added 2026-11-25. The owner wants ka-desk to run on Windows and probably Linux
(`products/ka-desk/docs/PRD_open_issues.md` § 4.1). ka-desk can only make a journey move where
KensaiApp can. Every move tool asks a launcher under `core/launchers/` to start the move, and those
launchers are bash scripts: `core/launchers/walk/launcher.sh` opens with `#!/usr/bin/env bash`, and
`grep -l caffeinate core/launchers/*/launcher.sh` matches 7 of them. `caffeinate` is a macOS command.
So on Windows, ka-desk could most likely read a journey and could not make a move, unless KensaiApp's
launchers and the journey server run there. Whether KensaiApp supports Windows is its own owner's
call, in the development instance.

## Not checked

Items 1 to 12 were first written without calling a tool, off the server's own description and its
reading modules. The calls made since are in § *Checked again, 2026-12-25*.

## Not repaired here

Two owners, and neither is this project.

- **The server** is built in KensaiApp's development instance, where the shared core lives. This
  project cannot change it (`products/ka-desk/docs/PRD.md` § Gates & External Dependencies). Items 1
  to 16 are its work, and the Windows question is its owner's.
- **The PRD's gate** is the CPO's. It is stale on starting and stopping a walk, and it lacks items 8
  and 9. A revision of the PRD would bring it in line.
