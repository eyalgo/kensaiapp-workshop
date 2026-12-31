# FDR decisions — ka-desk

This document holds each decision a rule in `fdr.md` traces to that no other document the Principal
PM read states. A rule cites an entry here by its number, such as `*(traces to: fdr_decisions.md D-1)*`.
Each entry gives the decision and its basis: the reasoning, where it follows from a stated fact, or the
item in `fdr_open_issues.md` where the owner confirms it, where it does not. An entry is never
renumbered or removed.

## D-1 — A folder is an instance when the journey server accepts it as one

**Decision:** a folder the owner adds counts as an instance only when KensaiApp's journey server accepts
it as an instance root. Otherwise it is listed as missing (`fdr.md` R-10, R-11).

**Basis:** derived. ka-desk holds no second copy of the journey's rules (PRD § Core Features, *Every
journey move from the screen*), and the journey server is its one way in (PRD § Assumptions). Telling an
instance from another folder by ka-desk's own test would be such a copy. The server states its own test
for an instance root in its description of its tools (checked 2026-11-24).

## D-2 — The header's state word follows the project view's order

**Decision:** the header reads "<n> waiting on you" when at least one item waits, otherwise "Walk
running" when a walk runs, otherwise "Resting" (`fdr.md` R-26).

**Basis:** derived. The PRD names the three words (PRD § UX Notes, *The header*) and orders the project
view with what waits first and what runs second (PRD § Core Features, *The project view*). When more
than one word applies, the header takes the one the view puts first.

**Extended:** two words come before the three, and the header has a case for a journey server that
does not give every kind of waiting item (`fdr.md` R-26, R-102, R-103, R-104). The header reads "Not
read yet" for a project whose journey the server has not given since the project was opened, else "No
journey yet" for a project with no journey, then the three words above in their order. With an old
reading on screen, it keeps that reading's words marked old and does not fall back to "Not read yet".
While the server gives some of the four kinds of waiting item and not others, "<n> waiting on you"
counts the waiting items of the kinds it gives. While any kind is not given, the header never reads
"Resting": with none of the given kinds waiting, it reads "Walk running" when a walk runs, and
otherwise says the project's state cannot be shown yet. Basis: "Resting" says nothing waits and no
walk runs, which ka-desk cannot know for a project it has not read or whose waiting items it is not
fully given, and which is untrue of a project with no journey (`fdr.md` R-21, R-24; PRD § Goals, *What
waits on the owner is never missed*). The SRS states the two words, their order, the old reading and
the case without what waits (SRS § 3.5 FR-32). The count of the kinds given is stated by no document
the FDR read. Drafted by a `companion-self-answer` run and confirmed with three additions by the
stand-in's answer, not the owner's (`trail/fdr/cycle-8.md` § 2.1).

**Overridden in part:** when at least one item waits and a walk runs, the header no longer takes only
the first word. It says both, "<n> waiting on you" first and then "Walk running", whichever walk
runs. That is the owner's answer (`trail/fdr/cycle-13.md` § 3.4), and PRD version 11 and SRS version 8
state it (PRD § UX Notes, *The header*; SRS § 3.5 FR-32). So `fdr.md` R-26 traces to them for that
case. The rest of this entry stands: "Not read yet", "No journey yet", the old reading, and the count
of the kinds the server gives.

## D-3 — A part the server cannot give says so, and never shows as empty

**Decision:** a part of the project view that the journey server does not give yet keeps its place and
says it cannot be shown yet. It never shows the words for an empty part (`fdr.md` R-21).

**Basis:** not derivable. The PRD says such parts "are not offered" (PRD § Gates & External
Dependencies) and that an empty part says so (PRD § Core Features, *The project view*). It does not say
what a part looks like when ka-desk cannot know what is in it. Confirmed by the owner, `trail/fdr/cycle-1.md`
§ 2.1.

## D-4 — Several waiting items are ordered by kind, then by age

**Decision:** stopped questions come first, then choices only the owner makes, then definition
documents. Within one kind, the oldest comes first (`fdr.md` R-32).

**Basis:** not derivable. The PRD names the three kinds and puts what waits first, but does not order
them against each other. Confirmed by the owner, `trail/fdr/cycle-1.md` § 2.2.

