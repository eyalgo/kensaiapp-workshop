# Brief: the KensaiApp management app, its first cut and what it must do

**Status:** Proposed. The owner has not ratified this document as a whole.
**Written:** 2026-11-19, from a design session between the owner and Claude.
**Changed:** 2026-11-20, for the owner's ruling that the app reaches KensaiApp through an MCP server.
**Read by:** the project-setup interview, and the writers of the two documents that follow it.

This brief is source material for a new project in this instance: the KensaiApp management app.
It records what the owner decided about the app on 2026-11-19, and what the session proposed.
A reader can use it to answer the project-setup interview. A reader can also write the Product
Requirements Document (PRD) and the finish line from it.

The app's look travels beside this brief, in
`docs/proposals/2026-11-19_kensaiapp-management-app/material/`. This brief states requirements. It
states no colour, no typeface and no shape.

## How a reader tells a decision from a proposal

Every claim in this brief is one of three kinds.

- **The owner's words.** A quoted line is the owner's, from the session of 2026-11-19 unless the
  line gives another date. It is decided.
- **A fact.** It names the file where it was checked, and the date.
- **Proposed.** The session suggested it, and no owner ruling stands behind it yet. Each one is
  marked *proposed*.

## The app is the place an owner runs KensaiApp from

`kensaiapp.md` § *What this is about* already names the product (checked 2026-11-19). It calls it
"the app an owner runs KensaiApp from", and says it "shows the instances, their projects and the
work in flight in one place".

The owner's words:

- "I'd like to work with you on designing an application for KensaiApp."
- "I like this idea: `https://github.com/Tencent/LoopForge` as a self hosted app."
- "We can make something like that for KensaiApp."

LoopForge is Tencent's open-source workspace for delivering software with coding agents. The
session compared it with KensaiApp on 2026-11-19. *Proposed*, from that comparison:

1. The app takes three things from LoopForge. The first is a home screen built around what waits
   on the owner. The second is one command that installs and starts it. The third is that the
   owner never has to open an instance's folders by hand.
2. The app does not take LoopForge's visual workflow editor. In KensaiApp, programs decide which
   step runs next. The development instance's `README.md` § *What kensaiapp is* says so (checked
   2026-11-19). An editor for the steps would contradict that.
3. The app takes no database and no user accounts. The journey on disk is the only state.

## The first cut is one screen, the project view

The owner's words:

- "My main work is on a project. I create less often projects and even less instances."
- "I lean to project view."

A project is one product's work inside an instance. It lives under `system/projects/<name>/`. The
project view is the screen that shows one project and lets the owner act on it.

The project view uses KensaiApp's journey model, which `<CORE>/docs/michi_agari.md` defines. This
brief uses six of its terms, in the plain words the owner chose:

| Word in this brief | What it means |
|---|---|
| seed | An idea for the project that waits to be worked. |
| station | One bounded goal on the way through a seed. Only one is open at a time. |
| change | One unit of work that a chain of steps carries from a spec to merged code. |
| walk | A run that carries changes, one after another, until the open station is reached. |
| finish line | The project's own statement of when the product is done. |
| trail | The record of seeds, stations and changes already finished. |

*Proposed*: the project view shows these things, in this order of prominence.

1. What waits on the owner: a step that stopped with a question, or a choice only the owner makes.
2. What is running now: the change in flight, and which step of its chain it is on.
3. Where the project stands: the finish line, the open station with its reached-when, and the seed
   being worked with its list of stations.
4. What comes next: the seeds nobody has picked yet.
5. What was walked: the trail, by name.

*Proposed*: the project view opens a file by showing its path. It is not a document reader.

## The app acts on the journey as well as showing it

The session asked whether the first cut acts or only reads. The owner's word: "all".

The project view must offer every journey move a project has. A journey move is a step that changes
the journey, such as picking a seed, opening a station, starting a walk or stopping one.

*Proposed*, as the rule that keeps this safe:

- The app must never write inside a journey folder.
- The app sends an intent. The skill or the launcher that owns the move performs it.
- After a move, the app must show which role ran it. `AGENTS.md` § *Direction and journey* says
  which role owns each move.

## The view stays current without a reload

