# FDR — ka-desk

**Status:** Draft
**Owner:** Principal PM
**Version:** 1 — the first statement of ka-desk's behaviour: the project view's five parts, what waits on the owner and how it is answered, the journey moves, the live reading and its failure states, the project switcher, the plain words, and the look's meanings and motion limits.
**Inputs read:** PRD Settled · Finish line declared (its template carries no status line; no companion beside it) · the owner's answers to the project-setup interview (read at `products/ka-desk/docs/trail/prd/cycle-1.md`; the card's path for it does not resolve, see the companion) · brief.md Proposed (its open points are settled by the PRD) · material/ approved 2026-11-19 (no status line) · PRD trail cycle-1, cycle-2 and self_answer-1 · Finish line trail cycle-1, cycle-2 and self_answer-1 · project doctrine (stamped, adds no rule)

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
> and where in it.

---

## Description

ka-desk is the desktop app a KensaiApp owner runs their projects from. It opens on one project and
shows that project's journey as it stands on disk, live: what waits on the owner, what is running,
where the project stands, what comes next and what was walked. The owner makes every journey move
from that screen, and the role that owns each move carries it out. This document states that
behaviour rule by rule, so that each rule can be checked against the running app. It serves the
PRD's purpose: the owner runs KensaiApp from ka-desk instead of the panel and a terminal
(`products/ka-desk/docs/PRD.md` § Purpose, § Goals).

The trace tags use six short names. **PRD** is `products/ka-desk/docs/PRD.md`. **Finish line** is
`system/projects/ka-desk/finish_line.md`. **Brief** is
`docs/proposals/2026-11-19_kensaiapp-management-app/brief.md`. **Look** is
`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md`, the rules of the look the
owner approved on 2026-11-19. **Waiting screen**, **running screen** and **resting screen** are the
three reference screens beside it, `material/reference/project-view-waiting.html`,
`project-view-running.html` and `project-view-resting.html`. **Decisions** is
`products/ka-desk/docs/fdr_decisions.md`.

The words seed, station, change, walk, finish line and trail mean what the PRD's table of six words
says they mean (PRD, the table before § Blurb). A **journey move** and **waits on the owner** mean
what the PRD defines in the paragraph after that table. The **journey server** is KensaiApp's
program that reads a project's journey and asks for its moves (PRD § Dependencies / Integrations).

---

## Rules

### The project view and its five parts

- **R-1:** The project view shows one project at a time. *(traces to: PRD § Core Features, The project view)*
- **R-2:** The project view holds five parts, in this order of prominence: what waits on the owner; what is running now; where the project stands; the seeds not yet picked; the trail. *(traces to: PRD § Core Features, The project view)*
- **R-3:** Each of the five parts is on the screen in every state of the project, including when it holds nothing. *(traces to: PRD § Core Features, The project view)*
- **R-4:** A part that holds nothing says so in words in its own place, such as "Nothing waits on you", "Nothing is running", "No station is open" and "No seed is picked". *(traces to: PRD § Core Features, The project view; PRD § UX Notes, The states the owner lands in; running screen; resting screen)*
- **R-5:** A part whose content the journey server does not give says that it cannot be read yet. It never says that the part is empty. *(traces to: Decisions D-6)*
- **R-6:** When anything waits on the owner, the waiting item is the most prominent thing on the screen when the project opens, with no scrolling and no click. *(traces to: PRD § Success Metrics, What waits is first)*
- **R-7:** At every project size, the first three parts stay on the screen without scrolling. The seeds not yet picked and the trail are shown in short form when showing them in full would push the first three parts off the screen. *(traces to: PRD § Core Features, The project view)*
- **R-8:** The short form of the seeds not yet picked and of the trail states how many entries each holds, and every entry stays reachable by its name from the project view. *(traces to: PRD § Core Features, The project view; PRD § Success Metrics, Readable at both sizes; waiting screen, trail panel)*
- **R-9:** A project whose journey does not exist yet is shown with the words that the project has no journey yet, never as an empty journey. *(traces to: PRD § UX Notes, The states the owner lands in)*

### The header

