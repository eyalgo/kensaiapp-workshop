# SRS — ka-desk

**Status:** Settled
**Owner:** CTO
**Version:** 4 — follows PRD version 7 on the owner’s launcher moves, the gated role of each running step, and the next move leading a resting project. Folds the stand-in’s answer in `trail/srs/cycle-3.md` § 2.1 throughout the requirements and acceptance criteria.
**Inputs read:** PRD Settled (version 7) · Finish line no Status line · `trail/prd/cycle-1.md` to `cycle-7.md` no status line · SRS Settled (version 3 at intake) · answered SRS companion no status line, preserved in `trail/srs/cycle-3.md` · `trail/srs/cycle-1.md`, `cycle-2.md` and `self_answer-1.md` to `self_answer-4.md` no status line · project doctrine (`ka-desk_doctrine.md`, `ai_responsibility.md`) no status line, stamped templates with no rule added · UXD Draft (version 3) and its companion no status line, relevant sections read for collisions only · FDR Draft (version 11), its companion and `fdr_decisions.md` no status line, relevant sections read for collisions only · NFDR Settled (version 2), `architecture_decisions.md` no status line and ADR-0001 to ADR-0009 Accepted, relevant sections read for collisions only · shared core journey server and change-step reader no status line, launcher and step contracts read · writing bar Settled (version 1.2.1)

> The SRS is the technical source of truth: the system-level **what**, derived from the PRD and
> read cold by the Principal PM (Delivery Plan / FDR) and the Principal Architect (ADR / NFDR).
> It is updated in place with versioning (bump the line above on each material change); every
> delta in a revision traces to an owner answer/directive or a change in the upstream PRD, and
> the Version line names what changed and why.
> Every requirement traces back to a PRD feature or goal — no requirement without a source. Keep the
> **how** — architecture, component design, delivery sequencing — out; that belongs downstream
> (the SDD you write, with the CPO's and the CDO's calls folded in, the ADRs/NFDR the Principal Architect owns, the Delivery
> Plan). Give every item a stable typed ID (`FR-n`, `NFR-n`, `DR-n`, `C-n`, `AC-n`) so downstream
> documents can reference it. Omit a section only when it genuinely does not apply; do not pad
> one to fill it.

This document states what ka-desk must do and the quality bars it must hold, so that each can be
tested on the built app. Every item traces to the PRD (`products/ka-desk/docs/PRD.md`), and the
words below are the PRD's.

The six journey words are defined in the table at the head of the PRD. A **seed** is an idea
waiting to be worked. A **station** is one bounded goal on the way through a seed. A **change** is
one unit of work carried from a spec to merged code. A **walk** is a run that carries changes until
the open station is reached. The **finish line** is the project's statement of done, and the
**trail** is the record of what was finished.

A **journey move** is a step that changes a project's journey, such as picking a seed. A **role**
is the KensaiApp seat that owns a move, such as the PM. KensaiApp's **journey server** is the program
that reads a project's journey as data and asks for its moves. An instance's **KensaiApp core** is
the set of shared tools and rules the instance reads. A **host** holds a core of its own. A
**satellite** names a host's core on the `CORE=` line of its `.env` file (PRD, the note above its
Blurb).

A requirement marked *(gated)* needs something the journey server does not give yet. The PRD's
§ Gates & External Dependencies owns that list, and FR-54 states what the system does until the
server gives it.

---

## 1. Purpose

ka-desk is a desktop app on the owner's own Mac from which a KensaiApp owner runs their projects. It
shows one project's journey as it stands on disk, live: what waits on the owner, what is running,
where the project stands, what comes next and what was walked. It lets the owner make every journey
move from that screen. A role-owned move is carried out by its owning role; starting or stopping an
owner’s launcher is the owner’s own move through the journey server (PRD § Core Features). The system reaches
KensaiApp only through the journey server, and it writes nothing inside a journey folder. It serves
the PRD's intent that the owner runs their projects from one screen instead of `kensaiapp-panel` and
a terminal (PRD § Purpose, § Goals).

## 2. Scope

**What this SRS covers.** All of the PRD's § Scope (In): the project view for one project at a time
with everything § Core Features lists; every journey move, asked from the screen, including the
owner’s launcher starts and stops and moves carried out by their owning roles; switching projects across the owner's instances; running on the owner's Mac in a
window of its own; installing from a ready macOS installer; finding each instance's KensaiApp core;
and saying what is missing.

**What it deliberately does not cover.** Everything in the PRD's § Out of Scope: a visual editor for
the steps; reading a document's contents; a database or user accounts; writing inside a journey
folder; creating instances or projects; a whole-instance view; a way in for an existing app; more
than one user; notifications outside the window; use away from the owner's computer; selling it;
installing anything but itself; Windows and Linux; and updating itself. The visual design is not
specified here either. The PRD's § UX Notes names the approved look of 2026-11-19 as the owner's
approved input to the experience, which the UXD and the design language state. This SRS states only
the behaviour the experience must carry.

**The terminus this SRS is scoped against** is the project's finish line,
`system/projects/ka-desk/finish_line.md`. ka-desk is done when every bar in the PRD's § Success
Metrics passes, with the PRD read as it stands. A new part of the bigger app enters the PRD first.
The finish line places nothing in the PRD outside done, so this SRS records no PRD requirement as
deliberately unspecified. The parts of the bigger app that the PRD names only as later (PRD § Out of
Scope, its opening paragraph) are outside done, and this SRS specifies none of them. Two of them
are worth not foreclosing: running on Windows or Linux, and more than one instance view. RN-14
records what this SRS does to keep them open.

**The gate.** The first release that meets the PRD cannot come before the journey server gives what
the PRD's § Gates & External Dependencies lists. This SRS specifies those parts in full, marks them
*(gated)*, and says in FR-54 how the system behaves without them.

## 3. Functional Requirements

### 3.1 Installing and opening

- **FR-1:** ka-desk must run in a window of its own on the owner's computer, not in a browser tab. *(traces to: PRD § Scope (In))*
- **FR-2:** The owner must be able to install ka-desk on macOS from an installer published on the workshop's GitHub releases. *(traces to: PRD § Scope (In); PRD § Success Metrics, Installed and opened as an app)*
- **FR-3:** Once installed, ka-desk must open from its icon, and no step of installing or opening it may use a terminal. *(traces to: PRD § Success Metrics, Installed and opened as an app)*
- **FR-4:** A new version of ka-desk must be installed the same way, from its own installer. ka-desk must never look for a new version of itself. *(traces to: PRD § UX Notes, The path end to end; PRD § Out of Scope, It does not update itself)*
- **FR-5:** ka-desk must install nothing on the computer apart from itself: not KensaiApp and not anything KensaiApp needs to run. *(traces to: PRD § Out of Scope, It installs nothing but itself)*
- **FR-6:** On start, ka-desk must open on the project that was open when it last closed. If that project is gone, it must open on the list of projects instead. *(traces to: PRD § UX Notes, The path end to end; PRD § Core Features, Project switcher)*
- **FR-7:** On first use, the list of instances must be empty. The screen must offer to add an instance by choosing its folder, and must point to how to get KensaiApp. *(traces to: PRD § UX Notes, The states the owner lands in, First use)*

### 3.2 Instances, projects and switching

