# FDR — ka-desk

**Status:** Draft
**Owner:** Principal PM
**Version:** 2 — a started move stays marked until the disk shows it done, with no way to clear it; a walk that reads as running shows as gone, and waits on the owner, when KensaiApp's own check finds none of its launches alive, in place of a 30-minute timer.
**Inputs read:** PRD Settled · Finish line declared, no companion · `docs/proposals/2026-11-19_kensaiapp-management-app/` (`brief.md`) Proposed · `docs/proposals/2026-11-19_kensaiapp-management-app/` (`material/`) no status line · fdr_decisions.md no status line · `trail/fdr/cycle-1.md` no status line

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
screen, and the role that owns each move carries it out (PRD § Purpose). A journey is a project's work
moving toward its finish line, and `<CORE>/docs/michi_agari.md` defines it. ka-desk reads the journey
and asks for moves only through KensaiApp's journey server, the program that reads a project's journey
as data and starts its moves (PRD § Dependencies / Integrations).

The surface uses six plain words, and every rule below uses them in the PRD's meaning: seed, station,
change, walk, finish line and trail (PRD, the table under its opening note). A **journey move** is a
step that changes a project's journey, such as picking a seed, opening a station, or starting or
stopping a walk. A **role** is the KensaiApp seat that owns a move, such as the PM (the project
manager seat that picks seeds and opens stations).

---

## Rules

### Starting and opening a project

- **R-1:** ka-desk must start from one command run in a terminal, and must open in a window of its own rather than in a browser tab. *(traces to: PRD § UX Notes, The path end to end; PRD § Scope (In))*
- **R-2:** On start, ka-desk must open on the project that was open when it last closed. *(traces to: PRD § UX Notes, The path end to end)*
- **R-3:** If the project that was open last no longer exists, ka-desk must open on the list of projects instead of on a project view. *(traces to: PRD § Core Features, Project switcher)*
- **R-4:** On first use, the list of instances must be empty, and the screen must offer to add an instance by choosing its folder. *(traces to: PRD § UX Notes, The states the owner lands in, First use)*

### The project switcher

- **R-5:** The switcher must list each instance the owner added, and under each instance, its projects. *(traces to: PRD § Core Features, Project switcher)*
- **R-6:** The project list for an instance must come from the journey server. Until the server gives that list, the switcher shows each instance with a note that its projects cannot be listed yet. *(traces to: fdr_decisions.md D-8)*
- **R-7:** Choosing a project in the switcher must open the project view on that project. *(traces to: PRD § Key Use Cases, 5)*
- **R-8:** The switcher must be reachable from the header of the project view. *(traces to: PRD § UX Notes, The path end to end)*
- **R-9:** Adding an instance must only add its folder to the list. It must not create an instance. *(traces to: PRD § Core Features, Project switcher)*
- **R-10:** A folder counts as an instance only when the journey server accepts it as an instance root. *(traces to: fdr_decisions.md D-1)*
- **R-11:** An instance whose folder is gone, or whose folder is not an instance by R-10, must stay in the list marked as missing until the owner removes it. *(traces to: PRD § Core Features, Project switcher)*
- **R-12:** The owner must be able to remove any instance from the list. Removing it changes nothing in its folder. *(traces to: PRD § Core Features, Project switcher)*

### What ka-desk keeps on the owner's computer

- **R-13:** ka-desk must keep exactly two things between runs, on the owner's computer: the list of instances and which project was open last. *(traces to: PRD § Data & Privacy)*
- **R-14:** When that stored setting is deleted, the next start must behave as first use (R-4). *(traces to: PRD § Data & Privacy)*

### The project view and its order