- **R-10:** The header always shows the instance's name and the project's name. *(traces to: PRD § UX Notes, The header; waiting screen, header)*
- **R-11:** Choosing the instance's name or the project's name in the header opens the project switcher. *(traces to: PRD § UX Notes, The path end to end; waiting screen, header)*
- **R-12:** The header always states the project's state in a few words. When anything waits on the owner, it states how many items wait, as in "1 waiting on you". *(traces to: PRD § UX Notes, The header; waiting screen, header)*
- **R-13:** When nothing waits and a walk runs, the header states "Walk running". *(traces to: PRD § UX Notes, The header; running screen, header)*
- **R-14:** When nothing waits and no walk runs, the header states "Resting". *(traces to: PRD § UX Notes, The header; resting screen, header; Decisions D-1)*
- **R-15:** When the journey server cannot say whether anything waits, the header never states "Resting" or "Walk running" as though nothing waits. It states that what waits cannot be read. *(traces to: Decisions D-6)*

### What waits on the owner

- **R-16:** Three kinds of item wait on the owner: a step that stopped with a question; a move that ended in a choice only the owner makes; and a definition document of the project whose open-questions file waits for answers. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-17:** A definition document counts as waiting only while its open-questions file exists beside it and holds at least one item with no answer yet. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-18:** A waiting definition document is shown with the document's name, the number of items with no answer yet, and the path of its open-questions file. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-19:** A waiting definition document leaves the list when its open-questions file holds no item without an answer, or when the file is gone. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-20:** ka-desk offers no answer for a waiting definition document. The owner answers it in its open-questions file, at the path ka-desk shows. *(traces to: Finish line § Done is checked against the PRD as it stands when the four weeks start; Decisions D-7)*
- **R-21:** A stopped step is shown with the step's name, the question it stopped with in full, and the path of its halt report. *(traces to: PRD § Key Use Cases, 1; waiting screen, Waiting on you panel)*
- **R-22:** A choice only the owner makes is shown with what the choice is, the role that asks for it, and the path of the file it concerns. *(traces to: PRD § Core Features, What waits on the owner; PRD § Core Features, Paths, not documents)*
- **R-23:** When more than one item waits, every one of them is listed in the waiting part, and none is hidden behind another. *(traces to: PRD § Goals, What waits on the owner is never missed)*

### Answering what waits

- **R-24:** The owner can write the answer to a stopped step's question, or to a choice only the owner makes, on the screen, and send it. *(traces to: PRD § Core Features, Answering in the app)*
- **R-25:** A sent answer travels through the journey server to the role that asked. ka-desk never writes the answer into a file. *(traces to: PRD § Core Features, Answering in the app)*
- **R-26:** An answer is offered only while the question still stands on disk. *(traces to: PRD § Core Features, Answering in the app)*
- **R-27:** Once an answer is sent, the screen shows it as sent to the role that asked. It shows the answer as taken only when the disk shows it taken. *(traces to: PRD § Core Features, Answering in the app)*
- **R-28:** If the question was answered somewhere else before the owner's answer was taken, the screen says so and keeps the text the owner wrote. *(traces to: PRD § Core Features, Answering in the app)*
- **R-29:** If the role that asked refuses the answer, the screen says so, gives the reason the role gave, and keeps the text the owner wrote. *(traces to: PRD § Core Features, Answering in the app; PRD § UX Notes, A move was refused)*
- **R-30:** While the journey server cannot be reached, no answer is offered. Text the owner had written before the server was lost is kept, and offered for sending again once the server answers. *(traces to: PRD § Core Features, Answering in the app)*
- **R-31:** While the journey server does not give a way to carry an answer to the step that asked, no answer is offered, and the waiting item shows the path where the owner can answer it. *(traces to: PRD § Gates & External Dependencies; Decisions D-6)*

### What is running now

- **R-32:** While a walk runs, the running part names the change in flight, the step of its chain it is on, and the role carrying that step, as in "The Developer is implementing the change". *(traces to: PRD § Key Use Cases, 2; running screen, Running now panel)*
- **R-33:** The running part states the step's place in the chain as "step <n> of <m>", where <m> is the number of steps the journey server gives for that change. *(traces to: running screen, Running now panel; PRD § Core Features, Every journey move from the screen)*
- **R-34:** The steps of the change in flight are shown in their order, each marked in words as done, running, waiting on the owner, or not reached. *(traces to: PRD § Key Use Cases, 2; waiting screen and running screen, Change in flight)*
- **R-35:** The list of steps in a change is the list the journey server gives. ka-desk holds no list of steps of its own. *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-36:** When the step of the change in flight changes on disk, the running part and the list of steps change with it, without a reload. *(traces to: PRD § Key Use Cases, 2; PRD § Core Features, Live)*
- **R-37:** When a walk reads as running but the run may have stopped, the screen does not keep stating that the walk runs. It states that the run may have stopped. *(traces to: PRD § UX Notes, The states the owner lands in)*

