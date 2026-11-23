# FDR — tracker18

**Status:** Settled
**Owner:** Principal PM
**Version:** 6 — the end-to-end tests' third leg is headless WebKit, the engine Safari is built on, run with no window, in place of the released Safari. No automated check runs in the released Safari. This follows the owner's ruling of 2026-11-23, as the PM recorded it (`products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1), which the PRD at version 5, the SRS at version 5 and the SDD at version 8 already state. The WebKit leg runs on every machine the suite runs on, a Mac or not, from a build setup fetches once with the network on. On Linux that step also installs the build's system libraries and asks for administrator rights. R-11, R-138 to R-140, R-171, R-200 and R-203 are restated, R-205 to R-208 and OOS-26 added, and PD-8 and PD-12 restated. PD-9 stands: Safari stays a supported browser on a Mac (RN-22). Nothing is left for the owner, so the companion is removed and this document is Settled (RN-23). At 5: the owner's answer to the fourth companion folded in (`products/tracker18/docs/trail/fdr/cycle-4.md` § 2.1, with the reasoning in `products/tracker18/docs/trail/fdr/self_answer-4.md` § 2.1). The answer confirms version 4's three record updates as drafted: RN-18's bullet on Edge stands as the record of version 3, the Inputs read line names the inputs as they stand, and PD-9 also traces to the PRD's § Out of Scope "Edge" line. No rule, product decision, exclusion or example moves. Nothing is left for the owner, so the companion is removed and this document is Settled (RN-21). At 4: the owner's answer to the third companion folded in (`products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1, with the reasoning in `products/tracker18/docs/trail/fdr/self_answer-3.md` § 3.1). The container runtime the end-to-end tests need also answers at the socket they reach: the one `DOCKER_HOST` names, or else the system's default socket. For a machine whose runtime offers no socket there, the instructions say how to make one. R-138, R-200 and PD-8 are restated, R-204 is added, RN-14 follows, and RN-20 gives the reason. RN-18 and the Inputs read line are brought up to date with the PRD at version 4, the SDD at version 6 and the finish line's second round, and PD-9 also traces to the PRD's new Edge line, as the companion's § 2.1 drafts. That draft waits for the owner, so this document is Draft (RN-20). At 3: the owner's answer to the second companion folded in (`products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1, with the reasoning in `products/tracker18/docs/trail/fdr/self_answer-2.md` § 3.1). The end-to-end tests run in three browsers: Chrome and Firefox from images a setup command builds on the machine, and Safari on a Mac. Edge is not supported, and nobody installs a browser or fetches a driver to run the suite. R-11, R-138 and R-200 are restated, R-202 and R-203 added, R-136, R-141 and R-201 withdrawn, and PD-8, PD-9 and PD-12 restated (RN-18). The SRS and the SDD, each at version 4, state the same change. Nothing is left for the owner, so the companion is removed and this document stays Settled (RN-19). At 2: the owner's answers to the first companion folded in (`products/tracker18/docs/trail/fdr/cycle-1.md`, with the reasoning in `products/tracker18/docs/trail/fdr/self_answer-1.md`). Carrying tracker17's FDR by reference is confirmed (§ 2.1). PD-20 is confirmed, and now says it does not cover starting tracker17 as a separate program beside tracker18 (§ 2.2). PD-8 is confirmed (§ 2.3), and then restated for the SDD at version 3, whose § 4 RT-3 and RT-4 now say where on Linux the end-to-end suite runs: R-200 has the instructions name those Linux systems, and R-201 says what installing the browsers on Linux asks for (§ 2.4; RN-16). Nothing is left for the owner, so the companion is removed and this document is Settled (RN-17). At 1: tracker18 keeps every rule, product decision, exclusion and example of tracker17's FDR at its version 8, under the same IDs, except the few restated or not carried below. It adds the behaviour of the new surface: running beside tracker17, the design surface, the pause control, the breathing border on overdue tasks, reduced motion, the two themes, the shipped fonts, and the page for unreadable saved data.
**Inputs read:** PRD Settled (version 5; no companion) · Finish line no Status line (`finish_line_template.md` carries none; read whole, after its third round) · the owner's answers to the project-setup interview, 2026-11-17 no Status line (resolved to `products/tracker18/docs/trail/prd/cycle-1.md`, an answered round; no commit to it since version 5 of this document) · tracker17 no Status line (`products/tracker17`, resolved and listed; no commit to it since version 5 of this document; tracker18's own SDD states the end-to-end set-up this revision moves, so its code was not re-read; tracker17's FDR Settled, version 8, carried by reference, its R-119 and R-120 re-read) · the tracker18 design system no Status line (`system/projects/tracker18/material/tracker18-design-system/`, resolved and listed; no commit to it since version 5 of this document; not re-read, because no rule it bears on moved) · SRS Settled (version 5; no companion) · SDD Settled (version 8; no companion) · FDR open issues (answered round, no Status line; § 3.1 holds the owner's ruling as the PM recorded it, and § 2.1 carries no answer) · FDR trail cycles 1 to 4 and self-answer reports 1 to 5 (no Status line) · SRS trail cycle 4 and PRD trail cycle 5 (answered rounds, no Status line) · UXD Settled (version 3; a sibling, not a source; no commit to it since version 4 of this document read it) · NFDR Settled (version 25; not a source) · ADR index no Status line (ADR-0008 Accepted; not a source) · architecture open issues (an open round, no Status line; its § 3.1 carries the same ruling to the ADR records; not a source) · tracker18 doctrine no Status line (stamped, unfilled) · writing_bar Settled (version 1.2.1)

> The FDR (Functional Design Requirements) is tracker18's **behavioural contract**: what the product
> does, and the product decisions every change after it is built against. It is written from the PRD
> (Product Requirements Document), the SRS (Software Requirements Specification) and the SDD (System
> Design Document). The Principal Architect, the PM, the Product Owner and the QA seat read it cold.
> It is updated in place, and its Version line is bumped on each material change. Every delta in a
> revision traces to an owner answer or directive, or to a change in one of the three upstream
> documents.
> **Keep the *how* out.** Module names, file paths, class names, protocols and data structures are the
> SDD's and the Principal Architect's, and this document states none of them.
> **Every entry carries a stable typed ID** — `R-n` a rule, `PD-n` a product decision, `OOS-n` an
> out-of-scope entry, `RN-n` a review note. An ID is never reused and never renumbered.
> **Every rule and product decision carries an inline trace tag** naming the upstream document and
> section it realizes.

This document says how tracker18 must behave, so a change can be specified, built and tested against
it. Every `PRD §`, `SRS` and `SDD §` reference below is to `products/tracker18/docs/PRD.md`,
`products/tracker18/docs/SRS.md` and `products/tracker18/docs/SDD.md`. "tracker17's FDR" is
`products/tracker17/docs/fdr.md` at its version 8. Paths are written from the instance root. The
owner's answers this document folds are kept in `products/tracker18/docs/trail/fdr/`.

