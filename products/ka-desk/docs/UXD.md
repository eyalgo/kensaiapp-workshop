# UXD — ka-desk

**Status:** Settled
**Owner:** CDO
**Version:** 9 — follows PRD version 11: a screen for one instance (UX-F10, UX-S15) and the path at the top (UX-I23); the project view in four parts, with what is running on the path's stones and beside the change's name (UX-F2, UX-S4, UX-S5); the stop for the change's own walk only (UX-I1); a header that says both what waits and that a walk runs (UX-S2); and a stone that shows its state by colour and ball (UX-A3). RN-33 to RN-38 record why.
**Inputs read:** PRD Settled (version 11) · Finish line no Status line · UXD Settled (version 8), the baseline · `UXD_open_issues.md` no status line, retired whole to `trail/uxd/cycle-8.md` · `trail/uxd/self_answer-10.md` no status line · `trail/prd/cycle-9.md` to `cycle-11.md` no status line · the instance-screen proposal (`docs/proposals/2026-12-30_ka-desk-instance-screen/brief.md`) Proposed, its `material/instance-screen.html` read for the kind of screen only · SRS Settled (version 8), read for collisions only, not a derivation source · DESIGN Settled (version 13), its stone rows and RN-18, read for collisions only · `system/experience/visual_restrictions.md` Settled (version 2) · `system/experience/voice_restrictions.md` Settled (version 2) · project doctrine (`ka-desk_doctrine.md`, `ai_responsibility.md`) no status line · `system/doctrine/writing_bar.md` Settled (version 1.2.1)

> The UXD is the experience source of truth: the experience-level **what**, derived from the
> settled PRD, authored concurrent with the SRS, and consumed cold by the SDD (so
> the architecture accommodates the experience) and by UI-touching change specs. It is updated
> in place with versioning (bump the line above on each material change); on a revision or a
> re-authoring it is **stable by default** — every delta traces to an owner answer or an
> upstream PRD change. Every entry traces back to a PRD feature, goal, use case, or `## UX
> Notes` item — no entry without a source. Keep technical feasibility and architecture out
> (SRS/SDD), and product intent out (PRD). Give every requirement-shaped entry a stable typed ID
> (`UX-Un`, `UX-Fn`, `UX-Sn`, `UX-In`, `UX-An`) so downstream documents can reference it. Omit a
> section only when it genuinely does not apply; do not pad one to fill it.

This document states what ka-desk is like to use. It says who uses it and where, and what each
screen shows in every state, the project view and the instance screen alike. It says how each journey move and each answer behaves, and the
accessibility bar every screen holds. The SDD reads it to shape the data and state ka-desk needs. The design language
(`products/ka-desk/docs/DESIGN.md`) reads § 9 to set the visual values.

The PRD (`products/ka-desk/docs/PRD.md`) defines the six journey words this document uses: seed,
station, change, walk, finish line and trail. A **journey move** is a step that changes a project's
journey, such as picking a seed. A **role** is the KensaiApp seat that owns a move, such as the PM.
KensaiApp's **journey server** is the program ka-desk reads the journey from and asks for moves
through. "The approved look" is the owner's approved design of 2026-11-19, in
`docs/proposals/2026-11-19_kensaiapp-management-app/material/`: its rules (`material/README.md`) and
its three reference screens of the project view. The PRD names it as the input to this document and
as the bar the running app is judged against (PRD § UX Notes, *The look is the approved look*).

---

## 1. Design Read

Reading this as: a desktop control screen for one KensaiApp owner, with a playful but exact
language, leaning toward the approved look's flat poster landscape with depth, built from its own
primitives.

Basis: the product is "the app an owner runs KensaiApp from", for one owner at their own Mac (PRD
§ Purpose, § Target Users, § Scope (In)). Its look is the approved look, "the journey as a place, a
path of stepping stones across water toward a finish line on the horizon, flat like a printed
poster, with depth carrying order" (PRD § UX Notes, *The look is the approved look*). It must show
what Claude design can do (PRD § Goals), while its words stay plain (PRD § Core Features, *Plain
words*).

## 2. Design Dials

Every value below is read off the approved look. The PRD makes the reference the expected baseline,
including its soft water edges where written material conflicts, and welcomes improvements that
preserve that baseline (PRD § UX Notes, *The look is the approved look*). RN-1 records the dials;
RN-29 records the baseline and motion requirements.

| Dial | Value (1–10) | Reasoning (from the PRD) |
|---|---|---|
| VARIANCE (layout experimentation: symmetric ↔ asymmetric) | 6 | ka-desk frames a perspective scene between two columns of panels, balanced left and right, with the trail band below. The scene's own depth, its perspective, its tilted water and its turn toward the pointer, takes the layout well past a flat grid. How the columns stand is the design language's (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-7.md` § 2.1; RN-32). Depth carries order (approved look, rule 6, which PRD § UX Notes cites). |
| MOTION (animation depth: static ↔ cinematic) | 8 | Motion is part of the product (PRD § UX Notes, *Motion is part of the product*). In the approved look everything in the scene moves, and the scene turns toward the pointer. It stops short of cinematic: there is no camera travel and no scene change, and every motion can be stopped (PRD § Core Features, *Motion that can be stopped*). |
| DENSITY (information per viewport: airy ↔ packed) | 5 | The owner reads where a project stands at a glance and acts from the same screen (PRD § Why This; § UX Notes, *What must feel effortless*). The approved look gives the scene the centre and keeps each panel short. The two long lists are held to a short form at the largest size (PRD § Core Features, *The project view*). |
| TYPOGRAPHY (conventional ↔ characterful) | 5 | The approved look sets headings and scene labels in a face with more character than the plain face it uses for reading text. Plain words read at a glance pull toward conventional (PRD § Core Features, *Plain words*). The showcase goal pulls the headings toward character (PRD § Goals). The faces themselves are the design language's. |

## 3. Users & Contexts

- **UX-U1** — **The owner at work.** One person, expert in KensaiApp's journey, on their own Mac. ka-desk sits in a window of its own beside coding-agent sessions and other windows. The owner spends most of the day inside one project and glances back at ka-desk to see whether anything needs them. They act with the pointer or the keyboard. The context sets two needs: what waits must be seen in one glance, and acting must not mean leaving the window. *(→ PRD § Target Users; § Problem Statement; § Scope (In))*
- **UX-U2** — **The owner moving between projects.** The same owner moves from a project in one instance to a project in another, several times a day. Projects range from small, like tracker18, to the largest in KensaiApp's development instance: 28 seeds not yet picked and 79 stations in the trail. Within one instance, they look across its projects to see the seed each is on and whether its walk runs, and open one from there. *(→ PRD § Target Users; § Key Use Cases, 5 and 7; § Goals, "It holds at every project size")*
- **UX-U3** — **The owner setting up.** The owner installs ka-desk from its macOS installer and opens it for the first time. The Mac may lack KensaiApp, or a tool KensaiApp needs, and ka-desk may need to be told where an instance's KensaiApp is. This happens rarely, and each time it must end on a working project view or on a screen that says exactly what to do next. *(→ PRD § Key Use Cases, 6; § UX Notes, *The path end to end*)*
- **UX-U4** — **The owner who changes how the screen behaves.** The owner may stop motion with the pause control, or have macOS's reduced-motion setting on. They may work by keyboard alone, enlarge text, or use a screen reader. The PRD names no assistive need by user; the instance's fence sets WCAG 2.2 Level AA for every screen, and it reaches all of these (`system/experience/visual_restrictions.md`, `wcag-2-2-aa`). *(→ PRD § UX Notes, *Readable for everyone who uses it*; § Core Features, *Motion that can be stopped*)*

## 4. Information Architecture

ka-desk is one window with a header and a body. It has no tabs, no sidebar and no menu of
destinations, because the product is one screen per project, one screen per instance, and the switch
between projects (PRD § Core Features, *The project view*, *The instance screen*, *Project switcher*).

**The header** is on every screen. From left to right it shows the path at the top, which says where
the owner is ("KensaiApp", the instance, the project), and on a project view the project's state in a
few words. At its right end is the control that pauses motion. Each name in the path leads where
UX-I23 says: the instance to its instance screen, KensaiApp to the project list. The project, on a
project view, opens the project list too.
*(PRD § UX Notes, *The header*; § Core Features, *The path at the top*, *Motion that can be stopped*;
RN-34)*

**The body is one of six screens.** The owner opens the instance screen (UX-S15) by choosing the
instance in the path, and it stays the body until the owner opens a project or the project list
takes them elsewhere. The first three screens below take the body ahead of it, as they do ahead of
a project view. ka-desk never opens on the instance screen: it opens on the project last open (PRD
§ Out of Scope, *No main screen over all the instances, for now*). Otherwise the body is chosen in
this order. The first that applies is shown.

1. **The missing-tools screen** (UX-S12), when a tool KensaiApp needs is not on the Mac. The tools
   are the Mac's, not one instance's, and nothing can be acted on until they are there.
2. **The first-use screen** (UX-S10), when no instance is on the list, including after the saved list
   could not be read.
3. **The core-choosing screen** (UX-S11), when the project to open belongs to an instance whose
   KensaiApp core cannot be found.
4. **The project list** (UX-S9), when the project last open is gone, or no project has been opened
   yet. A project whose reading the journey server refuses counts as gone here, because ka-desk
   cannot tell the two apart (UX-F5; stand-in's answer, not the owner's:
   `products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1; RN-30).
5. **The project view** (UX-S1), otherwise. It opens on the project last open.

**The project view** is the home of the product. Its four parts stand in the PRD's order of
prominence: what waits on the owner; where the project stands; what comes next; what was walked.
What is running has no part of its own: it shows on the path's stones, each carrying its step's
name, and beside the change's name in the second part (UX-F2; owner's answer:
`products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.3; RN-33). The next move is a panel of its own,
shown only when no walk runs. On a resting project, where nothing waits and no walk runs, the
waiting part is not shown and the next move takes the first place. When something waits and no walk
runs, the next move stands right after what waits. While a walk runs, whichever walk it is, there is
no next move panel (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.4; RN-33).
Every other empty part keeps its place. An incomplete reading of what waits never counts as resting
(UX-I17). *(owner's answers: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1 and
`products/ka-desk/docs/trail/uxd/cycle-8.md` §§ 3.3 and 3.4; PRD § Core Features, *The project
view*, *What is running shows on the path, not in a part of its own*)* Until the stones carry their
steps' names, the PRD keeps a part for what is running now, second in that order; this document
designs the screen with the names on the stones (RN-38).
In the approved look the scene fills the window behind the parts. The left column
holds what waits, the next move when it shows, and the seeds not yet picked. The right column holds
where the project stands: the open station with the change in flight beside it, the seed being
worked, the finish line. The trail is a band at the bottom centre. *(PRD § Core Features, *The
project view*; the approved look's three reference screens; the change's name moving to the right
panel, owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.3)*

**The instance screen** shows one instance's projects as stones on the same water, each with its
name and the seed it is on, and a panel that says the same in words and opens each project (UX-F10,
UX-S15). It shows nothing of what waits on the owner and no on-call. *(PRD § Core Features, *The
instance screen*; § UX Notes, *The instance screen belongs to the same place as the project view*;
owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.1)*

**Three layers open over the project view, below the header:** the project list, the full list of
seeds not yet picked, and the trail list. The project list also opens over the instance screen. One
layer is open at a time. The header stays visible above a layer, so the path, and on a project view
the project's state words, are always on screen. *(PRD § Success Metrics, *What waits is first*,
*Readable at both sizes*)*

**Where a move lives.** A move is offered in the part it acts on: a seed's moves on the seed, a
station's on the station, a change's on the change in flight, a waiting choice's on its waiting
item. The stop of the change's own walk stands beside the change's name (UX-I1). When no walk runs,
the moves that start the next work are offered in the next move panel. On a resting project, this is
the first visible part, with no empty waiting part before it (the owner's answer:
`products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1). *(PRD § Core Features, *Every journey move from
the screen*; § UX Notes, *The states the owner lands in*, *Resting, no seed picked*)*

**What the information architecture leaves room for.** KensaiApp in the path is already a control of
its own. A main screen over all the owner's instances, which the PRD names as a later part, takes
the project list's place there without moving anything on these screens (RN-17).

## 5. Key Flows

### 5.1 UX-F1 — Answer what waits *(→ PRD § Key Use Cases: 1)*

