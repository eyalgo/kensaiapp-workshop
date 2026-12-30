# Brief: a Home screen and an instance screen for ka-desk, and talking to an on-call session

**Status:** Proposed. The owner asked for this screen and has not ratified this document.
**Written:** 2026-12-30, from a design session between the owner and Claude.

This brief proposes new screens for ka-desk, the app an owner runs KensaiApp from. It says what the
owner asked for, what the session proposes, and what must exist before the screens can be built. A
reader can use it to write them into ka-desk's requirements document, `products/ka-desk/docs/PRD.md`.

These words are used throughout:

- An **instance** is one folder that KensaiApp manages projects from. This repository is one.
- The **host** is the instance that holds KensaiApp's shared core, the tools and rules every instance
  reads. A **satellite** is an instance that reads the host's core and holds none of its own
  (`<CORE>/doctrine/setup/shared_core_instance.md`).
- An **on-call** is a coding-agent session the owner has put on duty. It starts the runs it was given,
  fixes what stops them and asks the owner what only the owner can answer. Its rules are
  `<CORE>/doctrine/on-call/on_call_protocol.md`.
- A **walk** is a run that carries changes, one after another, until a project's open goal is reached.

## How a reader tells a decision from a proposal

- **The owner's words** are quoted, from the session of 2026-12-30.
- **A fact** names the file where it was checked. Every fact here was checked on 2026-12-30.
- **Proposed** marks what the session suggested. No owner ruling stands behind it yet.

## What the owner asked for

- "My idea is to have a screen for an instance"
- "In the screen I can ask for an on-call for this instance."
- "I'll see its messages in the screen."
- "I will be offered to reply using button/s when there is a question for me. I should probably be
  able to write messages to on-call session."
- "I should be able to ask to replace or dropped as an on-call."
- "It can be assigned to a queue or a project or whatever I ask."
- "The stones can be clickable to the project's panel."

About the main screen and what follows from it:

- "it's the main screen that shows all the satellites. At first installation it will ask to locate
  the host. this screen will allow to add new satellites."
- "We will need to have a setup-satellite screen. for voice and visual."
- "Also options to create a project, asking the "type" and then there would be an automatic creation."
- "Another vision: KensaiApp as an installable app for this and for the claude code. so once
  installing it, it's located in the host's location."
- "This screen will go to ka-desk requirements. after this is implemented, ka-reader will be opened in
  this screen." The session reads "ka-reader" as ka-desk, because ka-desk is the app this session
  designed. It reads "this screen" as the main screen.

## Home is the main screen, and the app opens on it

The owner decided that the main screen goes into ka-desk's requirements, and that the app opens on it
once it is built. The name **Home** and the rest of this section are *proposed*. "Home" needs no new
term, and it matches the path at the top of each screen: KensaiApp, then the instance, then the project.

The picture is `docs/proposals/2026-12-30_ka-desk-instance-screen/material/home.html`. It opens in a
browser and its buttons work, on sample instances. Each instance is a lighthouse on the water, and a
dashed line joins each satellite to the host. The lamps and the red ball mean what they mean on the
instance screen. A satellite whose setup is not finished stands in scaffolding.

1. **First use asks for the host.** The owner chooses its folder. ka-desk then lists the satellites
   the host already records. If the owner chooses a satellite's folder, the screen says so and offers
   that satellite's host.
2. **Home shows the host and each satellite.** Each one shows its projects' state, who is on call and
   how many questions wait on the owner. Clicking one opens its instance screen. A "Waiting on you"
   panel gathers the questions of every instance, so the owner need not open each one to find them.
3. **"Add a satellite" offers two ways.** The owner adds one that exists, or creates a new one.
   Creating one leads to the setup screen.
4. **The setup screen walks the steps KensaiApp already has.** They are the identity, the instance's
   own rules, the bar for its documents, then the visual half and the voice half
   (`<CORE>/doctrine/setup/setting_up_an_instance.md` § *The steps, in order*). Visual comes before
   voice, because that file fixes the order. The last steps run in rounds of questions, so the screen
   shows questions waiting on the owner, not a form filled in once. The look is chosen from drawn
   examples, and the voice from one message said three ways. The owner can also answer in their own
   words, or ask for a draft.
5. **"Create a project" asks for the type, then how much to define.** The type is software or no-code.
   The definition is every document, the first two only, or none. A no-code project is not offered
   every document, because KensaiApp does not allow it. Both are lines of the project's card
   (`<CORE>/doctrine/setup/setting_up_a_project.md` § *The flow at a glance*). The name, the product's
   folder and the idea are asked too, because nothing can be created without them.

## What the instance screen shows

The picture is `docs/proposals/2026-12-30_ka-desk-instance-screen/material/instance-screen.html`. It
opens in a browser and its buttons work, on sample messages. It uses the look the owner approved for
the project view, `docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md`. Everything
in this section is *proposed*, except where it carries out a line quoted above.

1. **Who watches what.** A panel lists each project and the queue, with the on-call that carries it.
   The queue is the instance's own list of work still to run. "Cover" asks for an on-call there.
   "Open" shows the conversation with the one already there.
2. **A lighthouse stands for the watch.** Its lamp is yellow while anyone is on call and grey while
   nobody is. A red ball pulses in the lamp while a question waits on the owner.
3. **One stone stands for each project.** A stone is blue while an on-call carries its project, and
   white while none does. A ball hops on the stone of a project whose walk is running. Clicking a
   stone opens that project's view. The project's name in the panel opens it too, because a narrow
   window covers the stones.
4. **The conversation.** The on-call's messages, the owner's messages and short event lines appear in
   the order they happened. The owner can write a message at any time.