**How this document is built.** tracker18 has exactly tracker17's features and rules (PRD § Core
Features). tracker17's FDR already states them as rules, written from tracker17's PRD at version 9,
its SRS at version 8 and its SDD at version 23. Those are the versions tracker18's PRD, SRS and SDD
carry. So this document carries tracker17's rules by reference, under the same IDs, and writes out in
full only what tracker18 restates or adds (§ *What tracker18 carries from tracker17's FDR*). A
reader can put the two documents side by side and see that only the surface changed (PRD § Why
This). The owner confirmed carrying the rules this way (`products/tracker18/docs/trail/fdr/cycle-1.md` § 2.1; RN-1).

---

## Description

tracker18 is tracker17's small task tracker, rebuilt on the tracker18 design system. One operator
runs it on their own machine and uses it in a desktop browser. It holds projects, the tasks in them,
a list of names tasks can be assigned to, labels, due dates and comments, and it filters, sorts and
summarises a project's tasks, all as tracker17 does. Its pages carry depth, 3D, motion and effects,
so a reader can see what Claude design does with a whole working product. A reader must also be
able to set it up, read its code, and see that only the surface changed from tracker17 (PRD
§ Purpose, § Why This, § Goals). The rules below are the behaviour that serves that intent, scoped to
the project's finish line, `system/projects/tracker18/finish_line.md`.

---

## Rules

### What tracker18 carries from tracker17's FDR

tracker18 meets each rule, product decision, out-of-scope entry and example listed below as
tracker17's FDR states it at version 8, reading "tracker17" as "tracker18" throughout. Inside a
carried entry, a cross-reference to an `R-n`, `PD-n` or `OOS-n` ID names the entry of the same ID in
this document. A trace tag inside a carried entry names tracker17's own PRD, SRS or SDD, which
tracker18's carry under the same IDs (SRS § 3.1; SDD § 3, § 4). A review note named inside a carried
entry is tracker17's own. Where this document restates an entry under the same ID, this document's
text governs. *(traces to: PRD § Core Features, "tracker18 has exactly tracker17's features and
rules"; SRS § 3.1; SDD § 4, "What is carried")* *(added; confirmed:
`products/tracker18/docs/trail/fdr/cycle-1.md` § 2.1; why, RN-1, RN-2)*

| Kind | Carried as tracker17's FDR v8 states them | Restated in this document | Not carried |
|---|---|---|---|
| Rules | R-1 to R-10, R-12 to R-28, R-30 to R-118, R-124 to R-131 | R-11, R-29 | R-119 to R-123 (RN-3) |
| Product decisions | PD-1 to PD-4, PD-6, PD-7, PD-10, PD-11, PD-14 to PD-16 | PD-5, PD-8, PD-9, PD-12, PD-13 | none |
| Out of scope | OOS-3 to OOS-13, OOS-15 to OOS-17 | OOS-1, OOS-2, OOS-14 | none |
| Examples | every row of tracker17's FDR § Examples | none | none |

The carried rules cover starting and reaching the tracker, the written setup instructions and saved
data. They cover projects, tasks, the status workflow, assignees and the operator's name, labels,
due dates and overdue, and comments. They also cover the length of typed text, task lists with
filtering and sorting, and the project summary. The rest cover refusals and failures, the protection
of the operator's data, and use from the keyboard.
Every entry this document adds takes an ID above the highest tracker17's FDR uses, so no ID here
means two things (RN-5).

### Running beside tracker17

- **R-132:** tracker18's local address is its own, and is never tracker17's address,
  `http://127.0.0.1:8017`. *(traces to: SRS § 3.2 FR-42)*
- **R-133:** Starting tracker18 while tracker17 runs succeeds, and starting tracker17 while tracker18
  runs succeeds. *(traces to: SRS § 3.2 FR-42)*
- **R-134:** tracker18's saved data is in a location different from tracker17's, and tracker18 never
  reads, writes or deletes tracker17's saved data. *(traces to: SRS § 3.2 FR-43)*
- **R-135:** The refusal R-5 states never refuses a start of tracker18 because tracker17 is running,
  and never refuses a start of tracker17 because tracker18 is running. *(traces to: SRS § 3.2 FR-43)*

### The written setup instructions

- **R-11:** *(restated)* The prerequisites say that setting up the test suite needs a network
  connection. Setup fetches the test dependencies, builds the Chrome and Firefox images, and fetches
  the headless WebKit build the end-to-end tests drive. Building the images again, to bring a browser
  up to its vendor's current release, needs the network again. So does fetching a new WebKit build
  after a change moves the pinned test dependency that names it. No step fetches a browser driver on
  its own: each image carries its browser's driver, and the WebKit leg needs none.
  *(traces to: SRS § 3.3 FR-44; § 5.3; SDD § 4 RT-4, TS-1)* *(changed by the owner's answer:
  `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1, and again by the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-4, RN-18, RN-22)*
- **R-136:** *(withdrawn)* There is no driver cache for the instructions to describe. This ID states
  nothing and is not reused. *(withdrawn by the owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1; why,
  RN-18)*
- **R-137:** The instructions say that the theme pick and the motion setting are kept in the saved
  data, so setting the saved data aside also resets both. *(traces to: SRS § 3.3 FR-44)*
- **R-138:** *(restated)* The instructions name the three legs the end-to-end tests run in:
  Chrome, Firefox and headless WebKit. They say that Chrome and Firefox run from images the setup
  command builds on the machine, and that setup fetches the WebKit build once, so nobody installs a
  browser. They name the two things the suite needs beyond what setting up the tracker needs. The
  first is a container runtime that runs Linux images for the machine's own architecture, asks for
  no account, key or sign-up, and answers at the socket the tests reach. That socket is the one the
  `DOCKER_HOST` setting names or, when `DOCKER_HOST` is not set, the system's default socket, and
  the instructions name it. The second, on Linux only, is the system libraries the WebKit build
  needs, which the step R-205 names installs. *(traces to: SRS § 3.3 FR-44; § 4.6 NFR-11; § 7 C-2;
  SDD § 4 RT-4, TS-1)* *(changed by the owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1, and again by
  `products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1, and by the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-18, RN-20, RN-22)*
- **R-204:** For a machine whose container runtime offers no socket where the tests look, the
  instructions give the step that makes one, in a form that works for any such machine. The
  operator turns on the runtime's own socket and sets `DOCKER_HOST` to that socket's full path, in
  the shell that runs both the command R-202 names and the end-to-end run, because the build reaches
  the runtime the same way the run does. The step names Linux with rootless Podman as one such
  machine: its socket sits under `XDG_RUNTIME_DIR`, not where the tests look, so the operator sets
  `DOCKER_HOST`. The step asks for no account, key or sign-up. It never sends the operator to a
  Docker context or a Podman machine connection, because the tests read neither. The instructions
  also say that an end-to-end run that reaches no socket fails, naming `DOCKER_HOST` and this step.
  *(traces to: SDD § 4 RT-4, TS-1; § 11 R-6; SRS § 3.3 FR-44; § 7 C-2)* *(added by the owner's
  answer: `products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1; why, RN-20)*
- **R-139:** *(restated)* The instructions say that the WebKit leg of the end-to-end tests runs on
  a Mac and on Linux alike, on the systems R-206 has them name, and is not limited to a Mac.
  *(traces to: SRS § 3.3 FR-44; § 4.6 NFR-11; SDD § 4 TS-1)* *(changed by the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-22)*
- **R-140:** *(restated)* The instructions give the one-time setup step, run with the network on,
  that fetches the headless WebKit build. For Linux they give that step in the form R-205 names.
  The step asks for no account, key or sign-up. The instructions name no step that turns on Safari's
  driver, because no test drives the released Safari. *(traces to: SDD § 4 RT-4; SRS § 5.3; § 7
  C-2)* *(changed by the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-22)*
- **R-141:** *(withdrawn)* Edge is not a supported browser, so the instructions name no Edge to
  install. This ID states nothing and is not reused. *(withdrawn by the owner's answer:
  `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1; why, RN-18)*
- **R-142:** The instructions say that the full automated test suite, once set up, runs with the
  machine's network turned off. *(traces to: SRS § 3.3 FR-44)*
- **R-200:** *(restated)* For Linux, the instructions say that the Chrome and Firefox legs of the
  end-to-end tests run wherever the container runtime R-138 names runs Linux images for 64-bit x86
  (amd64) or 64-bit Arm (arm64). They say that the WebKit leg runs on the Linux systems R-206 has
  them name. For the Chrome and Firefox legs they give no dated list of Linux systems and no
  vendor's page. *(traces to: SDD § 4 RT-3, RT-4; SRS § 3.3 FR-44)* *(changed by the owner's
  answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1, and again by `products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1, and by the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-16, RN-18, RN-20, RN-22)*
- **R-201:** *(withdrawn)* No browser installs through the package manager, and the SDD at version 4
  says nothing about administrator rights. This ID states nothing and is not reused. *(withdrawn by
  the owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1; why, RN-18)*
- **R-202:** The instructions give the one command, run with the network on, that builds both the
  Chrome image and the Firefox image. *(traces to: SDD § 4 RT-4; SRS § 3.3 FR-44)* *(added by the
  owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1; why, RN-18)*
- **R-203:** The instructions say that the command R-202 names is run again to bring a browser up to
  its vendor's current release. They say why: a run on an image built before that release does not
  drive the current release PD-9 names. They also say that each end-to-end run names the release
  of Chrome and of Firefox it drove, and the WebKit build it drove. *(traces to: SRS § 3.3 FR-44;
  § 4.6 NFR-11; SDD § 4 RT-4, TS-1)* *(added by the owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1; changed by
  the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-18, RN-22)*
- **R-205:** For Linux, the instructions give the form of R-140's step that also installs the system
  libraries the WebKit build needs. They say that this form uses the system's package manager and
  asks for administrator rights. They also say that the tracker and the tests that drive no browser
  need none of it. *(traces to: SDD § 4 RT-4; § 11 R-10)* *(why, RN-22)*
- **R-206:** The instructions name the macOS releases and the Linux systems the WebKit leg runs on.
  Those are the systems the pinned version of the test dependency that drives WebKit supports. The
  instructions say that this list changes only when a change moves that pin. *(traces to: SRS § 3.3
  FR-44; SDD § 4 RT-4)* *(added; why, RN-22)*
- **R-207:** The instructions say to run R-140's step and the end-to-end run from the same shell.
  *(traces to: SDD § 11 R-12; § 4 RT-4)* *(why, RN-22)*
- **R-208:** An end-to-end run that finds no WebKit build where it looks fails its WebKit leg, and
  does not skip it. The failure names R-140's step, the folder the leg looked in, and the setting that
  chooses that folder. *(traces to: SDD § 4 RT-4, TS-1; § 11 R-12)* *(why, RN-22)*

### Saved data

- **R-29:** *(restated)* The saved data holds only projects, tasks, comments, the assignee list, the
  operator's name and the two display choices R-185 names, with the fields SRS DR-1 to DR-5 and DR-7
  name. It holds nothing else about any person, and no record of requests, addresses or usage.
  *(traces to: SRS § 4.3 NFR-6; § 6 DR-7)*

### The design surface

- **R-143:** Every colour, type face, type size, spacing, radius, shadow, glow, depth and motion on
  every page is a value the tracker18 design system defines. *(traces to: SRS § 3.4 FR-45)*
- **R-144:** No visual choice of tracker17's appears on any page. *(traces to: SRS § 3.4 FR-45)*
- **R-145:** No task in `done` or `cancelled` offers "Reopen", and no move on any page is labelled
  "Reopen". *(traces to: SRS § 3.4 FR-46)*
- **R-146:** tracker18 has no sign-in screen. *(traces to: SRS § 3.4 FR-46)*
- **R-147:** Every task shown on a page carries its status word. *(traces to: SRS § 3.4 FR-47)*
- **R-148:** Every overdue task shown on a page carries the word "Overdue". *(traces to: SRS § 3.4
  FR-47)*
- **R-149:** No status, overdue state or finished state is shown by colour, depth or motion alone.
  *(traces to: SRS § 3.4 FR-47)*
- **R-150:** Each word R-147 and R-148 require stays on the page after every effect has ended.
  *(traces to: SRS § 3.4 FR-47)*
- **R-151:** Each count the project summary shows is written on the page as a number. A drawn height
  or shape never stands in for the number. *(traces to: SRS § 3.1, carried FR-38; § 3.4 FR-47; SDD
  § 9 TO-6)* *(added; why, RN-11)*

### Motion and the pause control

"Every page" below means every page the tracker serves in the browser (RN-6).

- **R-152:** Every page but the one shown when the saved data cannot be read carries a visible
  control that pauses motion. *(traces to: SRS § 3.5 FR-48)*
- **R-153:** The pause control works from the keyboard alone. *(traces to: SRS § 3.5 FR-48; § 4.7
  NFR-12)*
- **R-154:** The pause control says in words which motion setting is in effect. *(traces to: SRS
  § 3.5 FR-48; SDD § 4 EX-19)* *(why, RN-7)*
- **R-155:** When the machine asks for reduced motion, the pause control stays on the page and still
  works. *(traces to: SDD § 4 EX-19; SRS § 3.7 FR-54)*
- **R-156:** While motion is paused, every motion that, left with no further input from the operator,
  is still moving five seconds after it started is still. That includes motion that starts when the
  operator points at something or moves focus to it. *(traces to: SRS § 3.5 FR-49)* *(why, RN-8)*
- **R-157:** While motion is paused, a move that ends within five seconds still plays, such as a task
  travelling to its new status. *(traces to: SRS § 3.5 FR-50)*
- **R-158:** While motion is paused, each stilled thing still shows what it showed while it moved. A
  focused text field still shows that it has focus, and an in-progress status still shows its mark
  and its word. *(traces to: SRS § 3.5 FR-51)*
- **R-159:** The pause holds until the operator turns motion back on, across page loads, and after
  the tracker is stopped and started again. *(traces to: SRS § 3.5 FR-52)*

### The breathing border on overdue tasks

- **R-160:** A task's card carries the breathing border when the task is overdue under R-68, and at
  no other time. *(traces to: SRS § 3.6 FR-53)*
- **R-161:** While motion is paused, or when the machine asks for reduced motion, an overdue task's
  border is still, in the design system's overdue colour, `alarm`, and the card still carries
  "Overdue". *(traces to: SRS § 3.6 FR-53)*

### Reduced motion

- **R-162:** When the machine asks for reduced motion, nothing on a page travels, enters, sways,
  bursts or follows the pointer. *(traces to: SRS § 3.7 FR-54)*
- **R-163:** When the machine asks for reduced motion, a change of state is shown as an opacity fade
  no longer than the design system's `dur-fast` duration, or with no motion. *(traces to: SRS § 3.7
  FR-54; SDD § 4 MO-2)* *(why, RN-9)*
- **R-164:** When the machine asks for reduced motion, every action gives the same result as with
  the setting off. *(traces to: SRS § 3.7 FR-54; § 8 AC-27)*

### Motion never holds the operator back

- **R-165:** Every control on a page accepts input while any motion runs, and does what it does at
  rest. *(traces to: SRS § 3.8 FR-55)*
- **R-166:** A second status move made while a task is still travelling is applied, checked against
  the saved data as R-102 says. *(traces to: SRS § 3.8 FR-55; SDD § 4 MO-4)*
- **R-167:** Motion that plays when a page opens ends at the operator's first input. *(traces to: SRS
  § 3.8 FR-55)*
- **R-168:** The result of an action can be read on the page without waiting for any motion to end.
  *(traces to: SRS § 3.8 FR-55, FR-56)*
- **R-169:** Moving a task to its next status, seeing which tasks are overdue, and narrowing a list
  each take no more operator inputs in tracker18 than in tracker17. The inputs are counted from the
  page open, once by pointer and once by keyboard alone. *(traces to: SRS § 3.8 FR-56)*
- **R-170:** In each supported browser, every function works. *(traces to: SRS § 4.7 NFR-16)*
- **R-171:** *(restated)* A browser, or headless WebKit, that cannot draw a motion the surface uses
  may show that change of state in the form R-163 gives. *(traces to: SRS § 4.7 NFR-16; SDD § 4
  MO-5)* *(changed by the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-22)*

### Two themes

- **R-172:** Every page but the one shown when the saved data cannot be read offers the two themes,
  Night and Day. *(traces to: SRS § 3.9 FR-57)*
- **R-173:** Until the operator picks a theme, a page shows Day when the machine's light-or-dark
  setting is light, and Night when it is dark. A machine with no such setting shows Day. *(traces
  to: SRS § 3.9 FR-58)*
- **R-174:** Until the operator picks a theme, an open page follows a change of the machine's
  light-or-dark setting without being reloaded. *(traces to: SRS § 3.9 FR-58)*
- **R-175:** The operator picks Night or Day with a control that works from the keyboard alone.
  *(traces to: SRS § 3.9 FR-59; § 4.7 NFR-12)*
- **R-176:** Once the operator picks a theme, the pick holds over every later change of the machine's
  setting, across page loads, and after the tracker is stopped and started again. *(traces to: SRS
  § 3.9 FR-59)*
- **R-177:** Once a theme is picked, setting the saved data aside is the only way back to following
  the machine's setting. *(traces to: SRS § 3.9 FR-59)*

### The fonts ship with the product

- **R-178:** The three type families, Unbounded, Manrope and JetBrains Mono, are files inside every
  copy of tracker18, and setup fetches none of them. *(traces to: SRS § 3.10 FR-60)*
- **R-179:** Every page loads the three families only from the tracker itself. *(traces to: SRS
  § 3.10 FR-60)*
- **R-180:** Each shipped font has its copyright notice and the SIL Open Font License 1.1 beside it
  in the copy. *(traces to: SRS § 3.10 FR-61)*
- **R-181:** On every page, every character one of the three families carries is drawn in one of
  them, from the shipped files, and never in a fallback font. A page need not use all three.
  *(traces to: SRS § 3.10 FR-62)*
- **R-182:** Text the tracker itself writes uses only characters one of the three families carries.
  *(traces to: SRS § 3.10 FR-62)*
- **R-183:** A character the operator typed that none of the three families carries may be drawn in
  one of the machine's own fonts. *(traces to: SRS § 3.10 FR-62)*
- **R-184:** Text the browser draws outside the page, such as its own date picker, may be drawn in
  one of the machine's own fonts. *(traces to: SRS § 3.10 FR-62)*

### The display choices

- **R-185:** The tracker keeps two display choices. The theme pick is none until the operator picks,
  and then Night or Day. The motion setting is playing until the operator pauses, and then paused.
  *(traces to: SRS § 6 DR-7)*
- **R-186:** Every browser on the machine shows the same display choices. *(traces to: SRS § 6 DR-7)*
- **R-187:** While motion is paused, a page plays no motion of R-156's kind at any point while it
  opens. *(traces to: SRS § 3.11 FR-63)*
- **R-188:** While a theme is picked, a page shows no other theme at any point before it is drawn in
  the pick. *(traces to: SRS § 3.11 FR-63)*
- **R-189:** A display choice changed in one browser reaches a page already open in another browser
  only when that page is loaded again. *(traces to: SRS § 3.11 FR-64)*
- **R-190:** When pages in two browsers change the same display choice, the change saved last is the
  one kept. *(traces to: SRS § 3.11 FR-64)*
- **R-191:** A saved theme pick or motion setting outside the values R-185 names makes the saved data
  unreadable under R-21. *(traces to: SRS § 6 DR-8)*
- **R-192:** A request to set a display choice to a value outside those R-185 names is refused with
  the reason, and the saved data is unchanged. *(traces to: SRS § 6 DR-7; § 3.1, carried FR-39)*
  *(added; why, RN-10)*

### The page for unreadable saved data

- **R-193:** The page shown when the saved data cannot be read applies no saved display choice, even
  one saved before the data became unreadable. *(traces to: SRS § 3.11 FR-63)*
- **R-194:** That page shows the theme R-173 gives from the machine's light-or-dark setting.
  *(traces to: SRS § 3.11 FR-63; § 3.9 FR-57)*
- **R-195:** That page honours the machine's reduced-motion setting as R-162 and R-163 say. *(traces
  to: SRS § 3.11 FR-63)*
- **R-196:** That page carries neither the pause control nor the theme control. *(traces to: SRS
  § 3.11 FR-63; § 3.5 FR-48; § 3.9 FR-59)*
- **R-197:** Nothing on that page is still moving five seconds after it started. *(traces to: SRS
  § 3.11 FR-63; § 3.5 FR-48)*

### The instance's limits and the machine's settings

- **R-198:** Every limit in `system/experience/visual_restrictions.md` and
  `system/experience/voice_restrictions.md` passes its own check on every page. Each check passes in
  both themes, and with the machine's reduced-motion setting off and on. *(traces to: SRS § 4.7
  NFR-15)* *(why, RN-12)*
- **R-199:** A page reads two settings of the machine through the browser, light-or-dark and reduced
  motion, and changes neither. *(traces to: SRS § 5.1)*

---

## Product decisions

- **PD-5:** *(restated)* tracker18's features and rules are the ones tracker17's PRD,
  `products/tracker17/docs/PRD.md`, states at its version 9 under § Core Features. tracker18 adds no
  feature and drops none. A later change to tracker17's PRD, SRS or FDR reaches tracker18 only when
  tracker18's own PRD, SRS or this document says so. Any other departure from a tracker17 rule is a
  change to this document. tracker17's working code and tests are the preferred starting point.
  *(traces to: SRS § 7 C-5; PRD § Core Features; SDD § 12, "Above")*
- **PD-8:** *(restated)* The supported operating systems are macOS and Linux. Windows is not
  supported, and nothing is built or tested for it. The tracker has been checked on macOS only, and
  runs on any Linux with Python 3.11 or later. On Linux the end-to-end tests' Chrome and Firefox
  legs run where R-200 says. The end-to-end tests' WebKit leg runs on a Mac and on Linux, on the
  systems R-206 names. On a Linux with no container runtime of the kind R-138 names, socket
  included, the tracker and the tests that drive no browser still run. The same holds on a Linux the
  WebKit leg does not run on. *(traces to: SDD § 4 RT-3, RT-4, TS-1; SRS § 4.6 NFR-11)* *(confirmed:
  `products/tracker18/docs/trail/fdr/cycle-1.md` § 2.3; the Linux bound from SDD version 3, as § 2.4
  of that file asks; changed by the owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1, and again by `products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1, and by
  the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-4, RN-16, RN-18, RN-20, RN-22)*