- **Steps:**
  1. A step stops with a question. Within 2 seconds the project view shows it as the first part's
     leading item, with the header reading "1 waiting on you", followed by "Walk running" while a
     walk runs (UX-S2). With motion enabled, motion points
     at it and other animations quiet down while continuing (UX-I7). Pause or reduced motion
     keeps the words and stops the motion (UX-I16, UX-A7).
  2. The owner opens ka-desk, or brings it to the front. Keyboard focus is on that waiting item.
  3. The item shows the question in full, the step that asked and the role that will take the
     answer. It shows how long the question has waited, and the halt report's path with a control
     that copies it.
  4. The owner chooses "Answer". A labelled text field opens in place, under the question.
  5. The owner writes and sends. The item reads as sent to the role that asked.
  6. When the journey on disk shows the answer taken, the item leaves what waits, with a movement and
     the words "Answer taken by the <role>". The next waiting item takes the first place. With none
     left among the kinds the server gives, an incomplete reading shows "Nothing waits on you that
     ka-desk can show", above the lines naming the missing kinds. With every kind given, a running
     walk keeps "Nothing waits on you"; a resting project hides the waiting part and leads with the
     next move. *(owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1; stand-in's
     answer, not the owner's: the same file § 2.10; RN-27, RN-28)* With something still waiting and
     no walk running, the next move stands right after what waits (UX-S4).
- **Decision points:** several items wait (the first leads; UX-I12). The waiting item is a choice
  only the owner makes, so it shows the move that makes it (UX-I13). The waiting item is a definition
  document, so it shows the document, its count of items and its path, and is answered in its file.
  The waiting item is a gone walk (UX-F8).
- **Data the UI needs at each step:** each waiting item's kind, its name, when it began to wait, and
  its file's path. A stopped question also needs its text, the step and the role that asked. A
  choice also needs the move that makes it, where the journey server offers one. A definition
  document also needs its name and its count of unanswered items. For the answer: whether the
  question still stands on disk, and whether the role took or refused the answer, with the reason.
  The count of waiting items feeds the header. The reading also needs which waiting kinds the
  server gives, so an unavailable kind never reads as an empty one (UX-I17).
- **Failure/recovery:** the question is answered somewhere else while the owner writes: the item
  says so and keeps the owner's text, with a control that copies it. The role refuses the answer:
  the item says so with the reason, keeps the text, and offers to send again while the question
  stands. The journey server cannot be reached: "Send" is withdrawn with the reason, and the text
  stays. The owner switches project or closes the field: the text is kept for this session and
  returns when the item is opened again. The owner quits ka-desk with unsent text: ka-desk asks
  first, saying the text will be lost (UX-I6).

### 5.2 UX-F2 — Watch a change run *(→ PRD § Key Use Cases: 2)*

- **Steps:**
  1. A walk is running. The header reads "Walk running". When something also waits, it reads
     "<n> waiting on you" first and then "Walk running" (UX-S2; owner's answer:
     `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.6).
  2. In the scene, the stones on the path are the steps of the change in flight, in order, and each
     carries its step's name. The done ones are blue, the running one carries a hopping ball, and
     the rest are not reached yet. No word for a step's state is drawn on a stone (UX-A3; owner's
     answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.7).
  3. In the second part, beside the open station, the change in flight stands by name. Beside its
     name stand three things of the change's own walk: the running step's role, how long the run
     has gone, and the walk's stop, "Stop the walk". The role stands there only once the journey
     server gives it. Until then no role is named and none is inferred from the step's name; the
     running stone names the step, and its place on the path is its place in the chain. *(→ PRD
     § Core Features, *What is running shows on the path, not in a part of its own*, *Which role ran
     it*; § Gates & External Dependencies; owner's answer:
     `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.5; RN-19, RN-35)*
  4. A screen reader gets every step's name and its state in words, done, running, waiting on you or
     not reached, from the second part, in the chain's order. Nothing extra is drawn for them (UX-A12;
     owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.3; RN-36).
  5. When the run moves to the next step, the stones change with a movement: the done stone turns
     blue and the ball moves on. A word saying which step changed and when stands beside the change
     in flight, not on the stone (UX-I8; owner's answer:
     `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.7).
  6. When the change is merged, it joins the trail, and the station's part shows the next change or
     says that no change is in flight. The role, the run's time and the stop stay while the same
     walk runs, between two changes and when no station is open. When the change's own walk no
     longer runs, that place is empty.
  7. Any other running walk, such as the one that writes the product's documents, gets no line, no
     step, no role, no running time and no stop. The header's "Walk running" is all the screen says
     of it (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.5; RN-35).
- **Decision points:** the step stops with a question, which becomes UX-F1. The owner stops the
  change's own walk, which becomes UX-F4.
- **Data the UI needs at each step:** the change in flight's name and the path of its change request.
  Every step of its chain, in order, with each step's name and state. The step it is on, the role
  running it when the server gives that role, and when the run started. Which running walk is the
  change's own, the run that carries the change in flight, taken from the journey server and never
  worked out from a run's name. Whether any walk of the project runs, for the header. The path of the
  run's own record, where the journey server gives one. Whether the walk's run is still alive, where
  the server gives that check.
- **Failure/recovery:** the walk reads as running but its run is dead: UX-F8. The journey server
  stops answering mid-run: the last reading stays, marked as old (UX-I9). A step that fails without a
  question shows as the journey on disk shows it; ka-desk does not guess at a cause. The server gives
  only the steps the walk is on now: the stones show those, and the rest of the chain cannot be shown
  yet (UX-I10).

### 5.3 UX-F3 — See where the project stands *(→ PRD § Key Use Cases: 3)*

- **Steps:**
  1. The owner opens a project. The second part shows the open station by name, with its
     "Reached when" text and, beside it, its change in flight by name (UX-F2).
  2. Below it, the seed being worked, by name, with its list of stations in order. The open station
     is marked "open" in words, and a count reads such as "0 of 5 stations".
  3. Below that, the finish line: the project's own statement of done, and the path of its file.
  4. In the scene the open station is the gate, the steps of its change are the named stones on the
     path, the stations ahead on the seed are posts past the gate, and the finish line stands on the
     horizon.
- **Data the UI needs at each step:** the open station's name, its reached-when text and its path.
  The seed being worked: its name, its path, and its stations in order, each with its name and its
  state. The finish line's statement and its path. Each item's text is shown as given, and ka-desk
  never shortens a reached-when on its own.
- **Failure/recovery:** no station is open: the station's place says "No station is open". No seed is
  picked: the seed's place says "No seed is picked". The journey server does not give the finish
  line yet: its place says it cannot be shown yet, and never reads as empty (UX-I10).

### 5.4 UX-F4 — Make a journey move *(→ PRD § Key Use Cases: 4)*

- **Steps:**
  1. The project rests with no seed picked: nothing waits and no walk runs. The waiting part is not
     shown. "Next move" takes the first place and offers "Ask the PM to pick", with one line saying
     what the move does. Every other empty part keeps its place. *(owner's answer:
     `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1; PRD § UX Notes, *Resting, no seed picked*;
     RN-27)* When something waits and no walk runs, the next move stands right after what waits.
     While a walk runs, the next move is not shown (owner's answer:
     `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.4).
  2. The owner presses it. At once the control is replaced by a started mark: "Asked the PM to pick ·
     just now". The move is not offered again (UX-I3).
  3. When the journey server reports the run, the mark reads that the PM is picking, with how long
     ago the move was asked for. The clock keeps counting.
  4. When the journey on disk shows the pick, the picked seed appears in its place with a movement,
     and the words "Picked by the PM". The started mark goes.
  5. The same steps hold for every role-owned move the journey server offers, such as opening a
     station. For a launcher start or stop pressed in ka-desk, the mark names the owner and says
     only that the move was asked for. The launcher shows running or stopped only when the server
     reads it so; a refusal shows as refused. A launcher started or stopped elsewhere names no
     initiator (UX-I1, UX-I2). *(→ PRD § Key Use Cases, 4; § UX Notes, *A move was asked for*;
     RN-19)*
  6. A start pressed in the next move panel: once the server reads the launcher running, a walk is
     running and the next move panel leaves. When the run is the change's own walk, the mark moves
     beside the change's name, with the role, the run's time and the stop (UX-F2). Any other walk
     the owner started ends its mark there, and from then on only the header's words show it
     (UX-I1; RN-35).
- **Decision points:** the move ends work already running, stopping the change's own walk or
  dropping a change, so it asks for confirmation in place first (UX-I4). The move starts one of the
  owner's own launchers or stops the change's own walk, which is worded in the owner's voice as
  UX-I1 says.
- **Data the UI needs at each step:** the moves the journey server says the journey can take now,
  each with the role that owns it, or the mark that it is one of the owner's own launchers, and what
  it acts on. For each move, whether a run for it is going, and when that run started. The time the
  owner pressed it, for this session only. For a drop, the reason the owner typed, which the move
  needs. The server's reason when it refuses a move. The journey reading that shows the move done.
- **Failure/recovery:** the server refuses the move: the started mark is replaced by the reason, in
  words, and the journey is shown unchanged. The move's run ends and the journey does not show the
  move made: the mark says so, and the move is offered again once the server says no run for it is
  going. ka-desk restarts while a run is going: a role-owned move names its role; the change's own
  walk shows as running beside the change's name with no initiator named. Both show how long ago the
  run started, and the move is not offered (UX-I3). Any other running walk shows only in the
  header's words. A confirmation is open when a new reading shows its move
  is no longer offered: it closes and says why (UX-I4, UX-I22). The server cannot be reached: no move
  is offered, an open confirmation is withdrawn with them (UX-I22), and each started mark stays,
  marked as old.

### 5.5 UX-F5 — Switch project *(→ PRD § Key Use Cases: 5)*

- **Steps:**
  1. The owner chooses KensaiApp, or the project, in the path at the top. The project list opens
     below the header, with focus on the project now open. Within one instance, the owner can also
     open a project from its instance screen (UX-F10).
  2. The list shows each instance by name and, under it, its projects by name.
  3. The owner chooses a project in another instance. The list closes, and the project view opens on
     that project. If that instance's KensaiApp core cannot be found, the core-choosing screen opens
     instead (UX-F6).
  4. ka-desk remembers that project as the one open last.
- **While the journey server cannot list an instance's projects** *(stand-in's answer, not the
  owner's: `products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1; RN-30)*:
  1. Under that instance, beside the line saying its projects cannot be listed yet, the list shows a
     labelled text field, "Project name", and a control, "Open the project". The field is empty when
     the list opens, with no name filled in. If the instance in focus has no project open, focus is
     in the field. Otherwise focus is on the project open now, as step 1 says.
  2. The owner types the project's name. "Open the project" is offered only once the field holds
     text. Enter in the field opens, as the control does. Escape closes the list.
  3. The owner opens. The list stays open and says under the instance that the named project is
     being read. A second name opened while that reading is in flight replaces the first, and the
     answer to the earlier name never opens over it.
  4. The server reads the project. The list closes and the project view opens on it. The typed name
     is the project of every reading, of the header and of the window title, and ka-desk remembers
     it as the project open last (step 4).
  5. The next time the list opens, the project open now is named under its instance, marked in
     words, and the field is empty, for the next name.
  6. ka-desk never works a project list out from folders. The field keeps its place only while that
     instance's server cannot list its projects. When the server can, the field gives way to the
     list of projects, with no new installer (UX-I10).