## D-5 — The owner can clear a started move's mark

**Decision:** the owner can clear the mark of a started move that the disk does not yet show done.
Clearing it offers the move again, if the journey server says the journey can take it (`fdr.md` R-46).

**Basis:** not derivable. The PRD says a started move is not offered again until the disk shows it, and
that the server cannot report that a run failed (PRD § UX Notes, *A move was asked for*). It does not
say how a move whose run died is ever offered again.

**Overridden:** the owner did not take this decision. A started move stays marked until the disk shows
it done, and a move whose run died is made again outside ka-desk (`trail/fdr/cycle-1.md` § 2.3).
R-46 is withdrawn, and `fdr.md` OOS-11 states what holds instead.

## D-6 — A walk with no change on disk for 30 minutes may have stopped

**Decision:** a running walk shows how long ago its state on disk last changed. After 30 minutes with no
change, the screen says the run may have stopped (`fdr.md` R-52).

**Basis:** not derivable. The PRD says the screen does not keep claiming a run it cannot confirm (PRD
§ UX Notes, *A walk reads as running but nothing is running*), but names no signal and no time. The 30
minutes is the Principal PM's proposal.

**Overridden:** the owner did not take this decision. A walk shows as gone when KensaiApp's own check
finds none of its launches alive, and no timer is used (`trail/fdr/cycle-1.md` § 2.4). `fdr.md` R-52
states the owner's answer, and traces to it directly.

## D-7 — A waiting choice is made by its move, and a waiting document is answered in its file

**Decision:** a waiting choice is shown with the move that makes it, where the journey server offers that
move. A waiting definition document shows its path, and its questions are answered in the file, outside
ka-desk (`fdr.md` R-33, OOS-9).

**Basis:** not derivable for the choice. The PRD lets the owner answer a stopped step's question in the
app (PRD § Core Features, *Answering in the app*), and shows a waiting document's path (§ *What waits on
the owner*). It does not say how the owner acts on a waiting choice. Confirmed by the owner,
`trail/fdr/cycle-1.md` § 2.5.

## D-8 — The switcher's project list comes from the journey server

**Decision:** the projects listed under each instance come from the journey server. Until the server
gives that list, the switcher shows each instance with a note that its projects cannot be listed yet
(`fdr.md` R-6).

**Basis:** not derivable. The PRD makes the server the one way in (PRD § Assumptions), but its gate does
not name a project list, and the server gives none (its description of its tools, checked 2026-11-24).
Confirmed by the owner, `trail/fdr/cycle-1.md` § 2.6.

## D-9 — A gone walk comes after stopped questions and before choices

**Decision:** among the items waiting on the owner, a walk shown as gone comes after the steps that
stopped with a question and before the choices only the owner makes (`fdr.md` R-32).

**Basis:** not derivable. The owner made a gone walk a kind of item that waits on the owner
(`trail/fdr/cycle-1.md` § 2.4) but did not say where it comes in the order D-4 sets. D-4 puts first
what holds running work still. A stopped question and a gone walk both hold the open station's work
still, and a stopped question is put first because answering it in the app moves the walk on at
once. Confirmed by the owner, `trail/fdr/cycle-2.md` § 2.1.

## D-10 — After a restart, a started move shows how long ago its run started, where the server gives it

**Decision:** when ka-desk opens and the journey server says a run for a move is still going, the
screen shows how long ago that run started, where the server gives that time. Where it does not, the
screen says the move was asked for before ka-desk opened, and shows no time (`fdr.md` R-93).

**Basis:** not derivable. R-45 shows how long ago a move was asked for. The owner's answer keeps no
record of a started move between runs (`trail/fdr/cycle-3.md` § 3.1), so after a restart ka-desk no
longer knows when the move was asked for. Neither the PRD nor that answer says what the screen shows
in its place. Put to the owner in `trail/fdr/cycle-4.md` § 2.1.

**Overridden:** the owner did not take this decision. After a restart, a move whose run is still
going always shows how long ago its run started, as `kensaiapp-panel` does, and the journey server
gives that time. Until it does, the time is not shown, like the server's other gaps
(`trail/fdr/cycle-4.md` § 2.1). The PRD's version 5 states it (`trail/prd/cycle-5.md` § 4.1), so
`fdr.md` R-93 traces to the PRD and no longer to this entry.