- **PD-9:** *(restated)* The supported browsers are the current release of Chrome, Firefox and Safari
  on a desktop computer, where "current" means current on the day a check runs. Safari is supported
  where the machine is a Mac. Edge is not supported. The interface is in English and is built for a
  desktop browser. *(traces to: SRS § 4.7 NFR-13; PRD § Out of Scope, "Edge")* *(changed by the
  owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1; why, RN-18; the PRD trace, RN-20)*
- **PD-12:** *(restated)* The product is built test-first, and its automated suite has three layers:
  unit, integration and end-to-end. The end-to-end layer drives the tracker through the browser
  interface in three legs. Two are the released Chrome and the released Firefox. The third is
  headless WebKit, the engine Safari is built on, run with no window, in place of the released
  Safari. Every end-to-end run drives all three, whatever machine it runs on. Each run names the
  release of Chrome and of Firefox it drove, and the WebKit build it drove. The whole suite passes
  again with the machine's network turned off. *(traces to: SRS § 7, carried C-6; § 4.6 NFR-11; SDD
  § 4 TS-1; PRD § Out of Scope, "Automated checks in the released Safari")* *(changed by the
  owner's answer: `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1, and again by the owner's ruling as the PM recorded it: `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1; why, RN-18, RN-22)*
- **PD-13:** *(restated)* For every Core Feature the operator uses, tracker17's and the ones tracker18
  adds, a reader reaches the code that builds it and the tests that check it from tracker18's product
  definition documents. They follow what the documents and the code point to, without searching. A
  trace that passes through tracker17's documents still ends at tracker18's own code and tests.
  *(traces to: SRS § 4.6 NFR-9)*
- **PD-17:** How the pages look and move is replaceable without changing any task rule, the saved
  data, or what a page says about the operator's work. *(traces to: SDD § 3, The parts, the surface
  row; § 2, "What undoing it would take")*
- **PD-18:** The tracker18 design system is reference material, and three rules bound what tracker18
  takes from it. Where it disagrees with an instance limit, the limit holds. Where it shows a move or
  a screen tracker17 does not have, tracker17's rules hold (R-145, R-146). Where it says to load fonts
  from the network, tracker18 ships them instead (R-178, R-179). *(traces to: SRS § 7 C-9)*
- **PD-19:** No word, control or function depends on an effect being drawn. Each is on the page and
  works when no motion plays at all. *(traces to: SRS § 3.4 FR-47; § 3.7 FR-54; § 4.7 NFR-16; PRD
  § Goals, "It holds the instance's limits while it does so")* *(added; why, RN-13)*
- **PD-20:** tracker18 runs only code in its own copy, and imports nothing from tracker17's copy. A
  change to tracker17's code never changes tracker18's behaviour. PD-20 binds what tracker18 imports
  and runs as part of itself. Starting tracker17 as a separate program beside tracker18, as R-133 and
  R-135 require and SRS § 8 AC-22 checks, does not breach it. *(traces to: SDD § 9 TO-5; SRS § 8
  AC-22)* *(confirmed with an addition: `products/tracker18/docs/trail/fdr/cycle-1.md` § 2.2; why, RN-13)*
- **PD-21:** The display choices belong to the tracker, not to a browser. They are kept with the rest
  of the saved data, so setting the saved data aside resets them (R-137). *(traces to: SRS § 6 DR-7;
  SDD § 9 TO-4)*

---

## Out of scope

- **OOS-1:** *(restated)* Publishing tracker18, or a trial by an outside reader. The finish line's
  done does not require it. *(traces to: `system/projects/tracker18/finish_line.md`, "What this
  finish line does not require")*
- **OOS-2:** *(restated)* Re-checking the four bars on every later release. The finish line calls
  that upkeep after done. *(traces to: `system/projects/tracker18/finish_line.md`, "What this finish
  line does not require")*
- **OOS-14:** *(restated)* A phone or touch layout. *(traces to: PRD § Out of Scope; SRS § 4.7
  NFR-13)*
- **OOS-18:** A move, a control or a screen the design system shows that tracker17 does not have,
  such as "Reopen" on a finished task or a sign-in screen. R-145 and R-146 state the absence.
  *(traces to: PRD § UX Notes, "The design source and tracker17's rules"; SRS § 3.4 FR-46)*
- **OOS-19:** Loading fonts, or anything else, from the network. *(traces to: PRD § Out of Scope)*
- **OOS-20:** tracker17's visual choices. *(traces to: PRD § Out of Scope)*
- **OOS-21:** A redesign of the product itself. tracker17's product definition stays as it is, and
  only the look and the motion change. *(traces to: PRD § Out of Scope)*
- **OOS-22:** A control that returns the theme to following the machine once the operator has picked
  one. R-177 states the rule. *(traces to: SRS § 3.9 FR-59)*
- **OOS-23:** A smoothness bar for the effects, such as a frame rate. Whether the effects show the
  design is the owner's own call. *(traces to: SRS § SRS Review Notes, RN-14; § 8 AC-33)*
- **OOS-24:** A tracker a team shares over a network, with the showcase surface on every screen size.
  *(traces to: PRD § Goals, the full ambition; SRS § 2)*
- **OOS-25:** Turning a travelling task round in mid-air. A second move starts its travel from the
  lane the task landed in, and R-166 states what the move does. *(traces to: SDD § 9 TO-2)*
- **OOS-26:** An automated check in the released Safari. A check run in it stops whenever Safari's
  window loses focus, so headless WebKit runs the checks in its place. What only the released Safari
  does is reached by the owner's own calls, which may be made in Safari (PD-9). *(traces to: PRD § Out
  of Scope, "Automated checks in the released Safari"; § Success Metrics; SRS § 8, its second and
  third rules; SDD § 9 TO-3; § 11 R-5)*

---

## Examples

| Input / Scenario | Expected behaviour | Rule |
|---|---|---|
| tracker17 is running at `http://127.0.0.1:8017`, then tracker18 is started | tracker18 starts and opens at its own address. tracker17 keeps running, and its saved data is unchanged. | R-132, R-133, R-134 |
| A task in `done` | Its card offers no move, and nothing on it reads "Reopen". | R-145, R-56 |
| Motion is paused. The project page is open, with its drifting background, and a text field has focus | The background is still. The field's turning beam is replaced by a still border, and the field still shows that it has focus. | R-156, R-158 |
| Motion is paused. The operator moves a task from `todo` to `in-progress` | The task's travel to its new lane still plays, because it ends within five seconds. | R-157 |
| The stage turns toward the pointer, and the pointer stops | The stage stops with it. This motion is not one the pause covers. | R-156 |
| The stage sways with no pointer over it, and motion is paused | The stage is still. | R-156 |
| The operator pauses motion, stops the tracker and starts it again | Every page opens with motion paused, and no long motion plays while it opens. | R-159, R-187 |
| Today is 2026-11-17. Task A is due 2026-11-16 in `todo`. Task B is due 2026-11-17 in `todo`. Task C is due 2026-11-16 in `done`. Task D has no due date | Only A carries the breathing border and the word "Overdue". | R-160, R-148, R-68 |
| As above, with motion paused, and again with reduced motion on | A's border is still, in `alarm`, and A's card still carries "Overdue". | R-161 |
| A page is left open across midnight, and a task becomes overdue at midnight | The task shows the border and "Overdue" once the page is loaded again. | R-160, R-101 |
| Reduced motion is on. The operator moves a task to `in-progress` | The task appears in its new lane with a fade no longer than `dur-fast`. Nothing travels. The move's result is the same as with the setting off. | R-162, R-163, R-164 |
| A task is still travelling to `in-progress`, and the operator presses its move to `done` | The second move is applied, and the task is in `done`. | R-166, R-53 |
| No theme is picked, and the machine's setting is dark | The page shows Night. When the machine's setting changes to light, the open page shows Day without a reload. | R-173, R-174 |
| No theme is picked, and the machine has no light-or-dark setting | The page shows Day. | R-173 |
| The operator picks Night, then the machine's setting changes to light | The page stays in Night, after a reload and after a restart too. | R-176 |
| The operator picks Night, then sets the saved data aside and starts the tracker | The tracker follows the machine's setting again, and motion is playing. | R-177, R-137, R-185 |
| Browser 1 picks Day while browser 2 has a page open in Night | Browser 2's page stays in Night until it is loaded again, then shows Day. | R-189 |
| Browser 1 picks Day, then browser 2 picks Night | After a reload, every page shows Night. | R-190 |
| A request asks to set the theme to `sepia` | Refused with the reason. The saved data is unchanged. | R-192 |
| The saved data holds the theme pick `sepia` | The start shows the unreadable-data message, and every page says the saved data could not be read. | R-191, R-21, R-25 |
| Night is picked and motion is paused. The saved data is then broken. The machine's setting is light | The unreadable-data page shows Day. It carries no pause control and no theme control, and nothing on it is still moving five seconds after it opened. | R-193, R-194, R-196, R-197 |
| The operator picks a theme, and the save fails | The theme stays as it was, and the page says the action failed. | R-18, R-107 |
| The operator types an emoji in a task title | The emoji may be drawn in one of the machine's fonts. Every other character of the title is drawn in a shipped family. | R-181, R-183 |
| A project summary counts 7 open tasks | The number 7 is written on the page beside its drawn tower. | R-151 |
| The operator opens the instructions' test section to run the suite on Linux | It names the container runtime the suite needs and the socket the tests reach it at. It says the Chrome and Firefox legs run wherever that runtime runs amd64 or arm64 Linux images, and it names the Linux systems the WebKit leg runs on. It gives the Linux form of the step that fetches the WebKit build, and says that form asks for administrator rights. It names no browser to install and no driver to fetch. | R-200, R-206, R-205, R-138, R-11 |
| The machine runs Linux on arm64, on a system the WebKit leg runs on, with a container runtime that runs arm64 Linux images, both images built and the WebKit build fetched | The Chrome, Firefox and WebKit legs run. | R-200, R-206, PD-8 |
| The Chrome image was built before Chrome's latest release, and the suite runs | The run names the older Chrome release it drove. After the build command runs again with the network on, the next run names the current release. | R-203, PD-12, PD-9 |
| The suite runs on a Mac, and the operator brings another window to the front during the run | The WebKit leg runs to its result, because headless WebKit opens no window. The run names the Chrome release, the Firefox release and the WebKit build it drove. | PD-12, R-203 |
| The suite runs on a Mac where the WebKit build was never fetched | The WebKit leg fails and does not skip. The failure names the setup step that fetches the build, the folder the leg looked in, and the setting that chooses that folder. | R-208, R-140 |
| The machine runs Linux with rootless Podman, and `DOCKER_HOST` is not set | Until the operator acts, the Chrome and Firefox legs fail, naming `DOCKER_HOST` and the instructions' step for making a socket. The step has the operator turn on Podman's own socket and set `DOCKER_HOST` to its full path, in the shell that runs both the build command and the end-to-end run. | R-204, R-138 |

---

## FDR Review Notes

- **RN-1:** *(added)* This document carries tracker17's FDR at version 8 by reference, under the same
  IDs, instead of restating it. *Because* tracker18 keeps tracker17's features and rules "exactly"
  (PRD § Core Features). Its SRS and SDD already carry tracker17's SRS at version 8 and SDD at version
  23 the same way (SRS § 3.1; SDD § 4). tracker17's FDR header records that it was written from
  tracker17's PRD at version 9, SRS at version 8 and SDD at version 23, the versions tracker18 pins.
  So its rules are the behaviour of exactly the requirements tracker18 carries. A copy here would be a
  second statement of each rule that could drift from tracker17's. No input names tracker17's FDR,
  so the pin was the owner's call, and the owner confirmed it (`products/tracker18/docs/trail/fdr/cycle-1.md`
  § 2.1). *(re: every carried entry, PD-5;
  source: PRD § Core Features; SRS § 3.1; SDD § 4)*