### Where the project stands

- **R-38:** The open station is shown with its title, the word "open", and its reached-when text as the station itself states it. *(traces to: PRD § Core Features, The project view; waiting screen, Station panel)*
- **R-39:** The seed being worked is shown with its title, how many of its stations are reached out of how many it has, as in "0 of 5 stations", and every station on its list in order. *(traces to: PRD § Core Features, The project view; waiting screen, Seed panel)*
- **R-40:** Each station on the seed's list is marked in words as reached, open, or ahead. *(traces to: waiting screen, Seed panel; Look § Colour, a colour never carries a meaning alone)*
- **R-41:** The finish line is shown with its statement of when the product is done. *(traces to: PRD § Key Use Cases, 3; waiting screen, Finish line panel)*
- **R-42:** Where the journey server gives the names of the conditions the finish line is reached by, the finish line part shows those names beside its statement. *(traces to: waiting screen, Finish line panel; Decisions D-12)*

### The seeds not yet picked, and the trail

- **R-43:** Every seed nobody has picked yet is listed by its title. *(traces to: PRD § Core Features, The project view; waiting screen, Seeds not yet picked panel)*
- **R-44:** Choosing a seed not yet picked shows the path of its file, for the owner to copy. It does not pick the seed. *(traces to: PRD § Core Features, Paths, not documents; Decisions D-2)*
- **R-45:** The trail lists by name the seeds, stations and changes already finished. *(traces to: PRD § Core Features, The project view)*
- **R-46:** The trail's short form states how many seeds, stations and changes it holds, as in "6 seeds · 9 stations · 7 changes sealed". *(traces to: waiting screen, Walked so far panel)*
- **R-47:** Seeds that were dropped are counted apart from the trail, labelled "dropped", and each is reachable by name in the same way as a trail entry. *(traces to: waiting screen, Walked so far panel; Decisions D-8)*

### Journey moves

- **R-48:** Every journey move the journey server gives for the project can be asked for from the project view. *(traces to: PRD § Core Features, Every journey move from the screen; PRD § Scope (In))*
- **R-49:** A move is offered only when the journey server says the journey can take that move now. *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-50:** A move the journey server gives no such answer for is not offered. *(traces to: PRD § Core Features, Every journey move from the screen; PRD § Gates & External Dependencies)*
- **R-51:** Each move is phrased as asking the role that owns it, as in "Ask the PM to pick". The role named is the one the journey server gives for that move. *(traces to: PRD § Core Features, Every journey move from the screen; resting screen, Next move panel)*
- **R-52:** ka-desk never carries out a journey move itself. It asks the journey server, and the role that owns the move carries it out. *(traces to: PRD § Purpose; PRD § Out of Scope)*
- **R-53:** The ask to pick a seed names no seed. The PM chooses which seed to pick. *(traces to: PRD § Key Use Cases, 4; Decisions D-2)*
- **R-54:** Once a move is asked for, the screen states that the move was started, the role it was asked of, and how long ago it was asked for. *(traces to: PRD § UX Notes, A move was asked for)*
- **R-55:** A move is shown as done only when the journey on disk shows it done. *(traces to: PRD § UX Notes, A move was asked for; PRD § Success Metrics, Never ahead of the disk)*
- **R-56:** After a move is shown done, the screen names the role that carried it out. *(traces to: PRD § Core Features, Which role ran it)*
- **R-57:** While a move is asked for and not yet shown done, the same move is not offered again. It is offered again once the disk shows it done, once the move is refused, or once ka-desk is started again. *(traces to: PRD § UX Notes, A move was asked for; Decisions D-3)*
- **R-58:** When a move is refused, the screen says so in plain words, gives the reason, and shows the journey unchanged. *(traces to: PRD § UX Notes, A move was refused)*
- **R-59:** Stopping a walk asks the owner to confirm once before the stop is asked for. *(traces to: Decisions D-4)*
- **R-60:** The pick asks only for the pick. Opening the picked seed's first station is a move of its own, offered once the journey server says the journey can take it. *(traces to: PRD § Key Use Cases, 4)*