- **R-15:** The project view must show one project, in five parts, in this order of prominence: what waits on the owner; what is running now; where the project stands; what comes next; what was walked. *(traces to: PRD § Core Features, The project view)*
- **R-16:** "What is running now" must show the change in flight and the step of its chain it is on now. The step shown must change as the run moves to the next step. *(traces to: PRD § Key Use Cases, 2; PRD § Core Features, The project view)*
- **R-17:** "Where the project stands" must show the finish line, the open station with its reached-when, and the seed being worked with its list of stations. *(traces to: PRD § Key Use Cases, 3)*
- **R-18:** "What comes next" must show the seeds nobody has picked yet, each by name. *(traces to: PRD § Core Features, The project view)*
- **R-19:** "What was walked" must show the trail's seeds, stations and changes, each by name. *(traces to: PRD § Core Features, The project view)*
- **R-20:** A part with nothing in it must keep its place and say in words that it is empty, as "Nothing waits on you" does. *(traces to: PRD § Core Features, The project view)*
- **R-21:** A part the journey server does not give yet must keep its place and say that it cannot be shown yet. It must never show as empty. *(traces to: fdr_decisions.md D-3)*
- **R-22:** On a project with 28 seeds not yet picked and 79 stations in its trail, the first three parts must be on screen without scrolling. *(traces to: PRD § Core Features, The project view; PRD § Success Metrics, Readable at both sizes)*
- **R-23:** On a project of any size, every seed and every trail entry must be reachable by its name from the project view. *(traces to: PRD § Success Metrics, Readable at both sizes)*
- **R-24:** When a project has no journey, the project view must say that the project has no journey yet, instead of showing five empty parts. *(traces to: PRD § UX Notes, The states the owner lands in, A project with no journey)*

### The header

- **R-25:** The header must always show the instance, the project and the project's state in a few words. *(traces to: PRD § UX Notes, The header)*
- **R-26:** The state words must be "<n> waiting on you" when at least one item waits, otherwise "Walk running" when a walk runs, otherwise "Resting". *(traces to: fdr_decisions.md D-2)*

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
- **R-40:** Each move must be worded as asking the role that owns it, in the form "Ask the <role> to <move>", such as "Ask the PM to pick". *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-41:** A move must be offered only when the journey server says the journey can take it now. ka-desk never works this out from the journey's files itself. *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-42:** After a move is asked for, the screen must say the move was started and name the role that carries it out. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for; PRD § Core Features, Which role ran it)*
- **R-43:** A started move must show as done only when the journey read from the disk shows it done. *(traces to: PRD § Success Metrics, Never ahead of the disk)*
- **R-44:** While a started move is not yet shown done on disk, the same move must not be offered again, so one press cannot start two runs. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **R-45:** While a started move is not yet shown done on disk, the screen must show how long ago it was asked for. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **R-47:** When the journey server refuses a move, the screen must say so, give the reason the server gave, and show the journey unchanged. *(traces to: PRD § UX Notes, The states the owner lands in, A move was refused)*

### Live, and true to the disk

- **R-48:** A change to the project's journey on disk must appear on the screen without the owner reloading. *(traces to: PRD § Core Features, Live; PRD § Goals)*
- **R-49:** ka-desk must never write a file inside a journey folder. *(traces to: PRD § Success Metrics, Moves go through their owner; PRD § Out of Scope)*

### When something goes wrong

- **R-50:** When the journey server cannot be reached, the screen must say so and keep the last reading visible, marked as old. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*
- **R-51:** While the journey server cannot be reached, no move and no answer may be offered. Both return when the server answers again. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*
- **R-52:** A walk that reads as running on disk must show as gone exactly when KensaiApp's own check finds none of the walk's launches alive. *(traces to: PRD § UX Notes, The states the owner lands in, A walk reads as running but nothing is running; `trail/fdr/cycle-1.md` § 2.4)*
- **R-69:** A walk shown as gone must be listed under what waits on the owner, and must not be shown under what is running now. *(traces to: `trail/fdr/cycle-1.md` § 2.4)*
- **R-70:** The check R-52 names must come from the journey server. ka-desk never checks a launch itself. *(traces to: `trail/fdr/cycle-1.md` § 2.4; PRD § Assumptions)*