The owner's words: "Part of the requirements, is it should be updated. Like `kensaiapp-panel`."

`kensaiapp-panel` is the panel that shows a KensaiApp instance's work inside a coding-agent
session. It re-reads the journey every 15 seconds. That is the constant `REFRESH_MS = 15_000` in
`<CORE>/tools/kensaiapp-panel/hooks/register.tsx` (checked 2026-11-19).

The project view must show the journey as it stands on disk. A change on disk must appear without
the owner reloading.

*Proposed*: a change on disk appears within 2 seconds. What waits on the owner appears first.

## The words on the surface are plain English

The owner's words: "Remove Japanese names. Use seed, station, walk, change, build idea, etc."

The app's surface must use the plain words in the table above. It must not show the journey
model's Japanese names. A page that explains the model may still give them.

## The app is built to move and to have depth

The owner's words:

- "i want the craziest app we can create. moving, depth, visuals, etc."
- "I like the colors and the motions."
- "I prefer the strict rectangle corners to be a bit rounded. also the buttons."

`kensaiapp.md` § *What this is about* says this instance's products "look and move like a
showcase, with depth, 3D, motion and effects" (checked 2026-11-19).

Motion and depth are requirements of the product, not decoration added at the end. The look the
owner approved on 2026-11-19 is in the material folder beside this brief.

*Proposed*, as limits on that motion:

- A change of state is shown as a movement, never as a silent redraw.
- The most prominent moving thing on the screen must be what waits on the owner.
- One control must pause all motion. The app must also honour the operating system's
  reduced-motion setting.

## The app is a Rust core with a web surface in a Tauri shell

The owner asked: "Can we make it a Rust app?" The session offered three shapes. The owner chose
the first: a Rust core, a web surface, and a Tauri shell around both. Tauri is a toolkit that puts
a web surface in a native window with a Rust back end.

One thing follows from that choice. KensaiApp's reader of the journey is a Python program,
`<CORE>/tools/journey_status.py`. A Rust core cannot import it. So the app needs another way to
read the journey and to start a move.

The owner ruled on that way on 2026-11-20. The owner's words: "I liked the MCP idea." And: "the MCP
will replace needs 2-4." MCP is the Model Context Protocol. An MCP server offers named tools that
another program can call.

So the app must reach KensaiApp only through KensaiApp's MCP server. It must not run the journey's
reader or a launcher by itself, and it holds no second copy of the journey's rules. The server does
not exist yet. The section *What the app needs from the shared core* says what it must give.

## Only the PRD and the finish line are written first

The owner's words: "I plan to work there only using PRD+Finish-line. And then only FDR/ADR/NFDR."

The owner gave two reasons for that choice on 2026-11-19:

- "The design is the material."
- "I want to work more with KensaiApp, as people used to work with Claude."

The first reason means the look in the material folder stands in for the documents that would
describe the experience. The session reads the second reason this way: the owner says what is
wanted in a few words, and KensaiApp carries it. The owner does not write every document first.

The choice is the project card value `Definition: prd-and-finish-line`
(`<CORE>/doctrine/setup/setting_up_a_project.md` § *The flow at a glance*, checked 2026-11-19).
The three records the owner names are the Functional Design Requirements (FDR), the Architecture
Decision Record (ADR) and the Non-Functional Design Requirements (NFDR). The same file's § *The
foundation step* defines them, and calls writing them the foundation step.

Under that value nobody writes a requirements specification, an experience document or a design
document. So each decision those documents would hold must land in the PRD or in one of the three
records. *Proposed*, as where each decision in this brief belongs:

| Decision | Where it belongs |
|---|---|
| What the project view shows, and the journey moves it offers | PRD, then FDR |
| The plain words on the surface | PRD, then FDR |
| Rust core, web surface, Tauri shell | ADR |
| The app never writes in a journey folder, and sends intents | ADR |
| The app reaches KensaiApp only through its MCP server | ADR |
| How soon a change on disk appears | NFDR |
| Motion can be paused, and reduced motion is honoured | NFDR |
| The app runs on the owner's machine with no account and no database | NFDR |

## What the first cut leaves out

The owner ruled that the first cut starts from what KensaiApp already does. *Proposed*, as what
that leaves for later:

