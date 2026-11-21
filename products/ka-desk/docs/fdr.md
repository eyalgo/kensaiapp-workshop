# FDR — ka-desk

**Status:** Draft
**Owner:** Principal PM
**Version:** 1 — first statement of ka-desk's behaviour: the project view's five parts, what waits on the owner and how it is answered, the journey moves, the live reading and its failure states, the project switcher, file paths, plain words, motion and keyboard use.
**Inputs read:** PRD Settled · Finish line no status line · the owner's answers to the project-setup interview (`products/ka-desk/docs/trail/prd/cycle-1.md`) answered · brief.md Proposed · material/ approved 2026-11-19 · PRD trail cycle-2 answered · PRD self-answer report self_answer-1 recorded · project doctrine stamped, nothing declared · writing bar Settled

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

ka-desk is the desktop app an owner runs KensaiApp from. It opens on one project and shows that
project's journey as it stands on disk, with no reload. It shows what waits on the owner first, then
what is running, where the project stands, what comes next and what was walked. The owner makes every
journey move from that screen, and the role that owns each move carries it out (`products/ka-desk/docs/PRD.md`
§ Purpose). This document states that behaviour rule by rule.

Its words follow the PRD. A **seed**, a **station**, a **change**, a **walk**, the **finish line** and
the **trail** mean what the PRD's table of six plain words says. A **journey move** and **waits on the
owner** mean what the PRD's opening defines. The **journey server** is KensaiApp's program that reads a
project's journey and asks for its moves (PRD § Dependencies / Integrations). Two documents from the
project card's `Source material:` line are cited by short name. "The brief" is
`docs/proposals/2026-11-19_kensaiapp-management-app/brief.md`. "The approved look" is the
`material/` folder beside it, with `material/README.md` and its three reference screens under
`material/reference/`.

There is no SRS and no SDD. The project card reads `Definition: prd-and-finish-line`, so the PRD is the
source of every behavioural obligation, and the approved look details it.

---

## Rules

### The project view and its five parts

- **R-1:** The project view shows one project at a time. *(traces to: PRD § Scope (In))*
- **R-2:** The project view shows five parts, in this order of prominence: what waits on the owner; what is running now; where the project stands; the seeds not yet picked; the trail. *(traces to: PRD § Core Features, The project view)*
- **R-3:** A part with nothing in it keeps its place and says so in words. When nothing waits, the first part reads "Nothing waits on you". *(traces to: PRD § Core Features, The project view)*
- **R-4:** When no seed is picked, the third part reads "No seed is picked", offers the move that picks one, and reads "No station is open". *(traces to: PRD § UX Notes, The states the owner lands in, Resting)*
- **R-5:** At every project size, the first three parts are on the screen without scrolling. The seeds not yet picked and the trail are shown in short form wherever their full lists would push the first three parts off the screen. *(traces to: PRD § Core Features, The project view)*
- **R-6:** The short form of the seeds not yet picked shows how many there are and the names of as many as fit. *(traces to: material/reference/project-view-running.html, Seeds not yet picked)*
- **R-7:** The short form of the trail shows how many seeds, stations and sealed changes it holds, and how many changes were dropped. *(traces to: material/reference/project-view-running.html, Walked so far)*
- **R-8:** Every seed not yet picked and every trail entry can be reached by its name from the project view, on a project of any size. *(traces to: PRD § Success Metrics, Readable at both sizes)*
- **R-9:** The full list of seeds not yet picked, and the full trail, each open in one step from their part. Each list narrows to the entries whose names hold the text the owner types. *(traces to: fdr_decisions.md D-7)*

### The header