### Live, and when the journey server cannot be reached

- **R-61:** A change to the project's journey on disk appears on the screen without the owner reloading. *(traces to: PRD § Core Features, Live; PRD § Goals)*
- **R-62:** A change of state on the screen is never ahead of the journey on disk. *(traces to: PRD § Success Metrics, Never ahead of the disk)*
- **R-63:** When the journey server cannot be reached, the screen says so. It keeps the last reading visible and marks it as old. *(traces to: PRD § UX Notes, The journey server cannot be reached)*
- **R-64:** While the journey server cannot be reached, no move and no answer is offered. *(traces to: PRD § UX Notes, The journey server cannot be reached)*
- **R-65:** When the journey server answers again, the screen shows the new reading, and the old mark goes. *(traces to: PRD § UX Notes, The journey server cannot be reached)*

### The project switcher, and what ka-desk remembers

- **R-66:** The project switcher lists the owner's instances and, under each, its projects. Choosing a project opens the project view on it. *(traces to: PRD § Core Features, Project switcher; PRD § Key Use Cases, 5)*
- **R-67:** ka-desk remembers the list of the owner's instances and the project last open, on the owner's computer, and keeps nothing else between starts. *(traces to: PRD § Data & Privacy; PRD § Core Features, Project switcher; Decisions D-10)*
- **R-68:** On start, ka-desk opens on the project last open. *(traces to: PRD § UX Notes, The path end to end)*
- **R-69:** On first use the list of instances is empty, and the screen offers to add an instance by choosing its folder. *(traces to: PRD § Core Features, Project switcher; PRD § UX Notes, First use)*
- **R-70:** Adding an instance puts it on the list and creates nothing on disk. *(traces to: PRD § Core Features, Project switcher)*
- **R-71:** Choosing a folder the journey server does not accept as an instance adds nothing to the list, and the screen says the folder is not an instance. *(traces to: Decisions D-9)*
- **R-72:** An instance on the list whose folder is gone, or is no longer an instance, stays on the list marked as missing until the owner removes it. *(traces to: PRD § Core Features, Project switcher)*
- **R-73:** The owner can remove any instance from the list. Removing it changes nothing in the instance's folder. *(traces to: PRD § Core Features, Project switcher)*
- **R-74:** If the project last open is gone, ka-desk opens on the list of projects instead. *(traces to: PRD § Core Features, Project switcher)*

### Paths, not documents

- **R-75:** Where the screen points at a file, such as a halt report, a change request, an open-questions file, a seed or a trail entry, it shows the file's path and lets the owner copy it. *(traces to: PRD § Core Features, Paths, not documents)*
- **R-76:** ka-desk never displays the content of a document it points at. *(traces to: PRD § Out of Scope, Not a document reader)*
- **R-77:** A path is shown and copied exactly as it stands on disk, in full from the root of the computer's file system, so it opens from any folder. *(traces to: Finish line § What counts as needing a terminal; Decisions D-5)*

### The words on the surface

- **R-78:** The surface names the journey with the six plain words seed, station, change, walk, finish line and trail. *(traces to: PRD § Core Features, Plain words)*
- **R-79:** The surface never shows the journey model's Japanese names, except on a page that explains the model and inside a file's path. *(traces to: PRD § Core Features, Plain words; Decisions D-5)*
- **R-80:** The word "waiting" and the phrase "waits on you" are used only for what waits on the owner. A seed not yet picked is never called waiting. *(traces to: PRD, the definition of waits on the owner; PRD § Core Features, What waits on the owner)*
- **R-81:** The surface is in English only. *(traces to: PRD § UX Notes, Language)*

### The look's meanings, and motion