### Paths, not documents

- **R-53:** Where the screen points at a file, such as a halt report, a change request or a trail entry, it must show the file's path and a control that copies it. *(traces to: PRD § Core Features, Paths, not documents)*
- **R-54:** ka-desk must never display a file's contents. *(traces to: PRD § Core Features, Paths, not documents; PRD § Out of Scope)*

### Words on the surface

- **R-55:** The surface must use the six plain words: seed, station, change, walk, finish line and trail. *(traces to: PRD § Core Features, Plain words)*
- **R-56:** The surface must never show the journey model's Japanese names, except on a page that explains the model. *(traces to: PRD § Core Features, Plain words)*

### Motion

- **R-57:** With motion on, a change of state must be shown as a movement, never as a silent redraw. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **R-58:** When something waits, the waiting item must move more than anything else on the screen. *(traces to: PRD § UX Notes, Motion is part of the product; `material/README.md` § The idea in six rules, rule 5)*
- **R-59:** One control must pause all motion. With it on, nothing on the screen moves on its own. *(traces to: PRD § Core Features, Motion that can be stopped; PRD § Success Metrics, Motion can be stopped)*
- **R-60:** With the operating system's reduced-motion setting on, nothing on the screen moves on its own. *(traces to: PRD § Success Metrics, Motion can be stopped)*
- **R-61:** With motion stopped by either R-59 or R-60, a change of state must still be marked, without movement and with its word beside it. *(traces to: PRD § UX Notes, Motion is part of the product)*

### Readable and usable by keyboard

- **R-62:** A colour must never carry a meaning alone. The word for that meaning must be beside it. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-63:** Text must keep a contrast of at least 4.5 to 1 against what is behind it. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-64:** Every move and every answer must be possible with the keyboard alone. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-65:** The keyboard focus must always be visible. Its first stop on the project view must be what waits on the owner. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*

### Network

- **R-66:** The only thing ka-desk fetches from the network must be its two typefaces. *(traces to: PRD § Data & Privacy)*
- **R-67:** With no network, ka-desk must stay fully usable, showing fallback typefaces. *(traces to: PRD § UX Notes, The states the owner lands in, No network)*

### What the journey server does not give yet

- **R-68:** A part of the project view, or a move, that needs something the journey server does not give must not be offered. Every other part and move must work without it. *(traces to: PRD § Gates & External Dependencies)*

---

## Product decisions

- **PD-1:** ka-desk reads a project's journey, follows a running change and asks for every move only through KensaiApp's journey server. It runs no journey reader and no launcher of its own, and holds no second copy of the journey's rules. *(traces to: PRD § Dependencies / Integrations; PRD § Core Features, Every journey move from the screen; PRD § Assumptions)*
- **PD-2:** The journey server is the one way in, and no replacement for it is promised. Where ka-desk depends on it, nothing is built to swap it for another source. *(traces to: PRD § Assumptions; PRD § Risks, One way in)*
- **PD-3:** ka-desk writes nothing inside a journey folder. Every change to a journey is made by the role that owns the move. *(traces to: PRD § Out of Scope; PRD § Success Metrics, Moves go through their owner)*
- **PD-4:** ka-desk has no database and no user accounts. The journey on disk is the only state, apart from the one local setting R-13 names. *(traces to: PRD § Out of Scope; PRD § Data & Privacy)*
- **PD-5:** Nothing about the owner's projects leaves the owner's computer. *(traces to: PRD § Data & Privacy)*
- **PD-6:** ka-desk serves one owner, on that owner's own computer, in English only. *(traces to: PRD § Scope (In); PRD § UX Notes, Language; PRD § Out of Scope)*
- **PD-7:** The approved look of 2026-11-19, in `docs/proposals/2026-11-19_kensaiapp-management-app/material/`, is the statement of ka-desk's experience. This document does not restate it. Whether the running app matches it is the owner's sign-off. *(traces to: PRD § UX Notes, The look is the approved look; PRD § Success Metrics, Shows the design)*
- **PD-8:** ka-desk is not published as a package and not sold. It is run from this workshop's code by its owner. *(traces to: PRD § Out of Scope)*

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
- **OOS-11:** Offering a started move again before the disk shows it done. A move whose run died stays marked as started, and the owner makes it again outside ka-desk. *(traces to: `trail/fdr/cycle-1.md` § 2.3)*