5. **A question stays in sight.** It sits above the message box until the owner answers it, so later
   messages do not push it away. It carries the on-call's recommendation and one button per answer.

"Pause motion" stops everything that moves. The words and the buttons work the same while it is
stopped.

## What the owner can do with an on-call

All of this is *proposed*, from the on-call rules as they stand.

| Action | What the screen does |
|---|---|
| Ask for one | The owner chooses projects, the queue, or writes the job in their own words. |
| Answer | A button sends its answer into the conversation as the owner's message. |
| Replace | The screen first says that the new on-call takes over the work and the open question, and that walks keep running. |
| Drop | The screen first says that a running walk keeps running, and that nobody will watch it. |

An instance can have several on-calls at once, but no two of them carry the same project, and at most
one keeps the queue (`<CORE>/doctrine/on-call/on_call_protocol.md` § *More than one On Call*). So the
screen gives each on-call its own conversation, and offers only the work nobody carries yet.

## What must exist before this can be built

1. **ka-desk's requirements must change.** `products/ka-desk/docs/PRD.md` § *Out of Scope* leaves out
   creating instances and projects, a "whole-instance view", and installing KensaiApp. The finish
   line, `system/projects/ka-desk/finish_line.md`, says a new screen goes into that document first.
2. **KensaiApp must offer on-calls to an app.** ka-desk reaches KensaiApp only through its journey
   server, a program that answers questions about projects and starts moves
   (`products/ka-desk/docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`). The
   session found no tool among those the server offers that lists, starts, messages, replaces or
   drops an on-call.
3. **An on-call must leave its messages and questions where they can be read.** The record it writes
   today holds its name, its process, when that process started, its projects and whether it keeps
   the queue (`<CORE>/tools/kensai/domain/on_call/duty.py`). It holds no message and no question.
4. **A question must arrive with its answers.** The buttons need a question, a recommendation and a
   list of answers as separate parts. The on-call rules ask for a question in plain words and define
   no such parts (`<CORE>/doctrine/on-call/on_call_protocol.md` § *Telling the owner*). Claude Code's
   own question tool carries the question and its answers, as § *How ka-desk can talk to an on-call*
   shows.
5. **KensaiApp must offer creation to an app.** A program creates a satellite today,
   `<CORE>/tools/spawn_satellite.py`, and the `project-stamp` skill creates a project's folder. The
   session found no tool among those the journey server offers for either. Adding the new satellite
   to the host's list is done by hand (`<CORE>/doctrine/setup/shared_core_instance.md` § *Standing one
   up*).

Items 2 to 5 are work for the shared core, the tools and rules every instance reads. They are not
work for this instance.

## How ka-desk can talk to an on-call

The session ran a small trial on 2026-12-30, with Claude Code 2.1.358 and Anthropic's Agent SDK
0.2.205, a library for running Claude Code from a program. It used stand-in sessions in an empty
folder, not a real on-call. The two programs and what they printed are in
`docs/proposals/2026-12-30_ka-desk-instance-screen/material/session-trial/`.

| What was tried | What happened |
|---|---|
| Start a session from a program and show its messages | It worked. |
| Get a question with its choices, and answer it from a button's label | It worked. The session read the answer back correctly. |
| Send a message while the session was busy | It worked. The session finished its command, then did what the message asked. |
| Close the session and take it up again by its ID | It worked. It remembered the answer and the message. |
| Do the first three without the SDK, through the `claude` command alone | Showing messages, answering and sending a second message worked. Sending while busy was not tried this way. |
| Read a running session that the program had not started | It worked. The program read the messages of this design session, from the record Claude Code keeps on disk. |

Three things follow from it, all *proposed*:

1. **ka-desk starts the on-calls it talks to.** It can then show, answer and message them.
2. **ka-desk may not need a helper program.** The SDK is documented for Python and TypeScript, not Rust
   (`https://code.claude.com/docs/en/agent-sdk/overview.md`), but the command alone was enough. The
   messages it exchanges for questions are not documented, so a Claude Code update could change them.
   Choosing between the two is an architecture decision.
3. **An on-call started elsewhere can be shown, read-only.** No documented way was found to send a
   message into it or answer its question, and the trial did not try.

Two limits remain. A session's question arrives with choices only when it asks through Claude Code's
question tool, so the on-call rules would have to say so. And the SDK's overview page says other
developers' products may not offer the claude.ai login without approval, and must use an API key.

## What installing KensaiApp as an app would and would not solve

- **It would help first use.** ka-desk would know where the host is, so it need not ask.
- **It would not by itself connect ka-desk to a session.** The section above holds either way.
- **A Claude Code plugin cannot simply live in the host's folder.** A plugin is a package that adds
  skills, agents and tools to Claude Code. One installed from a marketplace is copied into Claude
  Code's own folder and cannot read files outside itself. One loaded by its folder's path runs in
  place (`https://code.claude.com/docs/en/plugins/loading.md`).

*Proposed*, from those facts: the installer puts the host in one folder, and Claude Code loads the
plugin from there by path. This is a separate piece of work, and it is the shared core's.

## What is not known yet

- **Whether a real on-call works this way through a long day.** The trial's sessions lasted seconds. The
  check is one real on-call, started by a program and left on duty.
- **What happens to an on-call when ka-desk closes.** The check is to close the program in the middle
  of a session, then resume it.
- **Whether the owner's own use on their own computer needs an API key.** The check is Anthropic's
  terms, or asking Anthropic.

## What awaits the owner

1. The name "Home".
2. Whether these screens come before or after the work already waiting in ka-desk.
3. Whether the instance screen goes into the requirements together with Home, or after it.