- **Decision points:** the instance is marked missing, so its projects are not listed. Every
  instance on the list offers "Remove from the list", missing or not, and whether or not the journey
  server can be reached (UX-I15; stand-in's answer, not the owner's:
  `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2; RN-31). The owner adds an instance from the
  same list ("Add an instance…").
- **Data the UI needs at each step:** the list of instances the owner added, each with its folder and
  whether it is missing now. For each instance, whether an answer or a drop's reason typed in one of
  its projects is not yet sent, which its removal's confirmation names (UX-I15). For each instance, its projects, from the journey server, or, while the
  server cannot list them, the name the owner typed. Whether each instance's server can list its
  projects, and whether it can say whether a folder is an instance. The project open now. For a
  named project: whether its reading is in flight, which name it was asked for, and the server's
  answer when it refuses.
- **Failure/recovery:** the journey server cannot list an instance's projects yet: the instance shows
  a line saying its projects cannot be listed yet, with the field beside it. The server refuses the
  reading of a named project: its answer shows under the instance, in its words, and the typed name
  stays in the field with focus. The instance is not marked "Missing" on that refusal, and the
  refusal does not read as "<project> has no journey yet" (UX-S1), because the server gives the same
  answer for a wrong name and for a folder that is not an instance. Any project open before stays
  open behind the list. When ka-desk reopens and the server refuses the project open last, the
  project list is the body (§ 4), with the refusal under its instance and the field empty, since
  the name was not typed in this session. The server cannot be reached: "Open the project" is withdrawn with the
  reason, and the text stays (UX-I9). "Remove from the list" stays offered, because it changes only
  ka-desk's own setting (UX-I15; stand-in's answer, not the owner's:
  `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2; RN-31). An instance's folder is gone or is not an instance: it stays
  listed, marked "Missing" in words, until the owner removes it. While the server cannot say whether
  a folder is an instance, the second case cannot be known, so only a folder that is gone is marked.
  Removing asks for confirmation in place and changes nothing in the folder (UX-I15). Escape closes
  the list and returns focus to the control that opened it. *(stand-in's answer, not the owner's:
  `products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1; RN-30)*

### 5.6 UX-F6 — Start on a Mac *(→ PRD § Key Use Cases: 6)*

- **Steps:**
  1. The owner downloads the macOS installer from the workshop's GitHub releases and installs
     ka-desk. This step is outside ka-desk's window.
  2. The first time the owner opens it, macOS warns about an app from an unknown developer. The owner
     lets it open once by hand, as Apple's own help describes. No step uses a terminal.
  3. ka-desk checks that the tools KensaiApp needs are on the Mac. If any is missing, the
     missing-tools screen names each one and points to how to get it (UX-S12). It checks again when
     the owner presses "Check again", and each time the window comes to the front.
  4. With no instance listed, the first-use screen says what ka-desk needs: a KensaiApp instance's
     folder. It offers "Choose an instance folder…", which opens macOS's folder chooser. It also
     points an owner who has no KensaiApp yet to KensaiApp's repository,
     `https://github.com/eyalgo/kensaiapp`.
  5. The owner chooses a folder. ka-desk finds that instance's KensaiApp core from the instance: a
     host holds it, and a satellite names it. It does not ask.
  6. If the core cannot be found, the core-choosing screen asks the owner to choose KensaiApp's
     folder for that instance, and points to KensaiApp's repository. The chosen folder is kept with
     the instance.
  7. KensaiApp's journey server says whether the folder is an instance. If it is, the instance joins
     the list, and the project list opens on its projects. The owner chooses one, and the project
     view opens. This order holds once the server can say whether a folder is an instance.
  8. While the server cannot say so, the chosen folder joins the list at once, and the project list
     opens on it. While the server also cannot list the instance's projects, the owner names the
     first project in the field under the instance, as UX-F5 says, and the project view opens when
     the server reads it. If the server refuses that reading, its answer shows under the instance in
     its words and the typed name stays. The instance is not marked "Missing". Like every listed
     instance, it offers "Remove from the list", so a wrong folder can be taken off (UX-I15). When
     the server can say whether a folder is an instance, step 7's order returns. *(stand-in's
     answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1; RN-30; removal on
     every instance: `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2; RN-31)*
- **Decision points:** a tool is missing (step 3). The instance's core is found or not (steps 5 and
  6). The folder is an instance or not (step 7), once the server can say so (step 8).
- **Data the UI needs at each step:** ka-desk's list of needed tools, with whether each is on the Mac
  and where the pointer to get it leads. Whether the saved list of instances could be read. For a
  chosen folder: whether it holds a core or names one, whether that core is there, and the journey
  server's word on whether the folder is an instance, where the server gives one. Whether the server
  gives that word and whether it can list projects, which decides between steps 7 and 8.
- **Failure/recovery:** the chosen folder is not an instance, as the server says: nothing is added,
  and the screen says why, in the journey server's words, and offers to choose again. While the
  server cannot say so, step 8's refusal and removal take its place. The folder is already on the list:
  ka-desk says so and opens that instance's projects. A folder chosen as KensaiApp's core cannot
  serve as one: the core-choosing screen says so and asks again. The saved list could not be read:
  the first-use screen says so and shows where the old file was set aside, with a control that
  copies its path.

### 5.7 UX-F7 — Find a seed or a trail entry by name *(→ PRD § Success Metrics: Readable at both sizes)*

- **Steps:**
  1. The third part lists the seeds not yet picked by name. When they do not all fit without pushing
     the first two parts off the screen, it lists as many as fit, then a control naming the total,
     such as "Show all 28 seeds". On a resting project the next move keeps the first place
     (UX-S4; owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1; RN-27).
  2. The trail band shows the trail's counts in words, such as "6 seeds · 9 stations · 7 changes
     sealed · 1 dropped", as the approved look shows them, and "Open the trail".
  3. Either control opens its full list as a layer below the header, with focus in a find field.
  4. The owner types part of a name. The list narrows to the entries whose name holds it.
  5. Each entry shows its name, its kind for the trail (seed, station or change), and its path with a
     control that copies it. Escape closes the list and returns focus to the control that opened it.
- **Data the UI needs at each step:** every seed not yet picked, and every trail entry, each with its
  name, kind and path, in the order the journey server gives. The counts by kind. No paging: the
  whole list is held, so the find narrows it at once.
- **Failure/recovery:** nothing matches: the list says that no entry's name holds the text typed. The
  journey server does not give the seeds not yet picked yet: the third part says they cannot be shown
  yet, and offers no full list.

### 5.8 UX-F8 — A walk that reads as running is gone *(→ PRD § UX Notes: The states the owner lands in, A walk reads as running but its run is dead)*

- **Steps:**
  1. The journey on disk says a walk is running. KensaiApp's own check, given by the journey server,
     finds no run of it alive.
  2. The walk leaves the stones and the place beside the change's name, and the header no longer
     counts it as running. It joins what waits on the owner as "The walk is gone", saying
     KensaiApp finds no run of it alive and since when the walk last changed on disk.
  3. The header counts it among what waits.
  4. The item offers the moves the journey server says the journey can take now, such as starting
     the walk again.
- **Data the UI needs at each step:** the walk's state as written, and the server's check of whether
  its run is alive. The step the walk was on, and the path of its record.
- **Failure/recovery:** the server does not give the check yet: the walk shows as running, as the disk
  reads it. ka-desk never checks a run itself.

### 5.9 UX-F9 — Lose the journey server and get it back *(→ PRD § UX Notes: The states the owner lands in, The journey server cannot be reached)*

- **Steps:**
  1. The journey server stops answering. A line under the header says ka-desk cannot reach
     KensaiApp's journey server for this instance, and shows when the screen was last read.
  2. Every part keeps the last reading, and each carries the word "old" with that time.
  3. Every move is withdrawn, and one line in its place says moves return when KensaiApp answers
     again. An open confirmation is withdrawn with them, and focus moves to that line if it was
     inside (UX-I22). An open answer field keeps its text, and "Send" is withdrawn with the same
     reason.
  4. The window stays responsive. The owner can still switch project, pause motion and copy a path.
  5. ka-desk keeps trying. When the server answers again, the line goes with a movement and the words
     "Reading again", the parts take the new reading, and moves and answers return with no reload.
- **Data the UI needs at each step:** the time of the last good reading, and whether the server is
  answering now.
- **Failure/recovery:** the server never answered since the project opened: each part says it cannot
  be shown because KensaiApp's journey server cannot be reached, and never reads as empty.

### 5.10 UX-F10 — Look across one instance *(→ PRD § Key Use Cases: 7)*

- **Steps:**
  1. On a project view, the owner chooses the instance in the path at the top. The body becomes that
     instance's screen, and the path ends at the instance (UX-I23).
  2. The scene shows each project of the instance as a stone on the same water as the project view.
     Each stone carries the project's name and the seed it is on. A stone whose project has a walk
     running carries the ball, whichever walk it is.
  3. Beside the scene, a panel lists the same projects in words, in the server's order. Each line
     holds the project's name as a control, its seed or "No seed is picked", and "Walk running" or
     "No walk is running". A line at the top of the panel says that what waits on the owner shows on
     each project's own view. Nothing on the screen calls a project resting.
  4. Focus starts on the first project's name in the panel.
  5. The owner clicks a project's stone, or chooses its name in the panel. That project's view opens,
     and ka-desk remembers it as the project open last.
  6. On that project view, choosing the instance in the path leads back. Focus returns to the name of
     the project the owner came from.
  7. A picked seed, or a walk that starts or stops, shows on the screen within 2 seconds, with a
     movement and a word beside the project's line (UX-I8, UX-I11).
- **Decision points:** the journey server cannot list the instance's projects, so there are no stones
  to draw. The instance's core cannot be found, so the core-choosing screen opens instead (§ 4).
- **Data the UI needs at each step:** the list of the instance's projects, from the journey server.
  For each project: its name; its picked seed's name, or that none is picked, or that it has no
  journey, or that its seed cannot be read; and whether any walk of the project runs, or that this
  cannot be read. Once the server gives the check, whether a walk that reads as running has a live
  run. The time of the last good reading. The project the owner came from, for this session only.
- **Failure/recovery:** the server cannot list the instance's projects yet: the screen says they
  cannot be listed yet and that a project is opened from the project list, with a control, "Open the
  project list". The path still works. The instance has no projects: the screen says so. A project's
  seed cannot be read: its stone and its line say so, never "No seed is picked". Whether a walk runs
  cannot be read: its line says so, never "No walk is running", and its stone carries no ball. A walk
  whose run KensaiApp finds dead never shows as running here, once the server gives that check
  (UX-F8). The journey server cannot be reached: the last reading stays, marked old (UX-I9); with no
  reading, the screen says the projects cannot be shown because the server cannot be reached.
  *(→ PRD § Key Use Cases, 7; § Core Features, *The instance screen*, *The path at the top*; § UX
  Notes, *On the instance screen*; § Success Metrics, *Every project of an instance is one press
  away*; owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.1; RN-37)*

## 6. Screen Inventory & States

Every state named below also carries its meaning in words, never by colour or motion alone (UX-A3).
The one exception is a step's stone on the path: it carries its step's name, its state reaches
screen readers in words, and no state word is drawn on it (UX-A3; owner's answer:
`products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.7). "Moves withdrawn" means no move control is
shown and one line says why.

| ID | Screen | Empty | Loading | Error | Success |
|---|---|---|---|---|---|
| UX-S1 | **The project view** (the whole body) | The project has no journey: the body says "<project> has no journey yet", in place of the four parts, and offers any move the journey server says the journey can take. | The first reading of a project just opened: each part keeps its place and says the journey is being read. A later reading never shows this state; the screen keeps what it has until the new reading lands. | The journey server cannot be reached: UX-F9. With an old reading, every part shows it marked old; with none, every part says it cannot be shown. | The parts in the order of prominence, live, with the scene behind them. On a resting project the waiting part is absent and the next move leads; every other empty part stays (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1; RN-27). |
| UX-S2 | **Header** | n/a — it always has an instance and a project to name; on the first-use, missing-tools and core-choosing screens it names only "KensaiApp" and what it can. On the instance screen it names KensaiApp and the instance, with no state words. | n/a — it takes its words from the reading the body shows. | The reading is old: the state words keep their value with "old" beside them. | The path, "KensaiApp / <instance> / <project>" (UX-I23). Then "<n> waiting on you" when anything waits, and "Walk running" whenever a walk runs, whichever walk it is; when both hold, both, "<n> waiting on you" first (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.6; RN-34). When neither holds, "Resting". See UX-I17 for a project with no journey or no reading, and for a journey server that does not give what waits. The pause control at the right end. |
| UX-S3 | **Part 1 — What waits on you** | With all waiting kinds given and a walk running: "Nothing waits on you", with no motion of its own. On a resting project this part is not shown (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1). Partial information follows the Error column, never this empty state. | Says the journey is being read. | Old reading: shown, marked old, answers and moves withdrawn. The server does not give what waits yet: says it cannot be shown yet. The server gives some kinds of waiting item and not others: shows the given items and one line for each kind it cannot show yet. With no given item waiting, "Nothing waits on you that ka-desk can show" leads those lines. Missing-kind lines are not waiting items, are not counted, and have neither the colour nor the motion of waiting (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10; RN-28). | The waiting items in one stable order. The first leads, open in full, with its question or its subject, its path, and its answer field or its move. The others are rows below it (UX-I12). With motion enabled, the leading item is the most prominent moving thing; other animations quiet down while continuing (UX-I7). Pause or reduced motion keeps the words and stops the motion (UX-I16, UX-A7). A kind newly given by the server loses its missing-kind line. Its items join this list and the header count, with a movement and a word. New waiting items are announced (UX-I8, UX-A9; stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10). |
| UX-S3a | **The answer field** (inside a stopped question) | Empty field with its visible label and the role it goes to. "Send" offered while the field holds text, the question stands and the server can be reached. | "Sending to the <role>". The text stays in view and cannot be changed while it sends. | Answered elsewhere: says so, keeps the text with a copy control. Refused: says so with the reason, keeps the text, offers to send again while the question stands. Server cannot be reached: "Send" withdrawn with the reason. | "Sent to the <role>", then "Taken by the <role>" when the disk shows it, and the item leaves what waits. |
| UX-S4 | **The next move** (a panel, shown only when no walk runs) | n/a — the panel holds the moves that start the next work. While the journey server does not say which moves can be taken, it says they cannot be shown yet (UX-I10). | Says the journey is being read. | Old reading: shown, marked old, moves withdrawn. | The moves the server says start the next work, each with one line on what it does, and a start for each of the owner's launchers the server can start (UX-I1). On a resting project, "Next move" is the first part, with no empty waiting part before it (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1; RN-27). When something waits and no walk runs, it stands right after what waits. While a walk runs, whichever walk it is, the panel is not shown (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.4; RN-33). A start pressed here keeps its mark here until the server reads the launcher running (UX-F4). |
| UX-S5 | **Part 2 — Where the project stands**: the station with its change in flight beside it, the seed, the finish line | "No station is open". "No seed is picked". "No change is in flight". Each fills its own place. While the change's own walk runs, its role, its run's time and its stop stand in the change's place even with no station open and between two changes (RN-35). | Says the journey is being read. | Old reading: shown, marked old, moves withdrawn. The finish line not given yet: says it cannot be shown yet. Steps the server does not give yet: says the rest of the chain cannot be shown yet. | The station's name, "Reached when" and its text, and its path. Beside it, the change in flight's name and its change request's path. While the change's own walk runs, beside the change's name: the running step's role once the server gives it, how long the run has gone, and the walk's stop (UX-I1, UX-I4). ka-desk never infers a role from a step name (PRD § Core Features, *Which role ran it*; § Gates & External Dependencies; RN-19). A word saying which step changed and when (UX-I8). Every step's name and its state in words, in order, for screen readers only, not drawn (UX-A12; RN-36). The seed's name, its stations in order with the open one marked, and its count. The finish line's statement and its path. Each with the moves the server offers on it. *(owner's answers: `products/ka-desk/docs/trail/uxd/cycle-8.md` §§ 3.3, 3.5 and 3.7)* |
| UX-S6 | **Part 3 — Seeds not yet picked** | "No seeds wait to be picked". | Says the journey is being read. | Not given by the server yet: says the seeds cannot be shown yet, never "none". | The count, and the seeds by name in the server's order. When they would push the first two parts off the screen, as many as fit, then "Show all <n> seeds" (UX-F7). The next move leads on a resting project (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1). A seed opens in place to show its path and the moves the server offers on it. |
| UX-S7 | **Part 4 — Walked so far** (the trail band) | "Nothing has been walked yet". | Says the journey is being read. | Old reading: shown, marked old. | The counts by kind in words, and "Open the trail" (UX-F7). |
| UX-S8 | **The full list** (all seeds not yet picked, or the trail), a layer | The find matches nothing: says no entry's name holds the text typed. | n/a — it opens on the reading already on screen and follows it live. | Old reading: shown, marked old. | A find field, then every entry by name, with its kind for the trail and its path with a copy control. |
| UX-S9 | **The project list** (layer over the project view, or the body when no project is open) | No instance yet: not shown; the first-use screen is shown instead. | An instance's projects are being read: says so under that instance. A named project is being read: says so under that instance, with the name. | The server cannot list projects yet: says so under that instance, with the "Project name" field and "Open the project" (UX-F5). The server refuses a named project: its answer under the instance, in its words, with the typed name kept; the instance is not marked "Missing" on it. The server cannot be reached: "Open the project" withdrawn with the reason, the text kept; "Remove from the list" stays offered. An instance is missing: marked "Missing", with "Remove from the list". *(stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1; removal while the server cannot be reached: `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2)* | Each instance by name, its projects by name under it, the project open now marked in words, and "Add an instance…". While the server cannot list an instance's projects, the project open now is named under it, marked in words, above the empty field. Every instance offers "Remove from the list" (UX-I15; stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2; RN-31). |
| UX-S10 | **The first-use screen** | This screen is the empty state of the whole product: "Add a KensaiApp instance", a line on what an instance is, "Choose an instance folder…", and the pointer to `https://github.com/eyalgo/kensaiapp` for an owner without KensaiApp. | Checking a chosen folder: says ka-desk is looking for that instance's KensaiApp. | The folder is not an instance, as the journey server says: says why, in the server's words, and offers to choose again. While the server cannot say so, the folder is added and the refusal of its first reading shows on the project list instead (UX-F6 step 8; RN-30). The saved list could not be read: the unreadable-setting notice (UX-S13) leads the screen. | n/a — once an instance is added, this screen gives way to the project list. |
| UX-S11 | **The core-choosing screen** | n/a — it appears only for an instance with no core found. | Checking a chosen folder: says so. | The folder chosen cannot serve as KensaiApp's core, or the one kept is gone: says so and asks again. | Says ka-desk cannot find KensaiApp for "<instance>": the instance holds no core and names none ka-desk can find. Offers "Choose KensaiApp's folder…" and points to `https://github.com/eyalgo/kensaiapp`. Once a folder serves, the instance opens. |
| UX-S12 | **The missing-tools screen** | n/a — it appears only when a tool is missing. | Checking again: says so. | n/a — the screen is itself the error state; it offers no move and no answer, and installs nothing. | Says KensaiApp needs tools this Mac does not have, names each missing tool by its name on ka-desk's list, and points each one to `https://github.com/eyalgo/kensaiapp`. Offers "Check again". |
| UX-S13 | **The unreadable-setting notice** (leads the first-use screen) | n/a | n/a | n/a — it reports an error itself. | Says ka-desk could not read its saved list of instances, so it started fresh. Shows where the old file now is, with a control that copies the path. It stays until the owner closes it or adds an instance. |
| UX-S14 | **The scene** (behind the project view) | No journey, or no reading: water and horizon only, with no path drawn. | Same as empty. | Old reading: the scene stays as last drawn; the parts carry the "old" word. Motion follows UX-I7, including quieter continuing background motion when an item waits, subject to pause and reduced motion (UX-I16, UX-A7). | The steps of the change in flight as stones on a path, each carrying its step's name: done stones blue, the running stone with its ball, which stays when motion stops, and the rest not reached (UX-A3). The open station as a gate, the stations ahead as posts, the seeds not yet picked as rings with their count in words, and the finish line on the horizon. Its motion follows UX-I7, UX-I16 and UX-A7. Every step's state is also said to screen readers by the second part (UX-A12). *(owner's answers: `products/ka-desk/docs/trail/uxd/cycle-8.md` §§ 3.3 and 3.7)* |
| UX-S15 | **The instance screen** (the body, for one instance) | The instance has no projects: says so, in place of the stones and the panel's lines. | The first reading of the instance: the panel says its projects are being read, and the scene shows water and horizon only. A later reading keeps what is on screen until it lands. | The server cannot list the instance's projects yet: says they cannot be listed yet and that a project is opened from the project list, with "Open the project list"; no stones are drawn, and the path still works. A project's seed cannot be read: its stone and line say so, never "No seed is picked". Whether its walk runs cannot be read: its line says so, never "No walk is running". The server cannot be reached: the last reading, marked old (UX-I9); with none, says the projects cannot be shown because the server cannot be reached. | Each project as a stone on the same water, with its name, its seed or "No seed is picked", or "No journey yet", and the ball while any walk of the project runs. The panel beside it: the line saying that what waits on the owner shows on each project's own view, then one line per project in the server's order, with its name as a control, the same seed words, and "Walk running" or "No walk is running". A stone or a name opens the project's view. Nothing of what waits, no word "Resting", and no on-call (UX-F10; owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.1; RN-37). |

## 7. Interaction Patterns

- **UX-I1** — **How a move reads.** A move owned by a role reads "Ask the <role> to <move>", such as "Ask the PM to pick". Starting and stopping one of the owner's own launchers are the owner's own moves, not a role's, and they read in the owner's voice. That covers all five launchers the journey server starts: the walk, the change, build-idea, product-docs and prd-and-finish-line. The walk's controls read "Start the walk" and "Stop the walk". The approved look shows "Stop the walk" on its running and waiting screens, and it shows no start. The other four starts read "Start the change", "Start the owed moves" (build-idea), "Start writing the product documents" (product-docs), and "Start writing the PRD and the finish line" (prd-and-finish-line), and the change launcher's stop reads "Stop the change" (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.8; RN-25). A start is offered in the next move panel, which shows only when no walk runs (UX-S4). The one stop ka-desk offers is the change's own walk's, the run that carries the change in flight. It stands beside the change's name while that walk runs, worded with its launcher's own name: "Stop the walk", or "Stop the change" when the change launcher carries the change (RN-35). It asks first (UX-I4). Any other running walk, or any other running launcher, gets no stop and no line; the owner stops it from a terminal, and the header's "Walk running" is all the screen says of a walk (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.5; RN-35). For a start or stop pressed in ka-desk in this session, the mark names the owner, such as "You started the walk · just now" or "You stopped the walk · just now". The mark acknowledges the request only; the running or stopped state waits for the server's reading (UX-I2). A start of a walk that does not carry the change in flight ends its mark once the server reads it running. A launcher started or stopped elsewhere, or observed after a restart, shows its state with no initiator named, for the change's own walk; any other walk shows only in the header's words. While the change's own walk runs, the running step's role stands beside the change's name only when the server gives it. Until then no role stands there, and none is inferred from the step's name (UX-F2). Only the moves the journey server says the journey can take now are offered. *(owner's answers carried by PRD version 7: `products/ka-desk/docs/trail/prd/cycle-7.md` §§ 2.1 and 2.3; RN-19; the change's own walk only, PRD version 11, `products/ka-desk/docs/trail/prd/cycle-11.md` § 2.1)* *(→ PRD § Core Features, *Every journey move from the screen*, *Which role ran it*, *What is running shows on the path, not in a part of its own*; § Out of Scope, *No showing or stopping of other running walks*; § Dependencies / Integrations)*
- **UX-I2** — **A move's life on the screen.** Pressed: the control is replaced at once by a mark naming the role, or the owner for a launcher press in this ka-desk session, and "just now". The mark acknowledges a request, never a completed start or stop. For a role-owned move, the server's report says the role is at work, with how long ago the move was asked for. Done on disk: the item changes with a movement and "<Done> by the <role>", and the mark goes. For a launcher, running or stopped is shown only when the server reads that state. Its running steps name their roles only as UX-I1 allows. Refused: the mark is replaced by the server's reason, and the journey is shown unchanged. Run ended without the move on disk: the mark says the run ended and the journey does not show the move made. The move is offered again once the server says no run for it is going. *(owner's answer carried by PRD version 7: `products/ka-desk/docs/trail/prd/cycle-7.md` § 2.1; RN-19)* *(→ PRD § UX Notes, *A move was asked for*, *A move was refused*; § Success Metrics, *Never ahead of the disk*, *Moves go through their owner*)*
- **UX-I3** — **One press, one run.** From the press until the server first reports the run, and while the server says the run is going, the move is not offered again. This holds across a restart: ka-desk keeps no record of its own, and a move the server says is still going shows as started, with how long ago its run started. A launcher seen after a restart names no initiator, because ka-desk keeps no record of the press between runs (PRD § Core Features, *Which role ran it*; § Data & Privacy; RN-19). *(→ PRD § UX Notes, *A move was asked for*)*
- **UX-I4** — **Which moves ask first.** A move that ends work already running asks for confirmation in place first, naming what stops. That is stopping the change's own walk, the one stop ka-desk offers (UX-I1), and dropping a change. Every other move acts on one press. No move offers undo, because ka-desk never writes the journey and cannot take a move back.
  - **Stopping the change's own walk.** The control, beside the change's name, turns into "Stop the <launcher> now" and "Keep it running", such as "Stop the walk now".
  - **Dropping a change.** The journey server needs a reason for a drop, so the confirmation holds a labelled field, "Why drop this change?", with "Drop the change" and "Keep the change". "Drop the change" is offered only once the field holds text. The text is kept as an answer's text is kept (UX-I6).
  - **Focus and Escape.** When a confirmation opens, focus is on the choice that keeps the work, such as "Keep it running". Escape chooses it.
  - **When the move goes away.** A confirmation closes when a new reading shows its move is no longer offered, and one line in its place says why, such as "The walk has already stopped". It is withdrawn with every other move when the journey server cannot be reached (UX-I9). Where focus goes when it closes or is withdrawn, and what happens to a reason already typed, is UX-I22.

  *(the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.3; RN-20)* *(→ PRD § UX Notes, *What must feel effortless*; § Out of Scope, *It never writes inside a journey folder itself*)*