---

## Examples

| Input / Scenario | Expected behaviour | Rule |
|---|---|---|
| A specs step stops with a question while a walk runs | The question leads the screen, the header reads "1 waiting on you", and the running step is second | R-15, R-26, R-31 |
| A walk is gone and a document's open questions wait | The gone walk is listed above the document | R-32 |
| A seed is picked, so "pick a seed" cannot be taken now | No "Ask the PM to pick" is offered, because the journey server does not say the journey can take it | R-41 |
| The journey server does not yet say whether any move can be taken now | No move is offered at all; the rest of the screen still works | R-41, R-68 |
| The owner presses "Ask the PM to pick"; the PM's run has not yet written the pick | The screen says the PM was asked and how long ago; the move is not offered again; the seed shows picked only once the disk shows it | R-42, R-43, R-44, R-45 |
| The PM's run for "Ask the PM to pick" died before writing the pick | The move stays marked as started with the time since it was asked, and is not offered again; ka-desk gives no way to clear the mark | R-44, R-45, OOS-11 |
| The journey server cannot tell ka-desk the seeds not yet picked | "What comes next" keeps its place and says it cannot be shown yet, not "No seeds" | R-21 |
| Nothing waits and the server can say so | "Nothing waits on you" keeps the first place | R-20 |
| The owner types an answer, and meanwhile the question is answered in a terminal | The screen says the question was answered elsewhere and keeps the owner's text | R-38 |
| A walk reads as running, and the journey server's check finds none of its launches alive | The walk shows as gone under what waits on you, not under what is running now, and the header reads "1 waiting on you" | R-52, R-69, R-26 |
| A walk reads as running, and the journey server does not yet give the check of its launches | The walk is shown as running, as the disk reads it; ka-desk does not check the launches itself | R-68, R-70 |
| The owner presses the control next to a halt report | The report's path is copied; its contents are not shown | R-53, R-54 |
| A project has 28 seeds not yet picked and 79 trail stations | The first three parts are on screen without scrolling; each seed and trail entry is reachable by name | R-22, R-23 |
| The pause control is on and a station closes | Nothing moves; the station's change is marked with its word | R-59, R-61 |
| The project last open was deleted | ka-desk opens on the list of projects | R-3 |

---

## FDR Review Notes

