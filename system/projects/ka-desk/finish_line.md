# Finish line — ka-desk's "done"

*The **project**-level declaration: this project's **finish line** — the terminus that defines when the
product is done, set by the CPO. A **declaration**, not a queue. A project has **no Michi** (it serves
the instance's Way — `system/michi.md`). `project-stamp` stamps this into
`system/projects/ka-desk/finish_line.md`. Upkeep that outlives done, such as a re-check on a cadence or a
correction when the world changes, does not keep the project open. It moves to the instance's upkeep
register, `system/upkeep.md` (`<CORE>/doctrine/setup/kensaiapp_structure.md` § App-level).*

---

ka-desk is done when **the owner rarely needs a terminal to run KensaiApp**. That is the owner's own
answer, given in the project-setup interview on 2026-11-21: "I will know when it is finished when I
rarely need to use the terminal" (`system/projects/ka-desk/trail/finish_line/cycle-1.md` § 1.1).
ka-desk is the app an owner runs KensaiApp from (`products/ka-desk/docs/PRD.md` § Purpose). So done is
the point where the owner runs KensaiApp from ka-desk, and a terminal is the exception.

The CPO drafted how done is checked, and a second round settled it
(`system/projects/ka-desk/trail/finish_line/cycle-2.md`). The answers in that round were given in the
owner's seat by an unattended run, with nobody present. That run was the companion-self-answer skill,
which answers a document's open questions in the owner's place. Its reasoning for each answer is in
`system/projects/ka-desk/trail/finish_line/self_answer-1.md`. Each section below names the item it
comes from.

On 2026-11-24 the owner took back three of those answers as their own questions: how rare "rarely"
is, whether all of the PRD's bars must hold for done, and how "it is never finished" is read. They are
open in `system/projects/ka-desk/finish_line_open_issues.md`. Until the owner answers them, the parts
below that rest on them hold the stand-in's suggestion, not a settled answer. The other two stand as
the stand-in answered them.

## Done is checked against the PRD as it stands when the four weeks start

*Settled in `system/projects/ka-desk/trail/finish_line/cycle-2.md` § 2.1.*

The PRD is ka-desk's product requirements document, `products/ka-desk/docs/PRD.md`. Meeting it at
version 2 is a step toward done, not done itself. The owner's answer says the journey is only the first
part of a bigger app, and that the product is not defined up front
(`system/projects/ka-desk/trail/finish_line/cycle-1.md` § 1.1). The journey is the record of a project's
work moving toward its finish line (`<CORE>/docs/michi_agari.md`). The PRD agrees: this version "starts
from the journey and leaves the rest" (`products/ka-desk/docs/PRD.md` § Out of Scope).

What keeps version 2 short of done is the terminal work it leaves inside its own scope. What it leaves
out weighs less, because the owner makes new projects less often and new instances less again
(`products/ka-desk/docs/PRD.md` § Target Users). Two kinds of work stay in a terminal under version 2:

- **Answering a document's open questions.** The owner answers them in a file and commits that file in
  a terminal, because ka-desk shows only the file's path (`products/ka-desk/docs/PRD.md` § Core
  Features, *What waits on the owner*).
- **The moves the journey server does not give yet.** The journey server is the KensaiApp program that
  reads a project's journey and asks for its moves (`products/ka-desk/docs/PRD.md` § Dependencies /
  Integrations). Until it gives what the PRD's gate lists, those moves are made in a terminal
  (`products/ka-desk/docs/PRD.md` § Gates & External Dependencies).

Each new part of the bigger app widens the PRD. The finish line is checked against the PRD as it stands
on the day the four weeks below start. A PRD revised during those four weeks counts only from the next
four weeks on.

## Reached when both of these hold

1. **The terminal is rare.** *Not settled: the stand-in's answer in
   `system/projects/ka-desk/trail/finish_line/cycle-2.md` § 2.2, open for the owner in
   `system/projects/ka-desk/finish_line_open_issues.md` § 2.1.*
   For four weeks of the owner's ordinary work on their active projects, the owner notes each time they
   need a terminal to run KensaiApp, and what for. The bar passes when the notes come to no more than
   four times in the four weeks, which is about once a week. What counts as needing a terminal is the
   next section's.
   - **One time is one sitting.** A single terminal or coding-agent session counts once, however many
     things the owner does in it. Its note lists each thing it was for.
   - **Only weeks of ordinary work count.** A week with no work on the owner's active projects does not
     count toward the four. The window runs on until it holds four weeks that do.
   - **One list of notes serves two bars.** It serves this bar and the PRD's *Used instead of the panel
     and terminal* bar together. Each time the owner leaves ka-desk to see a journey or make a move is
     also a time they need a terminal.
   - **The notes are the owner's own.** Nothing counts them for the owner, so a time the owner does not
     note is a time the bar does not see.