- Creating an instance, and creating a project.
- A view of a whole instance. In the first cut, the instance is a list for switching project.
- A door for a newcomer who brings an existing app and a list of its issues.
- More than one user.

## What the app needs from the shared core

The shared core is the set of tools and rules every KensaiApp instance reads. This instance reads
it from KensaiApp's development instance (`kensaiapp.md` § *What this is about*). The app needs two
things there. Each is work for that instance, not for this project.

1. **A chain that walks the foundation step alone, from the inputs this project has.** The owner's
   words: "There is one more gap in the core. We may need to bring back `product-foundation`, which
   runs on FDR and Architecture." The owner added: "I meant that the gap is that we'll need to
   bring that chain back." A chain is a program that walks a fixed list of documents in order.
   The gap has three parts.
   - **No launcher walks only the three records today.** The development instance had one, named
     `chain-foundation`. Its list was the FDR, then the ADR and the NFDR. It was retired on
     2026-09-17 and folded into the chain that walks every document (that instance's git history,
     checked 2026-11-19). The engine still accepts that list: `<CORE>/tools/chain.py` gives
     `'FDR,ADR,NFDR'` as its own example.
   - **Both skills need documents this project skips.** Each skill's `SKILL.md` § *Inputs and
     where the files land* names what it reads (checked 2026-11-19). `product-fdr` writes the FDR
     from `PRD.md`, `SRS.md` and `SDD.md`, and says "All three must exist". `product-architecture`
     writes the ADR and the NFDR from `SRS.md`, `SDD.md` and the FDR. This project writes neither
     `SRS.md` nor `SDD.md`. The owner's words: "We may need to modify some skills to be more
     flexible for the input."
   - **The material folder must reach those skills.** The owner's words: "we can put any input
     folder in the card. after we move the material to the project we will point it". The card is
     the project's `project.md`.

   So the owner's plan stops after the finish line until this gap is closed. *Proposed*, and
   confirmed by the owner on 2026-11-19 with "exactly": with no design document to derive from, the
   Principal Architect role proposes the architecture decisions and the owner confirms them.
2. **An MCP server for KensaiApp.** Before the ruling of 2026-11-20, this section listed three
   separate needs. They were the journey as data with names, a way to follow a running change, and
   a stated surface for the launchers. The owner's words replace all three with the server: "the
   MCP will replace needs 2-4." The development instance records the proposal for the server in
   its `docs/findings/2026-11-20_task-master-drives-its-tasks-through-an-mcp-server-and-kensaiapp-has-none.md`.
   What the three needs asked for is now what the server must give the app.
   - **The journey with names, not counts.** On 2026-11-19 the session ran `scan()` in
     `<CORE>/tools/journey_status.py`. It returned counts: how many stations a seed has, how many
     entries a trail holds. The project view needs each station on a seed's list, each trail entry
     by name, the open station's reached-when, and each item's path.
   - **The step a running change is on.** The project view shows it while the chain runs.
   - **Every journey move, as a tool the app can call.** *Proposed*: a tool that asks for a move
     hands it to the skill or the launcher that owns it, and returns at once.

## The view must hold for small and large projects

The owner's words: "The project may be tracker18 or ka-reader or kasanari. or any in `dev`. I work
on all of them."

The session measured two sizes on 2026-11-19, by running the same `scan()`.

- This instance's tracker18 had 5 seeds not yet picked, 1 seed being worked with 5 stations, 1 open
  station and 1 change in flight. Its trail held 6 seeds, 9 stations and 7 changes.
- The largest project measured in the development instance had 28 seeds not yet picked. The longest
  trail of stations there held 79 entries.

The project view must stay readable at both sizes.

## What is still open

- **The name.** "KensaiApp management app" is this instance's working name for the product. On the
  name `ka-management` the owner said: "I lean no." *Proposed*: `ka-desk`, `ka-horizon` or
  `ka-front`. Nobody has checked these against the package registries.
- **Where the product's code lives.** The project card's `Product path:` is not chosen.
- **The number of seconds** in "a change on disk appears within".
- **Whether the first release has the Tauri shell**, or the local web surface alone.