- **FR-8:** The owner must be able to add an instance by choosing its folder. Adding it only puts the folder on the list; it creates nothing and changes nothing in the folder. *(traces to: PRD § Core Features, Project switcher)*
- **FR-9:** Whether a chosen folder is an instance must be judged by KensaiApp, through the journey server. ka-desk must not judge it from the folder's files itself. *(traces to: PRD § Core Features, Every journey move from the screen, "it holds no second copy of the journey's rules"; PRD § Dependencies / Integrations)*
- **FR-10:** An instance whose folder is gone, or is not an instance, must stay on the list marked as missing until the owner removes it. The owner must be able to remove any instance, and removing it changes nothing in its folder. *(traces to: PRD § Core Features, Project switcher)*
- **FR-11:** The project switcher must list each instance on the list and, under each, its projects, taken from the journey server. It must be reachable from the header. *(gated)* *(traces to: PRD § Core Features, Project switcher; PRD § UX Notes, The path end to end; PRD § Gates & External Dependencies)*
- **FR-12:** Choosing a project in the switcher must open the project view on that project. *(traces to: PRD § Key Use Cases, 5)*

### 3.3 Finding each instance's KensaiApp core

- **FR-13:** ka-desk must learn an instance's KensaiApp core from the instance itself. A host's core is the one it holds. A satellite's core is the folder its `CORE=` line names. *(traces to: PRD § Core Features, Finding KensaiApp)*
- **FR-14:** An instance whose core FR-13 finds must open without the owner being asked where KensaiApp is. *(traces to: PRD § Success Metrics, Finds KensaiApp by itself)*
- **FR-15:** When FR-13 finds no core for an instance, and no core the owner chose is kept with it, the screen must ask the owner to choose the folder of that instance's core. That screen must also point to how to get KensaiApp. *(traces to: PRD § Core Features, Finding KensaiApp; PRD § UX Notes, The states the owner lands in, An instance's KensaiApp cannot be found)*
- **FR-16:** A core the owner chose must be kept with that instance on the list, and used on later runs without asking again. A newly chosen core replaces the one kept before. *(traces to: PRD § Core Features, Finding KensaiApp; PRD § Data & Privacy)*
- **FR-17:** When a chosen folder cannot serve as a KensaiApp core, or a kept core is gone or no longer serves, the screen must say so and ask the owner to choose again. *(traces to: PRD § UX Notes, The states the owner lands in, An instance's KensaiApp cannot be found)*
- **FR-18:** When FR-13 finds a core for an instance, ka-desk must use it, even where a core the owner chose is kept with that instance. *(traces to: PRD § Core Features, Finding KensaiApp)* — confirmed by the stand-in's answer, `trail/srs/cycle-1.md` § 2.1 (e); RN-20.
- **FR-19:** ka-desk must look for KensaiApp only as the core of an instance on its list. A computer without KensaiApp is met as an instance whose core cannot be found (FR-15) or as first use (FR-7). There is no separate "KensaiApp is missing" screen. Both of those screens must point to KensaiApp's public repository, `https://github.com/eyalgo/kensaiapp`, every time. *(traces to: PRD § Core Features, Saying what is missing; PRD § Success Metrics, Says what is missing; PRD § UX Notes, The states the owner lands in, First use, Something KensaiApp needs is missing and An instance's KensaiApp cannot be found)*

### 3.4 Saying what is missing

- **FR-20:** ka-desk must hold a fixed list of the tools KensaiApp needs to run: Claude Code, git and uv. When a tool on the list is not on the computer, the screen must name each missing tool by its name on the list. A tool that is there at an older version is not missing. A tool is on the computer when the owner's login shell finds it, whether or not ka-desk was opened from its icon. A file that only offers to install the tool, as macOS's git does before Apple's developer tools are installed, does not count as the tool. *(traces to: PRD § Core Features, Saying what is missing; PRD § Success Metrics, Says what is missing)* — confirmed by the stand-in's answer, `trail/srs/cycle-1.md` § 2.1 (f), which added the last two sentences; RN-20, RN-21.
- **FR-21:** For each missing tool it names, the screen must point to how to get it. The pointer leads to KensaiApp's public repository, `https://github.com/eyalgo/kensaiapp`. *(traces to: PRD § Core Features, Saying what is missing)* — the address is confirmed by the stand-in's answer, `trail/srs/cycle-1.md` § 2.1 (f); RN-20.
- **FR-22:** While anything FR-20 names is missing, no move and no answer may be offered. *(traces to: PRD § UX Notes, The states the owner lands in, Something KensaiApp needs is missing)*
- **FR-23:** When a missing tool is the cause, the screen must show the missing-tool state of FR-20, not the state where the journey server cannot be reached (FR-53). *(traces to: PRD § Core Features, Saying what is missing, "names exactly what is missing")*

### 3.5 The project view

- **FR-24:** The project view must show one project in five parts, in this order of prominence: what waits on the owner; what is running now; where the project stands; what comes next; what was walked. On a resting project, where nothing waits and no walk runs, the waiting part must not be shown, and the next move must take first place. *(traces to: PRD § Core Features, The project view; § UX Notes, Resting, no seed picked)* — the resting exception follows PRD version 7; RN-25.
- **FR-25:** "What is running now" must show the change in flight, every step of its chain in order, and the step it is on now. The step shown must change as the run moves on. While one of the owner’s launchers runs, the screen must also name each step’s role as that step runs, only once the journey server gives that role. Naming the role is *(gated)*. Until then, the screen must name the running step and its place in the chain, without inferring its role from its name. *(traces to: PRD § Key Use Cases, 2; § Core Features, The project view and Which role ran it; § Gates & External Dependencies)* — the role and its gate follow PRD version 7; RN-24.
- **FR-26:** "Where the project stands" must show the finish line, the open station with what it is reached when, and the seed being worked with its list of stations. The finish line is *(gated)*. *(traces to: PRD § Key Use Cases, 3; PRD § Gates & External Dependencies)*
- **FR-27:** "What comes next" must show each seed nobody has picked yet, by name. *(gated)* *(traces to: PRD § Core Features, The project view; PRD § Gates & External Dependencies)*
- **FR-28:** "What was walked" must show the trail's seeds, stations and changes, each by name. *(traces to: PRD § Core Features, The project view)*
- **FR-29:** A part with nothing in it must keep its place and say in words that it is empty, as "Nothing waits on you" does. Only on a resting project, where nothing waits and no walk runs, the empty waiting part must not be shown (FR-24). A part the journey server cannot give yet must keep its place and say it cannot be shown yet; it must never read as empty. *(traces to: PRD § Core Features, The project view; PRD § Goals, "The screen tells the truth about the disk")* — the unavailable-part rule is confirmed by the stand-in’s answer, `trail/srs/cycle-1.md` § 2.1 (a), RN-20; the resting exception follows PRD version 7, RN-25.
- **FR-30:** At any project size, every unpicked seed and every trail entry must be reachable by name from the project view. Unpicked seeds and the trail are shown in short form when long, so they never push the first three parts off the screen. On a resting project, that protection covers the next move and the remaining parts that precede the seeds and trail under FR-24. *(traces to: PRD § Core Features, The project view; PRD § Success Metrics, Readable at both sizes)* — the resting case follows PRD version 7; RN-25.
- **FR-31:** A project with no journey must say it has no journey yet, rather than show five empty parts. *(traces to: PRD § UX Notes, The states the owner lands in, A project with no journey)*
- **FR-32:** The header must always show the instance, the project and the project's state in a few words. The state reads "Not read yet" for a project the journey server has not given since the project was opened, else "No journey yet" for a project with no journey (FR-31), else "<n> waiting on you" when anything waits, else "Walk running" when a walk runs, else "Resting". With an old reading of the project on screen (FR-53), the header keeps that reading's word, marked old, and never falls back to "Not read yet". While the journey server does not give what waits on the owner (FR-34), the header never reads "Resting": it reads "Walk running" when a walk runs, and otherwise says in words that the project's state cannot be shown yet, as FR-29 has a part say. *(traces to: PRD § UX Notes, The header and A project with no journey; PRD § Goals, "The screen tells the truth about the disk"; PRD § Gates & External Dependencies)* — the words "Not read yet" and "No journey yet", the old mark and the case without what waits are confirmed by the stand-in's answer, `trail/srs/cycle-2.md` § 2.1; RN-23.
- **FR-33:** Where the screen points at a file, such as a halt report, a change request or a trail entry, it must show the file's path with a control that copies it. ka-desk must never display a file's contents. *(traces to: PRD § Core Features, Paths, not documents; PRD § Out of Scope, Not a document reader)*

