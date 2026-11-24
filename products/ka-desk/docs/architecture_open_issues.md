# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names.
> ka-desk has no SRS and no SDD, so every record is a proposal, and every decision none of those
> inputs states, which the run wrote into the decisions document, `architecture_decisions.md`, is a
> choice to confirm here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

---

## 1. Open issues — questions with no answer yet

Both items are about what the product does, so they are the Principal PM's to settle in the FDR. They
are here because the constraint set cannot be finished without the answer.

### 1.1 After ka-desk restarts, what does a move started before the restart show?
- **Lands in:** `nfdr.md` QC-3 and QC-29
- **Why it matters:** ka-desk may keep exactly two things between runs (`fdr.md` R-13), so a started
  move's mark is lost when ka-desk closes. But a started move must not be offered again until the disk
  shows it done (R-44). If the owner asks for a move, closes ka-desk and opens it while the move's run
  still goes, the move is offered again, and one press more starts a second run. Either R-13 lets the
  mark be kept, or R-44 holds only while ka-desk stays open, or the journey server is asked to say that
  a run for the move is still going. The answer is an FDR change, by the Principal PM.
- **Answer:** C. The journey server says whether a run for that move is still going, so ka-desk keeps no memory of its own. The FDR change is raised in `products/ka-desk/docs/fdr_open_issues.md` § 3.1. (owner's answer)

### 1.2 What does ka-desk do when its settings file is there but cannot be read?
- **Lands in:** `nfdr.md` QC-29 and QC-36
- **Why it matters:** the FDR says a deleted settings file means first use (`fdr.md` R-14). It does not
  say what happens when the file exists but is damaged or in a shape ka-desk does not know. Treating it
  as first use would overwrite the owner's list of instances on the next save; refusing to start would
  leave the owner with no app. QC-36 already writes the failure to standard error. What the screen
  does is an FDR rule, by the Principal PM.
- **Answer:** C. Start as on first use, set the unreadable file aside untouched, and say on the screen that the saved list could not be read and where the old file is. The FDR change is raised in `products/ka-desk/docs/fdr_open_issues.md` § 3.2. (owner's answer)

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

### 2.1 ka-desk is a Rust core and a web surface in a Tauri window
- **Lands in:** `adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`; `nfdr.md` QC-16
- **Drafted into the records:** ADR-0001, at Proposed: the Rust core, the web surface and the Tauri
  window, as you chose on 2026-11-19.
- **Rationale:** your words in the brief (§ *The app is a Rust core with a web surface in a Tauri
  shell*). The brief names only the shape you took, so the record's three ruled-out options are my
  reading of what was in play: a browser tab, Electron, and a native Rust toolkit. Please check that
  they are fair to what you weighed.
- **If overridden:** ADR-0001 is revised, and with it ADR-0004 to ADR-0009, which all assume two
  halves in a window; most of § 1 and § 3 of `nfdr.md` move with them.
- **Confirm or override:** confirm (owner's answer)

### 2.2 ka-desk reaches KensaiApp only as a client of the journey server, over its stdio transport
- **Lands in:** `adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`; `nfdr.md` QC-1,
  QC-3, QC-12, QC-14, QC-17, QC-27, QC-33, QC-39
- **Drafted into the records:** ADR-0002, at Proposed: the core starts the server as a child process
  and every reading and move is a tool call to it; a move's `started` is never read as done. The record
  names the server facts ka-desk rests on, so the day one of them changes, it says which promises move.
- **Rationale:** your ruling of 2026-11-20 ("I liked the MCP idea"; "the MCP will replace needs 2-4"),
  the FDR's PD-1 to PD-3, and the server's own description, which offers the stdio transport only.
- **If overridden:** every entry this item lists moves, and ADR-0003 and ADR-0005 are revised.
- **Confirm or override:** confirm (owner's answer)

### 2.3 One journey server for the whole run, from the shared core the start command names
- **Lands in:** `adr/0003-run-one-journey-server-from-the-core-the-start-command-names.md`;
  `architecture_decisions.md` D-1; `nfdr.md` QC-27, QC-38
- **Drafted into the records:** one server process serves every instance on the list, each call naming
  its instance; the start command names which shared core's server to run; the server is started with
  no `--role`, so every move is listed; no core path is stored.
- **Rationale:** the server answers for any instance a call names, and your coding sessions already
  reach every instance through one server. R-13 lets ka-desk keep only two things, so the core's path
  cannot be stored. The cost: a move for any instance runs on that one core, even where the instance
  reads another.
- **If overridden:** with one server per instance, each from its own core, ka-desk must read each
  instance's files to find its core; ADR-0003 is revised, QC-27 allows several processes, and QC-38
  changes.
- **Confirm or override:** confirm (owner's answer)

### 2.4 The Rust core holds every rule; the web surface only draws and sends presses
- **Lands in:** `adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`;
  `architecture_decisions.md` D-2; `nfdr.md` QC-2, QC-7, QC-8, QC-16, QC-18, QC-19, QC-26
- **Drafted into the records:** the core builds the whole screen's state; the page draws it as given
  and can send only ka-desk's own named commands, with no file, process or network permission.
- **Rationale:** no document says where the screen's rules live. Keeping them in Rust puts them next
  to the server's answers and tests them without a page, and it limits what a page influenced by text
  from a journey file could do to asking for the moves the server lists.
- **If overridden:** the surface holds rules, QC-2 goes, the page's commands widen, and the FDR's rules
  are tested in TypeScript.
- **Confirm or override:** confirm (owner's answer)

### 2.5 ka-desk follows the journey by asking the server again on a short fixed interval
- **Lands in:** `adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`;
  `architecture_decisions.md` D-3; `nfdr.md` QC-32, QC-33
- **Drafted into the records:** the core re-reads the open project through the server on an interval
  short enough for the 2-second bar, and watches no file itself. The interval's value is left to the
  change that builds it, held to the bar.
- **Rationale:** the server cannot tell a client that something changed, and watching the journey's
  files would make ka-desk hold where they live, which PD-1 forbids.
- **If overridden:** with file watching, ADR-0005 is revised and ka-desk gains a rule about the
  journey's layout, an exception to PD-1 that the FDR would have to state.
- **Confirm or override:** confirm — what I need is to see the journey move live, within 2 seconds; how ka-desk notices the change is the architect's call (owner's answer)

### 2.6 The scene and its motion are drawn as page elements with CSS, not in a WebGL canvas
- **Lands in:** `adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`;
  `architecture_decisions.md` D-4; `nfdr.md` QC-4, QC-9, QC-13
- **Drafted into the records:** CSS 3D and CSS and Web Animations for depth and motion; no 3D engine;
  every animation through one motion module that the pause control and reduced motion stop.
- **Rationale:** the approved look is flat by its own rule 3 and is drawn in CSS; text drawn as text
  keeps the keyboard, contrast and colour rules (R-62 to R-65) checkable. This is a choice of
  technique only; how the screen looks stays the approved look's.
- **If overridden:** with a WebGL scene, ADR-0006 is revised, QC-4 goes, and the words and controls
  need a separate accessible layer over the canvas.
- **Confirm or override:** confirm (owner's answer)

### 2.7 The web surface is TypeScript, with no component framework
- **Lands in:** `adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`;
  `architecture_decisions.md` D-5; `nfdr.md` QC-4
- **Drafted into the records:** TypeScript with the TypeScript packet's tools (Vite, Vitest,
  Playwright); no React, Svelte or other framework.
- **Rationale:** one screen drawn from a view the core sends, with motion on elements that must move
  rather than be redrawn. A framework would add a runtime and decide when elements are replaced;
  Svelte's files sit outside the packet's gates.
- **If overridden:** name the framework; ADR-0007 is revised and QC-4 allows it.
- **Confirm or override:** confirm — the architect's call (owner's answer)

### 2.8 The code is two Rust crates and one web package
- **Lands in:** `adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`;
  `architecture_decisions.md` D-6; `nfdr.md` §§ 1.2 and 1.3, QC-5 to QC-12, QC-15
- **Drafted into the records:** `crates/ka-desk-core` for the rules and the ports, `crates/ka-desk-app`
  for the adapters, the Tauri command handlers and the composition root, and `web/` for the surface.
- **Rationale:** the house's four layers in the Rust packet's form, so that the rule "the core reaches
  no machine" is held by the build and not only by review.
- **If overridden:** the import graph in § 1.2 is redrawn to the split you name.
- **Confirm or override:** confirm — the architect's call (owner's answer)

### 2.9 End-to-end tests and Behave reach the real core through a bridge built only for tests
- **Lands in:** `adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`;
  `architecture_decisions.md` D-7; `nfdr.md` QC-10, QC-28, § 9 (the `Behave way in:` line)
- **Drafted into the records:** a test build serves the page on the loopback address with a bridge to
  the real core; Playwright and Behave drive it in Chromium; a release build has no bridge and no open
  port. The Behave call is `behave` and its way in is `browser`.
- **Rationale:** on macOS nothing free drives the Tauri window, because Apple ships no WebDriver for the
  system web view. The cost: the tests run in Chromium, not in the web view you see, and the window
  itself opening is checked by your use at release.
- **If overridden:** with a WebDriver server embedded in the app, ADR-0009 is revised, the Behave way
  in goes back to unpicked until a way in for it exists, and QC-28 changes to cover that server.
- **Confirm or override:** confirm — the architect's call (owner's answer)

### 2.10 A critical dependency advisory is fixed before the next release, with no window in days
- **Lands in:** `architecture_decisions.md` D-8; `nfdr.md` QC-23
- **Drafted into the records:** the release audit blocks the build while a critical advisory reaches
  ka-desk; the advisory is fixed or recorded as not reached first.
- **Rationale:** the house's quality floor asks for a stated window and states none. ka-desk has no
  release schedule (PD-8), so a window in days has nothing to count against; the next release is the
  moment that matters.
- **If overridden:** name the window in days; QC-23 gains it and a named review gate for who watches
  the advisory feed between releases.
- **Confirm or override:** override: the security step on every change screens the dependencies. A critical advisory is fixed, or, where ka-desk does not reach it, recorded as an exception with the security step's stated default deadline and a row in the upkeep register, so each exception is scheduled. The NFDR names no deadline of its own. (owner's answer)

### 2.11 § 3's identity half does not apply
- **Lands in:** `nfdr.md` § 3
- **Reason it does not apply:** one owner, on their own computer, with no accounts and no remote
  access (`fdr.md` PD-4, PD-6, OOS-6, OOS-8; PRD § Out of Scope). A release build listens on no port
  (QC-28), so no one but the person at the computer reaches ka-desk. The privilege half still binds,
  as QC-26 to QC-28.
- **Confirm or override:** confirm — the architect's call (owner's answer)

## 3. Raised from downstream — an item from a seat that did not write these records

None.