- **R-10:** The header always shows the instance's name and the project's name. *(traces to: PRD § UX Notes, The header)*
- **R-11:** The header always shows the project's state in words. It reads "<n> waiting on you" when n things wait, with n of 1 or more. Otherwise it reads "Walk running" while a walk runs. Otherwise it reads "Resting". *(traces to: fdr_decisions.md D-1)*
- **R-12:** The number n in the header equals the number of entries in the first part. *(traces to: fdr_decisions.md D-1)*
- **R-13:** The control that pauses motion is in the header on every screen. *(traces to: material/README.md § The idea in six rules, rule 4)*

### What waits on the owner

- **R-14:** Three kinds of thing wait on the owner, and only these three: a step that stopped with a question; a move that ended in a choice only the owner makes; and a definition document of the project whose open questions wait for the owner's answers. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-15:** An entry for a stopped step shows which step stopped, the question it asked in full, and the path of the report the step left. *(traces to: material/reference/project-view-waiting.html, Waiting on you)*
- **R-16:** An entry for a choice only the owner makes shows what the choice is and which move ended in it. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-17:** A definition document counts as waiting only while its open-questions file exists beside it and holds at least one item with no answer. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-18:** An entry for a waiting definition document shows the document's name, how many of its items have no answer, and the path of its open-questions file. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-19:** A definition document's entry leaves the first part when every item in its open-questions file is answered, or when the file is gone. *(traces to: PRD § Core Features, What waits on the owner)*
- **R-20:** When anything waits, opening the project shows it as the most prominent thing on the screen, with no scrolling and no click. *(traces to: PRD § Success Metrics, What waits is first)*
- **R-21:** When several things wait, the first part lists every one. Stopped steps come first, then choices only the owner makes, then definition documents. *(traces to: fdr_decisions.md D-2)*

### Answering what waits

- **R-22:** The owner can answer a stopped step's question by writing the answer on the screen and sending it. *(traces to: PRD § Core Features, Answering in the app)*
- **R-23:** The owner answers a choice only the owner makes the same way: by writing the answer on the screen and sending it to the role whose move ended in the choice. *(traces to: fdr_decisions.md D-6)*
- **R-24:** An answer is carried to the role that asked through the journey server. ka-desk writes no answer into any file. *(traces to: PRD § Core Features, Answering in the app)*
- **R-25:** An answer is offered only while the question still stands on disk. *(traces to: PRD § Core Features, Answering in the app)*
- **R-26:** Once an answer is sent, the entry shows it as sent to the role that asked. It shows the answer as taken only once the disk shows it taken. *(traces to: PRD § Core Features, Answering in the app)*
- **R-27:** If the question was answered somewhere else before the answer arrived, the screen says so and keeps the text the owner wrote. *(traces to: PRD § Core Features, Answering in the app)*
- **R-28:** If the role refuses the answer, the screen says so and keeps the text the owner wrote. *(traces to: PRD § Core Features, Answering in the app)*
- **R-29:** While the journey server cannot be reached, no answer is offered. Text the owner already wrote stays on the screen. *(traces to: PRD § Core Features, Answering in the app)*
- **R-30:** Text the owner wrote and did not send is not kept once ka-desk closes. *(traces to: PRD § Data & Privacy)*
- **R-31:** A waiting definition document is not answered inside ka-desk. Its entry gives the path of its open-questions file, and the owner answers in that file. *(traces to: PRD § Core Features, What waits on the owner; finish line § Done is checked against the PRD as it stands when the four weeks start)*

### Journey moves