- **RN-2:** *(added)* Inside a carried entry, an `R-n`, `PD-n` or `OOS-n` ID names this document's
  entry, and a trace tag names tracker17's own documents. *Because* a carried rule such as R-25 or
  R-76 is cross-referenced by others under the same ID, so the IDs must land here. tracker17's trace
  tags name its own section numbers, which differ from tracker18's: tracker18's SRS § 3.4 is the
  design surface, where tracker17's is its tasks. *(re: the carry; source: SRS § 3.1, its
  cross-reference rule)*
- **RN-3:** *(added)* R-119 to R-123 are not carried. *Because* each traces to something tracker18
  does not keep. R-121 to R-123 realize tracker17's SRS FR-41, the README's naming of tracker17's two
  purposes, which tracker18's SRS does not carry (SRS § 3.1, its RN-2). R-119 is the Linux step that
  installs the browser tracker17's tests fetch. tracker18's tests drive Chrome and Firefox from
  images built on the machine, and Safari on a Mac, instead (SDD § 4 RT-4). R-120 names the Linux
  systems that fetched browser supports. R-200 stands in R-120's place, from tracker18's own SDD § 4
  RT-4 (RN-16, RN-18). R-201 stood in R-119's place until version 3 withdrew it. Nothing replaces it,
  because no browser installs on the machine (RN-18). From version 6 the third leg is headless
  WebKit, not Safari on a Mac. R-205 and R-206 take the shape of R-119 and R-120 for the WebKit
  build's system libraries and systems, and R-201 stays withdrawn (RN-22). *(re:
  R-119 to R-123, R-200, R-201, R-205, R-206, PD-8; source: SRS § 3.1; SDD § 4 RT-4)*
