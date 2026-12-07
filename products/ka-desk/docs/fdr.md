# FDR — ka-desk

**Status:** Settled
**Owner:** Principal PM
**Version:** 14 — background animations quiet down while continuing when attention is needed. The reference baseline includes soft water edges and permits improvements that preserve it; pause, reduced motion and the owner's visual sign-off remain decisive.
**Inputs read:** PRD Settled (8), no companion · SRS Settled (6), no companion · SDD Draft (4), with its unanswered cut call in `SDD_open_issues.md` § 3.2 · Finish line no status line · project card no status line · project-setup answers in `trail/prd/cycle-1.md` and owner clarification in `trail/prd/cycle-8.md` no status line · proposal `docs/proposals/2026-11-19_kensaiapp-management-app/brief.md` Proposed and its `material/`, including the three reference screens, no status line · FDR Settled (13), the baseline · answered FDR companion, `fdr_decisions.md` and FDR trails through `cycle-12.md` and `self_answer-6.md` no status line · project doctrine no status line, stamped templates with no added rule · writing bar Settled (1.2.1) · siblings read for collisions: UXD Settled (5), CONTENT Settled (2), DESIGN Draft (4) with `DESIGN_open_issues.md` § 1.2, NFDR Settled (2), architecture companion no status line

> The FDR is the product's **behavioural contract**: what the product does, and the product decisions
> every change after it is built against. It is written once per product from the PRD, the project's
> finish line and the documents the project card's `Source material:` line names, and from the SRS
> and the SDD where the product has them. Where a rule needs a decision that none of those documents
> states, the Principal PM writes it into the decisions document, `fdr_decisions.md`. The FDR is read
> cold by the Principal Architect (ADR / NFDR), the PM, the Product Owner specifying a change, and the
> QA seat deriving acceptance. It is updated in place with versioning (bump the line above on each
> material change). Every delta in a revision traces to an owner answer or directive, or to a change
> in one of the documents the FDR was written from.
> **Keep the *how* out.** Module names, layer names, file paths, class and method names, protocols and
> data-structure design belong to the SDD and to the Principal Architect's ADR;
> `<CORE>/../skills/principal-pm/.claude/skills/product-fdr/prompts/rich.md` § The altitude test owns the test that draws the line.
> **Every entry carries a stable typed ID** — `R-n` a rule, `PD-n` a product decision, `OOS-n` an
> out-of-scope entry, `RN-n` a review note — so an acceptance criterion, a change spec, or a later
> revision cites one entry rather than a paragraph. An ID is never reused and never renumbered.
> **Every rule and product decision carries an inline trace tag** naming the document it traces to
> and where in it. The document is one the Principal PM read — `*(traces to: SRS § 3.1 FR-2)*`,
> `*(traces to: PRD § Core Features)*`, `*(traces to: SDD § 4)*` — or the decisions document, whose
> tag names the entry: `*(traces to: fdr_decisions.md D-<n>)*`.
> Omit a section only when it genuinely does not apply; do not pad one to fill it.

---

## Description

This document states what ka-desk must do, rule by rule, so that each rule can be tested on the built
app. ka-desk is the app a KensaiApp owner runs their projects from. It opens on one project and shows
that project's journey as it stands on disk: what waits on the owner, what is running, where the
project stands, what comes next and what was walked. The owner makes every journey move from that
screen. A role carries out the moves it owns; the owner starts or stops their own launchers through
the journey server (PRD § Core Features, Every journey move from the screen). A journey is a project's work
moving toward its finish line, and `<CORE>/docs/michi_agari.md` defines it. ka-desk reads the journey
and asks for moves only through KensaiApp's journey server, the program that reads a project's journey
as data and starts its moves (PRD § Dependencies / Integrations).

The surface uses six plain words, and every rule below uses them in the PRD's meaning: seed, station,
change, walk, finish line and trail (PRD, the table under its opening note). A **journey move** is a
step that changes a project's journey, such as picking a seed, opening a station, or starting or
stopping a walk. A **role** is the KensaiApp seat that owns a move, such as the PM (the project
manager seat that picks seeds and opens stations). An instance's **KensaiApp core** is the set of
KensaiApp's shared tools and rules that the instance reads. A **host** is an instance that holds a core
of its own. A **satellite** is an instance that reads a host's core, and names that core on the
`CORE=` line of its `.env` file (PRD, the note on hosts and satellites above its Blurb).

---

## Rules

### Starting and opening a project

- **R-1:** ka-desk must open in a window of its own rather than in a browser tab. *(traces to: PRD § Scope (In))*
- **R-71:** On macOS, the owner must be able to install ka-desk from its installer, published on the workshop's GitHub releases. *(traces to: PRD § Success Metrics, Installed and opened as an app; PRD § Dependencies / Integrations)*
- **R-72:** Once installed, ka-desk must open from its icon. *(traces to: PRD § UX Notes, The path end to end)*
- **R-73:** No step of installing ka-desk or opening it may use a terminal. *(traces to: PRD § Success Metrics, Installed and opened as an app)*
- **R-74:** A new version of ka-desk must be installed the same way, from its own installer. ka-desk must never look for a new version of itself. *(traces to: PRD § UX Notes, The path end to end; PRD § Out of Scope, It does not update itself)*
- **R-75:** ka-desk must install nothing on the computer apart from itself: neither KensaiApp nor anything KensaiApp needs to run. *(traces to: PRD § Out of Scope, It installs nothing but itself; PRD § Success Metrics, Says what is missing)*
- **R-2:** On start, ka-desk must open on the project that was open when it last closed. *(traces to: PRD § UX Notes, The path end to end)*
- **R-3:** If the project that was open last no longer exists, ka-desk must open on the list of projects instead of on a project view. *(traces to: PRD § Core Features, Project switcher)*
- **R-4:** On first use, the list of instances must be empty, and the screen must offer to add an instance by choosing its folder. *(traces to: PRD § UX Notes, The states the owner lands in, First use)*
- **R-89:** On first use, beside the offer to add an instance, the screen must point to KensaiApp's public repository, `https://github.com/eyalgo/kensaiapp`, as the place to get KensaiApp. *(traces to: PRD § UX Notes, The states the owner lands in, First use; `trail/fdr/cycle-4.md` § 1.1; `trail/fdr/cycle-7.md` § 3.1)*

### The project switcher

- **R-5:** The switcher must list each instance the owner added, and under each instance, its projects. *(traces to: PRD § Core Features, Project switcher)*
- **R-6:** The project list for an instance must come from the journey server. Until the server gives that list, the switcher shows each instance with a note that its projects cannot be listed yet. *(traces to: fdr_decisions.md D-8; PRD § Gates & External Dependencies)*
- **R-7:** Choosing a project in the switcher must open the project view on that project. *(traces to: PRD § Key Use Cases, 5)*
- **R-8:** The switcher must be reachable from the header of the project view. *(traces to: PRD § UX Notes, The path end to end)*
- **R-9:** Adding an instance must only add its folder to the list. It must not create an instance. *(traces to: PRD § Core Features, Project switcher)*
- **R-112:** Adding an instance must change nothing in its folder. *(traces to: SRS § 3.2 FR-8)*
- **R-10:** A folder counts as an instance only when the journey server accepts it as an instance root. *(traces to: fdr_decisions.md D-1)*
- **R-11:** An instance whose folder is gone, or whose folder is not an instance by R-10, must stay in the list marked as missing until the owner removes it. *(traces to: PRD § Core Features, Project switcher)*
- **R-12:** The owner must be able to remove any instance from the list. Removing it changes nothing in its folder. *(traces to: PRD § Core Features, Project switcher)*

### What ka-desk keeps on the owner's computer

- **R-13:** ka-desk must keep exactly these things between runs, on the owner's computer: the list of instances and which project was open last. The list holds, for an instance, the core folder R-82 keeps for it. *(traces to: PRD § Data & Privacy)*
- **R-14:** When that stored setting is deleted, the next start must behave as first use (R-4). *(traces to: PRD § Data & Privacy)*
- **R-76:** When the stored setting is there but ka-desk cannot read it, because it is damaged or in a shape ka-desk does not know, ka-desk must start as on first use (R-4). *(traces to: `trail/fdr/cycle-3.md` § 3.2)*
- **R-77:** Before replacing an unreadable setting, ka-desk must set that file aside with its contents unchanged. It must never overwrite it, nor any file set aside on an earlier start; failed preservation follows R-113. *(traces to: `trail/fdr/cycle-3.md` § 3.2; SDD § 4, CTO conditions)*
- **R-78:** On the start that sets the file aside, the screen must say that the saved list of instances could not be read. It must show the path where the old file now is, with a control that copies it. *(traces to: `trail/fdr/cycle-3.md` § 3.2; PRD § Core Features, Paths, not documents)*
- **R-113:** If setting aside an unreadable setting fails, ka-desk must keep the original untouched, report that failure and prevent saving over it. *(traces to: SDD § 4, CTO conditions)*
- **R-114:** ka-desk must never load only the readable part of an unreadable setting. *(traces to: SDD § 4, CTO conditions)*