- **RN-1:** *(added)* R-10 takes "is an instance" from the journey server: a folder is an instance when the server accepts it as an instance root. *because* ka-desk holds no second copy of the journey's rules (PD-1), so deciding this from the folder itself would be such a copy. *(re: R-10, R-11; source: fdr_decisions.md D-1)*
- **RN-2:** *(added)* R-26 orders the header's three state words the same way the project view orders its parts. *because* the PRD puts what waits first and what runs second, and the approved look's three screens use exactly these three words. *(re: R-26; source: fdr_decisions.md D-2)*
- **RN-3:** *(added)* R-21, R-32, R-33 and R-6 state behaviour none of the inputs states. The owner confirmed each (`trail/fdr/cycle-1.md` §§ 2.1, 2.2, 2.5 and 2.6), and on R-33 added that ka-desk focuses on the journey and additions come later, which OOS-10 already holds. Where R-32 places a gone walk is a choice the owner confirms in `fdr_open_issues.md`. *(re: R-6, R-21, R-32, R-33; source: fdr_decisions.md D-3, D-4, D-7, D-8, D-9)*
- **RN-4:** The PRD's 2-second bound on *Live* is not in R-48. *because* how fast a change appears is a quality a change may alter without changing behaviour, and the brief places it in the NFDR (the brief § *Only the PRD and the finish line are written first*, its table). The NFDR is the Principal Architect's. *(re: R-48; source: PRD § Success Metrics, Live)*
- **RN-5:** The Rust core, the web surface and the Tauri shell are not product decisions here. *because* they say how ka-desk is built, and the brief places them in the ADR, which is the Principal Architect's. *(re: PD-1 to PD-8; source: the brief § Only the PRD and the finish line are written first, its table)*
- **RN-6:** The PRD's *Used instead of the panel and terminal* and *Shows the design* bars are not rules here. *because* each is a reading of the owner's own use or judgement over four weeks, not a behaviour a test can check. PD-7 holds the second as the owner's sign-off. *(source: PRD § Success Metrics)*
- **RN-7:** The brief's status is "Proposed", and its § *What is still open* lists four items. The settled PRD answers each: the name is ka-desk, the code lives at the card's product path, *Live* has a number, and ka-desk has a window of its own. So no open item of the brief reaches this document. *(source: the brief § What is still open; PRD § Scope (In), § Success Metrics)*
- **RN-8:** *(changed)* The approved look's reference screens carry the controls "Read the halt report", "Open the change request", "Open the trail" and "Follow the run". R-53 and R-54 follow the PRD instead: a control next to a file shows and copies its path. The PRD wins where it and the source material disagree, and the owner confirmed the choice (`trail/fdr/cycle-1.md` § 2.7). *(re: R-53, R-54; source: `material/reference/`, the three screens; PRD § Core Features, Paths, not documents)*
- **RN-9:** R-41 and R-68 together mean that, until the journey server says whether each move can be taken now, ka-desk offers no move at all. That is the PRD's own reading: the first release that meets the PRD waits on the gate. *(re: R-41, R-68; source: PRD § Success Metrics; PRD § Gates & External Dependencies)*
- **RN-10:** *(changed)* R-52 states the PRD's *A walk reads as running but nothing is running* as the owner set it: the walk shows as gone when KensaiApp's own check finds none of its launches alive, the check the panel's board already makes, and no timer is used. The PRD says the screen "says the run may have stopped"; the owner's word is gone. The time since a walk's state last changed is no longer shown, because its only basis was the 30-minute timer the owner turned down. *because* the owner overrode the drafted timer (`trail/fdr/cycle-1.md` § 2.4, the owner's answer). *(re: R-52, R-69, R-70; source: PRD § UX Notes, The states the owner lands in; `trail/fdr/cycle-1.md` § 2.4)*
- **RN-11:** *(changed)* R-27 counts four kinds of waiting item where the PRD names three: a gone walk is the fourth. *because* the owner's answer says a gone walk is waiting on the owner (`trail/fdr/cycle-1.md` § 2.4). The PRD's § Core Features, *What waits on the owner*, still names three, and its gate under § Gates & External Dependencies does not yet name the check of a walk's launches. Both are the CPO's to change in the PRD. Until the journey server gives the check, R-68 holds for the gone state, so the screen shows a dead walk as running, as the disk reads it: the owner accepted that with "like the server's other gaps". *(re: R-27, R-52, R-70; source: PRD § Core Features; PRD § Gates & External Dependencies)*
- **RN-12:** *(changed)* R-46, the way to clear a started move's mark, is withdrawn, and its ID is not reused. OOS-11 states what holds instead: R-44 keeps a started move from being offered again until the disk shows it done, with no end to that, and R-45 still shows how long ago it was asked for. *because* the owner judged clearing by hand not needed now (`trail/fdr/cycle-1.md` § 2.3, the owner's answer). *(re: R-44, R-45, OOS-11; source: `trail/fdr/cycle-1.md` § 2.3)*