- **RN-4:** *(added)* R-11 and PD-8 are restated, and R-136 to R-141 added, for the test suite's new
  set-up. *Because* tracker18's SDD § 4 RT-4 replaces tracker17's fetched browser with the machine's
  four installed releases and a driver per browser. At the SDD's version 2, RT-3 was carried from
  tracker17's and said the end-to-end suite runs on fewer Linux systems than the tracker, "and RT-4
  says which", while tracker18's restated RT-4 named no Linux system. The owner confirmed that this
  document names no Linux list until the SDD gives one (`products/tracker18/docs/trail/fdr/cycle-1.md` § 2.3).
  The SDD gives one from its version 3, and RN-16 says what that moved here. Version 3 of this
  document restates R-11 and R-138 again and withdraws R-136 and R-141. The SDD at version 4 replaces
  the installed releases with images built on the machine and drops Edge (RN-18). *(re: R-11, R-136
  to R-141, PD-8; source: SDD § 4 RT-3, RT-4; tracker17's SDD § 4 RT-3)*
- **RN-5:** *(added)* New entries start at R-132, PD-17 and OOS-18, and review notes start at RN-1.
  *Because* the carried entries hold R-1 to R-131, PD-1 to PD-16 and OOS-1 to OOS-17, and an ID never
  names two things. tracker17's review notes are not carried, so this document's notes cannot collide
  with an ID a carried entry uses. *(re: every new entry)*
- **RN-6:** *(added)* "Every page" means every page the tracker serves in the browser. *Because* the
  SRS left open which screens "every screen" ranges over (SRS § Open Questions). The SDD settled it:
  the end-to-end checks run on the UXD's pages UX-S3 to UX-S10, with the display controls on each but
  UX-S9, the unreadable-data page (SDD § 4 TS-7, EX-16). The setup instructions and the start command
  are not pages. *(re: R-143 to R-199)*
- **RN-7:** *(added)* R-154 says the pause control names the motion setting "in effect", not
  "playing or paused". *Because* SRS FR-48 says the control says "whether motion is playing or
  paused". The SDD has the control use, under reduced motion, "the words CONTENT gives it for that
  case" (SDD § 4 EX-19). That wording says motion is reduced by the machine, and never "playing"
  while nothing plays (`products/tracker18/docs/CONTENT.md` § Message patterns, Display controls). The
  SDD resolved that reading downstream of the SRS, so this document takes it. *(re: R-154, R-155;
  source: SRS § 3.5 FR-48; SDD § 4 EX-19)*
- **RN-8:** *(added)* R-156 decides which motion the pause covers by one test: left alone, is it still
  moving five seconds after it started? *Because* SRS FR-49 states that test, and SRS RN-6 works its
  two cases, the stage turning toward the pointer and the stage swaying. The Examples carry both.
  *(re: R-156; source: SRS § 3.5 FR-49, RN-6)*
- **RN-9:** *(added)* R-163 names the design system's `dur-fast` duration and not its value. *Because*
  SRS FR-54 bounds the fade by that token, which is 160 milliseconds in
  `products/tracker18/docs/DESIGN.md`'s duration table, as read 2026-11-17. A number here would be a
  second copy of a design value that can change. R-163's "or with no motion" is SDD § 4 MO-2's "or by
  nothing", which SRS FR-54's "nothing moves except by a fade" allows. *(re: R-163; source: SRS § 3.7
  FR-54; SDD § 4 MO-2)*