## D-11 — A chosen folder that ka-desk cannot use as a core is refused, and the owner is asked again

**Decision:** when the owner chooses a folder for an instance's KensaiApp core and ka-desk cannot use
it as one, the screen says so and asks again (`fdr.md` R-83).

**Basis:** not derivable. The PRD says ka-desk asks the owner to choose the core when it cannot find
it (PRD § Core Features, *Finding KensaiApp*). It does not say what happens when the chosen folder
holds no core. Confirmed by the owner, `trail/fdr/cycle-4.md` § 2.2.

## D-12 — What KensaiApp needs to run is KensaiApp's to name

**Decision:** the things KensaiApp needs to run are the ones KensaiApp itself names as needed. The
screen names each missing one by the name KensaiApp gives it, and this FDR keeps no list of its own
(`fdr.md` R-87).

**Basis:** not derivable. The PRD's bar *Says what is missing* takes away each thing KensaiApp needs,
one at a time (PRD § Success Metrics). It does not list those things or say who lists them. A list in
this FDR would go stale the day KensaiApp's needs change. Confirmed by the owner,
`trail/fdr/cycle-4.md` § 2.3. The owner named the list: the one KensaiApp's own doctor check
reports, with its names. That check is `tools/doctor.sh` in KensaiApp's shared core. How ka-desk
gets its report is the architecture's, as the owner said.

**Overridden:** the owner replaced this answer. ka-desk holds the list of the tools KensaiApp needs,
in place of reading KensaiApp's doctor check (`trail/fdr/cycle-5.md` § 2.1). `fdr.md` R-87 traces to
that answer directly, and D-17 records which tools are on the list.

## D-13 — The missing state comes before the state where the journey server cannot be reached

**Decision:** when ka-desk can tell that KensaiApp, or something it needs, is missing, the screen
shows that state and not the state where the journey server cannot be reached (`fdr.md` R-88).

**Basis:** derived. The PRD gives the two as separate states (PRD § UX Notes, *The states the owner
lands in*). Something KensaiApp needs being missing can also stop the journey server from answering.
The PRD's bar *Says what is missing* requires the screen to name exactly what is missing (PRD
§ Success Metrics), and the state where the server cannot be reached names nothing. So where ka-desk
can tell the cause, showing that state instead would fail the bar.

## D-14 — A kept core that cannot be used is asked for again, and a new choice replaces it

**Decision:** when the core folder kept with an instance is gone, or ka-desk cannot use it as that
instance's core, and the instance gives no core of its own, the screen asks the owner to choose that
instance's core again. A folder the owner chooses for an instance replaces the one kept with it before
(`fdr.md` R-94, R-95).

**Basis:** derived. The PRD's version 4 keeps a core the owner chose with its instance in the list
(PRD § Core Features, *Finding KensaiApp*; § Data & Privacy). It says ka-desk asks the owner only when
an instance's core cannot be found (same section). A kept folder that is gone, or holds no core ka-desk
can use, gives ka-desk no core for the instance, so the instance's core cannot be found, and ka-desk
asks. The PRD speaks of the owner's choice for an instance in the singular ("that choice is kept with
the instance in the list", § Data & Privacy), so the instance has one kept folder at a time, and a new
choice takes the old one's place.

## D-15 — An instance's own core comes before a core the owner chose for it

**Decision:** when ka-desk finds an instance's core from the instance itself, as a host's own core or
the core a satellite's `CORE=` line names, it uses that core, even where a core folder the owner chose
is kept with the instance (`fdr.md` R-96).

**Basis:** not derivable. The PRD says ka-desk learns an instance's core from the instance itself, and
asks the owner only when it cannot (PRD § Core Features, *Finding KensaiApp*). It does not say which
core wins when the instance later gives one and a chosen folder is also kept. Its § Data & Privacy
could be read either way. Confirmed by the owner, `trail/fdr/cycle-4.md` § 2.5.

## D-16 — The way to get each thing KensaiApp needs is KensaiApp's to state

**Decision:** for each missing thing KensaiApp needs, the screen points to the way to get it that
KensaiApp states beside that thing. Where KensaiApp states none, the pointer leads to KensaiApp's
public repository, `https://github.com/eyalgo/kensaiapp` (`fdr.md` R-98).