2. **The PRD's other bars hold over the same four weeks.** *Not settled: the stand-in's answer in
   `system/projects/ka-desk/trail/finish_line/cycle-2.md` § 2.3, which overrode the first draft, open
   for the owner in `system/projects/ka-desk/finish_line_open_issues.md` § 2.2.* Every
   bar in `products/ka-desk/docs/PRD.md` § Success Metrics passes but one, read as the PRD stands on the
   day the four weeks start. The bars kept are *Live*, *What waits is first*, *Moves go through their
   owner*, *Never ahead of the disk*, *Readable at both sizes*, *Motion can be stopped* and *Shows the
   design*.
   - **The bar left out is *Used instead of the panel and terminal*.** It allows no terminal at all for
     a journey, while the owner's word for done is "rarely"
     (`system/projects/ka-desk/trail/finish_line/cycle-1.md` § 1.1). Kept inside done, it would make
     done stricter than the owner said. Done would then grow stricter again with each new part that
     brought a bar of the same kind.
   - **Bar 1 takes its place in done.** A journey move or a journey view made in a terminal is one of
     the times bar 1 counts. The PRD keeps the bar left out as its own measure of a release.
   - **The design bar is read for the app as it then stands.** The PRD reads *Shows the design* as the
     owner's sign-off at the first release. For done, it is the owner's sign-off on the app as it stands
     on the day the four weeks start, with every part added since.

## What counts as needing a terminal

*Settled in `system/projects/ka-desk/trail/finish_line/cycle-2.md` § 2.4.*

It counts when the owner types a command, or opens a coding-agent session, to do KensaiApp's own work on
a project. These all count:

- starting a launcher or a skill, which are the ways a KensaiApp run is started today;
- making a journey move, or reading where a journey stands;
- committing an answered open-issues file;
- a terminal the owner opens because ka-desk or the journey server failed, since it is a time a
  terminal was needed;
- a session to work a definition document with a role, such as the FDR (the Functional Design
  Requirements) with the CPO and the CTO.

The last one matters most once the journey is in ka-desk. The owner said this project is built by
working those documents with the roles (`system/projects/ka-desk/trail/finish_line/cycle-1.md` § 1.1).
So for done to hold, those sessions must be rare too, or a later part of ka-desk must hold them.

Four things do not count:

- the one command that starts ka-desk, which the PRD puts in a terminal
  (`products/ka-desk/docs/PRD.md` § UX Notes, *The path end to end*);
- work on KensaiApp's own shared rules and tools, which is building KensaiApp rather than running it;
- work on a product's own code that the owner does by hand, outside KensaiApp's runs;
- opening, in an editor, a file whose path ka-desk gave. The PRD sends the owner to the file by design,
  because ka-desk is not a document reader (`products/ka-desk/docs/PRD.md` § Out of Scope).

## Done can be reached, and the work goes on after it

*Not settled: the stand-in's answer in `system/projects/ka-desk/trail/finish_line/cycle-2.md` § 2.5,
open for the owner in `system/projects/ka-desk/finish_line_open_issues.md` § 2.3.*

The owner's answer opens with "it is never finished". It points at how the projects of KensaiApp's
development instance are defined (`system/projects/ka-desk/trail/finish_line/cycle-1.md` § 1.1). That
instance is private, so here is what its finish lines held, as the self-answer run read them on
2026-11-21 (`system/projects/ka-desk/trail/finish_line/self_answer-1.md` § Header). Ten of its seventeen
state a bar that can be met. Each then says that once the bar is met the product settles, and that what
comes after "lands as its own journey". What never ends there is the work after done, not the finish
line.

So this finish line reads "never finished" as the bigger app having no fixed list of parts. Parts are
added one at a time, as the work shows they are needed. The terminus is a condition, not a list of
parts, so it can be reached however many parts it takes.

Reaching done does not close ka-desk:

- **A part wanted afterwards is walked here.** It starts as a revision of the PRD and is then walked on
  this project as a journey of its own. The finish line stays reached unless that part changes the
  terminus.
- **A later re-check is upkeep.** Re-checking the bars after done moves to `system/upkeep.md`. A
  re-check that fails, because something new sends the owner back to the terminal, is a correction owed
  under upkeep. It does not reopen the finish line.

## What done does not require

- **No second user.** The PRD serves one owner (`products/ka-desk/docs/PRD.md` § Out of Scope). Done is
  read against that owner's own work.
- **No release outside this workshop.** ka-desk is not published as a package and not sold
  (`products/ka-desk/docs/PRD.md` § Out of Scope). It is public anyway, because it is built in this
  public instance (`kensaiapp.md` § What this is about).