- **R-82:** The colour the look gives to what waits on the owner, red, marks only what waits on the owner. When nothing waits, nothing on the screen is red. *(traces to: Look § The idea in six rules, rule 2)*
- **R-83:** A colour never carries a meaning alone. Every coloured mark has its word beside it. *(traces to: PRD § UX Notes, Readable for everyone; Look § Colour)*
- **R-84:** Text keeps a contrast of at least 4.5 to 1 against what is behind it. *(traces to: PRD § UX Notes, Readable for everyone)*
- **R-85:** The scene shows the journey as a path of stones across water toward the finish line on the horizon. Each thing in it stands for what the look's table says it stands for. *(traces to: Look § The idea in six rules, rule 1; Look § What each thing on the screen stands for)*
- **R-86:** Every fact the scene shows is also stated in words in the parts of the project view. *(traces to: PRD § UX Notes, Readable for everyone; waiting screen, the scene is hidden from assistive technology)*
- **R-87:** A change of state is shown as a movement, never as a silent redraw. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **R-88:** When anything waits on the owner, the waiting item moves more than anything else on the screen. *(traces to: PRD § UX Notes, Motion is part of the product; Look § The idea in six rules, rule 5)*
- **R-89:** One control, "Pause motion", is always in the header, and states in words whether motion is paused. *(traces to: PRD § Core Features, Motion that can be stopped; waiting screen, header)*
- **R-90:** With "Pause motion" on, nothing on the screen moves on its own, and the scene does not turn toward the pointer. Turning the control off again starts the motion again. *(traces to: PRD § Success Metrics, Motion can be stopped; Look § Depth)*
- **R-91:** With the operating system's reduced-motion setting on, nothing on the screen moves on its own, whatever the state of "Pause motion". *(traces to: PRD § Success Metrics, Motion can be stopped)*
- **R-92:** While motion is stopped, by either means, a change of state is still marked, without movement and with its word beside it. *(traces to: PRD § UX Notes, Motion is part of the product)*

### The keyboard

- **R-93:** Every move and every answer can be made with the keyboard alone. *(traces to: PRD § UX Notes, Readable for everyone)*
- **R-94:** Where the keyboard is in focus is always visible. *(traces to: PRD § UX Notes, Readable for everyone)*
- **R-95:** The keyboard's first stop on the project view is what waits on the owner, and its order follows the order of prominence in R-2. *(traces to: PRD § UX Notes, Readable for everyone)*

### Starting, and the network

- **R-96:** ka-desk starts with one command run from a terminal, and opens in a window of its own. *(traces to: PRD § UX Notes, The path end to end; PRD § Scope (In))*
- **R-97:** With no network, ka-desk stays fully usable, and shows its text in typefaces already on the computer. *(traces to: PRD § UX Notes, No network; PRD § Dependencies / Integrations)*

---

## Product decisions

- **PD-1:** ka-desk reaches a project's journey only through KensaiApp's journey server: to read the journey, to follow a running change, to ask for every journey move and to carry every answer. A change that adds another way in contradicts this decision. *(traces to: PRD § Dependencies / Integrations; PRD § Assumptions)*
- **PD-2:** ka-desk holds no second copy of the journey's rules. Which moves exist, whether the journey can take one now, which role owns it, and which steps a change walks all come from the journey server. *(traces to: PRD § Core Features, Every journey move from the screen)*
- **PD-3:** ka-desk never writes a file inside a journey folder, and never writes an answer into a file. *(traces to: PRD § Out of Scope; PRD § Success Metrics, Moves go through their owner; PRD § Core Features, Answering in the app)*
- **PD-4:** ka-desk has no database and no user accounts. The journey on disk is the only state of a project. *(traces to: PRD § Out of Scope)*
- **PD-5:** Nothing about the owner's projects leaves the owner's computer. The one thing ka-desk fetches from the network is its two typefaces. *(traces to: PRD § Data & Privacy)*
- **PD-6:** ka-desk serves one owner, on their own computer, in a window of its own. It is run from this workshop's code, and it is not published as a package and not sold. *(traces to: PRD § Scope (In); PRD § Out of Scope)*
- **PD-7:** The look the owner approved on 2026-11-19 is the statement of ka-desk's experience, and its values (colours, type, shapes, depth and motion timings) are the look's own. This document pins only what the look's marks mean and the limits on motion. *(traces to: PRD § UX Notes, The look is the approved look)*
- **PD-8:** The journey server is the one seam the PRD and the source material name, and the PRD fixes it as the only way in. Nothing read names a second part that must stay replaceable, so this document states no other replaceability decision. *(traces to: PRD § Assumptions; PRD § Risks, One way in)*