- **RN-10:** *(added)* R-192 refuses a display-choice request whose value is outside R-185's.
  *Because* SRS DR-7 allows only those values, and carried R-51 refuses a priority outside its set the
  same way. Carried R-100 says what every refusal does. None of the three upstream documents states
  this case, so it is this seat's derivation from those rules. *(re: R-192; source: SRS § 6 DR-7;
  carried R-51, R-100)*
- **RN-11:** *(added)* R-151 has every summary count written as a number. *Because* SDD § 9 TO-6
  draws a tower to the nearest whole percent and says "the number under the tower already carries
  the exact value". Carried R-96 shows the counts, and SRS FR-47 keeps every state in words, not in
  shape alone. A tower with no number would show a count only by its height. *(re: R-151; source: SDD
  § 9 TO-6; carried R-96; SRS § 3.4 FR-47)*
- **RN-12:** *(added)* R-198 names the two limit files and restates none of their limits. *Because*
  each limit and its own check are owned by those files. A copy here would drift from them. The
  limits include the instance's accessibility floor, the Web Content Accessibility Guidelines (WCAG)
  2.2 at Level AA (SRS § 4.7 NFR-15). On the unreadable-data page the two themes are reached through
  the machine's setting, which R-194 states. *(re: R-198; source: SRS § 4.7 NFR-15)*
- **RN-13:** *(added)* PD-19 and PD-20 lift two SDD calls into product decisions. *Because* a product
  decision is what a later change must honour or escalate. PD-19 is the PRD's goal that "the showcase
  never costs a person the product", in the form FR-47, FR-54 and NFR-16 make testable. It promises
  nothing about a browser with scripts turned off, which SDD § 11 R-8 declines to promise. PD-20 is
  SDD § 9 TO-5, which rules out a package both products import. As a product decision it binds every
  later change. The owner confirmed it with one addition: it covers what tracker18 imports and runs
  as part of itself, and not starting tracker17 as a separate program beside it, which R-133, R-135
  and SRS § 8 AC-22 need (`products/tracker18/docs/trail/fdr/cycle-1.md` § 2.2). It is the promise for code
  that PD-5 makes for tracker17's documents. *(re: PD-19, PD-20)*
- **RN-14:** *(added)* Open questions left in the inputs move no rule. *Because* the SRS's two Open
  Questions are settled by the SDD: Selenium drives the released browsers (SDD § 4 RT-4), and the
  pages are UXD § 6's (SDD § 4 TS-7). The SRS at version 4 removes the first of them. The SDD's four
  Open Questions are facts the first build reads: a press during a travel, the 1,000-slab load time,
  the browser releases the first run drives, and Safari's driver. Each has a stated response that
  leaves R-166 and R-170 standing (SDD § 11 R-1, R-3, R-5). At its version 4 the SDD worded the
  third as the releases read on the day the images are built, and added a fifth: how a test reaches
  the container runtime. The owner has answered it: the tests reach the runtime only through the
  socket `DOCKER_HOST` names, or else the system's default socket
  (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2). The architecture companion that
  held the question is gone, and the SDD at version 5 removes it (its RN-25). The answer adds a step
  to the instructions, which reached this document as a new item, as
  `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1 foresaw. R-138 and R-204 state it
  (`products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1; RN-20). At its version 8 the SDD drives
  headless WebKit, through a second library, in place of Safari and its driver. Its Open Questions
  now ask which WebKit build the first run drives, and whether that build focuses a button on a click
  and draws cross-document view transitions. Each leaves R-166, R-170 and R-171 standing (SDD § 4
  MO-4, MO-5; § 11 R-5; RN-22). *(re: R-138, R-166, R-170, R-171, R-202, R-204)*