### 3.6 What waits on the owner

- **FR-34:** Four kinds of item must count as waiting on the owner: a step that stopped with a question; a walk shown as gone (FR-37); a move that ended in a choice only the owner makes; and a definition document whose open questions wait on the owner. *(gated)* *(traces to: PRD § Core Features, What waits on the owner; PRD § Gates & External Dependencies)*
- **FR-35:** A definition document must count as waiting only while its open-questions file exists beside it and holds at least one unanswered item. The entry must show which document it is, how many items wait and the file's path. It must leave the list once the items are answered or the file is gone. *(gated)* *(traces to: PRD § Core Features, What waits on the owner)*
- **FR-36:** When anything waits, opening the project must show it as the most prominent thing on the screen, with no scrolling and no click, every time. When several items wait, they must be shown in one stable order. *(traces to: PRD § Success Metrics, What waits is first)*
- **FR-37:** A walk that reads as running, but whose run KensaiApp's own check finds dead, must be shown as gone. It is listed under what waits on the owner and not under what is running now. The check must come from the journey server; ka-desk never checks a run itself. *(gated)* *(traces to: PRD § UX Notes, The states the owner lands in, A walk reads as running but its run is dead; PRD § Gates & External Dependencies)* — the test for "dead" is confirmed by the stand-in's answer, `trail/srs/cycle-1.md` § 2.1 (b); RN-20.

### 3.7 Answering a stopped question

- **FR-38:** The owner must be able to read a stopped step's question on the screen and write the answer there. The answer must travel through the journey server to the role that asked. ka-desk never writes it into a file. *(gated)* *(traces to: PRD § Core Features, Answering in the app; PRD § Gates & External Dependencies)*
- **FR-39:** An answer must be offered only while the question still stands on disk and the journey server can be reached. *(traces to: PRD § Core Features, Answering in the app)*
- **FR-40:** Once sent, the answer must show as sent to the role that asked. It must show as taken only when the disk shows it taken. *(traces to: PRD § Core Features, Answering in the app)*
- **FR-41:** If the question was answered elsewhere meanwhile, or the role refuses the answer, the screen must say which of the two happened and keep the text the owner wrote. *(traces to: PRD § Core Features, Answering in the app)*

### 3.8 Journey moves

- **FR-42:** The project view must offer every journey move the journey server can ask for on that project. A move owned by a role must be worded as asking that role, such as "Ask the PM to pick". Starting or stopping one of the owner’s own launchers must read in the owner’s voice, such as "Stop the walk". *(traces to: PRD § Scope (In); PRD § Core Features, Every journey move from the screen)* — the launcher exception follows PRD version 7; RN-24.
- **FR-43:** A move must be offered only when the journey server says the journey can take it now. ka-desk must never work this out from the journey's files. *(gated)* *(traces to: PRD § Core Features, Every journey move from the screen; PRD § Gates & External Dependencies)*
- **FR-44:** After a move is asked for, the screen must say it was started and name the role carrying it out. For a launcher start or stop pressed in ka-desk, it must name the owner instead. That acknowledgment means only that the move was asked for. A launcher must show as running only once the server reads it running, and a stop must show done only once the server reads it ended. Every other move must show done only when the journey read from disk shows it done. A refused start or stop must follow FR-48. *(traces to: PRD § UX Notes, A move was asked for and A move was refused; § Core Features, Which role ran it; § Success Metrics, Never ahead of the disk)* — the launcher cases follow PRD version 7 and the stand-in’s answer, `trail/srs/cycle-3.md` § 2.1; RN-24.
- **FR-45:** While the journey server says a started move's run is going, and between the press and the server first reporting that run, the same move must not be offered again, so one press cannot start two runs. Once the server says no run for that move is going, the move may be offered again under FR-43, whether or not ka-desk restarted. *(gated)* *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for; PRD § Gates & External Dependencies)*
- **FR-46:** While a move started in this session is not yet shown done, the screen must show how long ago it was asked for. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **FR-47:** ka-desk must keep no record of a started move between runs. When it opens a project, a role-owned move whose run the server says is still going must show as started, with its role and how long ago its run started. It must not be offered again while that run is going. A launcher found running without a press in the current ka-desk session must show as running, with how long ago its run started, and with no one named as having started it. A launcher stopped elsewhere must show as stopped with no one named. A move must be offered only while the server can say whether a run for it is going. *(gated)* *(traces to: PRD § UX Notes, A move was asked for; § Core Features, Which role ran it; § Data & Privacy; § Gates & External Dependencies)* — launcher attribution follows PRD version 7 and the stand-in’s answer, `trail/srs/cycle-3.md` § 2.1; RN-24.
- **FR-48:** When the journey server refuses a move, the screen must say so plainly, give the reason the server gave, and show the journey unchanged. *(traces to: PRD § UX Notes, The states the owner lands in, A move was refused)*
- **FR-49:** After a move owned by a role, the screen must name the role that carried it out. After a launcher start or stop pressed in ka-desk, it must name the owner instead. A start or stop without a press in the current session must name no one; FR-47 governs the state shown. While a launcher runs, FR-25 governs naming the running step’s role and its gate. *(traces to: PRD § Core Features, Which role ran it; PRD § Success Metrics, Moves go through their owner)* — the launcher exception follows PRD version 7 and the stand-in’s answer, `trail/srs/cycle-3.md` § 2.1; RN-24.

### 3.9 Live, and true to the disk

- **FR-50:** A change to the project's journey on disk must appear on the screen without the owner reloading. NFR-1 sets how soon. *(traces to: PRD § Core Features, Live; PRD § Goals)*
- **FR-51:** The screen must never show a move as done before the journey on disk shows it done. *(traces to: PRD § Success Metrics, Never ahead of the disk)*
- **FR-52:** ka-desk must never write a file inside a journey folder. A role-owned move is carried out by its owning role. A launcher start or stop is the owner’s move through the journey server; the launcher’s work runs through its steps. *(traces to: PRD § Success Metrics, Moves go through their owner; § Core Features, Every journey move from the screen; § Out of Scope, It never writes inside a journey folder itself)* — the launcher exception follows PRD version 7; RN-24.
- **FR-53:** When the journey server cannot be reached, the screen must say so, keep the last reading visible and marked as old, and offer no move and no answer. When the server answers again, moves and answers must return without a reload or a restart of ka-desk. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*
- **FR-54:** A part or a move that needs something the journey server does not give must not be offered, and every other part and move must work without it. *(traces to: PRD § Gates & External Dependencies, its contingency)*

### 3.10 Words, motion and access