- **R-32:** Every journey move the journey server offers for the project can be asked for from the screen. The moves the PRD names are picking a seed, opening a station, starting a walk and stopping one. *(traces to: PRD § Core Features, Every journey move from the screen; PRD § Scope (In))*
- **R-33:** Each move is labelled as asking the role that owns it, in the form "Ask the PM to pick". *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-34:** The role a move's label names, and the role named after the move, are the roles the journey server reports for that move. *(traces to: fdr_decisions.md D-3)*
- **R-35:** A move is offered only while the journey server says the journey can take it now. *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-36:** ka-desk does not work out from the journey's files whether a move can be taken. *(traces to: PRD § Core Features, Every journey move from the screen)*
- **R-37:** One press on an offered move asks for it once. No confirmation step comes between the press and the ask. *(traces to: fdr_decisions.md D-4)*
- **R-38:** Where the journey server says a move needs something from the owner beyond the press, ka-desk asks the owner for it on the screen before it asks for the move. *(traces to: fdr_decisions.md D-5)*
- **R-39:** After a move is asked for, the screen says the move was started and which role it went to. It also shows how long ago the move was asked for. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **R-40:** A move that was asked for is shown done only once the journey on disk shows it done. *(traces to: PRD § Success Metrics, Never ahead of the disk)*
- **R-41:** While a move is asked for and not yet shown done on disk, the same move is not offered again. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **R-42:** ka-desk never shows a move as failed. It shows how long ago the move was asked for instead. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*
- **R-43:** A move that was asked for is remembered only while ka-desk runs. After ka-desk restarts, the move is offered again wherever the journey server says the journey can take it. *(traces to: PRD § Data & Privacy)*
- **R-44:** When the journey server refuses a move, the screen says so plainly, gives the reason the server gave, and shows the journey unchanged. *(traces to: PRD § UX Notes, The states the owner lands in, A move was refused)*
- **R-45:** Once a move is shown done, the screen names the role that carried it out. *(traces to: PRD § Core Features, Which role ran it)*
- **R-46:** ka-desk asks for no move the owner did not ask for. *(traces to: PRD § Key Use Cases, 4; PRD § Assumptions, What it costs)*
- **R-47:** ka-desk writes no file inside any journey folder. *(traces to: PRD § Out of Scope)*

### What is running now

- **R-48:** While a change is in flight, the second part shows the change's name, every step of its chain in order, and which step it is on now. *(traces to: PRD § Key Use Cases, 2; PRD § Core Features, The project view)*
- **R-49:** Each step of the chain is marked as done, running, waiting on the owner, or not reached, and each mark carries its word. *(traces to: material/README.md § What each thing on the screen stands for; PRD § UX Notes, Readable for everyone who uses it)*
- **R-50:** The step the chain is on changes on the screen as the chain moves, with no reload. *(traces to: PRD § Key Use Cases, 2)*
- **R-51:** When no change is in flight, the second part says so. *(traces to: PRD § Core Features, The project view)*
- **R-52:** When the journey reads a walk as running and ka-desk cannot confirm a run is alive, the screen says the run may have stopped. It does not show the walk as surely running. *(traces to: PRD § UX Notes, The states the owner lands in, A walk reads as running but nothing is running)*

### Where the project stands

- **R-53:** The third part shows the project's finish line as its statement of when the product is done. *(traces to: fdr_decisions.md D-8)*
- **R-54:** The third part shows the open station's name and what it is reached when. *(traces to: PRD § Core Features, The project view)*
- **R-55:** The third part shows the seed being worked, every station on its list by name, which of them is open, and how many of them are reached. *(traces to: PRD § Core Features, The project view; material/reference/project-view-running.html, Seed)*

### The live reading and its failure states

- **R-56:** The screen follows the journey on disk with no reload. A change to a journey file appears on the screen without the owner doing anything. *(traces to: PRD § Core Features, Live)*
- **R-57:** A change to a definition document's open-questions file appears in the first part without the owner doing anything. *(traces to: PRD § Goals, The screen tells the truth about the disk, live)*
- **R-58:** While the journey server cannot be reached, the screen says so and keeps the last reading visible, marked as old. It offers no move and no answer. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*
- **R-59:** When the journey server answers again, the screen returns to the live reading with no reload. *(traces to: PRD § UX Notes, The states the owner lands in, The journey server cannot be reached)*
- **R-60:** A project with no journey shows that the project has no journey yet, rather than an empty journey. *(traces to: PRD § UX Notes, The states the owner lands in, A project with no journey)*
- **R-61:** A part or a move the journey server does not give yet keeps its place on the screen and says it is not available yet. Every other part and move works without it. *(traces to: fdr_decisions.md D-10)*