- **RN-15:** Reverse-walk drop-lines. These upstream items land as no rule here, each for the stated
  reason:
  - SRS § 4.1 NFR-1, the one-second bar, and the SDD's 1,000-slab question are quality bars, which
    the NFDR (non-functional design requirements) owns, as tracker17's FDR places NFR-1. R-168 keeps
    FR-56's behaviour: no result waits for a motion.
  - SRS § 8's owner checks, AC-1, AC-5, AC-30 and AC-33, are the owner's pass/fail calls. The rules
    they cover state the behaviour.
  - SDD § 4 EX-15 to EX-21 restate UXD entries, which the UXD owns. R-147 to R-150, R-155 and PD-19
    take the behaviour EX-15, EX-19 and EX-2 carry. EX-21's flash limit and EX-18's focus rule are
    WCAG criteria under R-198.
  - SDD § 4 SF-1 to SF-3, MO-1 to MO-5, DC-1 to DC-4, FT-1, FT-2, SEC-3 and TS-1 to TS-7 are
    mechanisms. The behaviour each serves is the rule that cites its SRS source. RT-5's address value
    stays the SDD's, and R-132 states only that it differs from tracker17's.
  - SDD § 9 TO-1, TO-7 and TO-8 change nothing an operator sees, and nor does TO-3 apart from its
    Linux bound, which lands as R-200 and PD-8. TO-2 lands as R-171 and OOS-25, TO-4 as PD-21, TO-5
    as PD-20, and TO-6 as R-151.
  - SDD § 11 R-10, Linux named as supported with no Linux run of the suite, is a risk the SDD
    carries. PD-8's "checked on macOS only" states what an operator is told about it.
  - SDD § 12's downstream boundaries, no ADR (Architecture Decision Record) and no call on Behave,
    are the Principal Architect's.
  - PRD § Risks are carried where they bear: behaviour drift by every rule here, contrast and zoom
    by R-198, stutter by OOS-23, and readability by carried PD-14.
- **RN-16:** *(added)* R-200 and R-201 are added, and PD-8 restated, from the SDD at version 3.
  *Because* that version restates § 4 RT-3 under its own ID, and its RT-4 now says on which Linux the
  end-to-end suite runs: where the vendors publish Chrome, Edge and Firefox for Linux, a bound that
  moves on the vendors' schedule. RT-4 has the instructions give that rule, the list with the date
  it was read and the three vendors' pages. It also has them say that the browsers install through
  the package manager, which asks for administrator rights, and that the tracker and the suite's
  command need none. The owner's answer to § 2.3 said that once the SDD names a list, a later run of
  this document adds the rule (`products/tracker18/docs/trail/fdr/cycle-1.md` § 2.3). § 2.4 of the same file,
  raised by a `companion-self-answer` run in the CTO's seat, asked for that rule in the shape of
  tracker17's R-120 and carries no answer. The SDD now states the rule, so it is derived from the SDD
  here rather than left for an answer. R-200 names no system, because the dated list is the SDD's and
  moves when the vendors' pages do; the Examples carry the arm64 case as read on 2026-11-17. PD-8's
  "the tests that drive no browser still run" follows SDD § 4 TS-1, where a browser that is not
  installed fails its own leg, and repeats tracker17's PD-8. Version 2 follows a change in an
  upstream document: PD-8's trace now names the SDD's own RT-3, RN-3, RN-4 and RN-15 follow it, and
  nothing else moved. Version 3 replaces the vendors' Linux lists with the container-runtime bound
  and withdraws R-201, on the owner's answer (RN-18). The rest of this note stands as the record of
  version 2. *(re: R-200, R-201, PD-8, RN-3, RN-4, RN-15, Examples; source: SDD § 4 RT-3,
  RT-4, TS-1; § 9 TO-3; § 11 R-10; SDD RN-21)*
- **RN-17:** *(added)* Version 2 removes the first companion and sets Status to Settled. *Because* the
  owner's answers settle § 2.1 to § 2.3, and § 2.4 is settled from the SDD at version 3 under the
  owner's answer to § 2.3 (RN-16). Nothing else was raised. The answered companion is kept whole at
  `products/tracker18/docs/trail/fdr/cycle-1.md`, and its absence beside this document is the done
  signal. *(re: the header)*
- **RN-18:** *(changed)* The end-to-end tests run in three browsers: Chrome and Firefox from images
  built on the machine, and Safari on a Mac. Edge is not supported. Versions 1 and 2 had the
  machine's own Chrome, Edge, Firefox and Safari, with drivers fetched into a cache. *Because* the
  owner ruled on 2026-11-20 that a stranger should not be forced to install browsers
  (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1). The same ruling drops Edge if its
  image does not set up on Apple-silicon Macs. ADR-0008 records the measurement that it does not
  (`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`).
  The SDD at version 4 states the design (§ 4 RT-4, TS-1; its RN-23). The SRS at version 4 states
  the requirement (§ 4.7 NFR-13, § 3.3 FR-44, § 5.3; its RN-22). The owner's answer had this
  document fold the change (`products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1). Version 6 puts
  headless WebKit in place of the Safari leg (RN-22), and this note stands as the record of version 3.
  - *What moved.* R-11, R-138 and R-200 are restated, and R-202 and R-203 added. R-136, R-141 and
    R-201 are withdrawn, and their IDs are kept and not reused. PD-8, PD-9 and PD-12 are restated.
    The Linux and arm64 rows of the Examples are rewritten, and one row is added. RN-3, RN-4, RN-14
    and RN-16 follow. R-139, R-140 and R-142 stand. R-142 holds because the built images are on the
    machine when the network is off (SDD § 4 TS-1).
  - *PD-9's trace.* The answer named NFR-13 "as the owner's ruling narrowed it, until the SRS folds
    its § 3.1". The SRS folded that item before this run, so PD-9 traces to NFR-13 at version 4 with
    no qualifier.
  - *R-11's wording.* The answer said "No driver is fetched". R-11 says instead that no step fetches
    a browser driver on its own. *Because* each image build installs its browser's driver (SDD § 4
    RT-4), so the shorter wording would be false of the build.
  - *Two inputs named Edge at version 3.* The PRD's § UX Notes and § Success Metrics narrowed on its
    own companion, `products/tracker18/docs/PRD_open_issues.md` § 4.1, then unanswered. The finish
    line's *Where each bar is checked* named Chrome, Edge, Firefox and Safari, and no companion item
    named it before that run. Neither held the fold back. The owner answered that the ruling
    outranks every definition document, as SRS RN-22 and SDD RN-23 record. No rule here traced to
    either line. Both inputs have since dropped Edge: the PRD at version 4 (§ Out of Scope, "Edge";
    `products/tracker18/docs/trail/prd/cycle-4.md` § 4.1), and the finish line in its second round
    (`system/projects/tracker18/trail/finish_line/cycle-2.md` § 2.1). Version 4 of this document
    restates this bullet as the record of version 3 (RN-20).
  *(re: R-11, R-136, R-138, R-141, R-200 to R-203, PD-8, PD-9, PD-12, Examples, RN-3, RN-4, RN-14,
  RN-16; source: SRS § 3.3 FR-44, § 4.7 NFR-13, § 5.3; SDD § 4 RT-4, TS-1; `products/tracker18/docs/trail/fdr/cycle-2.md` § 3.1)*
- **RN-19:** *(added)* Version 3 removes the second companion, and Status stays Settled. *Because*
  the owner's answer settles its one item, § 3.1, and nothing else was raised. The answered
  companion is kept whole at `products/tracker18/docs/trail/fdr/cycle-2.md`, and its absence beside
  this document is the done signal. RN-16 and RN-17 now say "Version 2" where they said "this
  revision", because a third version made those words point at the wrong one. Nothing else in either
  note moved. *(re: the header; RN-16, RN-17)*
- **RN-20:** *(added)* Version 4 folds the owner's answer to the third companion's § 3.1, and
  returns this document to Draft. *Because* the owner answered on 2026-11-20 that the end-to-end
  tests reach the container runtime only through the socket `DOCKER_HOST` names, or else the
  system's default socket, and that a machine with no such socket makes one and the instructions say
  how (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2, option (b)). The SDD at
  version 5 states the design (§ 4 RT-4, TS-1; § 11 R-6; its RN-25), and its RT-4 says the step's
  wording is this document's. ADR-0008 § Decision and NFDR QC-88 carry the same answer. The owner's
  answer to § 3.1 had this document fold it (`products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1, with the
  reasoning in `products/tracker18/docs/trail/fdr/self_answer-3.md` § 3.1).
  - *What moved.* R-138 is restated, so the runtime it names also answers at the socket the tests
    reach. R-204 is added: the instructions' step for a machine with no socket there. R-200 and PD-8
    now name the container runtime R-138 names, so their runtime is the one that answers at that
    socket, as the answer's item 3 says. RN-14 follows, as its item 4 says. One Examples row now
    names the socket, and one row is added for rootless Podman. R-11, R-142 and R-202 stand: making
    a socket needs no network, and the build and the run already share one runtime (SDD § 4 RT-4).
  - *The traces.* The answer traced the new rule to SDD § 4 RT-4 and § 6 `first-board` *Artifact*,
    ADR-0008 § Decision, NFDR QC-88 and the owner's answer. R-138 and R-204 trace to SDD § 4 RT-4,
    TS-1 and § 11 R-6, and to SRS § 3.3 FR-44 and § 7 C-2, and name the owner's answer in their
    change tags. They cite no ADR, no NFDR entry and no slice. The first two are not documents a rule
    here cites, and the SDD's slices are the route, which this document does not read. Every fact
    the § 6 line, ADR-0008 and QC-88 give for the step is also in SDD § 4 RT-4, TS-1 or § 11 R-6.
  - *The default socket.* R-138 names the system's default socket and not its path. The path is SDD
    § 4 RT-4's, as RN-9 keeps a design value in its own document.
  - *The records.* The companion's § 2.1, raised by a `companion-self-answer` run on 2026-11-20,
    found RN-18 and the Inputs read line describing the PRD at version 3, the SDD at version 4 and
    an architecture item since answered. This version drafts what that item asks. RN-18's bullet on
    Edge is restated as a record of version 3, and the Inputs read line names what this run read.
    PD-9 also gains a trace to the PRD's § Out of Scope "Edge" line, new at the PRD's version 4,
    which says what PD-9 already says. No rule moves. The draft waits for the owner, so the companion
    stays on disk and Status is Draft.
    The owner confirmed the draft, and version 5 removes the companion (RN-21).
  *(re: R-138, R-200, R-204, PD-8, PD-9, Examples, RN-14, RN-18, the header; source: SDD § 4 RT-4,
  TS-1; § 11 R-6; SRS § 3.3 FR-44; § 7 C-2; PRD § Out of Scope, "Edge"; `products/tracker18/docs/trail/fdr/cycle-3.md` § 3.1)*