- **UX-I5** — **Paths, not documents.** Wherever a file is concerned, such as a halt report, a change request, a run's record or a trail entry, the screen shows the file's path in a monospaced line and a control named "Copy path". After a copy, the control reads "Copied" until focus or the pointer leaves it. ka-desk never opens or shows a file's contents. *(→ PRD § Core Features, *Paths, not documents*)*
- **UX-I6** — **Nothing typed is lost.** An answer field's text, and a drop's reason (UX-I4), is kept for the session through a project switch, a closed field, a refusal, an answer given elsewhere and a lost server. ka-desk keeps nothing between runs but its one setting, so quitting with unsent text asks first: "Quit and lose the answer you have not sent?", or for a reason, "Quit and lose the reason you have not sent?" Removing an instance loses the unsent text typed in its projects, and its confirmation says so first (UX-I15; stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2; RN-31). *(→ PRD § Core Features, *Answering in the app*; § Data & Privacy)*
- **UX-I7** — **Motion points at what waits.** With motion enabled, while anything waits, the leading waiting item moves more than anything else on the screen, whatever its kind. Where it is a step of the change in flight, its stone in the scene also pulses and sends out ripples. Other animations become quieter than when nothing waits, but continue rather than stop; nothing else moves as much as the leading item. This is the PRD version 8 requirement (RN-29). Pause or reduced motion takes precedence and stops motion (UX-I16, UX-A7); the words remain (UX-I8). A line naming a waiting kind the server cannot show is not a waiting item; it takes neither waiting's colour nor its motion (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10; RN-28). *(→ PRD § UX Notes, *Motion is part of the product*)*
- **UX-I8** — **Every change is a movement and a word.** A change of state is shown as a movement, never a silent redraw. It is also marked in words beside the item, such as "Done 2 min ago" or "New · just now". For a step on the path, the word stands beside the change in flight, not on the stone, and names the step (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.7; RN-36). The word stays after the movement ends, until that item changes again or the owner switches project. With motion paused or reduced, the word is there and the movement is not. A clock that counts ("4 min ago") is not a change of state: it updates without moving. When the server begins giving a waiting kind, its missing-kind line leaves and its items join Part 1 and the header count. Each is a state change with a movement and a word; new waiting items are announced (UX-A9). Paused or reduced motion keeps the words alone (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10; RN-28). *(→ PRD § UX Notes, *Motion is part of the product*; § Problem Statement)*
- **UX-I9** — **An old reading.** When the journey server cannot be reached, the screen keeps the last reading, marks every part "old" with the time it was read, withdraws every move and "Send", and keeps trying. When the server answers again, all of it returns with no reload. *(→ PRD § UX Notes, *The journey server cannot be reached*)*
- **UX-I10** — **What the journey server does not give yet.** A part, a list or a move that needs something the journey server does not give yet keeps its place. It says, in words, that it cannot be shown yet. It never reads as empty, and the rest of the screen works without it. The resting exception never hides a waiting part whose information is incomplete (UX-S3, UX-I17; stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10). *(→ PRD § Gates & External Dependencies, its contingency)*
- **UX-I11** — **Live, within 2 seconds.** A change to the journey on disk shows on the screen within 2 seconds, with no reload, at every project size the owner runs. A new reading never moves keyboard focus, never clears an answer field, and never scrolls the screen. One exception: when a reading removes the control that has focus, focus goes to what takes its place, and nowhere else (UX-I22) (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.9; RN-24). *(→ PRD § Success Metrics, *Live*; § Core Features, *Live*)*
- **UX-I12** — **Several things wait.** The waiting items stand in one stable order: stopped questions, then gone walks, then choices only the owner makes, then definition documents, and the oldest first within a kind. The first is open in full. Each other item is one row with its kind, its name and how long it has waited, and opens in place on activation. *(→ PRD § Core Features, *What waits on the owner*; § Success Metrics, *What waits is first*)*
- **UX-I13** — **Acting on a waiting item.** A stopped question is answered in its answer field. A choice only the owner makes is made through the move that makes it, where the journey server offers one. A definition document shows its name, how many items wait and its open-questions file's path, and is answered in that file, outside ka-desk. *(→ PRD § Core Features, *What waits on the owner*, *Answering in the app*)*
- **UX-I14** — **The keyboard.** When a project view opens, focus is on the leading waiting item. With partial waiting information and no given item waiting, it starts on "Nothing waits on you that ka-desk can show" (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10; RN-28). With complete waiting information and a walk running, it starts on "Nothing waits on you". On a resting project it starts on the next move, and the absent waiting part has no keyboard stop (owner's answer: the same file § 2.1; RN-27). With no waiting information, focus starts on the line saying what waits cannot be shown (UX-I10). Tab follows the visible order: what waits when shown; the next move when shown; the station, its change and the change's own walk's stop; the seed; then the finish line. The seeds not yet picked, the trail and the header follow (owner's answers: `products/ka-desk/docs/trail/uxd/cycle-8.md` §§ 3.3 and 3.4). On the instance screen, focus starts on the first project's name in the panel, or, with no projects listed, on the line that says why or on "Open the project list". Tab follows the panel's lines in order, then the header. The stones are not keyboard stops, because each project's name in the panel does what its stone does (UX-F10; RN-37). Live changes follow UX-I11, so focus moves only if what held it disappears. Enter or Space acts. Escape closes an open layer or answer field and returns focus to the control that opened it. In an open confirmation, Escape chooses the choice that keeps the work (UX-I4), or the instance (UX-I15; stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2). No single-key shortcut is used. *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
- **UX-I15** — **Removing an instance.** Every instance on the project list offers "Remove from the list": one marked "Missing", one whose journey server cannot say whether a folder is an instance, and a working one. A wrong folder chosen at first use can be taken off this way. Removal stays offered while the journey server cannot be reached, because it changes only ka-desk's own setting (UX-I9).
  - **The confirmation.** It asks in place. It says the folder is not touched, and that a KensaiApp folder chosen for the instance is forgotten with it. It says that a walk or run going in that instance keeps going, and that ka-desk stops showing it. When an answer or a drop's reason typed in one of that instance's projects is not yet sent, it says that text is lost, as quitting does (UX-I6).
  - **Focus and Escape.** When the confirmation opens, focus is on the choice that keeps the instance, and Escape chooses it, as for a move that ends work (UX-I4). A stray key never takes a working instance off the list.
  - **After removal.** Removing the instance of the project open now, or of the instance screen shown now, closes that screen, and the body follows § 4's order. A named project's reading still in flight for a removed instance never opens over the screen, as for a replaced name (UX-F5). Focus goes to the next instance on the list, else the one before, else "Add an instance…". When the body changes by § 4's order, focus goes to that screen's first control. The removal is announced (UX-A9).

  *(stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1, RN-30, for the wrong folder at first use; `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2, RN-31, for removal on every instance)* *(→ PRD § Core Features, *Project switcher*; § Gates & External Dependencies)*
- **UX-I16** — **Pausing motion.** The header's "Pause motion" control is a toggle, reachable on every screen. While on, it reads as pressed, the word "Motion paused" stands beside it, nothing moves on its own, and the scene stops turning toward the pointer. macOS's reduced-motion setting does the same, and its word reads "Motion reduced by macOS". While that setting is on, turning the control off does not start motion, and "Motion reduced by macOS" stays beside the control. ka-desk follows the setting while it runs, so a change to it in macOS takes effect with no restart. Each launch starts with the control off, and the pause is not kept between launches (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.6; RN-23). *(→ PRD § Core Features, *Motion that can be stopped*; § Success Metrics, *Motion can be stopped*)*
- **UX-I17** — **The header's words when none of the three is true.** The three are "<n> waiting on you", "Walk running" and "Resting". When something waits and a walk runs, the header says the first two, "<n> waiting on you" first, in every case below that counts what waits (UX-S2; owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.6). On the instance screen the header carries the path and no state words (UX-S2). For a project with no journey, the header reads "No journey yet". For a project whose journey has never been read, it reads "Not read yet". Neither reads "Resting", because neither project is resting (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.4; RN-21). While the journey server does not give what waits on the owner, the header never reads "Resting", because ka-desk cannot know that nothing waits. It reads "Walk running" when a walk runs, and otherwise "State cannot be shown yet", the words Part 1 says in the same case (UX-S3, UX-I10). If the server then stops, the header keeps that word marked old, as for every word (UX-S2), and never falls back to "Not read yet" (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.7; RN-26). When the server gives some kinds of waiting item and not others, "<n> waiting on you" counts the items of the kinds it gives. With none of those waiting, the header reads "Walk running" or "State cannot be shown yet", never "Resting". A missing-kind line is not counted. When a kind becomes available, its waiting items join the count (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10; RN-28). *(→ PRD § UX Notes, *The header*, *A project with no journey*; § Gates & External Dependencies, its contingency)*
- **UX-I18** — **The window.** ka-desk opens, each time, in an ordinary window that fills the visible area of the screen it opens on: the part the menu bar and the Dock leave. It is not macOS's full-screen mode, which gives an app a space of its own, because ka-desk sits beside other windows (UX-U1). The owner may resize it at once, and the size is not kept, because ka-desk keeps no window size between runs. The PRD's bars "with no scrolling" are read on that window, on the owner's own Mac. A bar that fails there fails; the window is not resized to pass it. The window's title names the project and its state, such as "tracker18 — 1 waiting on you", or "tracker18 — 1 waiting on you · Walk running" when both hold. On the instance screen it names the instance. Its state takes the header's words in every case UX-I17 names, so it never reads "Resting" where the header does not (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.7; RN-26). In a smaller window the waiting part stays first and on screen; the other parts may scroll (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.5; RN-22). On a resting project the next move takes that first, visible place instead (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1; RN-27). The title follows the partial count in UX-I17 too (stand-in's answer, not the owner's: the same file § 2.10). *(→ PRD § Scope (In); § Data & Privacy; § Success Metrics, *What waits is first*)*
- **UX-I19** — **The opening effect never holds the owner back.** The panels' entrance when a screen opens can be cut short by the owner's first input, and every control works while it runs. Focus is placed before it starts. *(→ PRD § UX Notes, *What must feel effortless*)*
- **UX-I20** — **The address of KensaiApp.** Wherever the screen points to KensaiApp's repository, it shows the address in full, `https://github.com/eyalgo/kensaiapp`, as a link that opens the owner's own browser, with a control that copies it. *(→ PRD § Core Features, *Saying what is missing*)*
- **UX-I21** — **No network.** With no network, every screen works as it does with one, in the fallback typefaces. ka-desk shows no notice, because nothing but the typefaces comes from the network. *(→ PRD § UX Notes, *No network*; § Data & Privacy)*
- **UX-I22** — **A confirmation whose move goes away.** When a confirmation closes because a new reading shows its move is no longer offered (UX-I4), the line that says why takes its place, and focus moves to that line if it was inside the confirmation. Focus cannot go back to the control that opened the confirmation, because that control left with its move. A drop's reason already typed stays in that line with a control that copies it, as an answer given elsewhere does (UX-S3a), until the owner closes the line or switches project. The same holds when a confirmation is withdrawn because the journey server cannot be reached (UX-I9): the line saying moves return when KensaiApp answers takes its place, and focus moves to it if it was inside. A drop's reason typed then is kept (UX-I6), and is back in the field the next time that drop is opened. A stop's confirmation holds no typed text, so its line says why and nothing is kept (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.9; RN-24). *(→ PRD § UX Notes, *Readable for everyone who uses it*; § Core Features, *Answering in the app*)*
- **UX-I23** — **The path at the top.** The header's path reads "KensaiApp", then the instance, then the project, on every project view. On the instance screen it ends at the instance. Each name is a control. Choosing the instance opens its instance screen. Choosing KensaiApp opens the project list, because this version has no main screen above the instances; once there is one, it takes the list's place there. Choosing the project, on a project view, opens the project list too, with focus on the project open now (UX-F5). The last name in the path is where the owner is, and says so to screen readers. On the instance screen, choosing the instance does nothing new, because the owner is already there. With the journey server unreachable, every name in the path still works, because none of them is a journey move (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.2; RN-34). *(→ PRD § Core Features, *The path at the top*; § UX Notes, *The header always says where the owner is*; § Success Metrics, *Every project of an instance is one press away*)*

## 8. Accessibility Requirements

- **UX-A1** — Every screen meets WCAG 2.2 at Level AA, tested with every effect running. This is the instance's fence (`system/experience/visual_restrictions.md`, `wcag-2-2-aa`), and the entries below name where ka-desk most often meets it. *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
- **UX-A2** — Text holds a contrast of at least 4.5 to 1, and large text at least 3 to 1 (WCAG 2.2, 1.4.3). Controls, focus indicators and the shapes that carry a step's state hold 3 to 1 (1.4.11). Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it, at any moment (fence, `contrast-over-effects`). *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
- **UX-A3** — A colour never carries a meaning alone; its word is beside it (1.4.1). This covers the red of what waits, "old", "missing" and "open". No state is shown by motion, glow or light alone, and its word stays after the effect ends (fence, `effect-not-sole-carrier`). *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
  - **The stones on the path are the one exception.** A stone carries its step's name and draws no word for its state. It tells done from running by its colour and by the ball on the running stone, and the ball stays when motion is stopped, so the running step is a static mark, not an effect alone. A done stone and a stone not reached yet differ in colour and stand on either side of the running or waiting stone in the chain's order. Every stone holds 3 to 1 against the water behind it (1.4.11, UX-A2). A waiting stone's meaning is said in words by the waiting item, which names its step (UX-S3). Each step's state is said to screen readers in words by the second part (UX-A12). A step that changes gets its word beside the change in flight (UX-I8). *(owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.7; RN-36)* *(→ PRD § UX Notes, *Readable for everyone who uses it*, *Motion is part of the product, not decoration*)*
  - **The instance screen's stones are not an exception.** What a project's stone shows, its seed and whether its walk runs, also stands in words in the panel beside it (UX-S15).
- **UX-A4** — Every move, every answer and every control can be used with the keyboard alone (2.1.1), with no keyboard trap (2.1.2). This includes the project list, the full lists and their find fields, the "Project name" field and "Open the project", "Copy path", adding and removing an instance, the pause control, every name in the path at the top, and every project on the instance screen, opened from its name in the panel. *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
- **UX-A5** — Keyboard focus is always visible (2.4.7). No panel, layer or scene object covers the focused control (2.4.11; stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-7.md` § 2.1; RN-32). The focus order follows UX-I14 (2.4.3). *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
- **UX-A6** — Every target is at least the WCAG 2.2 AA minimum of 24 by 24 CSS pixels, or spaced as 2.5.8 allows. No action needs a drag (2.5.7). *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
- **UX-A7** — The pause control stops all motion that starts on its own (2.2.2; fence, `motion-can-pause`). With it on, or with macOS's reduced-motion setting on, nothing moves on its own. A change of state then uses at most a fade, with its word beside it, and every control still works (fence, `reduced-motion-honoured`). A change to macOS's setting takes effect while ka-desk runs, and turning the pause control off never starts motion while that setting is on (UX-I16). *(→ PRD § Core Features, *Motion that can be stopped*; § Success Metrics, *Motion can be stopped*)*
- **UX-A8** — Nothing flashes more than three times in any second (2.3.1; fence, `flashing-under-threshold`). This includes the ripples and the pulse of the stone that waits. *(→ PRD § UX Notes, *Motion is part of the product*)*
- **UX-A9** — Status changes are announced to assistive technology without moving focus (4.1.3). Announced: a new waiting item, a move's outcome (started, done, refused, run ended), an answer's outcome, losing and regaining the journey server, and a copied path. Also announced: a confirmation closing because its move went away or because the server was lost (UX-I22), and the server's refusal of a named project (UX-F5; RN-30). An instance's removal is announced, because nothing left on screen says it (UX-I15; stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2; RN-31). A new waiting item from a kind the server starts giving while ka-desk runs is announced too (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10; RN-28). A closed confirmation is announced only when focus was not inside it, because moving focus to the line that takes its place already reads that line out (the stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.9; RN-24). Not announced: a running step's progress, which would speak every few minutes, and the counting clocks. *(→ PRD § Goals, "What waits on the owner is never missed")*
- **UX-A10** — Every control has a name in text that holds its visible label, and states its role and its state, such as the pause control's pressed state (2.5.3, 4.1.2). The answer field, a drop's reason field and the "Project name" field have visible labels (3.3.2). An error names, in text, what it concerns and how to fix it where that is known (3.3.1, 3.3.3). The window's title names the project and its state (2.4.2). Every heading says what its part holds (2.4.6). *(→ PRD § UX Notes, *Readable for everyone who uses it*)*
- **UX-A11** — Text can be enlarged to 200% with nothing lost (1.4.4). In a narrow window, or at high zoom, the parts stack into one column in the order of prominence, with no scrolling in two directions (1.4.10). The scene may shrink or move behind, because nothing lives only there (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-7.md` § 2.1; RN-32). On a resting project the next move is first and the waiting part is absent in this layout too (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1; RN-27). On the instance screen the panel stays readable whole, and its scene may be covered or shrink, because every project opens from its name. *(→ PRD § UX Notes, *Readable for everyone who uses it*; § Success Metrics, *What waits is first*)*
- **UX-A12** — The scene is hidden from assistive technology, and it is not focusable. Everything it shows is also said in the parts. For the steps on the path, the second part gives screen readers, beside the change's name, every step's name and its state in words, in the chain's order, and draws nothing for them (owner's answer: `products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.3; RN-36). The instance screen's scene is hidden the same way, and its panel says everything the stones show (UX-S15). *(→ PRD § UX Notes, *Readable for everyone who uses it*; § Core Features, *What is running shows on the path, not in a part of its own*, *The instance screen*)*
- **UX-A13** — No effect covers, blurs or moves a control or a line of text out of reach once a transition ends, including the scene's turn toward the pointer (fence, `effects-never-hide`). No control waits for an effect to finish (fence, `effects-never-block`). *(→ PRD § UX Notes, *Motion is part of the product*)*

## 9. Design-System Direction

- **Direction:** a custom aesthetic family, built from its own primitives: the approved look's flat
  printed-poster landscape. A shape has one colour, a dark outline and a hard shadow, with no soft
  glow, no blur and no colour fade, except for the reference water strokes' soft edges. The reference
  is the expected baseline where written material conflicts. Each colour has one job, and depth
  carries order. No established design system or third-party component kit is taken. The reference
  and improvements preserving it are the bar the owner judges the app against, and no such system
  draws it (PRD § UX Notes, *The look is the approved look*; § Success Metrics, *Shows the design*). The approved look's own tokens
  (`material/tokens.css`, `material/tokens.json`) are the evidence the design language starts from.
- **Constraints the design language must satisfy:**
  - It preserves the reference as the expected baseline, including soft water edges where written
    material conflicts. Improvements that preserve that baseline are welcome, including quieter
    continuing background motion when attention is needed (PRD § UX Notes, *The look is the
    approved look*, *Motion is part of the product*; RN-29).
  - One theme only, the approved look's. ka-desk has no dark theme in this version, and does not
    follow macOS's dark appearance.
  - The colour that marks what waits on the owner marks nothing else, and it is the only colour with
    the most prominent motion when motion is enabled. Other animations quiet down while continuing
    (UX-I7); pause and reduced motion take precedence (UX-I16, UX-A7). A line naming a waiting kind
    the server cannot show uses neither that colour nor that motion (stand-in's answer, not the owner's:
    `products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10; RN-28).
  - Every colour that carries a meaning has a word beside it, and every pairing of text and ground
    clears UX-A2, including text over the scene at its lightest and darkest. The one exception is a
    step's stone on the path, which carries its step's name and tells its state by colour, by the
    running stone's ball and by its place in the chain (UX-A3; RN-36).
  - The instance screen belongs to the same place as the project view. It follows the approved
    look's rules, and its projects are stones on the same water. The instance-screen proposal's
    picture (`docs/proposals/2026-12-30_ka-desk-instance-screen/material/instance-screen.html`) shows
    the kind of screen meant; it is proposed, not approved, and its parts for an on-call are not in
    this version (PRD § UX Notes, *The instance screen belongs to the same place as the project
    view*; RN-37).
  - Every motion in the scene and the panels can be stopped by one switch (UX-A7). Every motion
    names, in DESIGN, what it does and what the owner still sees while it runs.
  - The two typefaces come from a web font service, with fallback faces on the Mac. The fallback
    faces keep every screen usable and every line of text within its place (UX-I21).
  - Targets meet UX-A6. The approved look asks for slightly rounded corners on panels and buttons
    (the brief § *The app is built to move and to have depth*, the owner's words).
  - The words the screen shows are the plain words of the PRD; the design language sets no wording.
- **Design language:** `products/ka-desk/docs/DESIGN.md` (authored by `product-design` off this
  direction; may trail the SDD).

## 10. Out of Scope

**The terminus.** This UXD is scoped against the project's finish line,
`system/projects/ka-desk/finish_line.md`: ka-desk is done when every bar in the PRD's § Success
Metrics passes, with the PRD read as it stands. The finish line places nothing the PRD holds outside
done, so no flow or screen here is recorded rather than designed on its account. A part of the bigger
app that the PRD does not hold yet is outside done, and this UXD designs none of it.

This UXD does not design:

- **Anything the PRD's § Out of Scope excludes.** That is a visual editor for the steps, reading a
  document inside ka-desk, and accounts or a database. It is creating instances or projects, a main
  screen over all the owner's instances, and a door for bringing in an existing app. It is an
  on-call in ka-desk, and any screen that shows who is on call. It is a line or a stop for a running
  walk that does not carry the change in flight. It is more than one user, and use away from the
  owner's Mac. It is updating itself, installing KensaiApp or its tools, and Windows and Linux.
- **What waits on the owner, on the instance screen.** It stays on each project's own view until the
  journey server can report it for a whole instance (PRD § Core Features, *The instance screen*).
- **Notifications outside the window**, including a badge on the Dock icon. KensaiApp already tells
  the owner when a launched run stops (PRD § Out of Scope).
- **Answering a definition document's open questions inside ka-desk.** ka-desk shows the document,
  its count and its path (UX-I13).
- **A page that explains the journey model.** The PRD allows such a page to give the journey's
  Japanese names, but no feature asks for one (PRD § Core Features, *Plain words*).
- **A dark theme, and themes of any kind.** The approved look has one theme.
- **Remembering the window's size, its place, or whether motion was paused.** ka-desk keeps one
  setting and nothing else (PRD § Data & Privacy).
- **A way to clear a started move's mark by hand.** A move whose run ended is offered again once the
  server says no run for it is going (UX-I2).
- **The steps outside ka-desk's window:** downloading the installer, and passing macOS's warning on
  first open. Their words are the product's setup instructions, not this screen's.
- **Any wording standard.** The words this document shows are the words each state needs. The
  standard they are written to is `CONTENT.md`'s, which the Content Manager writes.

---

## 11. Traceability

| UXD entry | PRD source |
|---|---|
| UX-U1 | § Target Users; § Problem Statement; § Scope (In) |
| UX-U2 | § Target Users; § Key Use Cases, 5 and 7; § Goals |
| UX-U3 | § Key Use Cases, 6; § UX Notes, *The path end to end* |
| UX-U4 | § UX Notes, *Readable for everyone who uses it*; § Core Features, *Motion that can be stopped* |
| UX-F1 | § Key Use Cases, 1; § Core Features, *What waits on the owner*, *Answering in the app*, *The project view*, *Motion that can be stopped*; § UX Notes, *Motion is part of the product*; § Gates & External Dependencies |
| UX-F2 | § Key Use Cases, 2; § Core Features, *The project view*, *What is running shows on the path, not in a part of its own*, *Which role ran it*; § UX Notes, *The header always says where the owner is*, *A walk runs and nothing waits*, *Readable for everyone who uses it*; § Out of Scope, *No showing or stopping of other running walks*; § Gates & External Dependencies |
| UX-F3 | § Key Use Cases, 2 and 3; § Core Features, *The project view* |
| UX-F4 | § Key Use Cases, 4; § Core Features, *The project view*, *Every journey move from the screen*; § UX Notes, *A move was asked for*, *A move was refused*, *Resting, no seed picked* |
| UX-F5 | § Key Use Cases, 5; § Core Features, *Project switcher*, *The path at the top*; § Gates & External Dependencies |
| UX-F6 | § Key Use Cases, 6; § Core Features, *Finding KensaiApp*, *Saying what is missing*, *Project switcher*; § UX Notes, *First use*, *An instance's KensaiApp cannot be found*, *The path end to end*; § Gates & External Dependencies |
| UX-F7 | § Success Metrics, *Readable at both sizes*; § Core Features, *The project view* |
| UX-F8 | § UX Notes, *A walk reads as running but its run is dead*; § Core Features, *What waits on the owner* |
| UX-F9 | § UX Notes, *The journey server cannot be reached* |
| UX-F10 | § Key Use Cases, 7; § Core Features, *The instance screen*, *The path at the top*; § UX Notes, *On the instance screen*; § Success Metrics, *Every project of an instance is one press away*; § Gates & External Dependencies |
| UX-S1 | § Core Features, *The project view*; § UX Notes, *A project with no journey*, *The journey server cannot be reached*, *Resting, no seed picked* |
| UX-S2 | § UX Notes, *The header*, *The header always says where the owner is*; § Core Features, *The path at the top* |
| UX-S3, UX-S3a | § Core Features, *What waits on the owner*, *Answering in the app*, *The project view*, *Motion that can be stopped*; § UX Notes, *Something waits*, *Resting, no seed picked*, *Motion is part of the product*; § Gates & External Dependencies |
| UX-S4 | § Core Features, *The project view*, *Every journey move from the screen*; § UX Notes, *Resting, no seed picked*; § Gates & External Dependencies |
| UX-S5 | § Key Use Cases, 2 and 3; § Core Features, *The project view*, *What is running shows on the path, not in a part of its own*, *Which role ran it*; § UX Notes, *A walk runs and nothing waits*, *Resting, no seed picked*; § Gates & External Dependencies |
| UX-S6 | § Core Features, *The project view*; § Success Metrics, *Readable at both sizes* |
| UX-S7 | § Core Features, *The project view*; § Success Metrics, *Readable at both sizes* |
| UX-S8 | § Success Metrics, *Readable at both sizes* |
| UX-S9 | § Core Features, *Project switcher*; § UX Notes, *An instance or project is gone*; § Gates & External Dependencies |
| UX-S10 | § UX Notes, *First use*; § Core Features, *Project switcher*; § Gates & External Dependencies |
| UX-S11 | § UX Notes, *An instance's KensaiApp cannot be found*; § Core Features, *Finding KensaiApp* |
| UX-S12 | § UX Notes, *Something KensaiApp needs is missing*; § Core Features, *Saying what is missing*; § Success Metrics, *Says what is missing* |
| UX-S13 | § Data & Privacy; § Core Features, *Paths, not documents* |
| UX-S14 | § UX Notes, *The look is the approved look*, *Motion is part of the product*, *Readable for everyone who uses it*; § Core Features, *Motion that can be stopped*, *What is running shows on the path, not in a part of its own*; § Goals, "It shows what Claude design can do" |
| UX-S15 | § Core Features, *The instance screen*; § UX Notes, *On the instance screen*, *The instance screen belongs to the same place as the project view*; § Success Metrics, *Every project of an instance is one press away*; § Out of Scope, *No on-call in ka-desk, for now*; § Gates & External Dependencies |
| UX-I1 | § Core Features, *Every journey move from the screen*, *Which role ran it*, *What is running shows on the path, not in a part of its own*; § Out of Scope, *No showing or stopping of other running walks*; § Dependencies / Integrations; § Gates & External Dependencies |
| UX-I2 | § UX Notes, *A move was asked for*, *A move was refused*; § Success Metrics, *Never ahead of the disk*, *Moves go through their owner* |
| UX-I3 | § UX Notes, *A move was asked for*; § Core Features, *Which role ran it*; § Data & Privacy; § Gates & External Dependencies |
| UX-I4 | § UX Notes, *What must feel effortless*; § Out of Scope, *It never writes inside a journey folder itself* |
| UX-I5 | § Core Features, *Paths, not documents*; § Out of Scope, *Not a document reader* |
| UX-I6 | § Core Features, *Answering in the app*; § Data & Privacy |
| UX-I7 | § UX Notes, *Motion is part of the product*; § Core Features, *What waits on the owner*, *Motion that can be stopped*; § Success Metrics, *Shows the design*; § Gates & External Dependencies |
| UX-I8 | § UX Notes, *Motion is part of the product*; § Problem Statement; § Gates & External Dependencies |
| UX-I9 | § UX Notes, *The journey server cannot be reached* |
| UX-I10 | § Gates & External Dependencies |
| UX-I11 | § Success Metrics, *Live*; § Core Features, *Live* |
| UX-I12 | § Core Features, *What waits on the owner*; § Success Metrics, *What waits is first* |
| UX-I13 | § Core Features, *What waits on the owner*, *Answering in the app* |
| UX-I14 | § UX Notes, *Readable for everyone who uses it*, *Resting, no seed picked*; § Gates & External Dependencies |
| UX-I15 | § Core Features, *Project switcher*; § Gates & External Dependencies |
| UX-I16 | § Core Features, *Motion that can be stopped*; § Success Metrics, *Motion can be stopped* |
| UX-I17 | § UX Notes, *The header*, *A project with no journey*; § Gates & External Dependencies |
| UX-I18 | § Scope (In); § Data & Privacy; § Success Metrics, *What waits is first*; § UX Notes, *Resting, no seed picked*; § Gates & External Dependencies |
| UX-I19 | § UX Notes, *What must feel effortless* |
| UX-I20 | § Core Features, *Saying what is missing*; § UX Notes, *First use* |
| UX-I21 | § UX Notes, *No network*; § Data & Privacy; § Dependencies / Integrations |
| UX-I22 | § UX Notes, *Readable for everyone who uses it*; § Core Features, *Answering in the app* |
| UX-I23 | § Core Features, *The path at the top*; § UX Notes, *The header always says where the owner is*; § Success Metrics, *Every project of an instance is one press away* |
| UX-A1 to UX-A6, UX-A10 to UX-A12 | § UX Notes, *Readable for everyone who uses it* |
| UX-A7 | § Core Features, *Motion that can be stopped*; § Success Metrics, *Motion can be stopped* |
| UX-A8, UX-A13 | § UX Notes, *Motion is part of the product* |
| UX-A9 | § Goals, "What waits on the owner is never missed"; § Gates & External Dependencies |

**The PRD's enumerable sections, walked unit by unit.**

- **Key Use Cases 1 to 7:** UX-F1 to UX-F6, and UX-F10 for the seventh.
- **Goals:** runs projects from ka-desk, UX-F4 and UX-F5. What waits is never missed, UX-S3 and
  UX-I7. Truth about the disk, live, UX-I11 and UX-I2. Every move by its owner, named, UX-I1. Every
  project size, UX-F7; every instance's projects, UX-F10. Shows what Claude design can do, § 2 and § 9.
- **Success Metrics:** *Used instead of the panel and terminal* is the owner's own record over four
  weeks; the experience serves it through UX-F4 and UX-F5, and no screen measures it; a running walk that does not carry the change in flight is left out
  of ka-desk on purpose (UX-I1). *Live*,
  UX-I11. *Installed and opened as an app*, UX-F6, steps 1 and 2. *Finds KensaiApp by itself*,
  UX-F6, step 5. *Says what is missing*, UX-S12. *What waits is first*, UX-S3 and UX-I14. *Moves go
  through their owner*, UX-I1 and UX-I2. *Never ahead of the disk*, UX-I2. *Readable at both
  sizes*, UX-F7. *Every project of an instance is one press away*, UX-F10, UX-S15 and UX-I23. *Motion can be stopped*, UX-I16 and UX-A7. *Shows the design* is the owner's
  sign-off against the reference baseline and improvements preserving it; § 9 carries that bar to
  the design language, and UX-I7 requires quieter continuing background motion while anything waits.
- **Core Features:** the project view, UX-S1 to UX-S7. What waits, UX-S3 and UX-I12. Answering in the
  app, UX-S3a. Every move, UX-I1. Which role ran it, UX-I2. Live, UX-I11. Project switcher, UX-S9, and while the server cannot list
  projects, the field in UX-F5 that stands in for its list.
  The resting exception is UX-S3, UX-S4 and UX-I14; launcher attribution and the step-role gate
  are UX-I1, UX-I2 and UX-F2. Finding KensaiApp, UX-F6 and UX-S11. Saying what is missing, UX-S12.
  Paths, not documents, UX-I5.
  Plain words, § 10 and RN-16. Motion that can be stopped, UX-I16. What is running shows on the path,
  UX-F2, UX-S5, UX-S14 and UX-A3. The instance screen, UX-F10 and UX-S15. The path at the top, UX-I23.
- **UX Notes:** the approved look, § 1, § 2 and § 9. Motion, UX-I7, UX-I8 and UX-A7. The header,
  UX-S2 and UX-I23. The instance screen in the same place, § 9 and UX-S15. The path end to end, UX-F6. The states the owner lands in: something waits, UX-S3. A walk
  runs, UX-F2 and UX-S5. Resting, UX-S3, UX-S4, UX-S5 and UX-I14. A move asked for or refused, UX-I2.
  Server unreachable, UX-F9. A walk gone, UX-F8. No journey, UX-S1. First use, UX-S10. Something missing, UX-S12. Core
  not found, UX-S11. On the instance screen, UX-F10 and UX-S15. An instance or project gone, UX-S9. No network, UX-I21. What must feel
  effortless, UX-F1 and UX-F4. Readable for everyone, § 8. Language, RN-16.
- **Target Users:** UX-U1 to UX-U4.
- **Out of Scope:** each exclusion is named in § 10; the instance screen's leaving out of what waits
  and of on-calls is UX-S15.
- **Scope (In):** the project view, UX-S1. Every move, UX-I1, with the one left out under § Out of
  Scope. Switching, UX-F5. The instance screen, UX-S15. The path at the top, UX-I23. A window of its own,
  UX-I18. macOS from an installer, UX-F6. Finding KensaiApp and saying what is missing, UX-F6 and
  UX-S12.

---

## UXD Review Notes

- **RN-1:** *(added)* The four dials in § 2 are readings of the approved look, not values this run
  chose — *because* the PRD makes the reference the expected baseline. PRD version 8 welcomes
  improvements preserving it (RN-29); the four readings remain the same. Each names the part of
  the look it is read from.
  *(re: § 2; PRD source: § UX Notes, *The look is the approved look*)*
- **RN-2:** *(added)* The approved look's "Read the halt report", "Open the change request" and
  "Follow the run" become a path with "Copy path" (UX-I5), and "Open the trail" opens a list of
  names inside ka-desk (UX-F7) — *because* the PRD says ka-desk shows a file's path
  and is not a document reader. The owner confirmed this reading of those four controls on the FDR
  (`products/ka-desk/docs/trail/fdr/cycle-1.md` § 2.7). So this departs from the approved look on the
  owner's word, and the PRD's rule is unchanged. *(re: UX-I5, UX-F7, UX-S7; PRD source: § Core
  Features, *Paths, not documents*)*
- **RN-3:** *(added)* Every change of state carries its word whether motion runs or not (UX-I8,
  UX-A3) — *because* the instance's fence requires the word to stay once an effect ends
  (`system/experience/visual_restrictions.md` and `system/experience/voice_restrictions.md`,
  `effect-not-sole-carrier`). The PRD asks for the word only while motion is stopped, and the fence
  tightens that. The word stays until the item changes again, with no timer, because the owner may
  not be looking when it lands. *(re: UX-I8; PRD source: § UX Notes, *Motion is part of the
  product*; § Problem Statement)*
- **RN-4:** *(added)* The missing-tools screen replaces the whole body, ahead of every other screen
  (§ 4) — *because* the tools are the Mac's, not one instance's, and no move or answer can be made
  while one is missing. It also keeps "what waits is first" true, since no project is open on that
  screen. It checks again on "Check again" and when the window comes to the front, which is the
  recovery the PRD leaves unstated. *(re: § 4, UX-S12, UX-F6; PRD source: § UX Notes, *Something
  KensaiApp needs is missing*)*
- **RN-5:** *(added)* A chosen folder that is not an instance is not added to the list (UX-F6) —
  *because* the PRD keeps an already listed instance marked "Missing" when its folder stops being an
  instance, but says nothing about a folder that never was one. Adding it only to mark it missing
  would put a dead entry on the list at once. This holds once the journey server can say whether a
  folder is an instance. Until then the folder is added, and RN-30 says what takes its place
  (stand-in's answer, not the owner's: `products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1). *(re:
  UX-F6, UX-S10; PRD source: § Core Features, *Project switcher*)*
- **RN-6:** *(added)* A started move whose run ends without the move on disk says so in words before
  the move is offered again (UX-I2) — *because* the mark leaving with no word would be a silent
  change, which the PRD rules out. The words state only what the server and the disk say, so the
  screen is never ahead of the disk. *(re: UX-I2; PRD source: § UX Notes, *A move was asked for*,
  *Motion is part of the product*)*
- **RN-7:** *(added)* Quitting with an unsent answer asks first (UX-I6) — *because* the PRD promises
  that nothing typed is lost, and also keeps nothing between runs but one setting. A question before
  quitting is the only way both hold. *(re: UX-I6; PRD source: § Core Features, *Answering in the
  app*; § Data & Privacy)*
- **RN-8:** *(added)* The order of several waiting items in UX-I12 is the owner's ruling on the FDR:
  stopped questions, gone walks, choices, then documents, oldest first within a kind
  (`products/ka-desk/docs/trail/fdr/cycle-1.md` § 2.2; `products/ka-desk/docs/trail/fdr/cycle-2.md` § 2.1). The first item
  open in full and the rest as rows are this document's — *because* the PRD puts what waits first
  "with no scrolling and no click", which needs one item to lead. *(re: UX-I12, UX-S3; PRD source:
  § Success Metrics, *What waits is first*)*
- **RN-9:** *(added)* A waiting choice is made through its move, and a waiting definition document is
  answered in its file (UX-I13) — *because* the PRD names both as waiting but gives an answer field
  only to a stopped question. The owner confirmed this on the FDR, "Focus on the journey; additions
  come later" (`products/ka-desk/docs/trail/fdr/cycle-1.md` § 2.5). *(re: UX-I13; PRD source:
  § Core Features, *What waits on the owner*)*
- **RN-10:** *(added)* Short form for the two long lists means "as many rows as fit, then a control
  naming the total", with a find field in the full list (UX-F7) — *because* the PRD's bar is that
  every entry "can be found by name", and at 28 seeds and 79 stations a list read by eye is not
  found by name. How many rows fit is the design language's. *(re: UX-F7, UX-S6, UX-S8; PRD source:
  § Success Metrics, *Readable at both sizes*)*
- **RN-11:** *(added)* Lists keep the order the journey server gives (UX-F7, UX-S6) — *because*
  ka-desk holds no second copy of the journey's rules, and an order of its own would be one. *(re:
  UX-F7, UX-S6; PRD source: § Core Features, *Every journey move from the screen*)*
- **RN-12:** *(added)* Focus starts where the screen leads (UX-I14): a waiting item, a qualified
  empty line when waiting information is partial, or the next move on a resting project. The header
  comes last in the Tab order — *because* the PRD makes the keyboard follow the screen's order.
  The resting first stop is the owner's answer (`products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1),
  carried by PRD version 7. The partial-information first stop is the stand-in's answer, not the
  owner's (the same file § 2.10). A running walk with complete waiting information keeps "Nothing
  waits on you" as the first stop. *(re: UX-I14, UX-A5; PRD source: § UX Notes,
  *Readable for everyone who uses it*; § Gates & External Dependencies)*