### The project switcher

- **R-62:** The project switcher is opened from the header and lists the owner's instances and, under each, its projects. *(traces to: PRD § Core Features, Project switcher; PRD § UX Notes, The path end to end)*
- **R-63:** Choosing a project in the switcher opens that project's view. *(traces to: PRD § Key Use Cases, 5)*
- **R-64:** ka-desk keeps the list of the owner's instances, and which project was open last, on the owner's computer across restarts. *(traces to: PRD § Data & Privacy)*
- **R-65:** ka-desk opens on the project that was open last. *(traces to: PRD § UX Notes, The path end to end)*
- **R-66:** On first use the list of instances is empty, and the screen offers to add an instance by choosing its folder. *(traces to: PRD § Core Features, Project switcher)*
- **R-67:** Adding an instance to the list writes nothing into the instance's folder. *(traces to: PRD § Core Features, Project switcher; PRD § Out of Scope)*
- **R-68:** An instance whose folder is gone, or whose folder is not an instance, stays in the list marked as missing until the owner removes it. *(traces to: PRD § Core Features, Project switcher)*
- **R-69:** The owner can remove an instance from the list. Removing it deletes nothing on disk. *(traces to: PRD § Core Features, Project switcher; PRD § Out of Scope)*
- **R-70:** If the project open last is gone, ka-desk opens on the list of its instance's projects. If that instance is missing too, it opens on the list of instances. *(traces to: PRD § Core Features, Project switcher)*

### Files are shown by their path

- **R-71:** Where the screen points at a file, such as a step's report, a change request or a trail entry, it shows the file's path and a control that copies the path. *(traces to: PRD § Core Features, Paths, not documents)*
- **R-72:** ka-desk does not display the contents of any document. *(traces to: PRD § Core Features, Paths, not documents; PRD § Out of Scope)*
- **R-73:** ka-desk does not hand a file to another app to open. Copying the path is the one action it offers on a file. *(traces to: PRD § Core Features, Paths, not documents; finish line § What counts as needing a terminal)*

### Plain words

- **R-74:** The surface names the journey's things with the six plain words: seed, station, change, walk, finish line and trail. *(traces to: PRD § Core Features, Plain words)*
- **R-75:** No screen shows the journey model's Japanese names, except a page whose purpose is to explain the model. *(traces to: PRD § Core Features, Plain words)*
- **R-76:** The surface never calls the seeds not yet picked "waiting". "Waiting" is used only for what waits on the owner. *(traces to: fdr_decisions.md D-9)*
- **R-77:** The surface is in English only. *(traces to: PRD § UX Notes, Language)*

### Motion

- **R-78:** While motion is on, a change of state on the screen is shown as a movement, never as a silent redraw. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **R-79:** While something waits on the owner and motion is on, what waits is the most prominent moving thing on the screen. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **R-80:** With the pause control on, nothing on the screen moves on its own. *(traces to: PRD § Success Metrics, Motion can be stopped)*
- **R-81:** With the operating system's reduced-motion setting on, nothing on the screen moves on its own, whatever the pause control's state. *(traces to: PRD § Success Metrics, Motion can be stopped)*
- **R-82:** While motion is stopped, by either means, a change of state is still marked, without movement and with its word beside it. *(traces to: PRD § UX Notes, Motion is part of the product)*
- **R-83:** Turning the pause control off starts motion again, unless the reduced-motion setting is on. *(traces to: PRD § Core Features, Motion that can be stopped)*

### Readable for everyone, and the keyboard