- **FR-55:** The surface must use the six plain words: seed, station, change, walk, finish line and trail. It must never show the journey model's Japanese names, except on a page that explains the model. *(traces to: PRD § Core Features, Plain words)*
- **FR-56:** With motion on, a change of state must be shown as a movement, never as a silent redraw. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **FR-57:** When something waits, the waiting item must be the most prominent moving thing on the screen. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **FR-58:** One control must pause all motion. With it on, or with the operating system's reduced-motion setting on, nothing on the screen moves on its own. *(traces to: PRD § Core Features, Motion that can be stopped; PRD § Success Metrics, Motion can be stopped)*
- **FR-59:** With motion stopped by either means, a change of state must still be marked, without movement and with its word beside it. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **FR-60:** A colour must never carry a meaning alone; the word must be beside it. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **FR-61:** Every move and every answer must be possible with the keyboard alone. The keyboard focus must always be visible, its first stop must be what waits on the owner, and its order must follow the screen’s order. On a resting project, where the waiting part is not shown, the first stop must be the next move. *(traces to: PRD § UX Notes, Readable for everyone who uses it)* — the resting exception follows PRD version 7; RN-25.
- **FR-62:** The surface must be in English only. *(traces to: PRD § UX Notes, Language)*

### 3.11 What ka-desk keeps on the owner's computer

- **FR-63:** Between runs, ka-desk must keep exactly one local setting: the list of instances, with the core the owner chose for an instance where they chose one, and which project was open last. It keeps nothing else. *(traces to: PRD § Data & Privacy)*
- **FR-64:** When that setting is deleted, the next start must behave as first use (FR-7). *(traces to: PRD § Data & Privacy, "Deleting that is deleting one local setting")*
- **FR-65:** When the setting is there but cannot be read, ka-desk must start as on first use and set the unreadable file aside with its contents unchanged. It must never overwrite that file, nor one set aside before. The screen must say the saved list could not be read and show the set-aside file's path with a control that copies it. *(traces to: PRD § Data & Privacy; PRD § Core Features, Paths, not documents)* — confirmed by the stand-in's answer, `trail/srs/cycle-1.md` § 2.1 (d); RN-20.

## 4. Non-Functional Requirements

### 4.1 Performance

- **NFR-1:** A change to a journey file must appear on the screen within 2 seconds, with no reload, every time it is checked. The 2 seconds run from the moment the file changes on disk to the moment the screen shows the change. The bar holds on a project with 28 unpicked seeds and 79 stations in its trail, and on tracker18. *(traces to: PRD § Success Metrics, Live)*
- **NFR-2:** A journey server that is slow or does not answer must never freeze the window. While it waits, the owner can still switch project, pause motion and copy a path, and the last reading stays on screen. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*

### 4.2 Availability & Reliability

- **NFR-3:** When the journey server stops or fails, ka-desk must recover without a restart. It keeps the last reading marked as old, tries the server again, and clears the mark with the next reading the server gives. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*
- **NFR-4:** A failure that reaches one instance, such as its core not being found or its journey server failing, must not stop the owner using another instance. *(traces to: PRD § Core Features, Finding KensaiApp; PRD § Core Features, Project switcher)*
- **NFR-5:** No sequence of presses, restarts or failures may start two runs for one move. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **NFR-17:** With no network, every part of the screen must stay usable, drawn in fallback typefaces. *(traces to: PRD § UX Notes, The states the owner lands in, No network; PRD § Dependencies / Integrations, A web font service)*

### 4.3 Security & Privacy

