# PRD — ka-desk

**Status:** Settled
**Owner:** CPO
**Version:** 11 — ka-desk stops only the walk that carries the change in flight, and shows no other running walk beyond the header's words; the header says both when something waits and a walk runs.

> The PRD is the product source of truth: the product-facing **what and why**, read cold
> by the CTO, the CDO, Principal PM, and Principal Architect. It is updated in place with
> versioning (bump the line above on each material change). Keep the **how** — architecture,
> system requirements, delivery sequencing — out; that belongs to the roles downstream.
>
> **A decision the CPO introduced, or departed from the input on, wears its relation inline** —
> beside the decision itself, in whatever section it lives, so a cold reader can tell what came
> from the input and what the CPO put there without holding the two documents side by side. Which
> relations exist, which marker each takes, and when one is owed are the authoring prompt's
> (`<CORE>/../skills/cpo/.claude/skills/product-prd/prompts/rich.md` § *Every decision cites its relation to your input*); this
> template says only that the markers sit in the body, never in a section of their own. A
> **suggested removal** has nothing to mark here — the thing it concerns is not in the document —
> and lives only in the companion as a choice to confirm.

Two inputs stand behind this document. The owner's answers to the project-setup interview are kept
in `trail/prd/cycle-1.md`, the answers on how ka-desk is installed and finds KensaiApp in
`trail/prd/cycle-3.md`, the answers on the systems it runs on, the installer, a chosen core and a
dead walk in `trail/prd/cycle-4.md`, the answer on when a run started in `trail/prd/cycle-5.md`, and
the answers on the owner's launchers, on who answered each round, on a running step's role and on the
resting screen in `trail/prd/cycle-7.md`, and the clarification of the reference baseline and welcome
improvements in `trail/prd/cycle-8.md`. The answers on the screen for one instance are in
`trail/prd/cycle-9.md` and `trail/prd/cycle-10.md`, and the answer on what is running now on the
project view is in `trail/prd/cycle-10.md` and `trail/prd/cycle-11.md`. A stand-in, not the owner, gave every answer in two rounds,
and those are cited as the stand-in's: the answers to the first draft's questions in
`trail/prd/cycle-2.md`, and the answers in `trail/prd/cycle-6.md`. In `trail/prd/cycle-7.md`, a
stand-in first gave the answers to items 2.1 and 2.2, and the owner adopted them as given, so they are
cited as the owner's. Two of the owner's answers on the FDR are cited from `trail/fdr/`.
The brief and the approved look are in the instance's
`docs/proposals/2026-11-19_kensaiapp-management-app/`: `brief.md`, and `material/` with the look's
rules, its tokens and three reference screens of the project view. Below, "the brief" and "the
approved look" name those two. "The instance-screen proposal" is
`docs/proposals/2026-12-30_ka-desk-instance-screen/brief.md` with its `material/`. It is proposed, not
approved: only the owner's words in it count as decided.

The product's surface uses six plain words for KensaiApp's journey (the brief § *The first cut is
one screen*):

| Word | What it means |
|---|---|
| seed | An idea for the project that waits to be worked. |
| station | One bounded goal on the way through a seed. Only one is open at a time. |
| change | One unit of work that a chain of steps carries from a spec to merged code. |
| walk | A run that carries changes, one after another, until the open station is reached. |
| finish line | The project's own statement of when the product is done. |
| trail | The record of seeds, stations and changes already finished. |

A **journey move** is a step that changes a project's journey, such as picking a seed, opening a
station, starting a walk or stopping one (the brief § *The app acts on the journey*). Something
**waits on the owner** when a step stopped with a question only the owner can answer, or when a move
ended in a choice only the owner makes (owner-confirmed: `trail/prd/cycle-1.md` § 1.4). The other
two things that count are under Core Features.