### Finding each instance's KensaiApp

- **R-79:** ka-desk must find an instance's KensaiApp core from the instance itself. A host's core is the one it holds. A satellite's core is the folder that the `CORE=` line of its `.env` file names. *(traces to: PRD § Core Features, Finding KensaiApp; PRD, the note on hosts and satellites above its Blurb)*
- **R-110:** A `CORE=` line counts only when the folder it names can serve as a KensaiApp core. When it names a folder that cannot, R-79 finds no core for that instance. *(traces to: SRS § 6 DR-9)*
- **R-80:** An instance whose core ka-desk finds by R-79 must open without the owner being asked where KensaiApp is. *(traces to: PRD § Success Metrics, Finds KensaiApp by itself)*
- **R-96:** When R-79 finds an instance's core, ka-desk must use that core, even where a core folder the owner chose is kept with the instance by R-82. *(traces to: fdr_decisions.md D-15)*
- **R-81:** When ka-desk cannot find an instance's core by R-79, and R-82 keeps no core folder for that instance, the screen must ask the owner to choose the folder of that instance's core. *(traces to: PRD § UX Notes, The states the owner lands in, An instance's KensaiApp cannot be found)*
- **R-82:** A core folder the owner chose for an instance must be kept with that instance in the list of instances. On later runs, ka-desk must use it for that instance without asking the owner again. *(traces to: PRD § Core Features, Finding KensaiApp; PRD § Data & Privacy)*
- **R-83:** When ka-desk cannot use the folder the owner chose as that instance's KensaiApp core, the screen must say so and ask again. *(traces to: fdr_decisions.md D-11)*
- **R-94:** When R-79 finds no core for an instance and the core folder R-82 keeps for it is gone or unusable, the screen must ask the owner to choose the instance's core again. *(traces to: fdr_decisions.md D-14)*
- **R-95:** A core folder the owner chooses for an instance must replace the core folder kept with that instance before. *(traces to: fdr_decisions.md D-14)*
- **R-101:** ka-desk must look for KensaiApp only as the core of an instance in its list, by R-79 and R-82. *(traces to: `trail/fdr/cycle-7.md` § 3.1; PRD § Core Features, Saying what is missing; SRS § 3.3 FR-19)*

### Saying what is missing

- **R-84:** When a tool on the list R-87 names is not on the computer, the screen must say so and name each tool that is missing. *(traces to: PRD § Core Features, Saying what is missing; PRD § Success Metrics, Says what is missing; `trail/fdr/cycle-7.md` § 3.1)*
- **R-85:** For each missing thing the screen names, it must point to how to get that thing. *(traces to: PRD § Core Features, Saying what is missing)*
- **R-97:** The screen that asks the owner to choose an instance's core, by R-81, R-83 or R-94, must point to KensaiApp's public repository, `https://github.com/eyalgo/kensaiapp`, as the place to get KensaiApp. *(traces to: `trail/fdr/cycle-4.md` § 1.1; `trail/fdr/cycle-7.md` § 3.1; PRD § UX Notes, The states the owner lands in, An instance's KensaiApp cannot be found)*
- **R-98:** For each missing tool on the list R-87 names, the pointer R-85 shows must lead to KensaiApp's public repository, `https://github.com/eyalgo/kensaiapp`. *(traces to: `trail/fdr/cycle-5.md` § 2.1)*
- **R-86:** While anything R-84 names is missing, no move and no answer may be offered. *(traces to: PRD § UX Notes, The states the owner lands in, KensaiApp, or what it needs, is missing)*
- **R-87:** The things KensaiApp needs to run must be the tools on a list ka-desk holds itself. ka-desk must not take that list from KensaiApp's doctor check. *(traces to: `trail/fdr/cycle-5.md` § 2.1)*
- **R-99:** The list R-87 names must hold exactly these tools: Claude Code, git and uv. The screen must name each missing one by its name on the list. *(traces to: fdr_decisions.md D-17)*
- **R-100:** A tool on the list counts as missing only when it is not on the computer. A tool that is there at an older version must not be named as missing. *(traces to: fdr_decisions.md D-18)*
- **R-106:** A tool on the list counts as on the computer when the owner's login shell finds it, whether or not ka-desk was opened from its icon. *(traces to: SRS § 3.4 FR-20)*
- **R-107:** A file that only offers to install a tool on the list, as macOS's git does before Apple's developer tools are installed, must not count as that tool. *(traces to: SRS § 3.4 FR-20)*
- **R-88:** When ka-desk can tell that something R-84 names is missing, the screen must show that state, not the state where the journey server cannot be reached (R-50). *(traces to: fdr_decisions.md D-13)*

### The project view and its order

- **R-15:** The view must show one project in five parts, except when resting (R-115). Their prominence order is: what waits on the owner; what is running now; where the project stands; what comes next; what was walked. *(traces to: PRD § Core Features, The project view; SRS § 3.5 FR-24)*
- **R-115:** When the journey server establishes that nothing waits and no walk runs, the waiting part must be hidden and the next move must take first place. Missing waiting information must never count as resting. *(traces to: SRS § 3.5 FR-24, FR-29, FR-32)*
- **R-16:** "What is running now" must show the change in flight and the step of its chain it is on now. The step shown must change as the run moves to the next step. *(traces to: PRD § Key Use Cases, 2; PRD § Core Features, The project view)*
- **R-116:** While an owner's launcher runs, the screen must name each running step's role only when the journey server gives it. Until then, it must show the step without inferring a role from its name. *(traces to: SRS § 3.5 FR-25; PRD § Gates & External Dependencies)*
- **R-105:** "What is running now" must show every step of the running change's chain, in order, with the step it is on now marked among them. *(traces to: SRS § 3.5 FR-25; PRD § Key Use Cases, 2)*
- **R-17:** "Where the project stands" must show the finish line, the open station with its reached-when, and the seed being worked with its list of stations. *(traces to: PRD § Key Use Cases, 3)*
- **R-18:** "What comes next" must show the seeds nobody has picked yet, each by name. *(traces to: PRD § Core Features, The project view)*
- **R-19:** "What was walked" must show the trail's seeds, stations and changes, each by name. *(traces to: PRD § Core Features, The project view)*
- **R-20:** A part with nothing in it must keep its place and say in words that it is empty, except the resting project's hidden waiting part (R-115). *(traces to: SRS § 3.5 FR-29)*
- **R-21:** A part the journey server does not give yet must keep its place and say that it cannot be shown yet. It must never show as empty. *(traces to: fdr_decisions.md D-3)*
- **R-22:** With 28 unpicked seeds and 79 trail stations, the first three parts must be on screen without scrolling. When resting, this covers the next move and remaining parts before the seeds and trail. *(traces to: PRD § Success Metrics, Readable at both sizes; SRS § 3.5 FR-30)*
- **R-23:** On a project of any size, every seed and every trail entry must be reachable by its name from the project view. *(traces to: PRD § Success Metrics, Readable at both sizes)*
- **R-108:** At any project size, seeds and trail must never push the first three parts off screen. When resting, this protects the next move and remaining parts before the seeds and trail. *(traces to: SRS § 3.5 FR-30)*
- **R-24:** When a project has no journey, the project view must say that the project has no journey yet, instead of showing five empty parts. *(traces to: PRD § UX Notes, The states the owner lands in, A project with no journey)*

### The header

- **R-25:** The header must always show the instance, the project and the project's state in a few words. *(traces to: PRD § UX Notes, The header)*
- **R-26:** The state words must be the first of these that holds: "Not read yet" when the journey server has not given the project's journey since the project was opened; "No journey yet" when the project has no journey (R-24); "<n> waiting on you" when at least one item waits; "Walk running" when a walk runs; otherwise "Resting". *(traces to: fdr_decisions.md D-2; SRS § 3.5 FR-32; `trail/fdr/cycle-8.md` § 2.1)*
- **R-102:** With an old reading of the project on screen (R-50), the header must keep that reading's state words, marked as old. It must not fall back to "Not read yet". *(traces to: SRS § 3.5 FR-32; `trail/fdr/cycle-8.md` § 2.1)*
- **R-103:** While the journey server gives some of the four kinds of waiting item R-27 counts and not others, "<n> waiting on you" must count the waiting items of the kinds it gives. *(traces to: fdr_decisions.md D-2; `trail/fdr/cycle-8.md` § 2.1)*
- **R-104:** While the journey server does not give one or more of the kinds of waiting item R-27 counts, the header must never read "Resting". With no item of the given kinds waiting, it must read "Walk running" when a walk runs, and otherwise say in words that the project's state cannot be shown yet. *(traces to: SRS § 3.5 FR-32; fdr_decisions.md D-2; `trail/fdr/cycle-8.md` § 2.1)*

### What waits on the owner

- **R-27:** Four kinds of item count as waiting on the owner: a step that stopped with a question; a walk shown as gone by R-52; a move that ended in a choice only the owner makes; and a definition document of the project whose open-questions file waits on the owner. *(traces to: PRD § Core Features, What waits on the owner; `trail/fdr/cycle-1.md` § 2.4)*
- **R-28:** A definition document counts as waiting only while its open-questions file exists beside it and holds at least one item with no answer yet. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-29:** A waiting definition document must show which document it is, how many items wait, and the path of its open-questions file. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-30:** A waiting definition document must leave the list when its items are all answered or its open-questions file is gone. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-31:** When anything waits, opening the project must show the waiting item as the most prominent thing on the screen, with no scrolling and no click. *(traces to: PRD § Success Metrics, What waits is first)*
- **R-32:** When several items wait, they must be ordered by kind: stopped questions first, then gone walks, then choices, then definition documents. Within a kind, the oldest comes first. *(traces to: fdr_decisions.md D-4; fdr_decisions.md D-9)*
- **R-33:** A waiting choice must be shown with the move that makes it, where the journey server offers that move. A waiting definition document is answered in its file, outside ka-desk. *(traces to: fdr_decisions.md D-7)*

### Answering a stopped question in the app

- **R-34:** The owner must be able to read a stopped step's question on the screen and write the answer there. *(traces to: PRD § Core Features, Answering in the app)*
- **R-35:** A written answer must travel through the journey server to the role that asked. ka-desk never writes the answer into a file. *(traces to: PRD § Core Features, Answering in the app)*
- **R-36:** An answer must be offered only while the question still stands on disk. *(traces to: PRD § Core Features, Answering in the app)*
- **R-37:** Once sent, the answer must show as sent to the role that asked. It must show as taken only when the disk shows it taken. *(traces to: PRD § Core Features, Answering in the app)*
- **R-38:** If the question was answered elsewhere meanwhile, or the role refuses the answer, the screen must say which of the two happened and keep the text the owner wrote. *(traces to: PRD § Core Features, Answering in the app)*

### Journey moves

- **R-39:** The project view must offer every journey move the journey server can ask for on that project. *(traces to: PRD § Scope (In); PRD § Core Features, Every journey move from the screen)*
- **R-40:** A role-owned move must be worded as asking that role, in the form "Ask the <role> to <move>", such as "Ask the PM to pick". *(traces to: SRS § 3.8 FR-42)*
- **R-117:** Starting or stopping an owner's launcher must read in the owner's voice, such as "Stop the walk". ka-desk must identify launcher actions from the server's offered tool, never a local list of launchers. *(traces to: SRS § 3.8 FR-42; § 4.6 NFR-15)*
- **R-41:** A move must be offered only when the journey server says the journey can take it now. ka-desk never works this out from the journey's files itself. *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-42:** After a role-owned move is acknowledged, the screen must say it was asked for and name the role carrying it out. After the move, the screen must name that role. *(traces to: SRS § 3.8 FR-44, FR-49)*
- **R-118:** An acknowledged launcher start or stop pressed in the current ka-desk session must name the owner as having asked for it. It must not attribute that request to a role. *(traces to: SRS § 3.8 FR-44, FR-49)*
- **R-119:** A launcher must show as running only after the journey server reads it running. A stop must show done only after the server reads it ended. An acknowledgment alone must establish neither state. *(traces to: SRS § 3.8 FR-44)*
- **R-43:** A started move must show as done only when the journey read from the disk shows it done. *(traces to: PRD § Success Metrics, Never ahead of the disk)*
- **R-44:** While a started move is not yet shown done on disk, the same move must not be offered again while the journey server says a run for that move is going, nor between the press and the server first reporting that run, so one press cannot start two runs. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for; SRS § 3.8 FR-45; `trail/fdr/cycle-4.md` § 2.4)*
- **R-45:** While a started move is not yet shown done on disk, the screen must show how long ago it was asked for. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **R-90:** ka-desk must keep no record of a started move between runs. Whether a move asked for before ka-desk opened still has a run going must come only from the journey server. *(traces to: `trail/fdr/cycle-3.md` § 3.1; PRD § Data & Privacy)*
- **R-91:** When ka-desk opens a project and the journey server reports a role-owned move's run still going, that move must show as started, with its role. It must not be offered. *(traces to: SRS § 3.8 FR-47)*
- **R-120:** A launcher found running without a press in the current session must show as running with no initiator named. A launcher stopped elsewhere must show as stopped with no initiator named. *(traces to: SRS § 3.8 FR-47, FR-49)*
- **R-92:** A move must be offered only while the journey server can say whether a run for that move is still going. *(traces to: PRD § Gates & External Dependencies; `trail/fdr/cycle-3.md` § 3.1)*
- **R-93:** For a run found going when the project opens, whether a role-owned move or a launcher, the screen must show how long ago its run started. *(traces to: SRS § 3.8 FR-47; `trail/fdr/cycle-4.md` § 2.1)*
- **R-47:** When the journey server refuses a move, the screen must say so, give the reason the server gave, and show the journey unchanged. *(traces to: PRD § UX Notes, The states the owner lands in, A move was refused)*
- **R-121:** If a lost connection leaves a move or answer's acceptance unknown, the screen must say its result is unknown. It must never claim that request started, completed or was refused. *(traces to: SDD § 3, Request lifecycle and capability gates)*
- **R-122:** An uncertain request must remain unavailable until the journey server reconciles it. ka-desk must offer no retry that could duplicate it, and must never replay a request after timeout, disconnection or process restart. *(traces to: SDD § 3, Request lifecycle and capability gates)*

### Live, and true to the disk

- **R-48:** A change to the project's journey on disk must appear on the screen without the owner reloading. *(traces to: PRD § Core Features, Live; PRD § Goals)*
- **R-49:** ka-desk must never write a file inside a journey folder. *(traces to: PRD § Success Metrics, Moves go through their owner; PRD § Out of Scope)*
- **R-111:** An answer from the journey server that is not complete, or not of the shape the server declares for it, must not be used. The part it would fill shows as old (R-50) or as not shown yet (R-21), never as empty and never as a guess. *(traces to: SRS § 6 DR-8)*
- **R-123:** A late server reply must never replace a different project's display or restore an action that a later reading withdrew. *(traces to: SDD § 3, Reading, switching and recovery)*
- **R-124:** Live updates must preserve text the owner is entering and focus on a control that remains available. When a focused control disappears, focus must move to a reachable replacement. *(traces to: SDD § 4, CDO conditions)*
- **R-125:** Answer drafts and drop reasons must stay with their instance, project and item for the current session, independently of whether their controls remain displayed. They must never persist across app runs. *(traces to: SDD § 3, What is held)*

### When something goes wrong

- **R-50:** When the journey server cannot be reached, the screen must say so and keep the last reading visible, marked as old. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*
- **R-51:** While the journey server cannot be reached, no move and no answer may be offered. When it answers again, they return subject to eligibility and uncertain-request exclusion (R-41, R-122). *(traces to: PRD § UX Notes, The journey server cannot be reached; SDD § 3, Request lifecycle and capability gates)*
- **R-52:** A walk that reads as running on disk must show as gone exactly when KensaiApp's own check finds none of the walk's launches alive. *(traces to: PRD § UX Notes, The states the owner lands in, A walk reads as running but its run is dead; `trail/fdr/cycle-1.md` § 2.4)*
- **R-69:** A walk shown as gone must be listed under what waits on the owner, and must not be shown under what is running now. *(traces to: PRD § UX Notes, The states the owner lands in, A walk reads as running but its run is dead; `trail/fdr/cycle-1.md` § 2.4)*
- **R-70:** The check R-52 names must come from the journey server. ka-desk never checks a launch itself. *(traces to: `trail/fdr/cycle-1.md` § 2.4; PRD § Assumptions)*

### Paths, not documents

- **R-53:** Where the screen points at a file, such as a halt report, a change request or a trail entry, it must show the file's path and a control that copies it. *(traces to: PRD § Core Features, Paths, not documents)*
- **R-54:** ka-desk must never display a file's contents. *(traces to: PRD § Core Features, Paths, not documents; PRD § Out of Scope)*

### Words on the surface

- **R-55:** The surface must use the six plain words: seed, station, change, walk, finish line and trail. *(traces to: PRD § Core Features, Plain words)*
- **R-56:** The surface must never show the journey model's Japanese names, except on a page that explains the model. *(traces to: PRD § Core Features, Plain words)*

### Motion

- **R-57:** With motion on, a change of state must be shown as a movement, never as a silent redraw. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **R-58:** With motion enabled, what waits on the owner must be the most prominent moving thing on the screen. *(traces to: SRS § 3.10 FR-57; PRD § UX Notes, Motion is part of the product)*
- **R-127:** With motion enabled and something waiting on the owner, other animations must become quieter than the same animations with nothing waiting, while their motion remains observable. Pause or reduced motion stops them under R-59 and R-60. *(traces to: SRS § 3.10 FR-66, § 8 AC-31; PRD § UX Notes, Motion is part of the product)*
- **R-59:** One control must pause all motion. With it on, nothing on the screen moves on its own. *(traces to: PRD § Core Features, Motion that can be stopped; PRD § Success Metrics, Motion can be stopped)*
- **R-60:** With the operating system's reduced-motion setting on, nothing on the screen moves on its own. *(traces to: PRD § Success Metrics, Motion can be stopped)*
- **R-61:** With motion stopped by either R-59 or R-60, a change of state must still be marked, without movement and with its word beside it. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **R-126:** Motion must never delay an action or hide focus. A change to the operating system's reduced-motion setting must take effect while ka-desk runs, and turning pause off must not override that setting. *(traces to: SDD § 4, CDO conditions)*

### Readable and usable by keyboard

- **R-62:** A colour must never carry a meaning alone. The word for that meaning must be beside it. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-63:** Text must keep a contrast of at least 4.5 to 1 against what is behind it. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-64:** Every move and every answer must be possible with the keyboard alone. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-65:** Keyboard focus must always be visible. Its first stop on the project view must be what waits on the owner, or the next move when the project is resting (R-115). *(traces to: SRS § 3.10 FR-61)*
- **R-109:** The keyboard focus must move through the project view in the order of the screen. *(traces to: SRS § 3.10 FR-61; PRD § UX Notes, Readable for everyone who uses it)*

### Network

- **R-66:** The only thing ka-desk fetches from the network must be its two typefaces. *(traces to: PRD § Data & Privacy)*
- **R-67:** With no network, ka-desk must stay fully usable, showing fallback typefaces. *(traces to: PRD § UX Notes, The states the owner lands in, No network)*

### What the journey server does not give yet

- **R-68:** A part of the project view, or a move, that needs something the journey server does not give must not be offered. Every other part and move must work without it. *(traces to: PRD § Gates & External Dependencies)*

---

## Product decisions

- **PD-1:** ka-desk reads a project's journey, follows a running change and asks for every move only through KensaiApp's journey server. It runs no journey reader and no launcher of its own, and holds no second copy of the journey's rules. *(traces to: PRD § Dependencies / Integrations; PRD § Core Features, Every journey move from the screen; PRD § Assumptions)*
- **PD-2:** The journey server is the one way in, and no replacement for it is promised. Where ka-desk depends on it, nothing is built to swap it for another source. *(traces to: PRD § Assumptions; PRD § Risks, One way in)*
- **PD-3:** ka-desk writes nothing inside a journey folder. Role-owned moves go through their role; the owner starts or stops their own launchers through the journey server. *(traces to: SRS § 3.9 FR-52; PRD § Success Metrics, Moves go through their owner)*
- **PD-4:** ka-desk has no database and no user accounts. The journey on disk is the only state, apart from the one local setting R-13 names. *(traces to: PRD § Out of Scope; PRD § Data & Privacy)*
- **PD-5:** Nothing about the owner's projects leaves the owner's computer. *(traces to: PRD § Data & Privacy)*
- **PD-6:** ka-desk serves one owner, on that owner's own computer, in English only. *(traces to: PRD § Scope (In); PRD § UX Notes, Language; PRD § Out of Scope)*
- **PD-7:** The three reference screens in `docs/proposals/2026-11-19_kensaiapp-management-app/material/` are the expected baseline for ka-desk's experience, including the water strokes' soft edges where written material conflicts. Improvements that preserve that baseline are welcome. The UXD states the experience and the design language records the visual call, both from that baseline; neither departs from it without the owner's word. This document restates neither. Whether the running app's depth and motion meet the expected baseline requires the owner's visual sign-off; no automatic check replaces it. *(traces to: PRD § UX Notes, The look is the approved look; PRD § Success Metrics, Shows the design; SRS § 7 C-8, § 8 AC-13)*
- **PD-8:** ka-desk is not sold. Its installer is published free on the workshop's GitHub releases, where anyone can download it. It is built for its one owner and promises nothing to anyone else. *(traces to: PRD § Out of Scope, Not sold, and made for one owner)*
- **PD-9:** ka-desk runs on macOS, from a ready installer. *(traces to: PRD § Scope (In))*
- **PD-10:** The installer carries no paid signing identity. The first time ka-desk is opened, macOS warns about an app from an unknown developer, and the owner lets ka-desk open once by hand. *(traces to: PRD § UX Notes, The path end to end; PRD § Assumptions, What it costs)*
- **PD-11:** ka-desk adds no running cost of its own. *(traces to: PRD § Assumptions, What it costs; SRS § 7 C-7)*
- **PD-12:** Presentation and motion must be replaceable independently of journey display and request rules. Neither replacement may redefine those rules. *(traces to: SDD § 3, The parts and The seams)*
- **PD-13:** Local settings storage, core discovery and native services must be replaceable independently of instance selection and request behavior. Replacing them must preserve what the owner keeps, sees and can do. *(traces to: SDD § 3, The seams)*
- **PD-14:** Communication with KensaiApp's journey server must be replaceable independently of display and request behavior. This promises no replacement journey source (PD-2). *(traces to: SDD § 3, The seams; § 9 TO-1)*

---

## Out of scope

- **OOS-1:** A visual editor for a chain's steps — in KensaiApp, programs decide which step runs next. *(traces to: PRD § Out of Scope)*
- **OOS-2:** Reading a document's contents in the app — ka-desk shows a path (R-53, R-54). *(traces to: PRD § Out of Scope)*
- **OOS-3:** Creating instances or projects. *(traces to: PRD § Out of Scope)*
- **OOS-4:** A view of a whole instance — an instance is only a list to switch project from. *(traces to: PRD § Out of Scope)*
- **OOS-5:** A way in for a newcomer who brings an existing app and its issues. *(traces to: PRD § Out of Scope)*
- **OOS-6:** More than one user. *(traces to: PRD § Out of Scope)*
- **OOS-7:** Notifications outside ka-desk's own window — KensaiApp already messages the owner when a launched run stops. *(traces to: PRD § Out of Scope)*
- **OOS-8:** Use away from the owner's computer: no phone and no remote access. *(traces to: PRD § Out of Scope)*
- **OOS-9:** Answering a definition document's open questions inside ka-desk — it shows the file's path (R-29, R-33). *(traces to: PRD § Core Features, What waits on the owner; fdr_decisions.md D-7)*
- **OOS-10:** Any part of the bigger app that the PRD does not yet hold. The finish line is the PRD as it stands, and a new part is added to the PRD first. *(traces to: `system/projects/ka-desk/finish_line.md` § A new part goes into the PRD first, and this file follows)*
- **OOS-11:** A way for the owner to clear a started move's mark by hand. A started move whose run died is offered again once the journey server says no run for it is going and the journey can take it, whether or not ka-desk restarted (R-41, R-44). *(traces to: `trail/fdr/cycle-1.md` § 2.3; `trail/fdr/cycle-4.md` § 2.4)*
- **OOS-12:** Updating itself, or looking for a new version — a new version is installed from its own installer (R-74). *(traces to: PRD § Out of Scope, It does not update itself)*
- **OOS-13:** Installing KensaiApp, or anything KensaiApp needs — ka-desk names what is missing and how to get it (R-84, R-85). Helping install KensaiApp is a later part of the bigger app. *(traces to: PRD § Out of Scope, It installs nothing but itself)*
- **OOS-14:** Windows and Linux — this version is built and measured on macOS only (PD-9). Each is a later part of the bigger app, added to the PRD when it is wanted. *(traces to: PRD § Out of Scope, No Windows and no Linux in this version)*
- **OOS-15:** A state of its own for KensaiApp being missing from the computer — ka-desk looks for KensaiApp only as the core of an instance in its list (R-101). Where it finds none, it asks the owner for that instance's core (R-81), and the pointer to KensaiApp shows there and on first use (R-89, R-97). *(traces to: `trail/fdr/cycle-7.md` § 3.1; PRD § UX Notes, The states the owner lands in, Something KensaiApp needs is missing)*
- **OOS-16:** A surface that other programs can call — ka-desk is used only through its own window. *(traces to: SRS § 5.2)*
- **OOS-17:** Implementing missing journey-server capabilities inside ka-desk. The affected behavior stays gated until the server supplies it (R-68). *(traces to: SDD § 12, What this design is not; PRD § Gates & External Dependencies)*

---

## Examples

| Input / Scenario | Expected behaviour | Rule |
|---|---|---|
| A specs step stops with a question while a walk runs | The question leads the screen, the header reads "1 waiting on you", and the running step is second | R-15, R-26, R-31 |
| A walk is gone and a document's open questions wait | The gone walk is listed above the document | R-32 |
| ka-desk opens a project, and the journey server has not yet given that project's journey | The header reads "Not read yet" | R-26 |
| The owner opens a project that has no journey | The project view says the project has no journey yet, and the header reads "No journey yet" | R-24, R-26 |
| A walk runs, then the journey server stops | The header keeps "Walk running", marked as old, and does not read "Not read yet" | R-50, R-102 |
| The journey server gives every kind of waiting item except waiting definition documents; nothing of the kinds it gives waits, and no walk runs | The header says the project's state cannot be shown yet, never "Resting" | R-104 |
| The journey server gives every kind of waiting item except waiting definition documents; one stopped question waits | The header reads "1 waiting on you" | R-26, R-103 |
| A walk runs with a change on its fourth of seven steps | "What is running now" shows the seven steps in order, with the fourth marked as the one the change is on | R-16, R-105 |
| A seed is picked, so "pick a seed" cannot be taken now | No "Ask the PM to pick" is offered, because the journey server does not say the journey can take it | R-41 |
| The journey server does not yet say whether any move can be taken now | No move is offered at all; the rest of the screen still works | R-41, R-68 |
| The owner presses "Ask the PM to pick"; the PM's run has not yet written the pick | The screen says the PM was asked and how long ago; the move is not offered again; the seed shows picked only once the disk shows it | R-42, R-43, R-44, R-45 |
| The owner presses "Ask the PM to pick", and the journey server has not yet reported the PM's run, so it says no run for the pick is going | "Ask the PM to pick" is not offered again | R-44 |
| The PM's run for "Ask the PM to pick" died before writing the pick, and ka-desk stays open | Once the journey server says no run for the pick is going, "Ask the PM to pick" is offered again if the server says the journey can take it; ka-desk gives no way to clear the mark by hand | R-41, R-44, OOS-11 |
| The owner asks the PM to pick, closes ka-desk and opens it while the PM's run still goes | The journey server says the run is going, so the move shows as started by the PM and is not offered | R-90, R-91 |
| The PM's run died, then the owner closes ka-desk and opens it again | ka-desk kept no mark, and the journey server says no run is going, so "Ask the PM to pick" is offered if the server says the journey can take it | R-41, R-44, R-90 |
| The journey server cannot yet say whether a run for a move is still going | No move is offered, so a press after a restart cannot start a second run | R-92, R-68 |
| The owner opens ka-desk while the PM's run for a pick, started 12 minutes before, still goes | The move shows as started by the PM 12 minutes ago, and is not offered | R-91, R-93 |
| The journey server says a role-owned move is running, but does not yet give when that run started | The move shows as started, with the role carrying it out, and no time is shown | R-91, R-68 |
| ka-desk starts and its settings file is damaged | ka-desk opens as on first use, says the saved list could not be read, and shows the old file's new path; the old file's contents are unchanged | R-76, R-77, R-78 |
| The owner adds a satellite whose `.env` names its core on the `CORE=` line, and that core is there | The instance opens and nobody is asked where KensaiApp is | R-79, R-80 |
| The owner adds an instance that is not a host and names no core | The screen asks the owner to choose the core's folder; the chosen folder is kept with the instance, and on the next run of ka-desk the instance opens without asking | R-81, R-82 |
| The core folder kept with an instance is deleted, and the instance names no core | The screen asks the owner to choose that instance's core again; the folder chosen then replaces the kept one | R-94, R-95 |
| An instance with a kept core folder later names a core on its `CORE=` line, and that core is there | ka-desk uses the core the `CORE=` line names, not the kept folder | R-79, R-96 |
| git is missing from the computer | The screen names git, points to `https://github.com/eyalgo/kensaiapp`, offers no move and no answer, and installs nothing | R-84, R-85, R-86, R-87, R-99, R-98, R-75 |
| podman is missing, and KensaiApp's doctor check reports it missing | The screen does not name podman, because podman is not on ka-desk's list | R-87, R-99 |
| uv is on the computer, at a version older than KensaiApp needs | The screen does not name uv as missing | R-100 |
| uv is in a folder the owner's login shell finds, and ka-desk was opened from its icon | The screen does not name uv as missing | R-106 |
| Apple's developer tools are not installed, so the only git on the computer is the one that offers to install them | The screen names git as missing | R-107, R-84 |
| A satellite's `CORE=` line names a folder that is not a KensaiApp core, and no core is kept with the instance | The screen asks the owner to choose the instance's core, and points to `https://github.com/eyalgo/kensaiapp` | R-110, R-81, R-97 |
| KensaiApp is not on the computer, and the owner adds an instance that is not a host and names no core | The screen asks the owner to choose that instance's core and points to `https://github.com/eyalgo/kensaiapp`; no screen says that KensaiApp itself is missing | R-81, R-97, R-101, OOS-15 |
| ka-desk opens for the first time | The list of instances is empty, the screen offers to add one by choosing its folder, and it points to `https://github.com/eyalgo/kensaiapp` as the place to get KensaiApp | R-4, R-89 |
| The owner installs ka-desk on macOS and opens it the first time | macOS warns about an app from an unknown developer; the owner lets it open once by hand, and from then on it opens from its icon; no terminal is used | R-71, R-72, R-73, PD-10 |
| The journey server cannot tell ka-desk the seeds not yet picked | "What comes next" keeps its place and says it cannot be shown yet, not "No seeds" | R-21 |
| Nothing waits, the server can say so, and a walk runs | "Nothing waits on you" keeps the first place | R-20 |
| The server establishes that nothing waits and no walk runs | The waiting part disappears; the next move leads and receives the first keyboard stop; other empty parts remain | R-115, R-20, R-65 |
| The owner types an answer, and meanwhile the question is answered in a terminal | The screen says the question was answered elsewhere and keeps the owner's text | R-38 |
| A walk reads as running, and the journey server's check finds none of its launches alive | The walk shows as gone under what waits on you, not under what is running now, and the header reads "1 waiting on you" | R-52, R-69, R-26 |
| A walk reads as running, and the journey server does not yet give the check of its launches | The walk is shown as running, as the disk reads it; ka-desk does not check the launches itself | R-68, R-70 |
| The owner presses the control next to a halt report | The report's path is copied; its contents are not shown | R-53, R-54 |
| A project with a running walk has 28 unpicked seeds and 79 trail stations | The first three parts are on screen without scrolling; each seed and trail entry is reachable by name | R-22, R-23 |
| The pause control is on and a station closes | Nothing moves; the station's change is marked with its word | R-59, R-61 |
| The project last open was deleted | ka-desk opens on the list of projects | R-3 |
| The owner presses "Stop the walk", and the server acknowledges but still reads the walk running | The screen names the owner's stop request, keeps the walk running and does not claim the stop is done | R-117, R-118, R-119 |
| A launcher start is acknowledged before the server observes a run | The owner's request is acknowledged; the launcher does not yet show as running | R-118, R-119 |
| The server refuses the owner's stop request | The refusal and its reason appear; the journey remains unchanged | R-47 |
| ka-desk reopens while a walk started outside the current session is running | The walk shows running with elapsed run time when supplied; nobody is named as its initiator | R-120, R-93, R-68 |
| A launcher is stopped elsewhere | The launcher shows stopped, with nobody named as having stopped it | R-120 |
| A step runs but the server supplies no role for it | The step and its place in the chain appear; no role is inferred from its name | R-16, R-105, R-116 |
| A resting project has 28 unpicked seeds and 79 trail stations | The next move and remaining leading parts stay visible without scrolling; every seed and trail entry remains reachable | R-22, R-23, R-108, R-115 |
| The connection drops after an answer is submitted, before its acceptance is known | The screen says the result is unknown; reconnecting does not retry the answer or restore it before reconciliation | R-121, R-122, R-51 |
| ka-desk cannot preserve a damaged settings file | It reports preservation failure, keeps the original unchanged, loads none of it and prevents saving over it | R-113, R-114, R-76 |
| A reply for the previous project arrives after the owner switches projects | The current project's display is not replaced | R-123 |
| The owner switches away from a project while typing an answer, then returns during the same session | Its answer draft remains attached to that question; another project's question never receives it | R-125 |
| The owner turns pause off while macOS still requests reduced motion | Motion stays stopped and controls remain usable | R-60, R-126 |
| With motion enabled, compare the same background animations with nothing waiting and then with each of R-27's four waiting kinds in turn | Background motion becomes quieter while remaining observable; what waits is the most prominent moving thing. Unchanged background motion or stopping every background animation fails this comparison | R-27, R-58, R-127 |
| Several items wait while motion is enabled | Waiting items retain R-32's order; waiting leads motion and the other animations continue more quietly than when nothing waits | R-32, R-58, R-127 |
| A waiting item remains while the owner enables pause, and separately while macOS enables reduced motion | All autonomous motion stops, including waiting and background motion. Subsequent state changes remain marked without movement and with their words | R-59, R-60, R-61, R-126, R-127 |
| The running app is presented for visual acceptance | The owner compares its depth and motion with the reference baseline, including soft water edges and quieter continuing background motion when attention is needed. Automatic checks do not replace that sign-off | PD-7, R-58, R-127 |

---

## FDR Review Notes

- **RN-1:** *(added)* R-10 takes "is an instance" from the journey server: a folder is an instance when the server accepts it as an instance root. *because* ka-desk holds no second copy of the journey's rules (PD-1), so deciding this from the folder itself would be such a copy. *(re: R-10, R-11; source: fdr_decisions.md D-1)*
- **RN-2:** *(added)* R-26 orders the header's three state words the same way the project view orders its parts. *because* the PRD puts what waits first and what runs second, and the approved look's three screens use exactly these three words. *(re: R-26; source: fdr_decisions.md D-2)*
- **RN-3:** *(added)* R-21, R-32, R-33 and R-6 state behaviour none of the inputs states. The owner confirmed each (`trail/fdr/cycle-1.md` §§ 2.1, 2.2, 2.5 and 2.6), and on R-33 added that ka-desk focuses on the journey and additions come later, which OOS-10 already holds. The owner also confirmed where R-32 places a gone walk (`trail/fdr/cycle-2.md` § 2.1). *(re: R-6, R-21, R-32, R-33; source: fdr_decisions.md D-3, D-4, D-7, D-8, D-9)*
- **RN-4:** The PRD's 2-second bound on *Live* is not in R-48. *because* how fast a change appears is a quality a change may alter without changing behaviour, and the brief places it in the NFDR (the brief § *Only the PRD and the finish line are written first*, its table). The NFDR is the Principal Architect's. *(re: R-48; source: PRD § Success Metrics, Live)*
- **RN-5:** The Rust core, the web surface and the Tauri shell are not product decisions here. *because* they say how ka-desk is built, and the brief places them in the ADR, which is the Principal Architect's. *(re: PD-1 to PD-8; source: the brief § Only the PRD and the finish line are written first, its table)*
- **RN-6:** The PRD's *Used instead of the panel and terminal* and *Shows the design* bars are not rules here. *because* each is a reading of the owner's own use or judgement over four weeks, not a behaviour a test can check. PD-7 holds the second as the owner's sign-off. *(source: PRD § Success Metrics)*
- **RN-7:** The brief's status is "Proposed", and its § *What is still open* lists four items. The settled PRD answers each: the name is ka-desk, the code lives at the card's product path, *Live* has a number, and ka-desk has a window of its own. So no open item of the brief reaches this document. *(source: the brief § What is still open; PRD § Scope (In), § Success Metrics)*
- **RN-8:** *(changed)* The approved look's reference screens carry the controls "Read the halt report", "Open the change request", "Open the trail" and "Follow the run". R-53 and R-54 follow the PRD instead: a control next to a file shows and copies its path. The PRD wins where it and the source material disagree, and the owner confirmed the choice (`trail/fdr/cycle-1.md` § 2.7). *(re: R-53, R-54; source: `material/reference/`, the three screens; PRD § Core Features, Paths, not documents)*
- **RN-9:** R-41 and R-68 together mean that, until the journey server says whether each move can be taken now, ka-desk offers no move at all. That is the PRD's own reading: the first release that meets the PRD waits on the gate. *(re: R-41, R-68; source: PRD § Success Metrics; PRD § Gates & External Dependencies)*
- **RN-10:** *(added)* R-52 states the PRD's *A walk reads as running but its run is dead* with the test the owner set (`trail/fdr/cycle-1.md` § 2.4, the owner's answer). The walk shows as gone exactly when KensaiApp's own check finds none of its launches alive. That is the check the panel's board already makes, and no timer is used. The PRD says a dead walk is shown as gone, but names no test for "dead", so the test is this FDR's addition from the owner's answer. The time since a walk's state last changed is not shown, because its only basis was the 30-minute timer the owner turned down. Up to the PRD's version 3 this note was a *changed* note, because that version said the screen "says the run may have stopped". The PRD's version 4 took the owner's word "gone" (`trail/prd/cycle-4.md` § 2.7), so R-52 no longer departs from it. *(re: R-52, R-69, R-70; source: PRD § UX Notes, The states the owner lands in; `trail/fdr/cycle-1.md` § 2.4)*
- **RN-11:** R-27 counts four kinds of waiting item, and so does the PRD since its version 4 (PRD § Core Features, *What waits on the owner*; `trail/prd/cycle-4.md` § 2.7). Up to version 3 the PRD named three, and this note was a *changed* note. The PRD's gate under § Gates & External Dependencies names the check of a walk's launches. Until the journey server gives the check, R-68 holds for the gone state, so the screen shows a dead walk as running, as the disk reads it: the owner accepted that with "like the server's other gaps" (`trail/fdr/cycle-1.md` § 2.4). *(re: R-27, R-52, R-70; source: PRD § Core Features; PRD § Gates & External Dependencies)*
- **RN-12:** *(changed)* R-46, the way to clear a started move's mark, is withdrawn, and its ID is not reused. OOS-11 states what holds instead: there is no way to clear the mark by hand, and R-45 still shows how long ago the move was asked for. *because* the owner judged clearing by hand not needed now (`trail/fdr/cycle-1.md` § 2.3, the owner's answer). Up to version 5, R-44 kept the mark with no end while ka-desk stayed open. Since version 6 the mark ends once the journey server says no run for the move is going (RN-20). *(re: R-44, R-45, OOS-11; source: `trail/fdr/cycle-1.md` § 2.3; `trail/fdr/cycle-4.md` § 2.4)*
- **RN-13:** *(changed)* R-1 no longer says ka-desk starts from one command run in a terminal. It keeps only the window of its own. *because* the PRD's version 3 has the owner install ka-desk from an installer and open it from its icon, with no terminal (PRD § UX Notes, *The path end to end*). R-71 to R-75 state the new path. *(re: R-1, R-71 to R-75; source: PRD § UX Notes; PRD § Success Metrics, Installed and opened as an app)*
- **RN-14:** *(changed)* PD-8 no longer says ka-desk is not published and is run from this workshop's code. *because* the PRD's version 3 publishes its installer free on the workshop's GitHub releases (PRD § Out of Scope, *Not sold, and made for one owner*). PD-9 and PD-10 come from the same version, and the PRD's version 4 narrowed both to macOS (RN-18). *(re: PD-8, PD-9, PD-10; source: PRD § Out of Scope; PRD § Scope (In))*
- **RN-15:** *(added)* R-90 to R-92, and the change to OOS-11, state the owner's answer on a move started before a restart (`trail/fdr/cycle-3.md` § 3.1). The journey server says whether a run for the move is still going, so ka-desk keeps no memory of its own. R-92 follows from that answer and R-68: without the server's word, a press after a restart could start a second run. R-45 still holds for a move asked for while ka-desk is open, and R-93 covers a move asked for before it opened. *(re: R-44, R-45, R-90 to R-93, OOS-11; source: `trail/fdr/cycle-3.md` § 3.1; `trail/fdr/cycle-4.md` § 2.1)*
- **RN-16:** *(added)* R-76 to R-78 state the owner's answer on a settings file that is there but cannot be read (`trail/fdr/cycle-3.md` § 3.2). What R-13 keeps does not change. The set-aside file is the owner's old copy of it, left untouched, and ka-desk does not read it again. A core folder kept with an instance by R-82 is part of that old copy, so once the owner adds that instance again, ka-desk asks for its core by R-81 wherever R-79 finds none. *(re: R-13, R-76 to R-78, R-81, R-82; source: `trail/fdr/cycle-3.md` § 3.2; PRD § Data & Privacy)*
- **RN-17:** *(added)* R-83, R-87 and R-88 state behaviour that none of the inputs states. R-88 is derived. The owner confirmed R-83 and R-87 (`trail/fdr/cycle-4.md` §§ 2.2 and 2.3). On R-87 the owner named the list: what KensaiApp's own doctor check reports, by its names. The owner later replaced that list with one ka-desk holds itself (RN-23). *(re: R-83, R-87, R-88; source: fdr_decisions.md D-11, D-12, D-13; `trail/fdr/cycle-4.md` §§ 2.2 and 2.3)*
- **RN-18:** The PRD this revision read is version 4, at `Settled`, with no companion beside it. Its version 4 took the owner's answers in `trail/prd/cycle-4.md` and moved these entries of this FDR. R-71, PD-8, PD-9, PD-10, OOS-14 and the example of a first install now name macOS alone (§§ 2.1, 2.2 and 3.1). R-13, R-81 and R-82 now keep a core the owner chose with its instance, where version 3 asked again on every run (§ 2.4). R-79 and the Description use the PRD's words host and satellite (§ 2.7). R-52 and R-69 now trace to the PRD, which shows a dead walk as gone (§ 2.7). The same answers confirmed the rest as version 3 stated it: R-74 and OOS-12 (§ 2.3), R-89 (§ 2.5), R-71, R-73, R-80 and R-84 to R-86 (§ 2.6), and R-6, R-70 and R-92 (§ 2.7). The PRD no longer carries the risk that KensaiApp may not run on Windows, so no rule needs a reading for Windows. *(re: the entries named; source: PRD, its `Status:` and `Version:` lines; `trail/prd/cycle-4.md`)*
- **RN-19:** *(added)* R-94 to R-96 state what the PRD's version 4 leaves unsaid about a kept core. R-94 and R-95 are derived (fdr_decisions.md D-14). The owner confirmed R-96 (`trail/fdr/cycle-4.md` § 2.5; fdr_decisions.md D-15), and confirmed the fold of the PRD's version 4 that RN-18 lists (`trail/fdr/cycle-4.md` § 2.6). *(re: R-94, R-95, R-96; source: fdr_decisions.md D-14, D-15; `trail/fdr/cycle-4.md` §§ 2.5 and 2.6)*
- **RN-20:** *(changed)* R-44, R-93 and OOS-11 follow two overrides by the owner. On R-44, a started move is offered again once the journey server says no run for it is going, whether or not ka-desk restarted (`trail/fdr/cycle-4.md` § 2.4). Version 5 kept the mark while ka-desk stayed open. On R-93, a move whose run still goes after a restart always shows how long ago its run started, as `kensaiapp-panel` does (`trail/fdr/cycle-4.md` § 2.1). Version 5 said the move was asked for before ka-desk opened, with no time, where the server gave none. That wording is gone, and fdr_decisions.md D-10 is marked overridden. Until the server gives the start time, R-68 holds and no time is shown. R-44 keeps the PRD's reason, that one press cannot start two runs. So the server's word that no run is going must not come before a run the owner just asked for has begun; meeting that is the architecture's. *(re: R-44, R-68, R-93, OOS-11; source: `trail/fdr/cycle-4.md` §§ 2.1 and 2.4; fdr_decisions.md D-10)*
- **RN-21:** The PRD this revision read is version 5, at `Settled`, with no companion beside it. Version 5 took the owner's answer in `trail/prd/cycle-5.md` § 4.1. After a restart, a move whose run still goes shows how long ago that run started (PRD § UX Notes, *A move was asked for*). The PRD's gate now lists when that run started among what the journey server does not give yet (PRD § Gates & External Dependencies). R-93 now traces to the PRD, and R-68 covers the gap. Nothing else in this FDR moved with it. The owner's own answer on `trail/fdr/cycle-4.md` § 2.1 asked for this change, so it is recorded here and not raised again as a choice. *(re: R-68, R-93; source: PRD, its `Status:` and `Version:` lines; `trail/prd/cycle-5.md` § 4.1)*
- **RN-22:** *(added)* R-97 and the change to R-89 state the owner's answer on where the pointer to KensaiApp leads: KensaiApp's public repository, which this workshop's README names as where KensaiApp is (`trail/fdr/cycle-4.md` § 1.1). R-98 states where the pointer leads for each thing KensaiApp needs. Version 6 drafted it from fdr_decisions.md D-16, and the owner overrode that draft (RN-23). *(re: R-85, R-89, R-97, R-98; source: `trail/fdr/cycle-4.md` § 1.1; fdr_decisions.md D-16)*
- **RN-23:** *(changed)* R-87 and R-98 follow the owner's override in `trail/fdr/cycle-5.md` § 2.1, the owner's answer. ka-desk holds the list of the tools KensaiApp needs, in place of reading KensaiApp's doctor check. That replaces the owner's answer in `trail/fdr/cycle-4.md` § 2.3, so fdr_decisions.md D-12 and D-16 are marked overridden. For each missing tool, the pointer leads to KensaiApp's public repository, which the owner names as the source for how to get each tool. The owner keeps its README up to date, and new KensaiApp versions will be cut before ka-desk works. So R-85 holds for a listed tool only while that README says how to get it. On 2026-11-25 the README names Claude Code, git and uv as needed and links a way to get uv only. The answer does not name the tools on the list, and does not say whether a tool at an older version counts as missing. KensaiApp's doctor check had covered both. R-99 and R-100 state both, and the owner confirmed them (RN-24; fdr_decisions.md D-17, D-18). *(re: R-85, R-87, R-98, R-99, R-100; source: `trail/fdr/cycle-5.md` § 2.1; fdr_decisions.md D-12, D-16, D-17, D-18)*
- **RN-24:** *(added)* R-99 and R-100 state behaviour that none of the inputs states, and the owner confirmed both as drafted (`trail/fdr/cycle-6.md` §§ 2.1 and 2.2, the owner's answer). R-99 takes the tools that KensaiApp's public README names as needed, which is the page every pointer of R-98 leads to. R-100 names a tool only when it is not on the computer, so ka-desk holds no version for any tool. A tool at an older version may then make KensaiApp's runs fail, and the screen shows what the journey server reports (R-50). *(re: R-87, R-98, R-99, R-100; source: fdr_decisions.md D-17, D-18; `trail/fdr/cycle-6.md` §§ 2.1 and 2.2)*
- **RN-25:** *(changed)* R-84, R-97, R-101, OOS-15 and the example of an instance whose core cannot be found follow the owner's answer in `trail/fdr/cycle-7.md` § 3.1, the owner's answer. ka-desk has no separate state for KensaiApp being missing, because it finds KensaiApp only through the instances added to it. Version 8 had R-84 name KensaiApp itself as a missing thing, and R-97 point to the repository "when KensaiApp itself is missing", with no rule saying when that is so. R-84 now names only the tools on R-87's list, and R-85, R-86 and R-88 follow it unchanged. R-97 now places the pointer on the screen that asks for an instance's core. The owner named R-81 for that screen, and R-97 also names R-83 and R-94, because each of them asks the owner to choose an instance's core in the same way. The PRD's *Saying what is missing* and its state *KensaiApp, or what it needs, is missing* still name KensaiApp among what may be missing. This FDR reads them through the owner's answer: on a computer without KensaiApp, no instance's core is found, so the owner meets R-81's screen and its pointer, or the first-use screen and its pointer (R-89). *(re: R-84, R-85, R-86, R-88, R-89, R-97, R-101, OOS-15; source: `trail/fdr/cycle-7.md` § 3.1; PRD § Core Features, Saying what is missing; PRD § UX Notes, The states the owner lands in)*
- **RN-26:** *(added)* R-26 now reads "Not read yet" and "No journey yet" before its three words, and R-102 to R-104 say what the header reads with an old reading and while the journey server does not give every kind of waiting item. *because* "Resting" says that nothing waits and no walk runs, and for a project ka-desk has not read, a project with no journey, or a project whose waiting items the server cannot all give, that is untrue or cannot be known. The grounds are R-21 (a part the server cannot give never reads as empty), R-24 (a project with no journey says so) and the PRD's goal "What waits on the owner is never missed" (PRD § Goals). The PRD's header sentence gives the words of its three reference screens and is not a closed list of states (PRD § UX Notes, *The header*). The SRS's FR-32 states the same words in the same order, and R-26, R-102 and R-104 trace to it. R-103, the count of the kinds the server gives, is stated by no document this FDR read, so it traces to fdr_decisions.md D-2. The rules were drafted by a `companion-self-answer` run, not by this seat, and confirmed with three additions by the stand-in's answer, not the owner's (`trail/fdr/cycle-8.md` § 2.1, with its reasoning in `trail/fdr/self_answer-1.md`). The additions are R-26's order, R-103 with R-104's case of some kinds given, and the grounds named here. The UXD states the same words (UX-I17). *(re: R-26, R-102, R-103, R-104; source: SRS § 3.5 FR-32; fdr_decisions.md D-2; `trail/fdr/cycle-8.md` § 2.1)*
- **RN-27:** The PRD this revision read is version 6, at `Settled`. Version 6 took the stand-in's answers in `trail/prd/cycle-6.md` §§ 2.1 and 2.2, not the owner's, and moved two entries of this FDR. PD-7 no longer says the approved look is the statement of ka-desk's experience: the approved look is the owner's approved input, and the UXD and the design language state the experience from it (PRD § UX Notes, *The look is the approved look*). R-44 now also bars the move between the press and the journey server first reporting its run (PRD § UX Notes, *A move was asked for*), which RN-20 had left to the architecture alone. How that window is closed stays the architecture's, and RN-28 names the case the SRS leaves open in it. The rest of version 6 this FDR already held, because the PRD took it from this FDR's own answers: a dead move offered again (R-44, OOS-11), and no state of its own for KensaiApp being missing (R-84, R-97, R-101, OOS-15). R-97, R-101 and OOS-15 now also trace to the PRD, and RN-25's remark that the PRD still names KensaiApp among what may be missing no longer holds. The item that asked for this fold, `trail/fdr/cycle-8.md` § 2.2, was raised by a `companion-self-answer` run and left unanswered. The fold follows from the PRD's own text, so it is recorded here and not raised again as a choice. *(re: PD-7, R-44, R-97, R-101, OOS-15, RN-20, RN-25; source: PRD, its `Status:` and `Version:` lines; `trail/prd/cycle-6.md` §§ 2.1 and 2.2; `trail/fdr/cycle-8.md` § 2.2)*
- **RN-28:** *(added)* The SRS, at version 3 and `Settled`, is read by this FDR for the first time. It was written after version 9 of this FDR, from the PRD's version 6. The rules it states and this FDR did not are now stated, each tracing to it: R-105 (every step of the running chain in order, FR-25), R-106 and R-107 (where a needed tool is looked for, FR-20), R-108 (a long list never pushes the first three parts off the screen, at any size, FR-30), R-109 (the keyboard's order, FR-61), R-110 (a `CORE=` line that names no usable core, DR-9), R-111 (an answer from the server that is not whole, DR-8), R-112 (adding an instance changes nothing in its folder, FR-8), PD-11 (no running cost, C-7) and OOS-16 (no surface for other programs, § 5.2). R-106, R-107 and FR-20's address rest on the stand-in's answer to the SRS, not the owner's (`trail/srs/cycle-1.md` § 2.1). Every other functional requirement, data requirement, constraint and acceptance criterion of the SRS lands on a rule, product decision or exclusion already here. Four do not land as rules, and each is stated so. The SRS's § 4 non-functional requirements, and the acceptance criteria that cover only them, are the NFDR's subject, which is the Principal Architect's. DR-1 to DR-7 describe what the rules already keep and show, and their structure is the architecture's. FR-36 leaves the order of several waiting items to the documents below the SRS, and R-32 states it. The SRS's open question on FR-45 is the case of a run that dies before the server ever reports it. Under R-44 and R-90 that move is not offered again until the server first reports the run, or until ka-desk restarts, and the SRS leaves to the design whether the server can say which run a press started. *(re: R-44, R-105 to R-112, PD-11, OOS-16; source: SRS, its `Status:` and `Version:` lines and § Open Questions)*
- **RN-29:** *(changed)* PRD 7 and SRS 4 now state the launcher exception and the running-step role gate. Neither has a companion, so the prior wait on those documents is resolved. This follows the stand-in's answer, not the owner's, preserved in `trail/fdr/cycle-10.md` § 1.1. R-40, R-42 and R-91 now apply to role-owned moves; R-117 to R-120 cover launcher wording, attribution and observation. R-116 names a running step's role only when supplied by the server. R-93, PD-3, the Description and the examples carry the same distinction. Unknown submission is handled by R-121, not by treating every press as acknowledged. *(re: the entries named; source: PRD § Core Features, Every journey move from the screen and Which role ran it; SRS § 3.5 FR-25, § 3.8 FR-42–FR-49; SDD § 3)*
- **RN-30:** *(changed)* The resting exception follows PRD 7 and SRS 4. R-115 defines its condition; R-15, R-20, R-22, R-108 and R-65 propagate it through prominence, empty parts, long lists and keyboard order. R-21 and R-104 still prevent missing waiting information from becoming an empty or resting state. The rules follow SRS FR-24, FR-29, FR-30 and FR-61 rather than choosing a new arrangement here. *(re: the entries named; source: SRS § 3.5, § 3.10; PRD § Core Features, The project view)*
- **RN-31:** *(added)* The SDD is read for the first time. Its § 3 supplies unknown-request behavior (R-121, R-122), late-reply isolation (R-123) and independently replaceable responsibilities (PD-12 to PD-14). Section 4 adds failed-preservation behavior and whole-setting recovery (R-113, R-114), qualifying R-77. Its experience conditions add text and focus preservation (R-124), session drafts (R-125, also § 3) and unblocked, live motion controls (R-126). Its remaining product conditions already land in R-13, R-41 to R-44, R-48 to R-51, R-57 to R-68, R-71 to R-78, R-90, R-111 and R-115 to R-120. Timing, asynchronous work, process lifetime, permissions, logging, wire formats, packaging mechanics and test routes remain the SDD, ADR and NFDR's subjects. Their mechanisms are not behavioral rules here. Section 4 delegates the remaining detailed experience specification to UXD §§ 7–8; this FDR does not copy its control layouts or visual choices. Section 9's TO-1 and TO-2 support PD-14; their translation and polling mechanisms stay architectural. TO-3 lands in PD-1, R-68 and OOS-17; TO-4 lands in R-13, R-90 and R-122. TO-5 concerns test evidence and stays outside this contract. TO-6 and §§ 6–8 concern delivery order and are not imported. Section 12's boundaries land in OOS-2, OOS-3, OOS-14, OOS-17, R-13 and RN-6. Its ownership of architecture and individual change designs stays outside this document. The uncertain-request behavior follows the stand-in's confirmation, not the owner's, in `trail/sdd/cycle-1.md` § 2.1. It resolves the loss-of-acceptance case without adding the durable ledger that R-90 forbids. *(re: the entries named; source: SDD §§ 3, 4, 9, 12; `trail/sdd/cycle-1.md` § 2.1)*
- **RN-32:** The questions about deriving this FDR from the unsettled SDD and design language, and their answers, are preserved in `trail/fdr/cycle-11.md` §§ 1.1–1.2. This FDR derives from the documents as read and chooses neither the cut nor the visual treatment. The design proposal must still satisfy R-58 and PD-7. The settled UXD now agrees with the launcher and resting rules. NFDR QC-3 still assigns a role to every observed move; SRS FR-47 distinguishes observed launchers, and SDD RN-8 already records the required alignment. This FDR follows the SRS; it does not edit the NFDR. *(re: R-58, R-120, PD-7; source: `trail/fdr/cycle-11.md` §§ 1.1–1.2; SDD_open_issues.md § 3.1; DESIGN_open_issues.md §§ 1.1, 2.3; UXD § 7, Interaction Patterns; nfdr.md QC-3; SRS § 3.8 FR-47; SDD RN-8)*
- **RN-33:** The stand-in's answers, not the owner's, retain the present behavioral contract. The SDD separates development increments from the complete product promise; its remaining cut choice requires no change to the request-uncertainty, settings-preservation or replacement boundaries. R-58 and PD-7 remain as written, with pause and reduced motion taking priority. This approves neither the water edge nor the proposed waiting treatment. Any owner-approved departure from the approved look must enter the PRD before an FDR change is derived from it. The PRD, SRS and SDD are unchanged since version 12, so this fold changes no rule, product decision, exclusion or example. *(re: R-58 to R-61, R-113, R-114, R-121, R-122, R-126, PD-7, PD-12 to PD-14; source: `trail/fdr/cycle-11.md` §§ 1.1–1.2; `trail/fdr/self_answer-5.md` §§ 1.1–1.2; SDD §§ 4, 9; PRD § UX Notes, The look is the approved look)*
- **RN-34:** PRD 8 and SRS 6 now carry the owner's reference and motion clarification. R-58 states prominence with motion enabled, and R-127 carries the separate requirement for quieter continuing background motion. PD-7 carries the expected baseline, soft water edges, permitted improvements and the owner's visual sign-off. The examples distinguish quieter motion from unchanged or stopped motion, cover every waiting kind and retain pause and reduced-motion priority. These changes follow the stand-in's confirmation, not the owner's, in `trail/fdr/cycle-12.md` § 2.1. The underlying product choice is the owner's answer in `trail/prd/cycle-8.md` § 4.1. RN-33 records the prior revision; its wait for an upstream change is now resolved. *(re: R-58 to R-61, R-126, R-127, PD-7; source: PRD § UX Notes and § Success Metrics, Shows the design; SRS FR-57 to FR-59, FR-66, C-8, AC-12, AC-13, AC-31; `trail/fdr/self_answer-6.md` § 2.1)*
- **RN-35:** The SDD's remaining question concerns delivery cuts, not the complete behavioral promise. Its §§ 3, 4, 9 and 12 require no further behavioral change beyond the motion requirement carried here. The prior stand-in answer allowing this derivation to stand still applies; this revision settles no cut. The design language has folded the visual answers and remains Draft for its format check alone. Its motion and water-edge constraints agree with the updated requirements. The earlier visual question therefore needs no new FDR answer. Architecture alignment remains recorded in `architecture_open_issues.md`; this revision changes no architecture obligation. *(re: RN-31 to RN-34; source: `trail/fdr/cycle-11.md` §§ 1.1–1.2; SDD §§ 3, 4, 9, 12; `SDD_open_issues.md` § 3.2; DESIGN §§ Elevation & Depth, Components; `DESIGN_open_issues.md` § 1.2; `architecture_open_issues.md` §§ 2.1–2.2)*