**Basis:** not derivable. The PRD's bar *Says what is missing* requires the screen to name how to get
each missing thing (PRD § Success Metrics). The owner made KensaiApp's doctor check the list of what
KensaiApp needs (`trail/fdr/cycle-4.md` § 2.3), and KensaiApp's public repository the place to get
KensaiApp (§ 1.1 of the same file). Neither answer says where the pointer leads for a tool such as
git or uv. Today the doctor check states a way to get only one of the things it reports, Chromium
(the shared core's `tools/doctor.sh`, version 1.1.0, checked 2026-11-25). The repository's own
setup section says how to get uv only, and does not name podman, tart or gh (checked 2026-11-25).
Taking the way from KensaiApp keeps ka-desk from holding a second copy of KensaiApp's facts, as
D-12 does for the list itself. Put to the owner in `trail/fdr/cycle-5.md` § 2.1.

**Overridden:** the owner did not take this decision. For each missing tool, the pointer leads to
KensaiApp's public repository, which the owner keeps as the source for how to get each tool by
keeping its README up to date (`trail/fdr/cycle-5.md` § 2.1). `fdr.md` R-98 traces to that answer
directly.

## D-17 — ka-desk's list of what KensaiApp needs holds Claude Code, git and uv

**Decision:** the list of the tools KensaiApp needs, which ka-desk holds itself, holds exactly Claude
Code, git and uv. The screen names a missing one by its name on the list (`fdr.md` R-99).

**Basis:** not derivable. The owner made the list ka-desk's own and named KensaiApp's public
repository as the source for how to get each tool on it (`trail/fdr/cycle-5.md` § 2.1). The answer
does not say which tools are on the list. The repository's README says "You need Claude Code, git and
uv" (checked 2026-11-25), and it is the page every pointer leads to, so the list takes the tools that
page names as needed. KensaiApp's doctor check also reports podman, tart, gh and Chromium (the shared
core's `tools/doctor.sh`, version 1.1.0, checked 2026-11-25). The README does not name them, so a
pointer for one of them would lead to a page that does not say how to get it. Confirmed by the owner,
`trail/fdr/cycle-6.md` § 2.1.

## D-18 — A tool at an older version is not named as missing

**Decision:** a tool on ka-desk's list counts as missing only when it is not on the computer. A tool
that is there at an older version is not named as missing (`fdr.md` R-100).

**Basis:** not derivable. The PRD's bar *Says what is missing* names what is missing and does not
speak of versions (PRD § Success Metrics). KensaiApp's doctor check reports a tool older than its
floor as too old (the shared core's `tools/doctor.sh`, version 1.1.0, checked 2026-11-25), and the
owner's answer took the list away from that check (`trail/fdr/cycle-5.md` § 2.1). Holding a version
floor for each tool in ka-desk would be a second copy of numbers KensaiApp changes on its own.
Confirmed by the owner, `trail/fdr/cycle-6.md` § 2.2.

## D-19 — While a walk runs, no move that starts the next work is offered

**Decision:** while a walk of the project runs, whichever walk it is, the project view offers no move
that starts the next work, the start of any of the owner's launchers among them. It still offers the
stop of the change's own walk, the move that makes a waiting choice and the answer to a stopped
question (`fdr.md` R-130).

**Basis:** derived. The PRD shows no next move while a walk runs (PRD § Core Features, *The project
view*). It also offers every move a project has, and lets the owner start each of their launchers
(PRD § Core Features, *Every journey move from the screen*). It does not say where a start appears
while a walk runs. The next move is where the next work is started. The PRD's resting case says so: the
next move takes the first place with the move that picks a seed (PRD § UX Notes, *Resting, no seed
picked*). The owner chose "When no walk runs" against a rationale that named the next move as the
place to start the next work (`trail/prd/cycle-11.md` § 2.2, the owner's answer). So no start is
offered while a walk runs. The stop of the change's own walk stands beside the change's name
(`fdr.md` R-133), and a waiting choice's move and an answer belong to what waits (`fdr.md` R-33,
R-34), so neither sits in the next move. The settled UXD holds the same arrangement (UX-S4).