Where an instance's KensaiApp core is, the PRD says in KensaiApp's own words (owner-confirmed:
`trail/prd/cycle-4.md` § 2.7). A **host** is an instance that holds KensaiApp's shared core. A **satellite** is an
instance that reads a host's core, and names that core on the `CORE=` line of its `.env` file
(verified (external): the shared core's `doctrine/setup/shared_core_instance.md`, its opening section).

---

## Blurb

ka-desk is the app a KensaiApp owner runs their projects from: one screen per project that shows,
live, what waits on them, what is running, where the project stands and what comes next, and lets
them make every journey move from there. One screen per instance shows its projects and opens them.

## Purpose

ka-desk is the app an owner runs KensaiApp from. It opens on one project and shows the journey as it
stands on disk, without a reload: what waits on the owner, what is running, where the project stands
and what comes next. The owner makes every journey move from that screen, but for the one § Out of
Scope names, and each move is carried out by the role that owns it (owner-confirmed:
`trail/prd/cycle-1.md` §§ 1.1 and 1.6; the one left out, `trail/prd/cycle-11.md` § 2.1). A second
screen, for one instance, shows the instance's projects and the seed each is on, and opens any of
them (owner-confirmed: `trail/prd/cycle-9.md` § 4.1). It also shows whether each project's walk is
running (owner-confirmed: `trail/prd/cycle-10.md` § 2.2). ka-desk is the first part of a
bigger app for KensaiApp, and the journey is where it starts.

Why now: KensaiApp now has a journey server that reads a project's journey as data and asks for its
moves (verified (external): the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its
module description) *(added — not in the input)*.

## Problem Statement

The owner of KensaiApp instances spends most of their time inside one project and moves between several
of them (owner-confirmed: `trail/prd/cycle-1.md` § 1.2). Today they watch the journey in
`kensaiapp-panel`, inside a coding-agent session, and make every journey move in a terminal,
and they want to manage the journeys more easily (owner-confirmed: `trail/prd/cycle-1.md` § 1.3).
That costs them in two ways *(added — not in the input: the two ways)*:

- **What needs them is easy to miss.** A step that stopped with a question sits until the owner
  thinks to look. The panel re-reads the journey every 15 seconds (verified (external): the shared
  core's `tools/kensaiapp-panel/hooks/register.tsx`, its refresh constant), and it lives inside a
  session the owner may not be looking at.
- **Acting means leaving the view.** Every move is a command the owner has to remember and type in
  another window.

## Why This

- **What the owner uses today:** the panel and a terminal. ka-desk puts the view and the moves on
  one screen, keeps the screen current within seconds, puts what waits on the owner first, and says
  which role carried out each move.
- **LoopForge**, Tencent's open-source, self-hosted workspace for building software with coding
  agents, is what the owner pointed at as the model (the brief § *The app is the place an owner runs
  KensaiApp from*, the owner's words). It has a visual designer for its workflows, a database and
  password-based user accounts, and it is installed by cloning it and running one start script
  (verified (external): `https://raw.githubusercontent.com/Tencent/LoopForge/main/README.md`). It does
  not read or drive a KensaiApp journey. Its workflow designer would contradict KensaiApp, where
  programs decide which step runs next (the brief, same section). ka-desk takes the idea of a home
  screen built around what waits on the owner, and leaves out the designer, the database and the
  accounts.
- **The honest limit:** for an owner who makes only a few moves a day, the terminal is nearly as
  good for acting. Then the edge is mostly that what waits on them is seen sooner, and that the
  journey is readable at a glance.

## Target Users

- **The owner of one or more KensaiApp instances**, working alone. They spend most of their time
  inside one project, make new projects less often and new instances even less, and move between
  several projects across instances (owner-confirmed: `trail/prd/cycle-1.md` § 1.2). The first such
  user is the owner of this workshop, who runs tracker18, ka-reader, kasanari and the projects of
  KensaiApp's development instance (owner-confirmed: `trail/prd/cycle-1.md` § 1.2).

## Goals

- **The owner runs their projects from ka-desk** instead of the panel and the terminal
  (owner-confirmed: `trail/prd/cycle-1.md` § 1.6).
- **What waits on the owner is never missed:** it is the first thing they see
  (owner-confirmed: `trail/prd/cycle-1.md` § 1.6).
- **The screen tells the truth about the disk, live:** a change on disk shows up within a couple
  of seconds without a reload (owner-confirmed: `trail/prd/cycle-1.md` § 1.6).
- **Every move is made by the role that owns it, and the screen says which** (owner-confirmed:
  `trail/prd/cycle-1.md` § 1.6).
- **It holds at every project size the owner runs,** from a small one like tracker18 to the largest
  in the development instance (owner-confirmed: `trail/prd/cycle-1.md` § 1.6).
- **It shows what Claude design can do:** it looks and moves like a showcase, with depth, motion and
  effects (this instance's `kensaiapp.md` § *What this is about*; the brief § *The app is built to
  move and to have depth*, the owner's words).

## Success Metrics

Each bar is read at the first release that meets this PRD and again four weeks after it. That
release cannot come before the journey server gives what the gate under *Gates & External
Dependencies* names, because until then some moves cannot be made from ka-desk at all
(the stand-in's answer: `trail/prd/cycle-2.md` § 2.5).

- **Used instead of the panel and terminal.** For the four weeks after that release, the owner
  makes every journey move on their active projects from ka-desk, and opens neither the panel nor a
  terminal to watch a journey or make a move. Each time the owner leaves ka-desk to make a journey
  move or to see a journey, the move or the view is noted, so a missed bar says what was missing
  (the stand-in's answer: `trail/prd/cycle-2.md` § 2.5). Watching or stopping a running walk that does
  not carry the change in flight does not count against this bar, because ka-desk leaves that out on
  purpose (owner-confirmed: ka-desk cannot stop it, `trail/prd/cycle-11.md` § 2.1) *(changed — the bar
  counted every move)*.
- **Live.** A change to a project's journey appears on the screen within 2 seconds, with no reload,
  every time it is checked. The 2 seconds run from the moment a journey file changes on disk to the
  moment the screen shows the change, and the bar holds on the largest project (28 seeds not yet
  picked, 79 stations in the trail) as well as on tracker18 (owner-confirmed: "within a couple of
  seconds", `trail/prd/cycle-1.md` § 1.6; the number and where it is measured, the stand-in's answer: `trail/prd/cycle-2.md`
  § 2.4).
- **Installed and opened as an app.** On macOS, the owner installs ka-desk from its installer,
  published on the workshop's GitHub releases, and from then on opens it from its icon. No step of
  installing or opening it uses a terminal (owner-confirmed: `trail/prd/cycle-3.md` § 4.1; macOS
  alone, `trail/prd/cycle-4.md` § 3.1) *(added — not in the input: the bar; owner-confirmed: `trail/prd/cycle-4.md` § 2.6)*.
- **Finds KensaiApp by itself.** Every host, and every satellite whose `CORE=` line names a core
  that is there, opens without the owner being asked where KensaiApp is. The owner is asked only for
  an instance whose core cannot be found (owner-confirmed: `trail/prd/cycle-3.md` § 4.2; the host and
  satellite words, `trail/prd/cycle-4.md` § 2.7) *(added — not in the input: the bar; owner-confirmed: `trail/prd/cycle-4.md`
  § 2.6)*.
- **Says what is missing.** On a computer where something KensaiApp needs to run is missing, the
  screen names exactly what is missing and how to get it, and offers no move. This holds for each
  thing KensaiApp needs, taken away one at a time, and ka-desk installs none of them
  (owner-confirmed: `trail/prd/cycle-3.md` § 4.3) *(added — not in the input: the bar; owner-confirmed:
  `trail/prd/cycle-4.md` § 2.6)*. On a computer with no KensaiApp, the first-use screen and the
  screen that asks for an instance's core each point to KensaiApp's repository,
  `https://github.com/eyalgo/kensaiapp`, every time (owner-confirmed: `trail/fdr/cycle-7.md` § 3.1 and
  `trail/fdr/cycle-4.md` § 1.1; the stand-in's answer: `trail/prd/cycle-6.md` § 2.2) *(changed — the
  bar named a screen for KensaiApp itself being missing)*.
- **What waits is first.** When anything waits on the owner, opening the project shows it as the
  most prominent thing on the screen, with no scrolling and no click, every time
  (owner-confirmed: `trail/prd/cycle-1.md` § 1.6).
- **Moves go through their owner.** Every journey move made from ka-desk is carried out by the role
  that owns it, and the screen names that role, for every move made (owner-confirmed:
  `trail/prd/cycle-1.md` § 1.6). For a start or stop of one of the owner's own launchers, pressed in
  ka-desk, the screen names the owner as the one who made the move. It names each step's role as that
  step runs, for the walk that carries the change in flight (owner-confirmed: `trail/prd/cycle-7.md`
  § 2.1; that walk alone, `trail/prd/cycle-11.md` § 2.1) *(changed — the bar named one role for every
  move)*. ka-desk writes no file inside a journey folder, ever.
- **Never ahead of the disk.** The screen never shows a move as done before the journey on disk
  shows it done: zero cases (the stand-in's answer: `trail/prd/cycle-2.md` § 2.5).
- **Readable at both sizes.** On tracker18, and on a project with 28 seeds not yet picked and 79
  stations in its trail, every seed and every trail entry can be found by name from the project view,
  and what waits on the owner stays first (owner-confirmed: `trail/prd/cycle-1.md` § 1.6; the sizes
  are the brief § *The view must hold for small and large projects*).
- **Every project of an instance is one press away.** The instance screen shows every project of the
  instance by name. Each has the seed it is on, or words saying it has none, and says whether its walk
  is running. One press on any of them opens that project's view, and one press on the instance in the
  path at the top leads back. The bar holds for every instance the owner runs
  *(added — not in the input: the bar; owner-confirmed: `trail/prd/cycle-10.md` § 2.3; the running
  walk, § 2.2)*.
- **Motion can be stopped.** With the pause control on, or the operating system's reduced-motion
  setting on, nothing on the screen moves on its own (the approved look, `material/README.md`
  § *The idea in six rules*, rule 4).
- **Shows the design.** The owner judges the running app against the expected reference baseline
  and the improvements welcomed under UX Notes, *The look is the approved look*, in its depth and
  its motion, at the first release (owner-confirmed: `trail/prd/cycle-8.md` § 4.1). With motion
  enabled, when something needs the owner's attention, the other animations quiet down without
  completely stopping (owner-confirmed: `trail/prd/cycle-8.md` § 4.1). No automatic reading can
  stand in for that judgement; the owner's sign-off is the bar.

## Key Use Cases

1. **Answer what waits.** A specs step stops with a question. The owner opens ka-desk, sees the
   question first, reads it, and answers it. The step that asked takes the answer, and the screen
   moves on (owner-confirmed: `trail/prd/cycle-1.md` § 1.4).
2. **Watch a change run.** A walk is running. The owner sees the change in flight, every step of its
   chain in order, and which step it is on now, changing as it runs (owner-confirmed:
   `trail/prd/cycle-1.md` § 1.4). The steps are the stones on the path, each with its name on it, and
   the change's name stands beside the open station (owner-confirmed: `trail/prd/cycle-10.md`
   § 4.1).
3. **See where the project stands.** The owner sees the finish line, the open station with what it
   is reached when, and the seed being worked with its list of stations (owner-confirmed:
   `trail/prd/cycle-1.md` § 1.4).
4. **Make a journey move.** A project is resting with no seed picked. The owner asks the PM to pick
   one. The screen shows that the PM was asked, and then shows the picked seed when it is on disk.
   The same holds for opening a station and every other move (owner-confirmed:
   `trail/prd/cycle-1.md` § 1.4). Starting or stopping a walk is the owner's own move: when the owner
   starts one, the screen says "You started the walk", shows the walk running only once the journey
   server reads it running, and names each step's role as that step runs
   (owner-confirmed: `trail/prd/cycle-7.md` § 2.1) *(changed — starting or stopping a walk was asked
   of a role, like the pick)*.
5. **Switch project.** The owner moves from tracker18 to a project in another instance, and the
   screen opens on that project (owner-confirmed: `trail/prd/cycle-1.md` § 1.4).
6. **Start on a Mac.** The owner downloads the macOS installer, installs ka-desk and opens it from
   its icon. They add an instance by choosing its folder, and ka-desk finds that instance's KensaiApp
   without asking. If something KensaiApp needs is not on the computer, the screen says exactly what
   is missing and how to get it (owner-confirmed: `trail/prd/cycle-3.md` §§ 4.1 to 4.3; macOS alone,
   `trail/prd/cycle-4.md` § 3.1). If the owner has no KensaiApp yet, the first-use screen points them
   to KensaiApp's repository (owner-confirmed: `trail/fdr/cycle-7.md` § 3.1; the stand-in's answer:
   `trail/prd/cycle-6.md` § 2.2) *(changed — the use case named a screen for KensaiApp itself being
   missing)*.

7. **Look across one instance.** The owner chooses the instance in the path at the top of a project's
   screen. The instance screen shows each project, the seed it is on and whether its walk is running.
   The owner clicks a project's stone, and that project's view opens (owner-confirmed:
   `trail/prd/cycle-9.md` § 4.1; the running walk, `trail/prd/cycle-10.md` § 2.2).

## Core Features

- **The project view** — one screen for one project. It shows, in this order of prominence
  (the stand-in's answer: `trail/prd/cycle-2.md` § 2.1; the approved look's three reference screens):
  1. what waits on the owner;
  2. where the project stands: the finish line, the open station with its reached-when and, beside it,
     the change in flight by name, and the seed being worked with its list of stations;
  3. what comes next: the seeds nobody has picked yet;
  4. what was walked: the trail, by name.

  A part with nothing in it keeps its place and says so, as "Nothing waits on you" does. The one
  exception is a resting project, where nothing waits on the owner and no walk runs: there the part
  for what waits is not shown, and the next move takes the first place, as the approved look's
  resting screen does with its "Next move" panel (owner-confirmed: `trail/prd/cycle-7.md` § 4.1)
  *(changed — every empty part kept its place)*. When something waits and no walk runs, the next move
  stands right after what waits. While a walk runs, there is no next move panel *(added — not in the
  input; owner-confirmed: `trail/prd/cycle-11.md` § 2.2)*. At the largest
  size, the seeds not yet picked and the trail are shown in short form, with every entry still
  reachable by name, so they never push the first two parts off the screen (the stand-in's answer: `trail/prd/cycle-2.md` § 2.1).
- **What is running shows on the path, not in a part of its own** — each stone on the path is one step
  of the change in flight and carries that step's name (owner-confirmed: `trail/prd/cycle-10.md`
  § 4.1) *(changed — what is running now was the second part of the project view)*.
  - **This holds once the stones carry their names.** Until they do, the project view keeps its part
    for what is running now, second in the order above (owner-confirmed: `trail/prd/cycle-10.md`
    § 4.1).
  - **A screen reader still gets the words:** every step's name and its state, though no extra words
    are drawn for it (owner-confirmed: `trail/prd/cycle-10.md` § 4.1).
  - **Beside the change's name stand** the role of the running step, how long the run has gone, and
    "Stop the walk". They belong to the change's own walk, the run that carries the change in flight.
    They stand there when no station is open, and between two changes of the same walk. When no such
    walk runs, that place is empty *(added — not in the input; owner-confirmed:
    `trail/prd/cycle-11.md` § 2.1)*.
  - **Any other running walk gets no line and no stop control.** That means any other run the journey
    server reads as a walk, such as the one that writes the product's documents. The header still says a walk is running, whichever walk it is, and ka-desk
    cannot stop it (owner-confirmed: `trail/prd/cycle-11.md` § 2.1).
- **What waits on the owner** covers four things: a step that stopped with a question; a walk whose
  run is dead, shown as gone (owner-confirmed: `trail/prd/cycle-4.md` § 2.7); a move that ended in a choice only
  the owner makes, such as the answer to a finished seed; and a definition document of the project
  whose open questions wait for the owner's answers. The last counts only
  while the document's open-questions file exists beside it and holds at least one item with no
  answer yet. ka-desk shows which document it is, how many items wait and the file's path, and the
  entry leaves the list when the file's items are answered or the file is gone (the stand-in's answer:
  `trail/prd/cycle-2.md` § 2.2).
- **Answering in the app** — the owner reads a waiting question and writes the answer on the
  screen, and the answer travels through the journey server to the role that asked; ka-desk never
  writes it into a file (the stand-in's answer: `trail/prd/cycle-2.md` § 2.3). An answer is offered only
  while the question still stands on disk. Once sent, the screen shows it as sent to the role that
  asked, and shows it as taken only when the disk shows it taken. If the question was answered
  somewhere else in the meantime, or the role refuses the answer, the screen says so and keeps what
  the owner wrote, so nothing typed is lost. While the journey server cannot be reached, no answer
  is offered (the stand-in's answer: `trail/prd/cycle-2.md` § 2.3).
- **Every journey move from the screen** — every move a project has, phrased as asking the role
  that owns it ("Ask the PM to pick") (owner-confirmed: `trail/prd/cycle-1.md` § 1.4; the phrasing
  is the approved look's resting screen). Starting or stopping one of the owner's own launchers, such
  as the walk, is the owner's own move, and it reads in the owner's voice, as "Stop the walk" does on
  the approved look's running and waiting screens (owner-confirmed: `trail/prd/cycle-7.md` § 2.1)
  *(changed — every move was phrased as asking the role that owns it)*. The owner can start each of
  their launchers from ka-desk, and can stop only the change's own walk; stopping another running walk
  is the one move left to the terminal (owner-confirmed: `trail/prd/cycle-11.md` § 2.1)
  *(changed — ka-desk stopped every launcher)*. The journey server starts and
  stops a launcher as the owner runs it by hand, not as a move asked of one role (verified
  (external): the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module
  description). A move
  is offered only when the journey server says the
  journey can take it now. ka-desk does not work this out from the journey's files itself, because
  it holds no second copy of the journey's rules (the stand-in's answer: `trail/prd/cycle-2.md` § 2.10;
  the brief § *The app is a Rust core with a web surface in a Tauri shell*).
- **Which role ran it** — after every move, the screen names the role that carried it out
  (owner-confirmed: `trail/prd/cycle-1.md` § 1.6). After the owner starts or stops one of their own
  launchers in ka-desk, the screen names the owner as the one who made the move, such as "You
  started the walk", and the owner sees which role did the work through each step's role, named as
  that step runs. The step's role is named only for the change's own walk (owner-confirmed:
  `trail/prd/cycle-11.md` § 2.1). A launcher started or stopped anywhere else, such as from a
  terminal, shows as running or stopped, with no one named (owner-confirmed: `trail/prd/cycle-7.md`
  § 2.1) *(changed — the screen named one role after every move)*. For any walk but the change's own,
  that is the header's words alone. Naming a step's role waits on the journey server
  giving it (the gate under *Gates & External Dependencies*); until then the screen names each
  running step and shows its place in the chain, and ka-desk never works a role out from a step's name
  (owner-confirmed: `trail/prd/cycle-7.md` § 2.3).
- **Live** — the screen follows the journey on disk with no reload (owner-confirmed:
  `trail/prd/cycle-1.md` § 1.6).
- **Project switcher** — a list of the owner's instances and their projects, to move between them
  (owner-confirmed: `trail/prd/cycle-1.md` § 1.4). The app remembers the owner's instances and the
  project last open. On first use the list is empty, and the owner adds an instance by choosing its
  folder; adding one to the list is not creating an instance. An instance whose folder is gone, or
  is not an instance, stays in the list marked as missing until the owner removes it. If the project
  last open is gone, ka-desk opens on the list of projects instead (the stand-in's answer:
  `trail/prd/cycle-2.md` § 2.9).
- **The instance screen** — one screen for one instance (owner-confirmed: `trail/prd/cycle-9.md`
  § 4.1). It shows:
  - **each project of the instance as a stone**, the circle of the owner's words. Clicking a stone
    opens that project's view (owner-confirmed: `trail/prd/cycle-9.md` § 4.1);
  - **the seed each project is on**, named on its stone. A project with no picked seed says "No seed is
    picked", as the project view does (the seed, owner-confirmed: `trail/prd/cycle-9.md` § 4.1);
  - **whether the project's walk is running**, shown on its stone (owner-confirmed:
    `trail/prd/cycle-10.md` § 2.2). It counts any walk of the project, as the project view's header
    does;
  - **the same three things in words, outside the drawing**, where each project's name opens its view
    too. The words are "Walk running" or "No walk is running". So nothing here depends on seeing or
    hitting a stone *(added — not in the input: the owner's words name only the stones; the names and
    seeds in words, owner-confirmed: `trail/prd/cycle-10.md` § 2.2)*.

  Questions that wait on the owner stay out of this screen until the journey server can report them
  (owner-confirmed: `trail/prd/cycle-10.md` § 2.2). A quiet stone must not be read as "nothing needs
  you". So the screen never calls a project resting, and it says in words that what waits on the owner
  shows on each project's own view *(added — not in the input: the words that say so)*.
- **The path at the top** — a line of names that says where the owner is and leads back up. The owner
  asked for it: "The breadcrumbs should not be forgotten" (owner-confirmed: `trail/prd/cycle-9.md`
  § 4.1). It reads KensaiApp, then the instance, then the project, on every project view and every
  instance screen, where it ends at the instance. Choosing the instance opens its screen. Choosing
  KensaiApp opens the project switcher's list of instances and projects, because this version has no
  main screen above the instances. Once there is one, it takes the list's place *(added — not in the
  input; owner-confirmed: `trail/prd/cycle-10.md` § 2.1)*.
- **Finding KensaiApp** — when the owner adds an instance, ka-desk learns where that instance's
  KensaiApp core is from the instance itself: a host holds the core, and a satellite names it on its
  `CORE=` line (owner-confirmed: `trail/prd/cycle-3.md` § 4.2; the host and satellite words,
  `trail/prd/cycle-4.md` § 2.7). Only when an instance's core cannot be found does ka-desk ask the owner to
  choose it (owner-confirmed: `trail/prd/cycle-3.md` § 4.2). A core the owner chose this way is kept
  with that instance in the list, so ka-desk does not ask for it again (owner-confirmed: `trail/prd/cycle-4.md`
  § 2.4).
- **Saying what is missing** — when anything KensaiApp needs to run is not on the computer, the
  screen says so, names exactly what is missing and points to how to get it. ka-desk installs
  nothing itself (owner-confirmed: `trail/prd/cycle-3.md` § 4.3). There is no separate screen for
  KensaiApp itself being missing, because ka-desk finds KensaiApp only through the instances added to
  it. A computer without KensaiApp shows as first use, or as an instance whose core cannot be found,
  and both screens point to KensaiApp's repository, `https://github.com/eyalgo/kensaiapp`
  (owner-confirmed: `trail/fdr/cycle-7.md` § 3.1 and `trail/fdr/cycle-4.md` § 1.1; the stand-in's
  answer: `trail/prd/cycle-6.md` § 2.2; verified (external): `https://github.com/eyalgo/kensaiapp`, a
  public repository) *(changed — this feature named KensaiApp itself among what can be missing)*.
- **Paths, not documents** — where the screen points at a file (a halt report, a change request, a
  trail entry), it shows the file's path and lets the owner copy it; it does not display the
  document (owner-confirmed: `trail/prd/cycle-1.md` § 1.5; copying the path, the stand-in's answer: `trail/prd/cycle-2.md`
  § 2.9).
- **Plain words** — the surface uses the six words above and never the journey model's Japanese
  names. A page that explains the model may still give them (the brief § *The words on the surface
  are plain English*, the owner's words).
- **Motion that can be stopped** — one control pauses all motion, and the operating system's
  reduced-motion setting is honoured (the approved look, `material/README.md` rule 4).

## UX Notes

- **The look is the approved look.** The screen looks and moves as the approved look of
  2026-11-19 shows: the journey as a place, a path of stepping stones across water toward a finish
  line on the horizon, flat like a printed poster, with depth carrying order (the approved look,
  `material/README.md` § *The idea in six rules* and § *What each thing on the screen stands for*).
  The approved look and its three reference screens are the owner's approved input to the
  experience (the brief § *Only the PRD and the finish line are written first*, the owner's words
  "The design is the material"). The UXD states the experience and the design language records the
  visual call, and both are written from the approved look
  (the stand-in's answer: `trail/prd/cycle-6.md` § 2.1) *(changed — the brief has only the PRD and
  the finish line written first, with no separate experience document)*. The reference screens are
  the expected baseline, including the water strokes' soft edges where the written rules contradict
  them (owner-confirmed: `trail/prd/cycle-8.md` § 4.1). Improvements that preserve that baseline are
  welcome, including quieting the other
  animations when something needs the owner's attention (owner-confirmed: `trail/prd/cycle-8.md`
  § 4.1). On one point the owner has since moved past the running reference screen: its "Running now"
  panel goes, as Core Features says (owner-confirmed: `trail/prd/cycle-10.md` § 4.1).
- **Motion is part of the product, not decoration**, and it is bounded (the stand-in's answer:
  `trail/prd/cycle-2.md` § 2.6; the approved look, `material/README.md` rules 4 and 5):
  - a change of state is shown as a movement, never a silent redraw;
  - the most prominent moving thing on the screen is what waits on the owner;
  - while something needs the owner's attention, the other animations quiet down without
    completely stopping, unless the pause control or reduced-motion setting stops all motion
    (owner-confirmed: `trail/prd/cycle-8.md` § 4.1);
  - the pause control and the reduced-motion setting stop all of it;
  - when motion is stopped, by either, a change of state is still marked, without movement and with
    its word beside it, so stopping motion never makes a change silent. For a step on the path, that
    word stands beside the change in flight, not on the stone *(added — not in the input;
    owner-confirmed: `trail/prd/cycle-11.md` § 2.4)*.
- **The header always says where the owner is and the project's state in a few words**: the path
  under Core Features, *The path at the top*, and on a project view "1 waiting on you", "Walk
  running" or "Resting" (the state words, the approved look's three reference screens; the path,
  owner-confirmed: `trail/prd/cycle-9.md` § 4.1) *(changed — the header named the instance and the
  project, with no level above them)*. The header says a walk is running whenever one runs
  (owner-confirmed: `trail/prd/cycle-10.md` § 4.1). When something also waits, it says both, with what
  waits first *(added — not in the input; owner-confirmed: `trail/prd/cycle-11.md` § 2.3)*.
- **The instance screen belongs to the same place as the project view.** It follows the approved
  look's rules, and its projects are stones on the same water. The picture in the instance-screen
  proposal, `material/instance-screen.html`, shows the kind of screen the owner asked for, and its
  parts for an on-call are not in this version (owner-confirmed: "It should include the UI",
  `trail/prd/cycle-9.md` § 4.1; no on-call, § 4.2).
- **The path end to end:** the owner installs ka-desk once, from the ready macOS installer on the
  workshop's GitHub releases, and from then on opens it from its icon, with no terminal
  (owner-confirmed: `trail/prd/cycle-3.md` § 4.1; macOS alone, `trail/prd/cycle-4.md` § 3.1). The installer
  carries no paid signing identity, so the first time the owner opens ka-desk, macOS warns about an
  app from an unknown developer, and the owner lets it open once by hand; after that it opens like
  any other app *(added — not in the input; owner-confirmed: `trail/prd/cycle-4.md` § 2.2)* (verified (external):
  `https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unknown-developer-mh40616/mac`).
  A new version is installed the same way, from its own installer; ka-desk does not update itself or
  look for a new version *(added — not in the input; owner-confirmed: `trail/prd/cycle-4.md` § 2.3)*. It opens on the project last open. What waits
  is seen first; the owner answers or acts; the screen moves as the journey on disk moves. The owner
  switches project from the header.
- **The states the owner lands in:**
  - *Something waits* — the waiting item leads the screen, with its question and a way to answer
    (the approved look, waiting screen).
  - *A walk runs and nothing waits* — "Nothing waits on you", the header says a walk is running, and
    the running step shows on its stone, with the change's name beside the open station
    (owner-confirmed: `trail/prd/cycle-10.md` § 4.1) *(changed — the running step led the screen in a
    part of its own)*.
  - *Resting, no seed picked* — "No seed is picked", with the move that picks one, and "No station
    is open" (the approved look, resting screen). Nothing waits and no walk runs, so the part for
    what waits is not shown and the next move leads the screen (owner-confirmed:
    `trail/prd/cycle-7.md` § 4.1).
  - *A move was asked for* — the screen says the move was started and by which role, and shows it
    done only when the journey on disk shows it. For a start or stop of one of the owner's own
    launchers, pressed in ka-desk, the screen names the owner instead, such as "You started the
    walk". That says only that the start was asked for, as for any move: the walk shows as running
    only once the journey server reads it running, and a start the launcher refuses shows as
    refused (owner-confirmed: `trail/prd/cycle-7.md` § 2.1) *(changed — every move named the role
    that started it)*. The same move is not offered again while the
    journey server says its run is going, nor between the press and the server first reporting that
    run, so one press cannot start two runs (the stand-in's answer: `trail/prd/cycle-2.md` § 2.7; the
    stand-in's answer: `trail/prd/cycle-6.md` § 2.2). Once the server says no run for it is going,
    the move is offered again, whether or not ka-desk restarted (owner-confirmed: `trail/fdr/cycle-4.md`
    § 2.4; the stand-in's answer: `trail/prd/cycle-6.md` § 2.2) *(changed — the move was not offered
    again until the disk showed it done)*. The screen shows how long ago the move was asked for,
    because the server says only whether a run is going, not whether its move was made
    (the stand-in's answer: `trail/prd/cycle-2.md` § 2.7; the reason, the stand-in's answer:
    `trail/prd/cycle-6.md` § 2.2). After ka-desk restarts, a move whose run is still going shows how
    long ago that run started (owner-confirmed: `trail/prd/cycle-5.md` § 4.1). For the owner's
    launchers, that holds for the change's own walk; any other running walk shows only in the header's
    words (owner-confirmed: `trail/prd/cycle-11.md` § 2.1) *(changed — it held for every launcher)*.
  - *A move was refused* — the screen says so plainly and gives the reason, and the journey is shown
    unchanged (the stand-in's answer: `trail/prd/cycle-2.md` § 2.7).
  - *The journey server cannot be reached* — the screen says so, keeps the last reading visible and
    marked as old, and offers no move and no answer until the server answers again
    (the stand-in's answer: `trail/prd/cycle-2.md` §§ 2.3 and 2.7).
  - *A walk reads as running but its run is dead* — the screen does not keep claiming a run it
    cannot confirm. It shows the walk as gone, under what waits on the owner and not as
    running (the stand-in's answer: `trail/prd/cycle-2.md` § 2.7; shown as gone, owner-confirmed: `trail/prd/cycle-4.md` § 2.7).
  - *A project with no journey* — the screen says the project has no journey yet, rather than
    showing an empty one (the stand-in's answer: `trail/prd/cycle-2.md` § 2.7).
  - *First use* — no instance is listed yet, and the screen offers to add one by choosing its folder
    (the stand-in's answer: `trail/prd/cycle-2.md` § 2.9). It also points an owner who does not have
    KensaiApp yet to how to get it *(added — not in the input; owner-confirmed: `trail/prd/cycle-4.md` § 2.5)*:
    KensaiApp's repository, `https://github.com/eyalgo/kensaiapp` (owner-confirmed:
    `trail/fdr/cycle-4.md` § 1.1).
  - *Something KensaiApp needs is missing* — the screen says so, names exactly what is missing and
    points to how to get it. It offers no move and no answer, and installs nothing
    (owner-confirmed: `trail/prd/cycle-3.md` § 4.3). There is no separate state for KensaiApp itself
    being missing: a computer without it lands on *First use*, or on the state below
    (owner-confirmed: `trail/fdr/cycle-7.md` § 3.1; the stand-in's answer: `trail/prd/cycle-6.md`
    § 2.2) *(changed — this state covered KensaiApp itself being missing)*.
  - *An instance's KensaiApp cannot be found* — the instance is not a host, names no core ka-desk can
    find, and has no core the owner chose kept with it, so the screen asks the owner to choose it
    (owner-confirmed: `trail/prd/cycle-3.md` § 4.2; `trail/prd/cycle-4.md` §§ 2.4 and 2.7). It also
    points to KensaiApp's repository, as *First use* does (owner-confirmed: `trail/fdr/cycle-7.md`
    § 3.1; the stand-in's answer: `trail/prd/cycle-6.md` § 2.2).
  - *On the instance screen* — a project with no picked seed says "No seed is picked", and a project
    with no journey says it has none yet. When a project's seed cannot be read, its stone says that,
    and never that no seed is picked. When the server cannot read whether a walk runs, the screen
    says that, and never "No walk is running". The server does not yet say whether a walk that reads
    as running still has a live run; once it does, a walk whose run is dead never shows as running
    here. An instance with no projects says so. While the journey server
    does not list an instance's projects, the screen says they cannot be listed yet, and a project
    is opened from the project switcher instead. When the server cannot be reached, the last
    reading stays, marked as old, as on the project view *(added — not in the input: these states
    carry the project view's own rules to this screen)*.
  - *An instance or project is gone* — the instance stays listed and marked as missing; a vanished
    last project opens the list of projects instead (the stand-in's answer: `trail/prd/cycle-2.md` § 2.9).
  - *No network* — the screen stays fully usable with fallback typefaces (owner-confirmed:
    `trail/prd/cycle-1.md` § 1.8).
- **What must feel effortless:** seeing what waits, answering it, and making the next move, without
  leaving the screen.
- **Readable for everyone who uses it:** a colour never carries a meaning alone, the word is always
  beside it, and text keeps a contrast of at least 4.5 to 1 (the approved look, `material/README.md`
  § *Colour*). The stones on the path are the one exception. A stone shows its step's name, and tells
  done from running by its colour and by the ball on a running stone, which stays when motion is
  stopped. The word for the state goes to screen readers and is not drawn (owner-confirmed:
  `trail/prd/cycle-11.md` § 2.4) *(changed — the word was always beside the colour)*.
  Every move and every answer can be made with the keyboard alone. Where the keyboard
  is in focus is always visible, and its first stop is what waits on the owner, so the keyboard
  follows the same order as the screen (the stand-in's answer: `trail/prd/cycle-2.md` § 2.12). On a
  resting project, where that part is not shown, the first stop is the next move
  (owner-confirmed: `trail/prd/cycle-7.md` § 4.1).
- **Language:** English only, in plain words (the brief § *The words on the surface are plain
  English*).

## Scope (In)

- The project view, for one project at a time, with everything Core Features lists.
- Every journey move a project has, asked for from the screen and carried out by the role that owns
  it (the brief § *The app acts on the journey as well as showing it*, the owner's word "all").
  The one left out is stopping a running walk that does not carry the change in flight, under § Out of
  Scope (owner-confirmed: `trail/prd/cycle-11.md` § 2.1).
- Switching between projects across the owner's instances.
- The instance screen, for one instance at a time, with its projects, the seed each is on, whether its
  walk is running and the way into each (owner-confirmed: `trail/prd/cycle-9.md` § 4.1 and
  `trail/prd/cycle-10.md` § 2.2).
- The path at the top, as Core Features states it (owner-confirmed: that there is one,
  `trail/prd/cycle-9.md` § 4.1).
- Running on the owner's own computer, in a window of its own rather than a browser tab, for one
  owner (owner-confirmed: "Desktop", `trail/prd/cycle-1.md` § 1.9; a window of its own, the
  stand-in's answer: `trail/prd/cycle-2.md` § 2.8).
- Running on macOS, from a ready installer (owner-confirmed: `trail/prd/cycle-3.md` § 4.1; macOS
  alone, `trail/prd/cycle-4.md` §§ 2.1 and 3.1).
- Finding each instance's KensaiApp from the instance, and saying what is missing when something
  KensaiApp needs is not on the computer (owner-confirmed: `trail/prd/cycle-3.md` §§ 4.2 and 4.3;
  `trail/fdr/cycle-7.md` § 3.1; the stand-in's answer: `trail/prd/cycle-6.md` § 2.2) *(changed — this
  named KensaiApp itself among what can be missing)*.

## Out of Scope

The full ambition is a bigger app for KensaiApp: creating instances and projects, a main screen over
all the owner's instances and working with an on-call from the app (the instance-screen proposal
§ *What the owner asked for*, the owner's words), a door for a newcomer who brings an existing app
and its issues, more than one user
(owner-confirmed: `trail/prd/cycle-1.md` §§ 1.1 and 1.5), helping the owner install KensaiApp
itself (owner-confirmed: `trail/prd/cycle-3.md` § 4.3), and running on Windows and Linux
(owner-confirmed: `trail/prd/cycle-4.md` §§ 2.1 and 3.1). This version starts from the journey, on macOS, and
leaves the rest:

- **No visual editor for the steps** — in KensaiApp, programs decide which step runs next
  (owner-confirmed: `trail/prd/cycle-1.md` § 1.5).
- **Not a document reader** — it shows a file's path (owner-confirmed: `trail/prd/cycle-1.md` § 1.5).
- **No database and no user accounts** — the journey on disk is the only state (owner-confirmed:
  `trail/prd/cycle-1.md` § 1.5).
- **It never writes inside a journey folder itself** — it asks, and the role that owns the move
  writes (owner-confirmed: `trail/prd/cycle-1.md` § 1.5).
- **No creating instances or projects, no door for bringing in an existing app, and one user only**
  (owner-confirmed: `trail/prd/cycle-1.md` § 1.5).
- **No on-call in ka-desk, for now** — an on-call is a coding-agent session the owner has put on duty
  to watch an instance's runs. In this version the owner cannot ask for one, message it, answer it,
  replace it or drop it from ka-desk, because KensaiApp does not yet offer that to an app
  (owner-confirmed: `trail/prd/cycle-9.md` § 4.2). For the same reason, no screen shows who is on call
  *(added — not in the input; owner-confirmed: `trail/prd/cycle-10.md` § 2.2)*.
- **No showing or stopping of other running walks** — ka-desk shows and stops the walk that carries
  the change in flight. For any other running walk, the header says a walk is running, and ka-desk
  does not say which one, how long it has run or what it is doing. The owner stops it from a terminal.
  The owner accepted that cost (owner-confirmed: `trail/prd/cycle-11.md` § 2.1).
- **No main screen over all the instances, for now** — no screen shows every instance together. First
  use does not ask for the host and list its satellites, and no satellite is set up from ka-desk.
  ka-desk still opens on the project last open. The owner asked for a main screen (the instance-screen
  proposal § *What the owner asked for*, the owner's words), and it is a later part of the bigger app
  *(added — not in the input; owner-confirmed: `trail/prd/cycle-10.md` § 2.1)*.
- **No notifications outside its own window** — KensaiApp already sends the owner a message when a
  launched run stops, so a run that stopped with a question already reaches them outside ka-desk
  (the stand-in's answer: `trail/prd/cycle-2.md` § 2.11; verified (external): the shared core's
  `tools/watch_agent.py`, its module description).
- **No use away from the owner's computer** — no phone, no remote access, because nothing about the
  owner's projects leaves the computer (the stand-in's answer: `trail/prd/cycle-2.md` § 2.11).
- **Not sold, and made for one owner** — its installer is published, free, on the workshop's
  GitHub releases (owner-confirmed: `trail/prd/cycle-3.md` § 4.1). The workshop is public, so anyone
  can download it (this instance's `kensaiapp.md` § *What this is about*), but ka-desk is built for
  its one owner and promises nothing to anyone else (owner-confirmed: one user only,
  `trail/prd/cycle-1.md` § 1.5).
- **It installs nothing but itself** — not KensaiApp and not what KensaiApp needs. Helping install
  KensaiApp is a later part of the bigger app (owner-confirmed: `trail/prd/cycle-3.md` § 4.3).
- **No Windows and no Linux in this version** — it is built and measured on macOS only. Each is a
  later part of the bigger app, added to this PRD when it is wanted. This version is about "making
  the app, and KensaiApp easier to use, from what KensaiApp already has", and what KensaiApp itself
  lacks to run on Windows is not known (owner-confirmed: `trail/prd/cycle-4.md` §§ 2.1 and 3.1).
- **It does not update itself** — a new version is a new installer the owner downloads, so ka-desk
  never reaches the network for its own updates *(added — not in the input; owner-confirmed:
  `trail/prd/cycle-4.md` § 2.3)*.

## Assumptions

- The journey server is, and stays, the one way in: it reads the journey and asks for every move,
  and a move it asks for runs under the role that owns it (owner-confirmed: `trail/prd/cycle-1.md`
  § 1.8; verified (external): the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module
  description). If the server stopped being the way in, ka-desk would need rethinking.
- The instances the owner runs are on the same computer as ka-desk.
- **What it costs:** ka-desk adds no running cost of its own. Each move it asks for is a run the
  owner would otherwise start from a terminal, at that run's own cost. It earns nothing: it is the
  owner's own tool, not a product for sale (the stand-in's answer: `trail/prd/cycle-2.md` § 2.8). Its
  installer carries no paid signing identity, so publishing it costs nothing either; the price is
  the warning on first open under *UX Notes* *(added — not in the input; owner-confirmed: `trail/prd/cycle-4.md`
  § 2.2)*.

## Dependencies / Integrations (Conceptual)

- **KensaiApp's journey server** — and only that — for reading the journey, following a running
  change and asking for every journey move (owner-confirmed: `trail/prd/cycle-1.md` § 1.8). It
  exists now. It reads a project's picked seed and its stations, the trail and the open stations,
  each with its file's path; it reads the steps a change walk is waiting on; it asks for the
  seed, station and change moves; and it starts and stops the owner's launchers, the walk among them
  (verified (external): the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module
  description) *(changed — the brief says the server does not exist yet; the stand-in's answer:
  `trail/prd/cycle-2.md` § 2.13)*. What it does not yet give is the gate under *Gates & External
  Dependencies*.
- **The workshop's GitHub releases** — where the installer is published and where the owner
  downloads it (owner-confirmed: `trail/prd/cycle-3.md` § 4.1).
- **A web font service** for the two typefaces, with fallback typefaces already on the computer when
  there is no network (owner-confirmed: `trail/prd/cycle-1.md` § 1.8).

## Data & Privacy

- ka-desk handles no one's personal data (owner-confirmed: `trail/prd/cycle-1.md` § 1.7). It has no
  accounts and keeps nothing about the person who uses it.
- It keeps, on the owner's computer, the list of the owner's instances and which project was open
  last, so it can open there next time. Deleting that is deleting one local setting
  (the stand-in's answer: `trail/prd/cycle-2.md` § 2.9). Where the owner chose an instance's KensaiApp core
  by hand, that choice is kept with the instance in the list (owner-confirmed: `trail/prd/cycle-4.md` § 2.4). It
  keeps nothing else: where every other instance's KensaiApp is, it learns from the instance each
  time (owner-confirmed: `trail/prd/cycle-3.md` § 4.2).
- Nothing about the owner's projects leaves the computer. The one thing it fetches from the network
  is the typefaces (owner-confirmed: `trail/prd/cycle-1.md` § 1.8).

## Risks

- **The journey server does not yet give everything the screen needs.** What it lacks is the gate
  below (verified (external): the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its list of
  tools and their outputs). Until it gives it, those parts of the screen and those moves cannot be
  offered.
- **A move that is started is not a move that is made.** The server reports that it started a run,
  not that the move landed (verified (external): the shared core's
  `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description). If the screen blurred the two, the
  owner would trust a move that later failed.
- **A run can read as running after it stopped.** The server reads the walk's state as written and
  does not check that a run is still alive (verified (external): the shared core's
  `mcp/kensai_mcp/domain/journey/change_step_reading.py`, its module description). The screen could show a
  run that has died.
- **Motion against reading.** At the largest size, 79 trail entries and 28 seeds on a moving scene
  could bury what waits on the owner. The bar on readability at both sizes is what catches it.
- **One way in.** Everything rests on the journey server. A change to what it offers changes what
  ka-desk can show.

## Open Questions

None.

## Gates & External Dependencies

- **The journey server gives the rest of what ka-desk needs** — it gates the parts of the project
  view, the instance screen's projects and the moves listed here, and the first release that meets
  this PRD; it is reached when the server gives all of them. Today the server does not give: the
  seeds not yet picked; the finish line; what waits on the owner, meaning a stopped step's question,
  a choice only the owner makes, and the definition documents whose open questions wait on the
  owner; a way to carry an answer to the step that asked; every step of a running change's chain,
  with the ones already done and still to come (the server gives only the steps the walk is on now:
  verified (external): the shared core's
  `mcp/kensai_mcp/entrypoints/kensaiapp/server_read_texts.py`, its description of
  `read_change_step`); whether each move can be taken now (the stand-in's answer:
  `trail/prd/cycle-2.md` § 3.1); the list of an instance's projects, for the project switcher and
  the instance screen; whether a walk that reads as running still has a live run; whether a run a
  move started is still going, so a move is not offered twice, and a move whose run died is offered
  again, whether or not ka-desk restarted *(added — not in the input: those three; owner-confirmed:
  `trail/prd/cycle-4.md` § 2.7; a dead move offered again, `trail/fdr/cycle-4.md` § 2.4, folded on
  the stand-in's answer: `trail/prd/cycle-6.md` § 2.2)*; when that run started, so that after
  ka-desk restarts the screen shows how long ago it started (owner-confirmed: `trail/prd/cycle-5.md`
  § 4.1); and the role each step of a running change runs under, so that the screen can name it
  beside the change's name (owner-confirmed: `trail/prd/cycle-7.md` § 2.3; that walk alone,
  `trail/prd/cycle-11.md` § 2.1; verified (external): the shared core's
  `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its description of `read_walk_states`, where a
  step has a name and a run) (verified (external): the shared core's
  `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its list of tools). Owner: the owner, in
  KensaiApp's development instance, where the shared core is built; this project cannot change the
  server. Contingency: until it lands, those parts and moves are not offered, and the rest of the
  screen works without them. The instance screen depends on the list of projects most: the server
  reads a project's picked seed only for a project it is given by name (verified (external): the
  shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its description of
  `read_journey`). It reads whether a project's walk runs the same way, by the project's name
  (verified (external): the same file, its description of `read_walk_states`). Without the list, the
  screen has no stones to draw and says the projects cannot be listed yet; the path at the top still
  works. Until the server gives a step's role, the screen names each running step and shows its
  place in the chain, not its role, and ka-desk never works a role out from a step's name
  (owner-confirmed: `trail/prd/cycle-7.md` § 2.3). Non-blocking because it decides when the first
  release can meet the PRD, not what the product is. Not yet performed.