---

## Out of scope

- **OOS-1:** A visual editor for the steps — in KensaiApp, programs decide which step runs next. *(traces to: PRD § Out of Scope)*
- **OOS-2:** Displaying a document's content — ka-desk shows a file's path. *(traces to: PRD § Out of Scope)*
- **OOS-3:** Creating instances or projects, a view of a whole instance, a door for bringing in an existing app, and more than one user. In this version an instance is only a list to switch project from. *(traces to: PRD § Out of Scope; Finish line § What done does not require)*
- **OOS-4:** Notifications outside ka-desk's own window — KensaiApp already sends the owner a message when a launched run stops. *(traces to: PRD § Out of Scope)*
- **OOS-5:** Use away from the owner's computer: no phone and no remote access. *(traces to: PRD § Out of Scope)*
- **OOS-6:** Publishing ka-desk as a package, or selling it. *(traces to: PRD § Out of Scope; Finish line § What done does not require)*
- **OOS-7:** Answering a definition document's open questions inside ka-desk. ka-desk shows the document, its count and its path, and the owner answers in the file. *(traces to: Finish line § Done is checked against the PRD as it stands when the four weeks start; Decisions D-7)*
- **OOS-8:** A view that follows a run's own output, such as the reference running screen's "Follow the run" button. The running part follows the change step by step, and the journey server does not follow the run. *(traces to: PRD § UX Notes, A move was asked for; PRD § Risks; Decisions D-11)*
- **OOS-9:** The parts of the bigger app the PRD leaves for later. Each is added by a revision of the PRD and walked as a journey of its own. *(traces to: Finish line § Done can be reached, and the work goes on after it)*

---

## Examples

| Input / Scenario | Expected behaviour | Rule |
|---|---|---|
| A specs step stops with a question, while a walk is running on tracker18. | The waiting item leads the screen: "The specs step stopped with a question", the question in full, and the halt report's path. The header states "1 waiting on you", not "Walk running". The specs step's stone is red. | R-6, R-12, R-21, R-82 |
| A walk runs, the change is on its implementation step, and nothing waits. | The waiting part states "Nothing waits on you". The running part states "The Developer is implementing the change" and "implementation · step 6 of 11". The header states "Walk running". Nothing on the screen is red. | R-4, R-13, R-32, R-33, R-82 |
| No seed is picked and nothing runs. | The waiting part states "Nothing waits on you" and the running part states "Nothing is running". The station part states "No station is open". "Ask the PM to pick" is offered if the journey server says the journey can take it. The header states "Resting". | R-4, R-14, R-49, R-51 |
| The journey server does not yet give the seeds not yet picked, or whether any move can be taken now. | The seeds part states that it cannot be read yet, rather than "No seeds". No move is offered at all. The rest of the screen works. | R-5, R-50 |
| The owner asks the PM to pick, and the pick has not landed on disk. | The screen states that the pick was asked of the PM and how long ago. "Ask the PM to pick" is not offered again. The picked seed appears only once it is on disk, and the screen then names the PM as the role that ran it. | R-54, R-55, R-56, R-57 |
| The owner writes an answer, and the question is answered in a terminal before it is taken. | The screen states that the question was answered elsewhere, and the owner's text stays on the screen. | R-28 |
| The journey server stops answering while the owner is typing an answer. | The screen states that the server cannot be reached and marks the last reading as old. No move and no answer is offered. The owner's text is kept, and offered for sending once the server answers. | R-30, R-63, R-64 |
| The PRD's open-questions file holds two items with no answer yet. | The waiting part lists the PRD, "2 items wait" and the file's path, which the owner can copy. No answer is offered for it. The entry leaves once both items are answered or the file is gone. | R-18, R-19, R-20 |
| A project has 28 seeds not yet picked and 79 stations in its trail. | The first three parts stay on the screen without scrolling. The seeds part and the trail show their counts in short form. Any one of the 28 seeds, and any one of the 79 stations, can be reached by its name. | R-7, R-8 |
| The owner turns on "Pause motion", and then a step finishes. | Nothing moves on its own, and the scene does not follow the pointer. The step's mark changes to "done", without movement, with the word beside it. | R-90, R-92 |
| The owner adds a folder that holds no instance. | The list of instances is unchanged, and the screen says the folder is not an instance. | R-71 |
| A seed's file sits under a folder named with a Japanese journey word. | The path is shown and copied exactly as it stands on disk, Japanese folder name included. No label elsewhere on the surface uses that word. | R-77, R-79 |