- **RN-13:** *(added)* The accessibility bar is WCAG 2.2 Level AA, wider than the PRD's contrast and
  keyboard lines (§ 8) — *because* the instance's fence sets that standard for every product, and a
  product may not relax it (`system/experience/visual_restrictions.md`, `wcag-2-2-aa` and the four
  entries after it). UX-A9's announcements and UX-A11's reflow come from criteria 4.1.3 and 1.4.10
  of that standard. *(re: § 8; PRD source: § UX Notes, *Readable for everyone who uses it*)*
- **RN-14:** *(added)* New readings never move focus, clear an answer field or scroll the screen
  (UX-I11) — *because* the screen changes every few seconds while a walk runs, and an owner typing an
  answer or moving by keyboard would otherwise lose their place. *(re: UX-I11; PRD source: § UX
  Notes, *What must feel effortless*)*
- **RN-15:** *(added)* Removing an instance asks first, and no move or removal offers undo (UX-I4,
  UX-I15) — *because* ka-desk cannot take back a move it never wrote, and removing an instance
  forgets a KensaiApp folder the owner chose for it. A confirmation in place costs one press and
  needs no timer. *(re: UX-I4, UX-I15; PRD source: § Core Features, *Project switcher*; § Out of
  Scope)*
- **RN-16:** *(added)* The words this document shows on screens follow the PRD's six plain words and
  never the journey model's Japanese names; English only — *because* the PRD's *Plain words* and
  *Language* say so. The approved look's scene label "5 seeds waiting" is kept as drawn for now; see
  the Open Questions below. *(re: § 5, § 6; PRD source: § Core Features, *Plain words*; § UX Notes,
  *Language*)*