- **R-84:** A colour never carries a meaning alone: the word for that meaning is always beside it. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-85:** All text has a contrast of at least 4.5 to 1 against what is behind it. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-86:** Every move and every answer can be made with the keyboard alone. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-87:** Where the keyboard focus is, is always visible. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*
- **R-88:** The keyboard moves through the screen in the screen's order of prominence. When something waits, the first keyboard stop is what waits on the owner. *(traces to: PRD § UX Notes, Readable for everyone who uses it)*

### Starting, and running with no network

- **R-89:** ka-desk starts with one command, run from a terminal, and opens in a window of its own rather than a browser tab. *(traces to: PRD § UX Notes, The path end to end; PRD § Scope (In))*
- **R-90:** With no network, ka-desk stays fully usable and shows its text in fallback typefaces. *(traces to: PRD § UX Notes, The states the owner lands in, No network)*
- **R-91:** The only thing ka-desk fetches from the network is its two typefaces. *(traces to: PRD § Data & Privacy)*

---

## Product decisions

- **PD-1:** The journey server is the one way ka-desk reads a journey, follows a running change, carries an answer and asks for a move. ka-desk runs no journey reader and no launcher of its own, and holds no second copy of the journey's rules. *(traces to: PRD § Assumptions; PRD § Dependencies / Integrations; brief § The app is a Rust core with a web surface in a Tauri shell)*
- **PD-2:** ka-desk never writes inside a journey folder. It asks, and the role that owns the move writes. *(traces to: PRD § Out of Scope)*
- **PD-3:** ka-desk has no database and no user accounts. The journey on disk is the only state, and the only things ka-desk keeps are the list of the owner's instances and the project open last. *(traces to: PRD § Out of Scope; PRD § Data & Privacy)*
- **PD-4:** Nothing about the owner's projects leaves the computer. *(traces to: PRD § Data & Privacy)*
- **PD-5:** ka-desk serves one owner on one computer. It has no sign-in, and whoever uses it acts as the owner, so every move and answer it offers is open to that person. *(traces to: PRD § Target Users; PRD § Out of Scope)*
- **PD-6:** ka-desk is a desktop app in a window of its own, run on the computer that holds the owner's instances. *(traces to: PRD § Scope (In); PRD § Assumptions)*
- **PD-7:** The surface uses plain English words, and English only. *(traces to: PRD § Core Features, Plain words; PRD § UX Notes, Language)*
- **PD-8:** Motion and depth are requirements of the product, not decoration. The approved look and its three reference screens are the statement of the experience, and this document does not restate how anything looks. *(traces to: PRD § UX Notes, The look is the approved look; PRD § Goals)*
- **PD-9:** The one seam the inputs name is the journey server. What ka-desk shows and offers follows what the server gives, so a part or move the server comes to give is offered without any rule here changing. No input names another seam, and this document invents none. *(traces to: PRD § Gates & External Dependencies; PRD § Risks, One way in)*
- **PD-10:** ka-desk is not published as a package and not sold. It is run from this workshop's code by its owner, and adds no running cost of its own. *(traces to: PRD § Out of Scope; PRD § Assumptions, What it costs)*

---

## Out of scope

- **OOS-1:** A visual editor for the steps. In KensaiApp, programs decide which step runs next. *(traces to: PRD § Out of Scope)*
- **OOS-2:** Reading documents inside ka-desk. It shows a file's path. *(traces to: PRD § Out of Scope)*
- **OOS-3:** A database and user accounts. *(traces to: PRD § Out of Scope)*
- **OOS-4:** Creating instances or projects. Adding an instance to the switcher's list is not creating one. *(traces to: PRD § Out of Scope; PRD § Core Features, Project switcher)*
- **OOS-5:** A view of a whole instance. An instance is only a list to switch project from. *(traces to: PRD § Out of Scope)*
- **OOS-6:** A door for a newcomer who brings an existing app and its issues. *(traces to: PRD § Out of Scope)*
- **OOS-7:** More than one user. *(traces to: PRD § Out of Scope)*
- **OOS-8:** Notifications outside ka-desk's own window. KensaiApp already sends the owner a message when a launched run stops. *(traces to: PRD § Out of Scope)*
- **OOS-9:** Use away from the owner's computer: no phone and no remote access. *(traces to: PRD § Out of Scope)*
- **OOS-10:** Publishing ka-desk as a package, or selling it. *(traces to: PRD § Out of Scope)*
- **OOS-11:** Answering a definition document's open questions inside ka-desk. The owner answers in the file whose path ka-desk shows. *(traces to: PRD § Core Features, What waits on the owner; finish line § Done is checked against the PRD as it stands when the four weeks start)*
- **OOS-12:** Reporting that a run failed. The journey server does not follow a run, so ka-desk shows how long ago a move was asked for instead. *(traces to: PRD § UX Notes, The states the owner lands in, A move was asked for)*