- **RN-21:** *(added)* Version 5 removes the fourth companion and sets Status to Settled. *Because*
  the owner's answer confirms its one item, § 2.1, as drafted: RN-18's bullet on Edge, the Inputs read
  line and PD-9's trace to the PRD's § Out of Scope "Edge" line stand as version 4 wrote them
  (`products/tracker18/docs/trail/fdr/cycle-4.md` § 2.1, with the reasoning in
  `products/tracker18/docs/trail/fdr/self_answer-4.md` § 2.1). No rule, product decision, exclusion or
  example moves, and no input changed since version 4 read it. RN-20's last bullet keeps its wording
  as the record of version 4 and now points here. The answered companion is kept whole at
  `products/tracker18/docs/trail/fdr/cycle-4.md`, and its absence beside this document is the done
  signal. *(re: the header; PD-9, RN-18, RN-20)*
- **RN-22:** *(changed)* The end-to-end tests' third leg is headless WebKit, in place of the
  released Safari, and it runs on every machine the suite runs on. No automated check runs in the
  released Safari. Version 5 had a Safari leg on a Mac, turned on by Safari's driver. *Because* the
  owner ruled on 2026-11-23: "Use WebKit." On the owner's Mac a test run in Safari stopped whenever
  Safari's window lost focus, so it could not run unattended. The ruling is in the companion's § 3.1
  answer slot, written by the PM quoting the owner (`products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1). The PRD at version 5, the SRS at
  version 5 and the SDD at version 8 state the change, so every rule this note names traces to them.
  The PRD states it in § Success Metrics and § Out of Scope, "Automated checks in the released
  Safari". The SRS states it in § 3.3 FR-44, § 4.6 NFR-11, § 4.7 NFR-16 and § 5.3, with its RN-23.
  The SDD states it in § 4 RT-4 and TS-1, § 9 TO-3 and TO-9, and § 11 R-5, R-10 and R-12, with its
  RN-33.
  - *What moved.* R-11, R-138, R-139, R-140, R-171, R-200 and R-203 are restated. R-205 to R-208 and
    OOS-26 are added. PD-8 and PD-12 are restated. Two rows of the Examples are rewritten, and two
    are added. RN-3, RN-14 and RN-18 follow. R-142 stands, because the WebKit build is already in its
    folder when the network is off (SDD § 4 TS-1). R-201 stays withdrawn, because R-205's step
    installs system libraries and not a browser.
  - *What the ruling left open.* Item 3.1 named two points for the upstream folds: where the WebKit
    leg runs, and what its release line names. SRS § 4.6 NFR-11 at version 5 and SDD § 4 TS-1 at
    version 8 settle both. The leg runs on every machine the suite runs on, and each run names the
    WebKit build it drove. R-139, R-203, R-206 and PD-12 take both from there.
  - *PD-9 stands.* Safari stays a supported browser where the machine is a Mac, and the owner's own
    calls may be made in it (SRS § 4.7 NFR-13; § 8, its second and third rules). OOS-26 says what that
    leaves. A defect only the released Safari shows reaches the owner's own calls first (SDD § 11 R-5).
  - *R-205 and R-206.* R-205 is the Linux step SDD § 4 RT-4 gives for the WebKit build's system
    libraries, in the shape of tracker17's R-119. R-206 is *added*: no input says that the
    instructions name the systems the WebKit leg runs on. It is derived from SRS § 3.3 FR-44, which
    has the instructions say what each leg needs on the machine. It is also derived from SDD § 4
    RT-4, which bounds the leg to the systems the pinned library supports. It takes the shape of
    tracker17's R-120. The list itself is the SDD's and moves only with the pin, so this document
    names no system, as RN-9 keeps a design value in its own document.
  - *R-207 and R-208.* Both come from SDD § 11 R-12. The install step and the run look for the build
    through the same setting, so a shell that sets it differently for one of them makes the WebKit
    leg fail. R-207 is the instruction that keeps the two in one shell. R-208 is the failure that
    names what to fix.
  - *R-11's driver sentence.* It now says that the WebKit leg needs no driver. *Because* that leg is
    driven through its library's own protocol, not through WebDriver (SDD § 4 TS-1).
  - *Item 2.1.* A `companion-self-answer` run raised it on 2026-11-23 and left its slot empty. That
    skill answers a companion's items in the seat each names, and its reasoning is in
    `products/tracker18/docs/trail/fdr/self_answer-5.md`. The item named R-11, the Linux step for the
    WebKit build's system libraries, and RN-3 and RN-14. Each follows a change in an upstream
    document this run read, so each is settled here from SDD § 4 RT-4 and SRS § 5.3. None was put to
    the owner. R-11 and R-205 state the first two, and RN-3 and RN-14 point here.
  *(re: R-11, R-138 to R-140, R-142, R-171, R-200, R-201, R-203, R-205 to R-208, PD-8, PD-9, PD-12,
  OOS-26, Examples, RN-3, RN-14, RN-18; source: PRD § Success Metrics; § Out of Scope; SRS § 3.3
  FR-44; § 4.6 NFR-11; § 4.7 NFR-16; § 5.3; SDD § 4 RT-4, TS-1; § 9 TO-3; § 11 R-5, R-12;
  `products/tracker18/docs/trail/fdr/cycle-5.md` § 3.1)*
- **RN-23:** *(added)* Version 6 removes the fifth companion and sets Status to Settled. *Because*
  the owner's ruling settles its § 3.1, and its § 2.1 is settled from the SDD and the SRS, as RN-22
  says. Nothing else was raised. The companion is kept whole at `products/tracker18/docs/trail/fdr/cycle-5.md`, and its absence beside this
  document is the done signal. *(re: the header)*