- **RN-17:** *(added)* Each name in the path at the top is a control of its own. The instance opens
  its instance screen, as the PRD now holds (RN-34). KensaiApp opens the project list — *because*
  the PRD names a main screen over all the instances as a later part, and a path that already treats
  KensaiApp as a place leaves room for it without a redesign. *(re: § 4, UX-F5, UX-I23; PRD source:
  § Out of Scope, its opening paragraph and *No main screen over all the instances, for now*; § Core
  Features, *The path at the top*)*
- **RN-18:** *(added)* A copied path, a link to KensaiApp's repository and the window's title are
  this document's (UX-I5, UX-I20, UX-I18) — *because* the PRD's copy-the-path rule needs feedback
  the owner can see, its repository pointer needs an address the owner can read and copy, and the
  fence's criterion 2.4.2 needs a title that names the screen. *(re: UX-I5, UX-I18, UX-I20; PRD
  source: § Core Features, *Paths, not documents*, *Saying what is missing*)*
- **RN-19:** Launcher controls read in the owner's voice. Only a start or stop pressed in ka-desk
  in the current session names the owner; a launcher observed from elsewhere or after a restart
  names no initiator. The press mark acknowledges the request, and the launcher shows running or
  stopped only when the server reads it so. A refusal shows as refused. Each running step names
  its role only when the server gives that role. Until then the step's name and place in the chain
  stand alone; ka-desk never infers a role from a step name. These are PRD version 7's rules,
  carrying the owner's answers (`products/ka-desk/docs/trail/prd/cycle-7.md` §§ 2.1 and 2.3).
  *(added for the restart case)* No initiator is retained across a restart, because the PRD lets
  ka-desk keep only its instance list and last-open project between runs. *(re: UX-I1,
  UX-I2, UX-I3, UX-F2, UX-F4, UX-S4; PRD source: § Core Features, *Every journey move from the
  screen*, *Which role ran it*; § UX Notes, *A move was asked for*; § Data & Privacy;
  § Gates & External Dependencies)*