- **NFR-6:** The only network destination ka-desk reaches is the web font service, for its two typefaces. Nothing about the owner's projects leaves the computer, and ka-desk never asks the network for a new version of itself. *(traces to: PRD § Data & Privacy; PRD § Out of Scope, It does not update itself)*
- **NFR-7:** ka-desk must accept no connection from another program or another computer. *(traces to: PRD § Out of Scope, No use away from the owner's computer; PRD § Out of Scope, one user only)*
- **NFR-8:** Text that comes from the journey, such as a name, a question, a reason or a path, must be shown as text only. No such text may add a control to the screen or cause a move to be asked for. *(traces to: PRD § Goals, "Every move is made by the role that owns it"; PRD § Success Metrics, Moves go through their owner)*
- **NFR-9:** From an instance's `.env` file, ka-desk must take only the value of the `CORE=` line. No other value from that file may be kept, shown, logged or passed on. *(traces to: PRD § Data & Privacy, "It keeps nothing else")*
- **NFR-10:** The only file ka-desk writes is its own setting (FR-63), and a set-aside copy of it (FR-65). It writes nothing in any instance folder and nothing in any core folder. *(traces to: PRD § Data & Privacy; PRD § Out of Scope, It never writes inside a journey folder itself; PRD § Core Features, Project switcher, "adding one to the list is not creating an instance")*
- **NFR-11:** ka-desk must hold no personal data and no user accounts. *(traces to: PRD § Data & Privacy; PRD § Out of Scope, No database and no user accounts)*

### 4.4 Scalability

- **NFR-12:** Every bar in this SRS that names a project size holds on a project with 28 unpicked seeds and 79 stations in its trail. FR-30's short form and reach by name hold at any size. *(traces to: PRD § Goals, "It holds at every project size the owner runs"; PRD § Success Metrics, Readable at both sizes)*

### 4.5 Observability

- **NFR-13:** Every failure the owner can act on must be shown on the screen in words, naming what failed. That covers a journey server that cannot be reached, a missing tool, a core that cannot be found or cannot serve, a refused move with its reason, a refused answer, and an unreadable setting. *(traces to: PRD § UX Notes, The states the owner lands in; PRD § Core Features, Saying what is missing)*
- **NFR-14:** Each move ka-desk asks for, each answer it sends, and each failure it meets must be written to the operating system’s own log, not to a file ka-desk keeps. A move’s line names the time, the instance, the project, the move, the role and the outcome. For a launcher start or stop pressed in ka-desk, the line must name the owner in place of a role. Each field a line names must show in the log as written, never hidden in its place. No line may hold a value NFR-9 keeps out. It is the record of what ka-desk asked, sent and met over the days the operating system keeps its log, not over four weeks. *(traces to: PRD § Success Metrics, Moves go through their owner and Never ahead of the disk; PRD § UX Notes, A move was asked for)* — the log’s field and record-span rules are confirmed by the stand-in’s answer, `trail/srs/cycle-1.md` § 2.2, RN-22; launcher attribution by the stand-in’s answer, `trail/srs/cycle-3.md` § 2.1, RN-24.

### 4.6 Maintainability

- **NFR-15:** ka-desk must hold no journey rule of its own. Which moves can be taken, what counts as waiting, whether a run is going and which role owns a move all come from the journey server. Whether a move starts or stops an owner’s launcher must come from the tool the server offers, never a launcher list kept by ka-desk. A running step’s role must come from the server, never from ka-desk interpreting its name. *(traces to: PRD § Core Features, Every journey move from the screen and Which role ran it; § Assumptions; § Gates & External Dependencies)* — launcher classification is confirmed by the stand-in’s answer, `trail/srs/cycle-3.md` § 2.1; the step-role boundary follows PRD version 7; RN-24.
- **NFR-16:** ka-desk must offer each gated part and move according to what the running journey server gives. A server that gains a capability on the PRD's gate list must light up the part or move that needs it without a new ka-desk installer. *(traces to: PRD § Gates & External Dependencies, its contingency; PRD § Out of Scope, It does not update itself)*

## 5. Interfaces

### 5.1 User Interface

- **The window.** One window of its own on macOS (FR-1), opened from its icon (FR-3).
- **The project view.** One project in the parts FR-24 orders, with the resting exception it states, and the header that names the instance, the project and its state (FR-24 to FR-33).
- **The project switcher.** The list of instances and their projects, reached from the header, with adding and removing an instance (FR-8 to FR-12).
- **The first-use screen.** The empty list, the offer to add an instance, and the pointer to how to get KensaiApp (FR-7).
- **The core-choosing screen.** Asks the owner to choose an instance's core, with the pointer to how to get KensaiApp (FR-15, FR-17).
- **The missing-tools screen.** Names each missing tool and points to how to get it (FR-20 to FR-23).
- **The unreadable-setting notice.** Says the saved list could not be read and shows the set-aside file's path (FR-65).
- **Operating-system surfaces.** The folder chooser, the clipboard for copied paths, and the reduced-motion setting (FR-8, FR-33, FR-58).

### 5.2 API

- ka-desk exposes no programmatic surface to other programs (NFR-7).

### 5.3 External Services

- **KensaiApp's journey server, and only it**, for each instance's core. ka-desk relies on it to read the journey, the step a change walk is on and the state of the project's walks. It also relies on it to ask for every journey move and to start and stop the owner's launchers, the walk among them. A role-owned move runs under its owning role; a launcher start or stop is the owner’s own move (PRD § Core Features, Every journey move from the screen). The server returns without following the work it started (PRD § Dependencies / Integrations; PRD § Risks). As of 2026-12-03 its description lists three reading tools, a move tool per move, and launcher start, stop and preview tools (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description). What it does not give yet is the PRD's § Gates & External Dependencies list.
- **An instance's KensaiApp core**, found from the instance (FR-13) or chosen by the owner (FR-15). ka-desk reads from an instance only what it needs to find the core: whether it holds one, and its `CORE=` line.
- **The workshop's GitHub releases**, where the installer is published and the owner downloads it (FR-2).
- **A web font service** for the two typefaces, with fallback typefaces on the computer when there is no network (NFR-6, AC-25).
- **KensaiApp's public repository**, as the place the pointers of FR-7, FR-15 and FR-21 lead to.

## 6. Data Requirements

- **DR-1:** **Instance entry.** One per instance the owner added. Key fields: the instance's folder; the core the owner chose for it, where they chose one; and whether it is missing now. The missing mark is worked out on each run and is not kept (FR-10, FR-16, FR-63).
- **DR-2:** **Last open project.** The instance and project open when ka-desk last closed (FR-6, FR-63).
- **DR-3:** **The local setting.** Holds the list of instance entries (DR-1) and the last open project (DR-2), and nothing else. A set-aside copy of an unreadable setting is kept unchanged and never read again (FR-63 to FR-65).
- **DR-4:** **A journey reading.** What the journey server gave for one project at one moment. It holds the waiting items, the running change and its steps, and the finish line. It also holds the open station and its reached-when, the seed being worked and its stations, the unpicked seeds and the trail. Each item has its name and, where it has a file, that file’s path. Each running step also carries its role when the server gives it, subject to FR-25’s gate (PRD § Gates & External Dependencies; RN-24). A reading is held only while ka-desk runs, and it carries whether it is old (FR-24 to FR-37, FR-53).
- **DR-5:** **A waiting item.** Its kind (FR-34), its name, and what its kind needs. A stopped step carries its question's text, and a choice carries the move that makes it. A definition document carries its count of waiting items and the open-questions file's path (FR-35).
- **DR-6:** **A started move.** Holds the move and when it was asked for in this session or when its run started. It names the carrying role, or the owner for a launcher start or stop pressed in ka-desk. A launcher observed without that press has no attributed initiator (FR-47, FR-49). The record is held only while ka-desk runs and is never kept between runs (FR-44 to FR-47). — Launcher attribution follows PRD version 7 and the stand-in’s answer, `trail/srs/cycle-3.md` § 2.1; RN-24.
- **DR-7:** **The list of needed tools.** Each tool's name as shown, and where the pointer to get it leads (FR-20, FR-21).

**What the system requires of the data it takes in.**

- **DR-8:** **The journey server's answers.** An answer must be complete and of the shape the server declares for it before any of it is used. An answer that fails this is not used. The part it would fill shows as old or as not shown yet, never as empty or as a guess (FR-29, FR-53).
- **DR-9:** **The `CORE=` line.** Its value counts only when it names a folder that can serve as a KensaiApp core. Otherwise the instance's core counts as not found (FR-13, FR-15).
- **DR-10:** **The local setting.** A setting that cannot be read in full is handled by FR-65; ka-desk never starts from part of one.

## 7. Constraints

- **C-1:** This version runs on macOS only. Windows and Linux are later parts of the bigger app. *(traces to: PRD § Scope (In); PRD § Out of Scope, No Windows and no Linux in this version)*
- **C-2:** KensaiApp's journey server is the one way in. ka-desk reads the journey, follows a running change and asks for every move only through it, and runs no journey reader or launcher of its own. *(traces to: PRD § Dependencies / Integrations; PRD § Assumptions)*
- **C-3:** ka-desk never writes inside a journey folder. *(traces to: PRD § Out of Scope, It never writes inside a journey folder itself)*
- **C-4:** No database and no user accounts. It serves one owner, on that owner's own computer, with the instances on the same computer. *(traces to: PRD § Out of Scope; PRD § Assumptions)*
- **C-5:** The installer carries no paid signing identity. The first time ka-desk opens, macOS warns about an app from an unknown developer, and the owner lets it open once by hand. *(traces to: PRD § UX Notes, The path end to end; PRD § Assumptions, What it costs)*
- **C-6:** ka-desk is not sold. Its installer is published free on the workshop's GitHub releases. It is built for its one owner and promises nothing to anyone else. *(traces to: PRD § Out of Scope, Not sold, and made for one owner)*
- **C-7:** ka-desk adds no running cost of its own. *(traces to: PRD § Assumptions, What it costs)*
- **C-8:** The approved look of 2026-11-19, in `docs/proposals/2026-11-19_kensaiapp-management-app/material/`, is the owner's approved input to the experience and the bar the running app must match. The UXD and the design language state the experience from it. A departure from it holds only once the owner's acceptance is written into the PRD's § UX Notes. *(traces to: PRD § UX Notes, The look is the approved look; PRD § Success Metrics, Shows the design)*
- **C-9:** The first release that meets the PRD waits on the journey server giving what the PRD's § Gates & External Dependencies lists. This project cannot change the server. *(traces to: PRD § Gates & External Dependencies)*

## 8. Acceptance Criteria

- **AC-1:** **Installed and opened as an app.** On a Mac, the owner downloads the installer from the workshop's GitHub releases, installs ka-desk and opens it from its icon. They pass the unknown-developer warning once by hand, and no step uses a terminal. Verified by the owner, by hand, at each release. *(covers: FR-1, FR-2, FR-3, C-5)*
- **AC-2:** **No update check, no other network use.** Over a session that opens projects, makes a move and sends an answer, ka-desk's network traffic reaches only the web font service. Verified by observing the network. *(covers: FR-4, NFR-6)*
- **AC-3:** **Finds KensaiApp by itself.** A host, and a satellite whose `CORE=` line names a core that is there, each open without the owner being asked where KensaiApp is. Verified by a test over sample instances. *(covers: FR-13, FR-14, DR-9)*
- **AC-4:** **A core the owner chose.** An instance with no findable core asks for one and points to KensaiApp's repository. The chosen core is kept across a restart, a new choice replaces it, and a gone one is asked for again. A found core is used over a kept one. Verified by a test. *(covers: FR-15 to FR-19)*
- **AC-5:** **Says what is missing.** With each tool on the list taken away in turn, the screen names that tool and points to how to get it. It offers no move and no answer, does not show the server-unreachable state, and installs nothing. With ka-desk opened from its icon, a tool the owner's login shell finds counts as there, and macOS's git that only offers to install Apple's developer tools counts as git missing. Verified by a test, and once by the owner at release. *(covers: FR-5, FR-20 to FR-23)*
- **AC-6:** **First use.** With no setting kept, ka-desk opens with an empty list, offers to add an instance by choosing its folder, and points to KensaiApp's repository. Verified by a test. *(covers: FR-7, FR-19, FR-64)*
- **AC-7:** **Live.** A journey file changed on disk shows on the screen within 2 seconds, with no reload. This holds every time it is checked, on a project with 28 unpicked seeds and 79 trail stations and on tracker18. Verified by a timed test of ka-desk's own share, and read in full by the owner at release. *(covers: FR-50, NFR-1, NFR-12)*
- **AC-8:** **What waits is first.** For each of the four kinds of waiting item, opening the project shows it as the most prominent thing, with no scrolling and no click. The first keyboard stop is that item. Verified by a test for each kind. *(covers: FR-34 to FR-37, FR-61)*
- **AC-9:** **Moves go through their owner.** Every role-owned move made from ka-desk starts under its owning role, and the screen names that role. A launcher start or stop pressed in ka-desk reads in the owner’s voice and names the owner. A launcher observed without a press in the current session names no initiator, including after a restart. Each running step’s role appears only when the server gives it; otherwise the step and its place in the chain appear without an inferred role. Over the same runs, ka-desk writes no file inside any journey folder. Verified by tests recording requests, displayed attribution and file writes, with and without the step-role capability. Over four weeks, role-owned moves are checked against the instance’s git history; launcher starts and stops are checked against the owner’s notes, with NFR-14’s log for the recent days it holds. *(covers: FR-25, FR-42, FR-44, FR-47, FR-49, FR-52, DR-6, NFR-10, NFR-14, NFR-15, C-3)* — launcher coverage follows PRD version 7 and `trail/srs/cycle-3.md` § 2.1; RN-24.
- **AC-10:** **Never ahead of the disk.** A move whose run is held back before it writes shows as started and not done, then done only once the disk shows it. A launcher start stays an acknowledgment until the server reads it running; a stop stays an acknowledgment until the server reads it ended. A refused start or stop shows the refusal and reason, never a successful state. Zero cases occur in the test or over the four weeks. Verified by a test; over the four weeks, by the owner’s own notes, with NFR-14’s record read for the recent days it holds. *(covers: FR-44, FR-48, FR-51, NFR-14)* — launcher cases follow PRD version 7 and `trail/srs/cycle-3.md` § 2.1; RN-24.
- **AC-11:** **Readable at both sizes.** On tracker18 and on a project with 28 unpicked seeds and 79 trail stations, every seed and trail entry is found by name from the project view. The first three parts stay on screen without scrolling, and what waits stays first. On a resting project, the waiting part is absent, the next move leads, and the remaining parts ahead of the seeds and trail stay on screen. Every other empty part keeps its place. Verified by a test at both sizes, with a waiting item, a running walk and a resting project in turn. *(covers: FR-24, FR-29, FR-30, NFR-12)* — resting coverage follows PRD version 7; RN-25.
- **AC-12:** **Motion can be stopped.** With the pause control on, and separately with the reduced-motion setting on, nothing on the screen moves on its own. A change of state is still marked, with its word beside it. Verified by a test and by the owner. *(covers: FR-56 to FR-59)*
- **AC-13:** **Shows the design.** The owner judges the running app to match the approved look, in its depth and its motion, at the first release. Verified by the owner's sign-off; no automatic check stands in for it. *(covers: C-8, FR-56, FR-57)*
- **AC-14:** **Used instead of the panel and terminal.** For four weeks after the first release that meets the PRD, the owner makes every journey move on their active projects from ka-desk. Each time they leave it to make a move or see a journey, they note what was missing. Verified by the owner's own record. *(covers: FR-42)*
- **AC-15:** **Answering in the app.** An answer is offered only while its question stands and the server can be reached. A sent answer shows as sent, and as taken only once the disk shows it. A question answered elsewhere, or a refused answer, is named as such, with the owner's text kept. Verified by a test of each case. *(covers: FR-38 to FR-41)*
- **AC-16:** **Moves offered only when they can be taken.** Only moves the server says can be taken now are offered. A started move is not offered again while the server says its run is going, before or after a restart, nor between the press and the server first reporting that run. Once the server says no run for it is going, the move is offered again, with or without a restart. A refused move shows its reason with the journey unchanged. Verified by a test of each case. *(covers: FR-43, FR-45 to FR-48, NFR-5)*
- **AC-17:** **The server cannot be reached.** With the server stopped, the screen says so, keeps the last reading marked as old, and offers no move and no answer. The window stays responsive. With the server back, moves and answers return with no restart. Verified by a test. *(covers: FR-53, NFR-2, NFR-3)*
- **AC-18:** **What the server does not give yet.** Against a server lacking each gated capability in turn, the part or move that needs it is not offered and says it cannot be shown yet. The rest works. When the capability appears, the part lights up without a new installer. Verified by a test. *(covers: FR-29, FR-54, NFR-16)*
- **AC-19:** **The switcher and what is kept.** ka-desk reopens on the project last open. A vanished last project opens the list of projects. A gone instance stays listed as missing until removed, and removing it changes nothing in its folder. Verified by a test. *(covers: FR-6, FR-8 to FR-12, FR-63)*
- **AC-20:** **An unreadable setting.** With a damaged setting, ka-desk opens as on first use, says the list could not be read and shows where the old file now is. The old file, and any set aside before, are unchanged byte for byte. Verified by a test run twice. *(covers: FR-65, DR-10)*
- **AC-21:** **The header.** The header always names the instance, the project and the state. With each case set up in turn, it reads "Not read yet" before the journey server first gives the opened project, "No journey yet" for a project with no journey, and "<n> waiting on you", "Walk running" or "Resting" by FR-32's order. With the server stopped after a reading, it keeps that reading's word marked old and does not read "Not read yet". Against a server that does not give what waits on the owner, it never reads "Resting": it reads "Walk running" while a walk runs, and otherwise says the project's state cannot be shown yet. Verified by a test. *(covers: FR-32, FR-31, FR-53)*
- **AC-22:** **Paths, not documents.** Each file the screen points at shows its path with a copy control, and no file's contents are ever shown. Verified by a test. *(covers: FR-33)*
- **AC-23:** **Plain words.** No screen but a page that explains the model shows a Japanese journey name. Verified by a scan of the surface's text. *(covers: FR-55, FR-62)*
- **AC-24:** **Readable for everyone.** Text keeps a contrast of at least 4.5 to 1. No colour carries a meaning without its word. Every move and every answer can be made with the keyboard alone, with the focus always visible. On a resting project, the first keyboard stop is the next move, and no empty waiting part appears. When something waits, that item leads and takes the first keyboard stop. Verified by an automatic contrast check and a keyboard-only test of both states. *(covers: FR-24, FR-29, FR-60, FR-61)* — resting coverage follows PRD version 7; RN-25.
- **AC-25:** **No network.** With the network off, every part of the screen works in fallback typefaces, and a move can be made. Verified by a test. *(covers: NFR-6, NFR-17)*
- **AC-26:** **Journey text and secrets stay in their place.** A seed named with markup shows as those characters and adds nothing to the screen. A value beside `CORE=` in an instance's `.env` appears in no screen, log line or setting. Verified by a test. *(covers: NFR-8, NFR-9, NFR-14)*
- **AC-27:** **No way in from outside.** A release build accepts no connection from another program or computer. Verified by inspecting the release build. *(covers: NFR-7, NFR-10, NFR-11)*
- **AC-28:** **One instance's failure stays its own.** With one instance's core gone, another instance still opens and offers its moves. Verified by a test. *(covers: NFR-4)*
- **AC-29:** **Failures are named.** Each failure NFR-13 lists shows on the screen in words naming what failed, and each move, answer and failure writes its line to the operating system's log, with every field the line names readable there as written. Verified by a test of each failure, and once by the owner reading the log at release. *(covers: NFR-13, NFR-14)*
- **AC-30:** **No journey rule of ka-desk's own.** Every decision NFR-15 names comes from the server: with a server that gives a different answer, ka-desk shows that answer. Verified by a test against a scripted server, and by review of each change's design. *(covers: FR-9, FR-43, NFR-15, C-2)*

---

## SRS Review Notes

- **RN-1:** *(added)* FR-9 has KensaiApp, through the journey server, judge whether a folder is an instance. *because* the PRD says ka-desk holds no second copy of the journey's rules, and judging an instance from its files would be such a copy. *(re: FR-9, FR-10; PRD source: § Core Features, Every journey move from the screen)*
- **RN-2:** *(added)* FR-17 has the screen say so and ask again when a chosen or kept core cannot serve. *because* the PRD asks the owner for a core only when it cannot be found, and a folder that cannot serve as one leaves the core still not found. *(re: FR-15, FR-17; PRD source: § UX Notes, An instance's KensaiApp cannot be found)*
- **RN-3:** *(added)* FR-23 shows the missing-tool state rather than the server-unreachable state when a missing tool is the cause. *because* a missing tool stops the server from running, so both states could show, and the PRD asks the screen to name exactly what is missing. *(re: FR-23; PRD source: § Core Features, Saying what is missing)*
- **RN-4:** *(added)* FR-30 makes the short form and reach by name hold at any size, while the measured bars stay at the PRD's two sizes (NFR-12). *because* the PRD's goal says "every project size the owner runs", which grows. The short form is a mechanism the PRD itself states, and it does not depend on a count. *(re: FR-30, NFR-12; PRD source: § Goals; § Core Features, The project view)*
- **RN-5:** *(added)* FR-32 states three of the header's state words as "<n> waiting on you", "Walk running" and "Resting", in that order; RN-23 gives the rest. *because* the PRD names these three from the reference screens and puts what waits before what runs; "<n>" generalises the PRD's "1 waiting on you". *(re: FR-32; PRD source: § UX Notes, The header)*
- **RN-6:** *(added)* FR-36's second sentence asks for one stable order among several waiting items, without naming it. *because* the PRD asks that what waits is first every time, which a shifting order would break; which order is a rule-level product call this SRS leaves to the documents below it. *(re: FR-36; PRD source: § Success Metrics, What waits is first)*
- **RN-7:** *(added)* FR-53's last sentence, and NFR-3, have moves and answers return without a reload or a restart. *because* the PRD says none is offered "until the server answers again", which only holds if ka-desk notices the server answering on its own. *(re: FR-53, NFR-3; PRD source: § UX Notes, The journey server cannot be reached)*
- **RN-8:** *(added)* NFR-2 keeps the window responsive while the server is slow or silent. *because* the PRD keeps the last reading visible while the server cannot be reached, and a frozen window could not show it or let the owner switch project. *(re: NFR-2; PRD source: § UX Notes, The journey server cannot be reached)*
- **RN-9:** *(added)* NFR-4 keeps one instance's failure from stopping another. *because* the PRD finds each instance's core from that instance, and an owner who moves between instances would otherwise lose all of them to one bad folder. *(re: NFR-4; PRD source: § Core Features, Finding KensaiApp and Project switcher)*
- **RN-10:** *(added)* NFR-7 and NFR-8 are security floors the PRD does not state. *because* the PRD rules out use away from the computer and has role-owned moves made by their owning roles and launcher starts and stops made on the owner’s word (PRD § Core Features, Every journey move from the screen; RN-24). Journey text is written by runs, not the owner, so text drawn as markup could add a control that asks for a move. *(re: NFR-7, NFR-8; PRD source: § Out of Scope; § Goals)*
- **RN-11:** *(added)* NFR-9 takes only the `CORE=` value from an instance's `.env`. *because* that file may hold other values, the PRD says ka-desk keeps nothing else, and nothing about the projects leaves the computer. *(re: NFR-9; PRD source: § Data & Privacy)*
- **RN-12:** *(added)* NFR-10 limits what ka-desk writes to its own setting and its set-aside copy. *because* the PRD keeps one local setting and nothing else, and adding or removing an instance changes nothing in its folder. *(re: NFR-10; PRD source: § Data & Privacy; § Core Features, Project switcher)*
- **RN-13:** *(added)* NFR-16 has gated parts follow what the running server gives, so a server that gains a capability lights the part up without a new installer. *because* the server changes in KensaiApp's own instance, on its own schedule, and ka-desk does not update itself. A gate fixed at build time would make the owner reinstall for each item on the PRD's gate list. *(re: NFR-16, AC-18; PRD source: § Gates & External Dependencies; § Out of Scope, It does not update itself)*
- **RN-14:** *(added)* Two later parts of the bigger app are not foreclosed. C-1 holds macOS alone without any requirement naming a macOS mechanism where a plain one serves. FR-11 and DR-1 keep instances as a list that a later whole-instance view could read. *because* the PRD names Windows, Linux and a whole-instance view as later parts. *(re: C-1, FR-11, DR-1; PRD source: § Out of Scope, its opening paragraph)*
- **RN-15:** *(added)* DR-8 to DR-10 state what ka-desk requires of the data it takes in. *because* a reading taken from a malformed answer would draw a screen that is simply wrong, and the PRD's goal is that the screen tells the truth about the disk. *(re: DR-8, DR-9, DR-10; PRD source: § Goals)*
- **RN-16:** *(added)* AC-13 and AC-14 are verified by the owner rather than by a machine. *because* the PRD's bars *Shows the design* and *Used instead of the panel and terminal* are the owner's own judgement and use; the PRD says no automatic reading can stand in for the first. *(re: AC-13, AC-14; PRD source: § Success Metrics)*
- **RN-17:** No performance bar beyond NFR-1 is set, such as a time to open or to show a started move. *because* the PRD sets none and none can be derived from its goals; each would be an invented promise. *(re: § 4.1; PRD source: § Success Metrics)*
- **RN-20:** *(added)* Five calls the PRD leaves open are stated as the owner made them on the FDR's open-issues file: FR-29's second sentence, a part the server cannot give yet says so and never reads as empty (`trail/fdr/cycle-1.md` § 2.1); FR-37's test, a walk is gone when KensaiApp's own check, given by the journey server, finds its run dead (`trail/fdr/cycle-1.md` § 2.4); FR-65, an unreadable setting set aside untouched (`trail/fdr/cycle-3.md` § 3.2); FR-18, a found core used over a chosen one (`trail/fdr/cycle-4.md` § 2.5); and FR-20 with FR-21, ka-desk's own list of Claude Code, git and uv, no version check, and the pointer to `https://github.com/eyalgo/kensaiapp` (`trail/fdr/cycle-5.md` § 2.1; `trail/fdr/cycle-6.md` §§ 2.1 and 2.2). *because* each changes what the owner sees, so none is the CTO's to decide, and each is confirmed for this SRS by the stand-in's answer, not the owner's, which checked it against the owner's answer it cites (`trail/srs/cycle-1.md` § 2.1, letters (a), (b), (d), (e) and (f)). *(re: FR-18, FR-20, FR-21, FR-29, FR-37, FR-65, DR-7, DR-8, DR-10, AC-4, AC-5, AC-8, AC-18, AC-20; PRD source: § Core Features, Finding KensaiApp, Saying what is missing and The project view; § UX Notes, A walk reads as running but its run is dead; § Data & Privacy)*
- **RN-21:** *(added)* FR-20's last two sentences say where a needed tool is looked for: a tool is on the computer when the owner's login shell finds it, however ka-desk was opened, and a file that only offers to install it does not count. *because* an app opened from its icon on macOS is given the bare system `PATH`, not the owner's shell's, so a check made in ka-desk's own environment would call a tool the owner has missing; and macOS's `/usr/bin/git` only offers to install Apple's developer tools until they are there, so it would count git present when it is not (the sources listed in `trail/srs/self_answer-1.md`, read 2026-12-03). The bar is the stand-in's answer, not the owner's, `trail/srs/cycle-1.md` § 2.1, its first addition. *(re: FR-20, AC-5; PRD source: § Core Features, Saying what is missing; § Success Metrics, Says what is missing)*
- **RN-22:** *(added)* NFR-14 writes a line for each move, answer and failure to the operating system's own log, with every field it names readable there, and it is the record of recent days rather than of four weeks. AC-9’s four-week check of role-owned moves is read from the instance’s git history, where each commit that writes the journey carries a line naming its role (`<CORE>/doctrine/governance/commit_format.md`). Its launcher attribution is checked from the owner’s notes, with the system log for recent days (RN-24). AC-10’s and AC-14’s four-week checks use the owner’s own notes. *because* the PRD's § Data & Privacy has ka-desk keep nothing beyond its one setting, which rules out a log file of its own. The macOS log keeps ordinary entries in full for about three days and few past a week, and Apple publishes no figure (as of 2026-12-03, the measurements cited in `trail/srs/self_answer-1.md`), so it cannot carry a four-week bar. macOS shows a value logged from a variable as "private" unless it is marked public, so without the readable-field bar a line could name nothing; NFR-9 still keeps every secret out of every line. The log serves seeing why something failed and whether a move was asked twice (NFR-5). Confirmed by the stand-in's answer, not the owner's, `trail/srs/cycle-1.md` § 2.2. *(re: NFR-14, AC-9, AC-10, AC-14, AC-29; PRD source: § Success Metrics, Moves go through their owner and Never ahead of the disk; § Data & Privacy)*
- **RN-23:** *(added)* FR-32's header reads "Not read yet" for a project the journey server has not given since it was opened and "No journey yet" for a project with no journey. With an old reading on screen it keeps that reading's word, marked old. While the server does not give what waits on the owner, it never reads "Resting", and reads "Walk running" or says the state cannot be shown yet. AC-21 tests each case. *because* "Resting" says that nothing waits and no walk runs, and in each case that is untrue or cannot be known. A project with no journey says so rather than showing an empty one (PRD § UX Notes, A project with no journey; FR-31). ka-desk cannot know the state of a project it has not read. A header reading "Resting" above a part that says what waits cannot be shown yet (FR-29) would contradict that part on the same screen. The PRD's header sentence names the words of its three reference screens and is not a closed list of states (PRD § UX Notes, The header), and the PRD's goal is that the screen tells the truth about the disk (PRD § Goals). The case without what waits reaches released builds, not only those made before the gate: ka-desk follows what each instance's running server gives (NFR-16), and AC-18 tests it against a server lacking each gated capability. Two readings follow from the answer and are stated here. "No journey yet" comes before the waiting count because FR-31 puts the no-journey statement in place of the five parts, so no waiting part is shown. "What waits on the owner" means every kind of item FR-34 counts, so the header does not read "Resting" while any kind is not given, since ka-desk then cannot know that nothing waits. Confirmed by the stand-in's answer, not the owner's, `trail/srs/cycle-2.md` § 2.1, with its two additions; the reasoning is `trail/srs/self_answer-2.md`. *(re: FR-32, AC-21; PRD source: § UX Notes, The header and A project with no journey; § Goals; § Gates & External Dependencies)*

- **RN-24:** *(added)* A launcher start or stop pressed in ka-desk names the owner; an observed launcher without a press in the current session names no initiator. Each running step’s role is named only once the server gives it, never inferred from its name. These properties follow PRD version 7, § Core Features, § UX Notes and § Gates & External Dependencies, on the owner’s answers in `trail/prd/cycle-7.md` §§ 2.1 and 2.3. The stand-in’s answer, not the owner’s, in `trail/srs/cycle-3.md` § 2.1 confirms their full propagation into this SRS. It also confirms owner attribution in the log and started-move data, and server-supplied classification of launcher tools. A start acknowledges a request until the server reads it running; a stop acknowledges a request until the server reads it ended. Refusals stay refusals. AC-9 uses the owner’s notes for four-week launcher attribution because starting or stopping a launcher need not itself write a journey commit; the existing notes and recent system log avoid adding retained data. The server’s launcher contract describes starts and stops separately from role-owned moves (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, module description, as of 2026-12-03). *(re: §§ 1, 2, 5; FR-25, FR-42, FR-44, FR-47, FR-49, FR-52; NFR-14, NFR-15; DR-4, DR-6; AC-9, AC-10, AC-29, AC-30; RN-10, RN-22; PRD source: § Core Features, Every journey move from the screen and Which role ran it; § Success Metrics, Moves go through their owner and Never ahead of the disk; § Gates & External Dependencies)*
- **RN-25:** The resting exception follows PRD version 7, § Core Features, The project view, and § UX Notes, Readable for everyone who uses it. Its source is the owner’s answer in `trail/prd/cycle-7.md` § 4.1. Only when nothing waits and no walk runs does the waiting part disappear and the next move lead, including the first keyboard stop. Every other empty part keeps its place. *(added)* FR-30 and AC-11 apply the existing protection from long seed and trail lists to the visible leading parts in that state, because an absent waiting part cannot occupy screen space. An unavailable waiting part is not empty, so FR-29 and FR-32 still prevent treating an unknown state as resting. *(re: FR-24, FR-29, FR-30, FR-61; § 5.1; AC-11, AC-24; PRD source: § Core Features, The project view; § UX Notes, Resting, no seed picked and Readable for everyone who uses it)*

---

## Open Questions

- [OPEN: FR-45 keeps a move unoffered between its press and the journey server first reporting its run. A run that dies before the server ever reports it would leave the move unoffered until ka-desk restarts, because ka-desk keeps no started move between runs (FR-47) and FR-46 only shows how long ago it was asked for. Whether the server can tell ka-desk which run a press started, so that the window ends when that run does, is the SDD's to settle against the server and the PRD's gate list; NFR-5 is the bar it must meet.]

- [OPEN: The UXD’s UX-I1 and UX-S4 name a running step’s role without FR-25’s gate, and UX-S3, UX-F4 and UX-I14 still keep the empty waiting part first on a resting project. The CDO’s next UXD fold must reconcile these collisions against PRD version 7, § Core Features and § Gates & External Dependencies. The resting choice is the owner’s answer in `trail/prd/cycle-7.md` § 4.1; no new owner decision is requested here.]