---

## Examples

| Input / Scenario | Expected behaviour | Rule |
|---|---|---|
| A walk runs, and the specs step of its change stops with a question. | The header reads "1 waiting on you", not "Walk running". The question leads the screen. The chain marks the specs step as waiting on the owner. | R-11, R-20, R-49 |
| Nothing waits, no walk runs, a seed is picked and a station is open. | The header reads "Resting". The first part reads "Nothing waits on you". | R-3, R-11 |
| The PRD's open-questions file holds 4 items and 1 of them is answered. | The first part lists the PRD, with 3 items waiting and the file's path. The entry offers no answer box. | R-17, R-18, R-31 |
| The owner answers all 3 remaining items in that file and saves it. | The PRD's entry leaves the first part without a reload. | R-19, R-57 |
| The owner sends an answer, and the step's question is still on disk. | The entry reads as sent to the role that asked. It reads as taken only once the disk shows the answer taken. | R-26 |
| The owner wrote an answer, and the same question is answered from a terminal before it is sent. | The screen says the question was answered elsewhere, and the owner's text is still in the answer box. | R-27 |
| The owner presses "Ask the PM to pick". | The screen says the pick was started and went to the PM, and shows "asked 0 minutes ago". The pick is not offered again until the picked seed is on disk, and the seed is then shown. | R-39, R-40, R-41 |
| Twenty minutes after a pick was asked for, no picked seed is on disk. | The screen still says the pick was started, and shows "asked 20 minutes ago". It does not say the pick failed. | R-42 |
| The journey server refuses "open a station" and gives a reason. | The screen says the move was refused and gives that reason. The journey on the screen is unchanged. | R-44 |
| The journey server stops answering. | The screen says it cannot reach the journey server. The last reading stays, marked as old. No move and no answer is offered. | R-58 |
| The project open last was deleted, and its instance is still on disk. | ka-desk opens on that instance's list of projects. | R-70 |
| The instance's folder was moved away. | The instance stays in the list, marked as missing, until the owner removes it. | R-68 |
| Reduced motion is on in the operating system, and a station closes. | Nothing moves. The closed station is marked as reached, with its word beside it. | R-81, R-82 |
| The owner types "slab" in the full list of seeds not yet picked. | The list shows only the seeds whose names hold "slab". | R-9 |

---

## FDR Review Notes