- **RN-20:** *(added)* A move that ends work already running asks first, and only such a move: stopping
  the change's own walk, the one stop ka-desk offers (RN-35), and dropping a change. A drop's confirmation collects the reason the
  journey server needs. Focus rests on the choice that keeps the work, and Escape chooses it, so a
  stray Enter or Escape never ends a run (UX-I4) — *because* the PRD wants acting to feel effortless
  and is silent on which moves ask first, and ka-desk cannot take a move back. Confirmed by the
  stand-in's answer, not the owner's (`products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.3). *(re:
  UX-I4, UX-I6, UX-I14, UX-F4, UX-A10; PRD source: § UX Notes, *What must feel effortless*; § Out of
  Scope)*
- **RN-21:** *(added)* The header reads "No journey yet" for a project with no journey and "Not read
  yet" for a project never read (UX-I17) — *because* neither project is resting, and the PRD has a
  project with no journey say so rather than show an empty one. Confirmed by the stand-in's answer, not
  the owner's (`products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.4). The header while the journey server
  does not give what waits is RN-26. *(re: UX-I17, UX-S2; PRD source: § UX Notes, *The header*, *A
  project with no journey*)*
- **RN-22:** *(added)* ka-desk opens each time in an ordinary window filling the visible area, not in
  macOS's full-screen mode, and the PRD's "no scrolling" bars are read on that window on the owner's
  own Mac (UX-I18) — *because* those bars depend on the window's size, the PRD names none, and ka-desk
  keeps no size between runs (PRD § Data & Privacy). Full-screen mode would put ka-desk in a space of
  its own, away from the windows it sits beside (UX-U1). Confirmed by the stand-in's answer, not the
  owner's (`products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.5). *(re: UX-I18; PRD source: § Scope
  (In); § Data & Privacy; § Success Metrics, *What waits is first*)*
- **RN-23:** *(added)* The pause control starts off on each launch and is not kept. While macOS's
  reduced-motion setting is on, turning the control off starts nothing, and ka-desk follows that
  setting while it runs (UX-I16, UX-A7) — *because* the PRD lets ka-desk keep two things and nothing
  else, and macOS's own setting already gives a lasting way to stop motion. A control that read as
  "motion on" while nothing moved would say something untrue. Confirmed by the stand-in's answer, not
  the owner's (`products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.6). *(re: UX-I16, UX-A7; PRD source:
  § Core Features, *Motion that can be stopped*; § Data & Privacy)*
- **RN-24:** *(added)* When a confirmation closes because its move went away, or is withdrawn because
  the journey server cannot be reached, focus moves to the line that takes its place, and a typed
  reason is kept (UX-I22). UX-I11's rule that a reading never moves focus gains one exception: when a
  reading removes the control that has focus, focus goes to what takes its place. The closing is
  announced only when focus was not inside (UX-A9) — *because* focus inside a confirmation that
  disappears would otherwise land nowhere, against the fence's WCAG 2.2 criteria on focus order and
  visible focus (2.4.3, 2.4.7). WCAG 2.2's focus-order guidance sends focus, when a dialog closes, to
  the control that opened it or to what follows it, and the control that opened this one has gone
  with its move. The PRD promises that nothing typed is lost, and a second announcement would repeat
  what the moved focus already reads out. Confirmed by the stand-in's answer, not the owner's
  (`products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.9). *(re: UX-I22, UX-I4, UX-I11, UX-A9, UX-F4,
  UX-F9; PRD source: § UX Notes, *Readable for everyone who uses it*; § Core Features, *Answering in
  the app*)*
- **RN-25:** *(added)* The four launchers other than the walk are each worded by what they do: "the
  change" for the change launcher, which runs the project's one active change; "the owed moves" for
  build-idea, which runs the moves a review of the route left owed; "writing the product documents"
  for product-docs; and "writing the PRD and the finish line" for prd-and-finish-line (UX-I1, UX-S4).
  Of their stops, only the change launcher's is still offered, beside the change's name, when that
  launcher carries the change in flight (RN-35) — *because* the PRD's six plain words name only a
  walk and a change, and a name by function needs no word the owner must learn. "The owed moves"
  keeps build-idea apart from the next move panel's own "next move". "PRD" stays, because the PRD's
  plain-words rule bars the journey model's Japanese names, not every other word, and the owner works
  with the PRD by that name. The standard these words are finally written to is `CONTENT.md`'s. Confirmed by the stand-in's
  answer, not the owner's (`products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.8). *(re: UX-I1, UX-S4;
  PRD source: § Core Features, *Every journey move from the screen*, *Plain words*; § Dependencies /
  Integrations)*