---

## FDR Review Notes

- **RN-1:** *(added)* The behaviour of the screens is drawn from the approved look and its three reference screens wherever the PRD leaves the detail open — *because* the owner directed it for this run, on 2026-11-21, in the session that started the run: "The design should come from the material." Where the screens and the PRD disagree, the PRD's statement is the rule, and each disagreement is a choice to confirm in the companion. *(re: R-10 to R-14, R-21, R-32 to R-34, R-38 to R-47, R-82 to R-90; source: owner directive, 2026-11-21)*
- **RN-2:** *(changed)* The waiting screen and the resting screen leave out the running part, and the resting screen leaves out "Nothing waits on you". R-3 and R-4 keep every part in its place — *because* the PRD says "A part with nothing in it keeps its place and says so". *(re: R-3, R-4; source: PRD § Core Features, The project view)*
- **RN-3:** *(changed)* The reference screens offer "Read the halt report", "Open the change request" and "Open the trail". R-75 and R-76 turn the first two into a path the owner copies, and the third into the full list of the trail by name — *because* the PRD says ka-desk shows a file's path and is not a document reader. *(re: R-75, R-76, R-45; source: PRD § Core Features, Paths, not documents)*
- **RN-4:** *(changed)* The scene's label "5 seeds waiting" becomes a count of seeds not yet picked — *because* the PRD gives "waits on the owner" one meaning, and a second use of "waiting" for seeds would make the screen's most important word mean two things. *(re: R-80; source: PRD, the definition of waits on the owner)*
- **RN-5:** *(changed)* The resting screen says "The PM runs the pick and opens its first station." R-60 keeps the pick and the opening of a station as two moves — *because* the PRD lists picking a seed and opening a station as separate moves. *(re: R-60; source: PRD § Key Use Cases, 4)*
- **RN-6:** *(added)* R-5 and R-15 say a part the journey server does not give "cannot be read yet", never "empty" — *because* the PRD's goal is that the screen tells the truth about the disk, and its gate says those parts are not offered until the server gives them. Stating "Nothing waits on you" when the server cannot read what waits would be false. *(re: R-5, R-15, R-31; source: PRD § Goals; PRD § Gates & External Dependencies; Decisions D-6)*
- **RN-7:** *(added)* The 2-second bar on how soon a change appears is not restated as a rule — *because* how fast the screen follows the disk can change without changing what the product does, and the brief places that bar in the NFDR. The PRD's *Live* bar stays the measure of a release. *(re: R-61; source: PRD § Success Metrics, Live; Brief § Only the PRD and the finish line are written first)*
- **RN-8:** *(added)* The implementation shape the owner chose in the brief, a Rust core with a web surface in a Tauri shell, is not stated here — *because* the brief places it in the ADR, and it constrains how ka-desk is built rather than what it does. *(re: PD-6; source: Brief § Only the PRD and the finish line are written first)*
- **RN-9:** *(added)* R-38 takes the reached-when from the open station itself — *because* the PRD names "the open station with its reached-when", and the look notes that its sample text is a shortened form of the seed's text, not the station's. *(re: R-38; source: PRD § Core Features, The project view; Look § What in the reference screens is real and what is a sample)*
- **RN-10:** *(added)* The list of things the journey server does not give yet is the PRD's gate, and it decides which rules can be met at the first release. The rules are stated in full regardless, because the gate decides when, not what. *(re: R-5, R-31, R-50; source: PRD § Gates & External Dependencies)*
- **RN-11:** *(added)* The card's first `Source material:` entry, the owner's interview answers, was read at `products/ka-desk/docs/trail/prd/cycle-1.md`. The card writes it as `docs/trail/prd/cycle-1.md`, which does not resolve from the instance root. *(re: Inputs read; source: `system/projects/ka-desk/project.md`, the `Source material:` line)*