- **RN-1:** *(added)* Where the inputs set no order or form, rules R-9, R-11, R-12, R-21, R-23, R-34, R-37, R-38, R-53, R-61 and R-76 trace to entries in `products/ka-desk/docs/fdr_decisions.md` — *because* no document the run read states those calls. Each is also a choice for the owner to confirm in `products/ka-desk/docs/fdr_open_issues.md` § 2. *(re: R-9, R-11, R-12, R-21, R-23, R-34, R-37, R-38, R-53, R-61, R-76; source: fdr_decisions.md D-1 to D-10)*
- **RN-2:** *(added)* R-30 and R-43 say that unsent text and a move's asked state are not kept across a restart — *because* the PRD's Data & Privacy section names the only two things ka-desk keeps: the list of instances and the project open last. Keeping anything else would add a third. *(re: R-30, R-43; source: PRD § Data & Privacy)*
- **RN-3:** *(added)* R-67 and R-69 say that adding or removing an instance writes or deletes nothing on disk — *because* the PRD says adding one is not creating an instance, and that ka-desk never writes inside a journey folder. *(re: R-67, R-69; source: PRD § Core Features, Project switcher; PRD § Out of Scope)*
- **RN-4:** *(added)* R-70's second sentence, for a project whose instance is also missing, follows from the PRD's two rules in its Project switcher feature — *because* the list of an instance's projects cannot be read when the instance is missing, and the PRD keeps the missing instance listed. *(re: R-70; source: PRD § Core Features, Project switcher)*
- **RN-5:** *(added)* R-46 says ka-desk asks for no move the owner did not ask for — *because* the PRD's fourth use case has the owner ask, and its cost assumption says each move is a run the owner would otherwise start. *(re: R-46; source: PRD § Key Use Cases, 4; PRD § Assumptions)*
- **RN-6:** *(added)* R-57 widens the live reading to the open-questions files of definition documents. Those files sit outside the journey folders, and the PRD's Live bar names only journey files — *because* the PRD's goal says a change on disk shows up without a reload, and the third kind of waiting item is read from those files. *(re: R-57; source: PRD § Goals)*
- **RN-7:** *(changed)* The approved look's reference screens carry the buttons "Read the halt report", "Open the change request" and "Open the trail". R-71 to R-73 read the first two as showing and copying a path, and R-9 reads "Open the trail" as opening the full list of trail entries by name — *because* the PRD says ka-desk shows a file's path and does not display the document. A `Source material:` document never outranks the PRD, so the disagreement goes to the owner as `products/ka-desk/docs/fdr_open_issues.md` § 2.12. *(re: R-9, R-71, R-72, R-73; source: material/reference/project-view-waiting.html; PRD § Core Features, Paths, not documents)*
- **RN-8:** *(changed)* The running and waiting reference screens label the seeds not yet picked "5 seeds waiting" in their header scene. R-76 keeps "waiting" for what waits on the owner only — *because* the PRD defines what waits on the owner, and one word for two things breaks that definition on the screen. *(re: R-76; source: material/reference/project-view-running.html; PRD, the opening definition of waits on the owner)*
- **RN-9:** *(added)* The PRD's Live bar sets 2 seconds from a change on disk to the change on screen. This FDR states the behaviour, a screen that follows the disk with no reload, and leaves the number to the NFDR — *because* a latency figure is what a behaviour-preserving change may move. The brief's own table also places "how soon a change on disk appears" in the NFDR. The PRD's bar is unchanged and still binds the release. *(re: R-56; source: PRD § Success Metrics, Live; brief § Only the PRD and the finish line are written first)*
- **RN-10:** *(added)* The choice of a Rust core, a web surface and a Tauri shell is not a product decision here — *because* the brief's table places it in the ADR, which is the Principal Architect's. *(re: PD-6; source: brief § Only the PRD and the finish line are written first)*
- **RN-11:** *(added)* The reference screens' "Follow the run" control on the running screen has no rule here — *because* no document the run read says what it does, and the PRD wins over a `Source material:` document. It is an open question in `products/ka-desk/docs/fdr_open_issues.md` § 1.3. *(re: R-48; source: material/reference/project-view-running.html)*
- **RN-12:** *(added)* The PRD's gate says the journey server does not yet give several parts and moves that rules here need, among them the seeds not yet picked, the finish line, what waits and starting or stopping a walk. The rules are stated as the product's behaviour all the same — *because* the gate decides when the first release can meet the PRD, not what the product is. R-61 says what the screen does until then. *(re: R-14, R-22, R-32, R-35, R-53, R-61; source: PRD § Gates & External Dependencies)*