- **RN-26:** *(added)* While the journey server does not give what waits on the owner, the header and
  the window's title never read "Resting". They read "Walk running" when a walk runs, and otherwise
  "State cannot be shown yet"; an old reading keeps its word marked old (UX-I17, UX-I18, UX-S2) —
  *because* "Resting" says that nothing waits and nothing runs, and while the server does not give
  what waits, ka-desk cannot know that. Part 1 says in the same case that what waits cannot be shown
  yet (UX-S3, UX-I10), so "Resting" above it would contradict it on the same screen. The case reaches
  released builds, not only those made before the PRD's gate, because ka-desk offers each part by what
  the running server gives. The PRD's header sentence names the words of its three reference screens
  and is not a closed list. Confirmed by the stand-in's answer, not the owner's
  (`products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.7). With some kinds given, the header and title
  count the items of those kinds; zero takes the same fallback, never "Resting". That case is
  confirmed by the stand-in, not the owner (`products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10).
  RN-28 gives its treatment inside Part 1. *(re:
  UX-I17, UX-I18, UX-S2, UX-S3; PRD source: § UX Notes, *The header*; § Goals, "The screen tells the
  truth about the disk"; § Gates & External Dependencies)*
- **RN-27:** On a resting project, nothing waits and no walk runs. The waiting part is absent and
  the next move comes first, including its keyboard stop and its place in a smaller window.
  Every other empty part keeps its place. This is the owner's answer
  (`products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.1), carried by PRD version 7
  (`products/ka-desk/docs/trail/prd/cycle-7.md` § 4.1). Partial waiting information does not prove
  rest and never hides Part 1. *(re: § 4, UX-F1, UX-F4, UX-F7, UX-S1, UX-S3, UX-S4, UX-S6,
  UX-I10, UX-I14, UX-I18, UX-A11; PRD source: § Core Features, *The project view*;
  § UX Notes, *Resting, no seed picked*, *Readable for everyone who uses it*)*
- **RN-28:** *(added)* Partial waiting information stays visibly incomplete. With no given item
  waiting, Part 1 leads with "Nothing waits on you that ka-desk can show", above the missing-kind
  lines. Focus starts there on opening, and the line replaces the last given waiting item.
  A missing-kind line is not a waiting item: it contributes neither a count nor waiting's colour
  or motion. When the server begins giving that kind, its line leaves and its items join Part 1
  and the header count. Each change has its movement and word; new waiting items are announced.
  Paused or reduced motion keeps the words alone. These additions are the stand-in's answer,
  not the owner's (`products/ka-desk/docs/trail/uxd/cycle-3.md` § 2.10) — *because* unavailable
  information cannot support "Nothing waits on you", and a missing capability asks for no owner
  answer. Existing focus stays put unless its target disappears (UX-I11). *(re: UX-F1, UX-S3,
  UX-I7, UX-I8, UX-I10, UX-I14, UX-I17, UX-I18, UX-A9, § 9; PRD source: § Goals, "The screen tells
  the truth about the disk"; § Core Features, *What waits on the owner*; § UX Notes, *Motion is
  part of the product*, *Readable for everyone who uses it*; § Gates & External Dependencies)*
- **RN-29:** The reference is the expected baseline, including the water strokes' soft edges where
  written material conflicts. Improvements preserving that baseline are welcome. With motion
  enabled, other animations become quieter when an item waits, compared with when nothing waits,
  and continue rather than stop. Pause and reduced motion still stop motion; the words stay.
  These are PRD version 8 requirements, carrying the owner's answer
  (`products/ka-desk/docs/trail/prd/cycle-8.md` § 4.1). The confirmation to align this UXD is the
  stand-in's answer, not the owner's (`products/ka-desk/docs/trail/uxd/cycle-4.md` § 2.1).
  No further preference decision is required to carry those requirements. The design language
  sets their visual values. *(re: § 2, UX-F1, UX-S3, UX-S14, UX-I7, § 9, § 11, RN-1;
  PRD source: § UX Notes, *The look is the approved look*, *Motion is part of the product*;
  § Success Metrics, *Shows the design*; § Core Features, *Motion that can be stopped*)*
- **RN-30:** *(added)* While the journey server cannot list an instance's projects, the owner names
  the project in a labelled field, "Project name", under that instance on the project list. "Open
  the project" is offered once the field holds text, and is withdrawn with the reason while the
  server cannot be reached, the text kept. The field is empty when the list opens. Focus is in it
  when the instance in focus has no project open, Enter opens, and Escape closes the list. A second
  name opened while a reading is in flight replaces the first. The typed name is the project of
  every reading, of the header and of the window title, and is kept as the project open last (SRS
  DR-2). The field gives way to the server's list when the server can list projects, with no new
  installer. ka-desk never works a project list out from folders. A refused reading shows under the
  instance in the server's words, with the typed name kept. It does not mark the instance "Missing",
  and it is not read as "<project> has no journey yet", because today's server gives the same
  refusal for a wrong name and for a folder that is not an instance. While the server cannot say
  whether a folder is an instance, a chosen folder joins the list at once (UX-F6 step 8). A wrong
  folder added this way can be taken off with "Remove from the list", which every listed instance
  offers (RN-31). When the server can say so, UX-F6 step 7's order returns. These are the stand-in's answer, not
  the owner's (`products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1). They rest on the owner's ruling
  that the owner names the project and that no list is worked out from folders
  (`products/ka-desk/docs/trail/sdd/cycle-4.md` § 5.1) — *because* the PRD gates the server's list of
  an instance's projects, and its contingency keeps the rest of the screen working without it, but
  the settled UXD gave no way to open a project in that case. The PRD keeps a folder that is not an
  instance marked as missing. That mark needs the server's judgement, which SRS FR-9 requires and
  today's server does not give, so it waits on the server like every other gated part.
  Three points are this document's own derivation from that answer. The control's label follows the
  UXD's other controls, which name what they do ("Open the trail"). The list stays open while a
  named project is read, because a refusal has to show under its instance. A last-open project
  refused on reopening sends the body to the project list with the field empty, because the PRD
  sends a gone last-open project there, and ka-desk cannot tell a refused project from a gone one.
  The stand-in offered removal on "an instance added this way". RN-31 makes removal the general rule
  for every listed instance, which covers that case. *(re: § 4, UX-F5, UX-F6, UX-S9, UX-S10, UX-I15,
  UX-A4, UX-A9, UX-A10, RN-5; PRD source: § Core Features, *Project switcher*; § Key Use Cases, 5
  and 6; § Gates & External Dependencies)*
- **RN-31:** *(added)* Every instance on the project list offers "Remove from the list", not only one
  marked "Missing" or one whose journey server cannot judge a folder (UX-I15). Removal stays offered
  while the server cannot be reached, because it changes only ka-desk's own setting and touches no
  folder. Its confirmation keeps focus on the choice that keeps the instance, and Escape chooses it,
  as UX-I4 does for a move that ends work. It says that a walk or run going in that instance keeps
  going, and that unsent text typed in its projects is lost (UX-I6). A named project's reading in
  flight for a removed instance never opens. Focus goes to the next instance on the list, else the
  one before, else "Add an instance…", or to the first control of the screen § 4's order brings.
  The removal is announced (UX-A9). These are the stand-in's answer, not the owner's
  (`products/ka-desk/docs/trail/uxd/cycle-6.md` § 2.2) — *because* the PRD puts the list in the
  owner's hands, "until the owner removes it", and forbids no removal. The settled SRS (FR-10) and
  FDR (R-12) both require that the owner can remove any instance, and the UXD alone offered less.
  An owner with a retired or test instance would otherwise have no way to take it off. A removal now
  offered beside a working project needs the keep-first focus, so a stray key never takes it off.
  The confirmation's words name what is lost and what remains, the pattern `CONTENT.md` sets for
  leaving or removing. *(re: UX-F5, UX-F6, UX-S9, UX-I6, UX-I14, UX-I15, UX-A9, RN-30; PRD source:
  § Core Features, *Project switcher*)*
- **RN-32:** *(added)* This document does not say how the panel columns stand. The VARIANCE reading
  in § 2 rests on the scene's own depth, its perspective, its tilted water and its turn toward the
  pointer, and its value stays 6. UX-A5 and UX-A11 no longer name a turned column, and nothing in
  § 4 or § 9 moves — *because* the owner ruled that both panel columns stand straight, departing from
  the approved look, which turns them ("Straight. The left panel column stands straight too, so both
  columns match.", `products/ka-desk/docs/trail/design/cycle-10.md` § 3.1). The design language
  carries that value (its *Panel columns* row and RN-16, version 11). A reading of the look that
  named the turn would contradict it, and UX-A11's "the turned columns flatten" could lead a change
  to build a turn only to undo it. Leaving the stance to the design language keeps it in one place,
  as the left-out clouds are kept there alone, so § 2's "every value below is read off the approved
  look" and RN-1 hold unchanged. The PRD's rule that the reference is the expected baseline is
  unchanged: the departure is the owner's word, as in RN-2. Confirmed by the stand-in's answer, not
  the owner's (`products/ka-desk/docs/trail/uxd/cycle-7.md` § 2.1). *(re: § 2, UX-A5, UX-A11, RN-1;
  PRD source: § UX Notes, *The look is the approved look*)*
- **RN-33:** The project view has four parts: what waits, where the project stands, the seeds not yet
  picked, and the trail. What is running has no part of its own. It shows on the path's stones and
  beside the change's name. The next move is a panel shown only when no walk runs. It leads on a
  resting project, stands right after what waits when something waits, and is not shown while any
  walk runs. These are the owner's answers (`products/ka-desk/docs/trail/uxd/cycle-8.md` §§ 3.3 and
  3.4), carried by PRD version 11 (`products/ka-desk/docs/trail/prd/cycle-10.md` § 4.1;
  `products/ka-desk/docs/trail/prd/cycle-11.md` § 2.2). *(added)* UX-S4 keeps its ID and now names
  the next move panel — *because* the next move already lived in UX-S4, and every later reference to
  it still finds it there. The parts after it take their new numbers. A start keeps its mark in the
  panel until the server reads the launcher running. Then the mark moves beside the change's name
  for the change's own walk, and ends for any other walk — *because* the panel leaves as soon as a
  walk runs, and the PRD has a start say only that it was asked for until the server reads it
  running. *(re: § 4, UX-F1, UX-F2, UX-F3, UX-F4, UX-F7, UX-S1, UX-S4 to UX-S7, UX-I1, UX-I14; PRD
  source: § Core Features, *The project view*, *What is running shows on the path, not in a part of
  its own*; § UX Notes, *A walk runs and nothing waits*, *A move was asked for*)*
- **RN-34:** The header carries the path at the top: KensaiApp, the instance, the project. The
  instance opens its instance screen, and KensaiApp opens the project list until a main screen takes
  its place. When something waits and a walk runs, the header says both, "<n> waiting on you" first.
  It says "Walk running" whichever walk runs. These are the owner's answers
  (`products/ka-desk/docs/trail/uxd/cycle-8.md` §§ 3.2 and 3.6), carried by PRD version 11
  (`products/ka-desk/docs/trail/prd/cycle-9.md` § 4.1; `products/ka-desk/docs/trail/prd/cycle-10.md`
  §§ 2.1 and 4.1; `products/ka-desk/docs/trail/prd/cycle-11.md` § 2.3). *(added)* The project, on a
  project view, opens the project list — *because* the PRD moves only the instance, and the
  project's control is this document's own, which nothing in the PRD changes. The last name tells screen readers that it is where the owner is
  (4.1.2), so the path says where the owner is without sight too. The instance screen's header has no state words —
  *because* the PRD gives the state words to a project view. The path works while the journey server
  cannot be reached, because no name in it is a journey move. The window's title takes both words,
  and on the instance screen names the instance (2.4.2). *(re: § 4, UX-S2, UX-I17, UX-I18, UX-I23,
  UX-F1, UX-F2, UX-F5, RN-17; PRD source: § Core Features, *The path at the top*; § UX Notes, *The
  header always says where the owner is*)*
- **RN-35:** ka-desk shows and stops only the change's own walk, the run that carries the change in
  flight. Beside the change's name stand the running step's role once the server gives it, how long
  the run has gone, and the walk's stop. They stay while the same walk runs between two changes or
  with no station open. Any other running walk gets no line and no stop, and only the header's words
  show it. The owner can still start each of their launchers. These are the owner's answers
  (`products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.5), carried by PRD version 11
  (`products/ka-desk/docs/trail/prd/cycle-11.md` § 2.1). *(added)* The stop is worded with its own
  launcher's name: "Stop the walk", or "Stop the change" when the change launcher carries the change
  in flight — *because* UX-I1 words each launcher's controls by its own name (RN-25), and the PRD's
  "Stop the walk" is the walk launcher's case. Which run is the change's own comes from the journey
  server, never from a run's name, for the same reason ka-desk never infers a role from a step's
  name (RN-19). Until the server gives the role, no role stands beside the change's name — *because*
  the running stone already names the step and its place on the path is its place in the chain, and
  the owner chose that nothing extra is drawn for the steps. *(re: UX-F2, UX-F4, UX-F8, UX-S5,
  UX-I1, UX-I4, RN-19, RN-20, RN-25; PRD source: § Core Features, *What is running shows on the
  path, not in a part of its own*, *Every journey move from the screen*, *Which role ran it*; § Out
  of Scope, *No showing or stopping of other running walks*; § Gates & External Dependencies)*
- **RN-36:** A stone on the path carries its step's name and draws no word for its state. It tells
  done from running by its colour and by the ball on the running stone, which stays when motion is
  stopped. Screen readers get every step's name and state in words. When a step changes, its word
  stands beside the change in flight, not on the stone. These are the owner's answers
  (`products/ka-desk/docs/trail/uxd/cycle-8.md` §§ 3.3 and 3.7), carried by PRD version 11
  (`products/ka-desk/docs/trail/prd/cycle-10.md` § 4.1; `products/ka-desk/docs/trail/prd/cycle-11.md`
  § 2.4). *(added)* The screen-reader words stand in the second part, beside the change's name, in
  the chain's order, and the scene stays hidden from assistive technology (UX-A12) — *because* the
  scene says nothing to screen readers, and a second reading from the stones would say each step
  twice. The exception holds inside the instance's fence. The ball is a static mark, so the running
  step is not shown by an effect alone (fence, `effect-not-sole-carrier`). A done stone and one not
  reached yet differ in colour and in their place on either side of the running or waiting stone.
  The waiting stone's meaning is said in words by the waiting item, which names its step, and every
  stone holds UX-A2's 3 to 1 against the water. The changed step's word stands whether motion runs or
  not, as RN-3 has every change's word stand. What would reopen it: a check showing that, with no
  running or waiting stone, a done stone and one not reached yet cannot be told apart without seeing
  hue. That would go to the owner, since the exception is theirs. *(re: § 6, UX-F2, UX-S5, UX-S14,
  UX-I8, UX-A3, UX-A12, § 9, RN-3; PRD source: § UX Notes, *Readable for everyone who uses it*,
  *Motion is part of the product, not decoration*; § Core Features, *What is running shows on the
  path, not in a part of its own*)*
- **RN-37:** The instance screen shows one instance's projects as stones on the same water. Each
  stone carries its project's name and the seed it is on, and the ball while any walk of the project
  runs. The same facts stand in words outside the drawing, with each name opening its project. It
  shows nothing of what waits and calls no project resting, and it says that what waits shows on
  each project's own view. It shows no on-call. This is the owner's answer
  (`products/ka-desk/docs/trail/uxd/cycle-8.md` § 3.1), carried by PRD version 11
  (`products/ka-desk/docs/trail/prd/cycle-9.md` §§ 4.1 and 4.2; `products/ka-desk/docs/trail/prd/cycle-10.md`
  §§ 2.2 and 2.3). *(added)* The words stand in a panel beside the scene, one line per project in the
  server's order, with the line on what waits at its top. Focus starts on the first project's name,
  and leading back from a project returns focus to that project's name. The stones are pointer
  targets only, hidden from assistive technology and not keyboard stops — *because* each name in the
  panel does what its stone does, and two stops for one project would double the keyboard's path.
  The order follows RN-11. The case where the server cannot list the projects offers "Open the
  project list" — *because* the PRD sends the owner to the project switcher then, and a sentence with
  no way there would leave the keyboard owner to find it. A stone whose walk cannot be read carries no
  ball, and its line says so. ka-desk never opens on this screen, and the missing-tools, first-use
  and core-choosing screens take the body ahead of it — *because* the PRD keeps the opening on the
  project last open, and nothing on this screen can work while those hold. The proposal's picture
  shows the kind of screen meant and decides none of this; its parts for an on-call are left out.
  *(re: § 4, § 9, UX-U2, UX-F10, UX-S15, UX-I14, UX-I15, UX-A3, UX-A4, UX-A11, UX-A12; PRD source:
  § Key Use Cases, 7; § Core Features, *The instance screen*; § UX Notes, *On the instance screen*,
  *The instance screen belongs to the same place as the project view*; § Success Metrics, *Every
  project of an instance is one press away*; § Out of Scope, *No on-call in ka-desk, for now*,
  *No main screen over all the instances, for now*)*
- **RN-38:** *(added)* This document designs the project view with the steps' names on the stones.
  The PRD keeps a part for what is running now, second, for a build whose stones do not carry their
  names, and that clause governs such a build as the PRD states it — *because* designing that part
  again would give one state two screens, and the PRD's own words already say what it holds. *(re:
  § 4; PRD source: § Core Features, *What is running shows on the path, not in a part of its own*)*

---

## Open Questions

- [OPEN: The approved look labels the rings in the scene "5 seeds waiting", while "waiting" on the
  rest of the surface means waiting on the owner. One word for two things is a question for the
  verbal language. `CONTENT.md` settles it when the Content Manager writes it.]
- [OPEN: Which file "Follow the run" points at depends on whether the journey server gives the path
  of a run's record. The SDD settles it against the server; until then the control is not shown.]
- [OPEN: A move pressed whose run dies before the journey server ever reports it would stay unoffered
  until ka-desk restarts. The SRS records the same question for the SDD (SRS § Open Questions). The
  experience UX-I3 asks for holds once the SDD closes that window.]
