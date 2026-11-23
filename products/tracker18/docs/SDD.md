# SDD — tracker18

**Status:** Settled
**Owner:** CTO — writes every part; the CPO and the CDO decide the parts the lane table names, through `SDD_open_issues.md` items carrying their `Seat:`
**Version:** 9 — the eighth companion's one item folded in (`products/tracker18/docs/trail/sdd/cycle-8.md` § 5.1). The PM raised it from downstream on 2026-11-23, and a `companion-self-answer` run decided it in the CTO's seat (the reasoning is in `products/tracker18/docs/trail/sdd/self_answer-8.md` § 5.1). § 4 TS-1 said that `uv run pytest tests/e2e/` runs every test once in each of the three legs. That was false of the two tests under `tests/e2e/` that drive no browser. TS-1 now says that a test that drives a browser runs once in each leg, and that a test that drives no browser runs once (SRS § 8, its first rule). It names the `browser` fixture as the mechanism. § 9 TO-8's heading carried the same count and moves with it. § 12 now names ADR-0009, which records the ruling of 2026-11-23 and supersedes ADR-0008, where version 8 said no record did yet. No design moves. RN-36 says why. Nothing is left for the owner, so the companion is removed and this document stays Settled (RN-37). At 8: the seventh companion's one item folded in (`products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1). The PM raised it from downstream on 2026-11-23, and its answer slot holds the owner's ruling of that day, "Use WebKit.", as the PM recorded it. The end-to-end layer's third leg is headless WebKit, Safari's engine run with no window, in place of the released Safari, which stopped whenever its window lost focus and so could not run unattended. The leg runs through Playwright's Python bindings, from the WebKit build the pinned release bundles, fetched once at setup into the library's browser folder, and it runs on every machine the suite runs on. Chrome and Firefox stay as version 4 placed them, in images built on the machine, driven through Selenium. The two libraries sit behind one port of the harness. § 4 RT-4 and TS-1 state the design. § 1's browser bullet, § 2's forces, § 4 MO-5, § 6's preamble and every "Both suites pass" line follow. So do `first-board`'s command and artifact lines, `slab-travel`'s command line, § 9 TO-3 and the new TO-9, § 11 R-1, R-5, R-10 and the new R-12, § 12 and the Open Questions. § 10 opens with RC-1, because a slice's bar could not be met as written. RN-33 holds the reasoning, and RN-34 says why § 10 opens now. Nothing is left for the owner, so the companion is removed and this document stays Settled (RN-35). At 7: the sixth companion's one item folded in (`products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1). The PM raised it from downstream on 2026-11-21, after the change that built the two browser images landed, and a `companion-self-answer` run decided it in the CTO's seat (the reasoning is in `products/tracker18/docs/trail/sdd/self_answer-6.md` § 5.1). § 3's units paragraph now places `images/`: it sits at the product root outside both units, as `.behave/` does, and takes no unit row. It holds the two image build definitions and the one bash command that builds them, setup tooling for the end-to-end suite and no part of the tracker. The same paragraph now says the project card's `Languages:` line reads `Python, JavaScript, Shell`, with `Shell` for `images/build.sh`, which the shell packet governs and no unit row carries. § 6 `first-board`'s artifact line follows § 3 on both points, and RN-6 takes the addition. No design moves. RN-30 says why. Nothing is left for the owner, so the companion is removed and this document stays Settled (RN-31). At 6: the fifth companion's two items folded in (`products/tracker18/docs/trail/sdd/cycle-5.md`). Item 2.1 is the CPO's. A `companion-self-answer` run confirmed § 1's browser bullet in that seat, as version 5 redrafted it against the PRD and the SRS at version 4 (the reasoning is in `products/tracker18/docs/trail/sdd/self_answer-5.md` § 2.1). The bullet's awaiting-the-CPO marker is gone, and RN-26 records the confirmation. Item 2.2 is the CTO's, raised with an empty slot, and this run decides it in that seat. § 11 R-5 now says the Safari leg fails where the other two pass, and RN-12 now says the font check and the outbound check are standard in all three browsers. § 11 R-2 carried the same stale count, which the item did not name, and it now says the Firefox leg joins the two that check the travel (RN-28). No design moves. Nothing is left for the owner, so the companion is removed and this document is Settled (RN-29). At 5: the fourth companion's item 5.1, raised by the PM from downstream and decided in the CTO's seat, folded in (`products/tracker18/docs/trail/sdd/cycle-4.md` § 5.1, with the reasoning in `products/tracker18/docs/trail/sdd/self_answer-4.md` § 5.1). The end-to-end layer reaches the container runtime through one socket and never through the home: the Docker-compatible socket `DOCKER_HOST` names, or else `/var/run/docker.sock`, as the owner answered on 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2) and as ADR-0008 and NFDR QC-88 carry it. § 4 TS-1 states the rule. § 4 RT-4 names the socket as part of the suite's prerequisite and binds the build command to the same socket. § 6 `first-board`'s artifact line names the instructions' step for making a socket, § 9 TO-3 and § 11 R-6 follow, and § 11 gains R-11 for the pinned testing rule that does not yet cover the design. The Open Question on the runtime is closed, and RN-25 says why. The companion's item 2.1 stays open for the CPO: § 1's browser bullet is redrafted against the PRD and the SRS at version 4 and awaits that seat's confirmation (RN-26). So this document is Draft while the companion is on disk (RN-27). At 4: the one item the third companion carried, raised by the Principal Architect from downstream and decided in the CTO's seat, folded in (`products/tracker18/docs/trail/sdd/cycle-3.md` § 5.1, with the reasoning in `products/tracker18/docs/trail/sdd/self_answer-3.md` § 5.1). The end-to-end design follows the owner's ruling of 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) and the architecture companion's § 1.1 answer (`products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1). The supported browsers are Chrome, Firefox and, on a Mac, Safari, and Edge is in no leg and no list. Chrome and Firefox run in containers, from images built on the machine at setup by one command run with the network on. Each build starts from a base image fixed by an exact tag committed in the repository, and installs the vendor's current Linux release of the browser with the driver of the same release (§ 4 RT-4). A run never builds or pulls, and a leg whose image is not built fails naming the build command (§ 4 TS-1). The driver fetch, the driver cache under the home folder, the driver manager's offline switch and the vendors' Linux install pages leave the design, and the Linux bound becomes any container runtime that runs amd64 or arm64 Linux images. § 1, § 2's forces, § 4 MO-5, § 6's command, artifact and *Moves toward* lines, § 9 TO-3 and TO-8, § 11 R-1, R-4, R-6 and R-10 and the Open Questions follow. A new Open Question carries the one point still the owner's, how a test reaches the container runtime. RN-4 and RN-21 take the change, and RN-23 says why. Nothing is left for the owner, so the companion is removed and this document stays Settled (RN-24). At 3: the one item the second companion carried, decided in the CTO's seat, folded in (`products/tracker18/docs/trail/sdd/cycle-2.md` § 2.1, with the reasoning in `products/tracker18/docs/trail/sdd/self_answer-2.md` § 2.1). § 4 RT-3 is restated under its own ID, so its two pointers land in this document: RT-4 for the Linux systems the end-to-end suite runs on, and § 11 R-10 for the Linux risk. RT-4 states the bound: the suite runs on Linux where the browser vendors publish Chrome, Edge and Firefox, and the bound moves on the vendors' schedule, not on a pin. As read on 2026-11-17, that is 64-bit x86 Linux on Ubuntu 18.04 or later, Debian 10 or later, openSUSE 15.5 or later, or Fedora Linux 39 or later. No arm64 Linux is in it, because Microsoft publishes no Edge for Linux arm64. § 6 `first-board`'s artifact line cites this document's RT-3 and RT-4, § 9 TO-3 names the bound's new source, and § 11 gains R-10. Nothing is left for the owner, so the companion is removed and this document stays Settled (RN-21, RN-22). At 2: the owner's seven answers folded in (`products/tracker18/docs/trail/sdd/cycle-1.md`, with the reasoning in `products/tracker18/docs/trail/sdd/self_answer-1.md`). The project card's `Languages:` line takes `Python, JavaScript`, and § 3's units table stands (§ 1.1). The end-to-end layer drives the four released browsers through WebDriver with Selenium (§ 2.1). The harness sets the driver manager's offline mode for its own process, and the driver cache is the machine's, not the copy's. The travel is a cross-document view transition, Firefox shows a fade in its place, and a second press starts the next travel from the landing lane (§ 2.2); `DESIGN.md` at version 4 now states that too. Every behaviour bar and the three arrive-in-steps rules are confirmed (§ 2.3), and the three cut calls keep the cut as drawn (§§ 3.1 to 3.3). One item that round raised in the CTO's seat, § 2.4, is decided here (§ 4 MO-3, MO-4; RN-18). The page being left names the departing slab, or the theme segment, by a mark the script sets at the form's submission, not by focus, because Safari does not focus a button on a click. Nothing is left for the owner, so the companion is removed and this document is Settled (RN-20). At 1: first authoring, from PRD version 3, SRS version 3 and UXD version 2. It keeps tracker17's design whole, as SRS C-5 prefers, and puts a surface layer on it: the design system's tokens and styles in CSS, long motion and moves in CSS, the travel between lanes as a cross-document view transition, and one small script for pointer-driven motion, the entrance's skip and the burst. It cuts the work into eight slices, the first of which proves the surface layer and the four-browser suite on a board of slabs.
**Inputs read:** PRD Settled (version 5) · SRS Settled (version 5) · UXD Settled (version 4) · SDD open issues (answered round, no Status line; its one item, § 5.1, holds a stand-in's answer, not the owner's) · SDD trail cycle 7 and self-answer report 8 (answered rounds, no Status line) · finish line no Status line (`finish_line_template.md` carries none) · tracker18 doctrine no Status line (stamped, unfilled) · writing_bar Settled (version 1.2.1) · project card no Status line (its `Languages:` line reads `Python, JavaScript, Shell`) · ADR index no Status line (ADR-0001 to ADR-0004, ADR-0006, ADR-0007 and ADR-0009 Accepted, ADR-0005 and ADR-0008 Superseded; ADR-0009 read whole) · NFDR Settled (version 26; its header) · `tests/e2e/`'s listing, `conftest.py`'s docstring, `test_start_command.py`'s docstring and the test names in it and in `test_first_project.py`, and `trail/sdd/`'s listing, read 2026-11-23 (why, RN-2)

> The SDD is the technical **how**, and it ends in a **cut**. It states the architecture the rest of
> the system builds against — derived from the PRD (the *what and why*), the SRS (the system-level
> *what*) and the UXD (the experience) — and it then cuts that architecture into an ordered set of
> **slices, each of which delivers something on its own**. A slice is not itself a unit of work:
> the Principal PM draws one and cuts it into **one or more** 根回し Nemawashi seeds. § 8 states how
> a slice's fields land in them; how many seeds, when a slice is drawn, and what a seed's stations
> reach into are all `<CORE>/roles/loaders/principal_pm_global.md`'s.
>
> **The cut is the point of the document.** Part B states the method — the steps that turn a design
> into contained slices — and Part C is what those steps produce. A reader who needs to know how to
> plan opens § 5. A reader who needs to know what was planned opens § 6.
>
> It is a **living document**, updated in place with versioning: bump the Version line above on each
> material change. When the build contradicts the cut, § 10 records the contradiction before the cut
> is redrawn.

This document says how tracker18 is built and in what order, so the Principal PM can cut seeds
from it and the Principal Architect can record its decisions. Every `PRD §`, `SRS` and `UXD`
reference below is to `products/tracker18/docs/PRD.md`, `products/tracker18/docs/SRS.md` and
`products/tracker18/docs/UXD.md`. `DESIGN` and `CONTENT` are `products/tracker18/docs/DESIGN.md`
and `products/tracker18/docs/CONTENT.md`. "tracker17's SDD" is `products/tracker17/docs/SDD.md` at
its version 23. Paths to code are relative to the product root, `products/tracker18/`. Paths to the
instance are written from the instance root. SDD means System Design Document.

**How this document is built.** tracker18 keeps tracker17's features and rules, and tracker17's
working code is the preferred starting point (SRS C-5). So this design keeps tracker17's five parts,
seven seams and most of its conditions, and carries them by reference to tracker17's SDD under the
same IDs (§ 3, § 4). It writes out in full only what tracker18 changes or adds: the surface layer,
the display choices, the fonts, the browsers, and the cut. A reader can put the two documents side
by side and see that only the surface changed, which is what PRD § Why This asks of the product.

**How to read the markers.** A statement with no marker is derived from the PRD, the SRS, the UXD
or tracker17's SDD, and names its source inline. A statement marked *(confirmed:
`products/tracker18/docs/trail/sdd/cycle-1.md` § n.n)* is a call the inputs do not make. The CTO
drafted it, and the seat the item names answered it in that item of that file, sometimes with an
addition the statement now carries. The reasoning behind each answer is in
`products/tracker18/docs/trail/sdd/self_answer-1.md`, under the same item. A statement marked
*(decided: `products/tracker18/docs/trail/sdd/cycle-2.md` § 2.1)* is a call the inputs do not make
and no draft preceded. A `companion-self-answer` run, a skill that answers a companion's items in the
seat each item names, made it in the CTO's seat in that item of that file. Its reasoning is in
`products/tracker18/docs/trail/sdd/self_answer-2.md` § 2.1. A statement marked *(decided:
`products/tracker18/docs/trail/sdd/cycle-3.md` § 5.1)* is a correction the Principal Architect raised
from downstream after the owner's ruling of 2026-11-20, and the same kind of run decided it in the
CTO's seat. Its reasoning is in `products/tracker18/docs/trail/sdd/self_answer-3.md` § 5.1. A statement marked
*(decided: `products/tracker18/docs/trail/sdd/cycle-4.md` § 5.1)* is a correction the PM raised from
downstream after the owner's answer of 2026-11-20 on how the end-to-end layer reaches the container
runtime, and the same kind of run decided it in the CTO's seat. Its reasoning is in
`products/tracker18/docs/trail/sdd/self_answer-4.md` § 5.1. A statement marked
*(decided by the CTO; why, RN-n)* is a call inside the CTO's own part that the inputs leave open,
and the named Review Note says why it reads as it does. A statement marked *(confirmed:
`products/tracker18/docs/trail/sdd/cycle-5.md` § 2.1)* is the CTO's draft of a part the CPO decides,
which a `companion-self-answer` run confirmed in the CPO's seat in that item of that file. Its
reasoning is in `products/tracker18/docs/trail/sdd/self_answer-5.md` § 2.1. A statement marked
*(decided: `products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1)* is a correction the PM raised from
downstream on 2026-11-21, after the change that built the two browser images landed, and the same
kind of run decided it in the CTO's seat. Its reasoning is in
`products/tracker18/docs/trail/sdd/self_answer-6.md` § 5.1. A statement marked *(folded:
`products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1)* follows the owner's ruling of 2026-11-23,
"Use WebKit.", which the PM raised from downstream and recorded in that item's answer slot, quoting
the owner. The calls that ruling left to this document are marked *(decided by the CTO; why,
RN-33)*. A statement marked *(decided: `products/tracker18/docs/trail/sdd/cycle-8.md` § 5.1)* is a
correction the PM raised from downstream on 2026-11-23, after the carried end-to-end tests landed,
and the same kind of run decided it in the CTO's seat. Its answer is a stand-in's, not the owner's,
and its reasoning is in `products/tracker18/docs/trail/sdd/self_answer-8.md` § 5.1. No statement
awaits a seat, so no companion is on disk beside this document, and this document is Settled
(RN-37). Its absence is the done signal, as it was at versions 2, 3, 4, 6, 7 and 8 (RN-20, RN-22,
RN-24, RN-29, RN-31, RN-35).

## Who decides what

The CTO writes every part of this document. The table below does not say who writes a part; it says
whose call the part is. A part the CPO or the CDO decides is still drafted by the CTO, best-effort,
from the inputs and any answers already in hand. A call that the inputs leave unsettled, or that the
draft needs that seat to confirm, reaches the document through an `SDD_open_issues.md` item carrying
`- **Seat:** cpo` or `- **Seat:** cdo`, and the answer is folded in on the skill's next round.

**The rule every row follows:** a part is decided by the seat that would have to be overruled for it
to be wrong. Where two seats would each be overruled about different clauses of one part, the part is
split by named clause and each clause names its seat. No part is shared — a shared row is an open
question in the shape of an answer.

| Part | Decided by |
|---|---|
| § 1 What this design must achieve | **CPO** |
| § 2 The shape, and what it was chosen over | **CTO** |
| § 3 The parts, and the seams between them | **CTO** |
| § 4 — runtime and deployment shape, instrumentation and failure visibility, identity, authorization, data protection | **CTO** |
| § 4 — the experience conditions the UXD binds on every surface | **CDO** |
| § 5 step 1 — the entries themselves | **CPO** |
| § 5 step 1 — that each entry is genuinely observable, not an architecture box | **CDO** |
| § 5 step 2 Strike the fragments | **CPO** |
| § 5 step 3 Separate dependency from preference | **CTO** |
| § 5 step 4 Size each one against a reached-when | **CPO** |
| § 5 step 5 Order by what each slice falsifies | **CTO** |
| § 6 *Slug*, *Delivers*, *Moves toward*, *Not in this slice* | **CPO** |
| § 6 *Rests on*, *Why here in the order* | **CTO** |
| § 6 *Reached when* — the behaviour observable in the running product | **CDO** |
| § 6 *Reached when* — the command and its result, and the artifact that must exist | **CTO** |
| § 6 *Traces to* — the PRD section | **CPO** |
| § 6 *Traces to* — the SRS `FR-n` / `NFR-n` / `DR-n` / `C-n` | **CTO** |
| § 6 *Traces to* — the UXD section | **CDO** |
| § 7 The order, and why | **CTO** |
| § 9 Trade-offs taken | **CTO** |
| § 10 Re-cut record | the seat whose ground moved — see below |
| § 11 Technical risks | **CTO** |
| § 12 — the PRD boundary | **CPO** |
| § 12 — the SRS boundary, and the downstream boundary | **CTO** |
| § 12 — the UXD boundary | **CDO** |
| *Open Questions* | **CTO** |

§ 8 is decided by nobody — it is left as written. *SDD Review Notes* names the seat whose call it was on every entry.

**§ 10 has no standing deciding seat, deliberately.** A re-cut is written when a cut meets a reality
that contradicts it, and the trigger says whose ground moved: a *Reached when* that cannot be met
belongs to whichever half failed; a slice that turned out to be a fragment is the CPO's, by § 5
step 2; no slice left that can be started is the CTO's, by step 3; an upstream change belongs to the
seat that owns that document. The CTO writes the record, and it names that seat as the one whose
call moved. A standing decider here would have one seat recording another's error as its own
verdict, which is how a correction stops being distinguishable from a drift.

**What each seat must not decide:** the CTO, whether a slice is worth delivering — that is product
value. The CPO, the architecture style, the data model and the seams. The CDO, product scope and the
technical order.

---

# Part A — What is being cut

## 1. What this design must achieve

tracker18 shows what Claude design can do with a whole working product. It is tracker17's task
tracker, with the same features and the same rules, rebuilt on the tracker18 design system so that
its surface carries depth, 3D, motion and effects (PRD § Purpose, § Core Features). A reader puts it
beside tracker17 and sees that only the surface changed (PRD § Why This). The showcase never costs a
person the product: what it shows stays readable, reachable and usable, for people who ask for less
motion too (PRD § Goals).

The design is scoped against the project's finish line, `system/projects/tracker18/finish_line.md`.
Done is the owner passing four bars on one run-through: **Works**, **Simple to set up**, **Simple to
read** and **Shows the design**. The finish line places publishing, an outside reader's trial and a
re-check on later releases outside done, and this design builds for none of them.

Five things were fixed before any choice below was made, and each bounds the design:

- **The features and rules are tracker17's, unchanged.** They are tracker17's PRD at version 9 and
  its SRS at version 8, carried under the same IDs, and tracker17's working code is the preferred
  starting point (SRS § 3.1, C-5). No part of this design re-decides a rule.
- **The reader reads all of it.** The code and tests must stay plain enough for the owner to judge
  simple on a cold read, and one feature must be traceable from the definition documents to its code
  and tests without searching (SRS NFR-9, NFR-10). Every part this design adds is a part the reader
  has to read. PRD § Risks names the surface's code as the first thing that could fail this bar.
- **Setup is at most three commands and ten minutes**, with no account, key or sign-up, and the
  tracker needs no network at any point (SRS C-2, C-7, FR-60).
- **One operator, one machine, nothing leaves it**, in three browsers. There is no hosting, no login
  and no outside service (SRS C-1, NFR-5, NFR-7). The supported browsers are the current release of
  Chrome, Firefox and, where the machine is a Mac, Safari (PRD § UX Notes, "Where people use it";
  SRS NFR-13). Edge is not among them (PRD § Out of Scope, Edge). Every automated check passes in
  the current release of Chrome and of Firefox, and in headless WebKit, the engine Safari is built
  on, run with no window, in place of the released Safari. No automated check runs in the released
  Safari, so the automated checks do not show what only the released Safari does. The owner's own
  pass/fail calls may still be made in it (PRD § Success Metrics, the paragraph on where an
  automated check passes; § Out of Scope, "Automated checks in the released Safari"; SRS NFR-11,
  NFR-16). The PRD at version 5 and the SRS at version 5 state that bar, on the owner's ruling of
  2026-11-23. *(confirmed at version 6: `products/tracker18/docs/trail/sdd/cycle-5.md` § 2.1; why,
  RN-26; the WebKit sentences folded: `products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1; why,
  RN-33)*
- **The design system sets the look and the motion, and the instance's limits hold over it.** Where
  the design system shows a move or a screen tracker17 does not have, tracker18 leaves it out (SRS
  C-9, FR-46). Every limit in `system/experience/visual_restrictions.md` and
  `system/experience/voice_restrictions.md` passes on every screen, in both themes, with reduced
  motion off and on (SRS NFR-15).

## 2. The shape, and what it was chosen over

**The shape taken is tracker17's rule core behind server-rendered pages, kept whole, with a surface
layer on top.** The task rules sit in one part that touches no disk, clock or network. Operator
actions apply them and save the result. One part turns browser requests into actions and builds each
whole HTML page. One part reads and writes the saved data. One module wires them. That is
tracker17's shape (tracker17's SDD § 2), and it carries over with its code. What tracker18 adds is
one part, the **surface**: the design system's tokens and the product's styles in CSS, every long
motion and every move drawn in CSS, the travel between lanes drawn as a cross-document view
transition between two whole pages, and one small script for what CSS cannot do. Every page carries
its whole state in its markup, so the script adds nothing a person needs to read or act.

**The forces the choice was weighed against**, each from this product's documents:

1. **Where change arrives.** The rules are pinned and finished (SRS C-5), so change arrives in the
   surface and nowhere else inside the finish line's horizon: in the pages, the styles, the motion
   and the two new saved fields (SRS DR-7). The PRD names the surface as where behaviour could drift
   (PRD § Risks). A shape that lets the surface change without touching the rules is what this
   product needs, and tracker17's shape already keeps the rules in a part no page imports.
2. **What the system talks to.** The browser, the machine's disk and the machine's clock, as in
   tracker17 (SRS § 5), plus two settings of the machine read through the browser: light or dark,
   and reduced motion (SRS § 5.1). The one edge that moved is the browser: three of them now, and
   what each can draw differs (SRS NFR-16). The suite reaches that edge through two libraries, one
   for the two released browsers and one for headless WebKit (§ 4 RT-4). That edge is where this
   design insulates.
3. **Judgment against plumbing.** The rules are a real body of judgment, and tracker17 already
   guards them in a core with no input or output. The surface is almost all presentation. The one
   rule set tracker18 adds is small: the two display choices and when a saved one is broken (SRS
   DR-7, DR-8). No new core is needed, and the small rule set joins the existing one.
4. **What must be replaceable.** Tests replace the clock and the saved-data part, as in tracker17
   (SRS AC-26, AC-9). The end-to-end harness must drive two released browsers and one headless
   engine build, through two driving libraries behind one port of the harness's own, exercised on
   every run (SRS NFR-11; § 4 TS-1). The way a move is drawn must have a fallback a browser that
   cannot draw it takes (SRS NFR-16), and Firefox exercises that fallback today (§ 4 MO-5).
5. **What the numbers force at run time.** One operator, one process, at most 1,000 tasks on one
   page (SRS NFR-1, NFR-7). Nothing argues for more than one process. The UXD's open question, a
   board of up to 1,000 slabs on a 3D stage within the one-second bar, is answered by the design
   language's floor-and-angle stage (DESIGN § Elevation & Depth) and checked by `first-board`'s bar.
6. **What a first slice could prove.** A board of slabs on the stage, built on carried code, in the
   shipped fonts, driven in three legs, exercises the surface layer, the asset serving, the fonts
   and the three-leg suite at once. That is `first-board` in § 6.
7. **What being wrong costs.** Stated per row below and in the closing paragraph.

| Shape | Right when | Wrong when | Taken? |
|---|---|---|---|
| **tracker17's core and pages, kept whole, with a surface layer**: CSS for every token, long motion and move; cross-document view transitions for the travel; one script for pointer-driven motion, the entrance's skip, the burst and the departing mark | The rules are finished and the surface is where change arrives (force 1). Pages appear whole and do not update themselves (UXD UX-I8, UX-I9). The design asks for motion CSS alone cannot drive: a stage that turns toward the pointer, an entrance that ends at the first input, a burst on one canvas (UXD UX-I10, UX-I11; DESIGN § Motion). It also needs the page being left to name the slab departing at the press (§ 4 MO-4). | The design asked for nothing pointer-driven and no skip, so the script would be a part with no job. Or pages had to change in place, so whole-page moves could not carry the experience. | **yes** — forces 1 and 3 keep tracker17's shape, and the four jobs above are what adds the script |
| **tracker17's shape exactly, with no script in any page** (tracker17's SDD § 4 EX-2, § 9 TO-2) | No motion follows the pointer, nothing has to end at the operator's first input, no effect needs a canvas, and every supported browser focuses a pressed button. It would win here if the CDO dropped the pointer tilt, the sheen, the magnet, the skip and the burst, and Safari focused a button on a click. | The UXD and the design language require all five (UXD UX-I10, UX-I11; DESIGN § Motion, § Components). CSS reacts to hover and focus and to nothing else: it cannot read the pointer's position, detect the first input, or draw particles. Nor can it name the pressed slab in a browser that does not focus a button on a click (§ 4 MO-4; RN-18). | no — force 1: the surface's own requirements need a script, and a page that cannot meet them is not the surface the PRD asks for |
| **A browser application over a local data interface**: the page fetches data and draws the board itself | Pages must change without a reload: live updates, drag and drop, a travel that continues from mid-air on a second press. It would win here if the UXD asked for any of them. | Pages do not update themselves and each appears whole (UXD UX-I8, UX-I9). The product exposes no programmatic interface (SRS § 5.2). It adds a second state to keep in step, an interface between the two, and a body of code the reader has to read (SRS NFR-10). | no — forces 1 and 3, and § 1: it rebuilds what is finished and makes the product harder to read for no UXD entry |
| **Whole pages with script-driven travel**: a script measures the slab before the move, keeps its position in the browser, and animates it on the next page | Every supported browser must draw the travel the same way today, and the second press must redirect the slab from mid-air. It would win here if the design language asked for either; DESIGN § Motion at version 4 asks for the opposite, the next travel starting from the lane the slab landed in (its RN-24). | The slab's position has to survive a page load, so the browser holds state between requests, which tracker17's shape forbids (tracker17's SDD § 4 RT-7), and the script becomes the thing that draws the signature move. A browser that cannot draw a view transition today draws one tomorrow with no change here. | no — force 4: the fallback a view transition gives costs nothing, and the browser state it avoids is the cost § 9 TO-2 names |
| **Partial-page updates**: the page fetches a fragment and swaps it in place after each action | Some actions should not reload the page, and a server-rendered fragment is cheaper than a whole page. | A page appears whole or not at all, and pages do not update themselves (UXD UX-I8, UX-I9). The browser's back, forward and reload must work on every page (UXD § 4). | no — § 1 and force 1: the UXD rules it out, and it adds the interface the shape above adds |

**Where this product falls.** tracker18 has finished rules, a surface where every change arrives,
and one edge that moved: three browsers whose drawing differs. The shape taken keeps the core and the
pages as they are, puts everything that can change in one part, and insulates against the one edge
that moved. Every move has a form a browser that cannot draw it takes, and the harness reaches all
three legs through one port of its own, whichever library stands behind each (§ 4 TS-1).

**What undoing it would take.** Removing the surface layer is cheap: it is one directory and the
page builders in `web`, and no rule depends on it. Dropping the script costs the pointer-driven
motion, the entrance's skip, the burst and the departing mark, so the travel and the theme
cross-fade take their MO-5 form in every browser; nothing else changes, because the pages are
complete without it (§ 4 MO-3). Replacing the view transitions with script-driven travel is the one reversal with a
cost, and § 9 TO-2 states it. Replacing either browser-driving library costs that library's adapter in the end-to-end harness
and nothing above it (§ 9 TO-3).

## 3. The parts, and the seams between them

**The parts.**

| Part | Lives in | Owns | Must not own |
|---|---|---|---|
| `domain` | | The rule core, as the directory `domain/` at the product root, as tracker17's SDD § 3 states it. tracker18 adds one module, `domain/display.py`: the two display choices as values, a theme pick that is none, `night` or `day`, and a motion setting that is `playing` or `paused`, their defaults, and the typed refusal for a saved value outside those (SRS DR-7, DR-8). | Any input or output: no file, no clock, no network, no HTML, no CSS. Any import of another part. Any wording shown to the operator. Any knowledge of the machine's light or dark or reduced-motion setting, which only the browser holds. |
| `application` | | The operator's actions, as the directory `application/`, as tracker17's SDD § 3 states it. tracker18 adds two actions: pick a theme, and set motion to playing or paused. Each saves the whole new state and only then makes it current (§ 4 SD-2, carried). It answers what a page needs to show, the two saved display choices included. | Any rule of its own. Any HTML, CSS or request detail. Any knowledge of how or where the state is saved. Any import of `web`, `surface` or `persistence`. |
| `persistence` | | The saved data, as the directory `persistence/`, as tracker17's SDD § 3 states it: where the file is, its format, reading it once at start, writing it whole and atomically, and the lock that lets one running tracker use a location. The file holds the two display choices with the rest of the state (SRS DR-7). | Any data rule: it builds the state through `domain`'s constructors and reports their refusal as unreadable data, a broken display choice included (SRS DR-8). Any decision about what happens when data is unreadable. Any import of `application`, `web` or `surface`. |
| `web` | | The browser interface, as the directory `web/`, as tracker17's SDD § 3 states it: listening on the loopback address, the check every request passes first, the addresses of pages and actions, reading form fields, calling one `application` action per request, and building each whole HTML page. tracker18 adds: building the board, the slabs, the lanes, the display controls and every other component as markup in the vocabulary `surface` reads (`SM-8`); writing the saved display choices onto the page's root element; and serving the surface's files at addresses under `/surface/`. | Any rule. Any style, animation or script of its own: it writes markup and nothing that draws. Any access to the saved data or the clock. Any state kept between requests. Any import of `surface`'s files as code: it serves them as bytes. |
| `surface` | `web/surface` | What the browser draws and moves, as the directory `web/surface/`: the design system's `tokens.css`, copied; the product's one stylesheet, `tracker18.css`, holding every component's style, every long motion, every move, the view transitions, the two themes, the reduced-motion forms and the stilled forms; the one script, `motion.js` (§ 4 MO-3); and `fonts/`, holding the three type families as shipped, with each family's copyright notice and licence beside its files (SRS FR-60, FR-61). It owns the markup vocabulary `web` writes to: the attribute names, class names and transition names (`SM-8`). | Any rule, any wording, any fetch, any storage, and any change to what a page says about the operator's work (§ 4 MO-3). Any value not in the design language: every colour, duration, depth and type level is `DESIGN`'s, through `tokens.css`. |
| `main` | | The composition root, as `main.py` at the product root, as tracker17's SDD § 3 states it. It builds the other parts with tracker18's address, its saved-data location and the real clock, chooses between the normal tracker and the page for unreadable data, and writes the start messages to the console. | Any rule, page, style or file format. It is the only module that names a concrete `persistence` or `web` class. |

**The units.** One row per *distinct* value in `Lives in` above — no more, no fewer.

| Unit | Language | Kind |
|---|---|---|
| | `Python` | `package` |
| `web/surface` | `JavaScript` | `directory` |

Five parts sit at the product root, so `Lives in` is empty on their rows and the first unit is the
product root itself, a Python package as tracker17's is. Its frame places `main.py`, `errors.py`,
`pyproject.toml`, `uv.lock` and `tests/` there. `errors.py` holds the single base error every typed
error derives from. The second unit, `web/surface`, is a directory of files the browser reads and
Python never imports: CSS, one JavaScript file, and font files. The JavaScript packet governs the
script, so the row names JavaScript. It takes `directory` for its Kind because nothing is built from
it: the browser reads the files as they stand.

Two folders sit at the product root outside both units, and neither takes a unit row. `.behave/` is
the Behave scenario folder, which NFDR QC-1 already places there. `images/` holds the build
definition for each of the two browser images, `images/chrome/Dockerfile` and
`images/firefox/Dockerfile`, and the one bash command that builds them, `images/build.sh` (§ 4
RT-4). Both are setup tooling for the end-to-end suite and no part of the tracker. The root unit's
frame does not place `images/`. The frame is the Python packet's layout for a package root, and a
folder of two image build definitions and one shell command is not in that layout. No part lives in
`images/`, so the units table keeps its two rows. `images/` holds no Python module, so the root
listing test that checks the parts passes with it there *(decided:
`products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1; why, RN-30)*.

Every language a unit row names must be on the project card's `Languages:` line, and the card may
name a language no unit row carries. The card reads `Python, JavaScript, Shell`. `Python` and
`JavaScript` are the two units' languages, and the owner set them *(confirmed:
`products/tracker18/docs/trail/sdd/cycle-1.md` § 1.1; why, RN-6)*. `Shell` is for `images/build.sh`,
which the shell packet governs and which no unit row carries *(decided:
`products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1; why, RN-30)*. The card read
`Python, JavaScript` when this revision was written, on 2026-11-21. A `product-card` run writes the
card, as it did for the first two languages, and this document does not edit it.

**The seams.** Each names what crosses and which side owns the contract.

| Seam | What crosses | Owner of the contract |
|---|---|---|
| `SM-1` `web` ↔ `application` | As tracker17's SDD § 3 states it, plus: inward, the two display-choice actions with their plain values; outward, the saved display choices a page writes onto its root element. No HTML and no request object crosses. | `application` |
| `SM-2` `application` ↔ `domain` | As tracker17's SDD § 3 states it, plus the display choices as values `domain/display.py` defines. | `domain` |
| `SM-3` `application` ↔ `persistence` | As tracker17's SDD § 3 states it. The whole state, the display choices included, crosses inward; confirmation or failure crosses outward. | `application` |
| `SM-4` `persistence` ↔ `domain` | As tracker17's SDD § 3 states it, plus: a saved display choice is handed to `domain/display.py`'s constructor, and its refusal is reported as unreadable data (SRS DR-8). | `domain` |
| `SM-5` `main` ↔ `persistence` | As tracker17's SDD § 3 states it. | `persistence` |
| `SM-6` `main` ↔ `web` | As tracker17's SDD § 3 states it, with tracker18's own address (§ 4 RT-5). | `web` |
| `SM-7` `main` ↔ `application` | As tracker17's SDD § 3 states it. | `application` |
| `SM-8` `web` ↔ `surface` | Inward to `surface`: markup in its vocabulary. The root element's `data-theme` attribute, present only when a theme is picked, and `data-motion` attribute, present only when motion is paused (§ 4 DC-1); the `data-page` attribute naming the page; each component's class names as `DESIGN` § Components names them (`slab`, `lane-header`, `pause-control`, `theme-segment`, …); each slab's `data-status` and `data-priority`; the marker on a slab the last action moved; and the addresses `web` serves the files at, `/surface/<file>`. Outward to `web`: nothing. `surface` never writes markup and never calls `web`. | `surface` |

**The direction of dependence.** `web` imports `application`. `application` imports `domain`.
`persistence` imports `domain`. `main` imports all four Python parts. `domain` imports no other
part, and no part imports `main`. Every Python part may import `errors.py`. `surface` is imported by
nothing and imports nothing: `web` serves its files as bytes, and the browser reads them. The four
layers of `<CORE>/doctrine/engineering/arch_defaults.md` § The four layers stand as tracker17's SDD
§ 3 names them, and `surface` is an adapter's asset: it sits with `web` and touches nothing but the
browser.

**What the system holds.** The whole of what tracker18 keeps is one value, the *tracker state*, made
of the five things tracker17's SDD § 3 names, project, task, comment, assignee list and operator name
(SRS DR-1 to DR-5, carried), plus one more:

- **Display choices** (SRS DR-7): one theme pick, none until the operator picks and then `night` or
  `day`, and one motion setting, `playing` until the operator pauses and then `paused`. They are two
  fields of the one state and are saved in the one file with it, so setting the saved data aside
  resets them (SRS FR-44) and every browser on the machine shows the same choices (DR-7). A saved
  value outside those makes the whole saved data unreadable (DR-8; § 4 SD-5, carried). They say
  nothing about any person (SRS NFR-6).

## 4. What every slice inherits

Each condition below binds every slice in § 6. Each names the requirement it serves, and each is
written so that a slice breaking it could be named.

**What is carried.** The conditions below hold as tracker17's SDD § 4 states them at version 23,
reading "tracker17" as "tracker18" and "`products/tracker17/`" as "`products/tracker18/`", except
where this section restates one under the same ID: RT-1, RT-2, RT-6 to RT-11; SD-1 to SD-6;
OB-1 to OB-4; SEC-1, SEC-2, SEC-4; TS-2, TS-5, TS-6; EX-1, EX-3 to EX-9, EX-11 to EX-14. A review
note or trail path inside a carried condition names tracker17's own. Each of them binds every slice
here as it bound tracker17's. The conditions below are restated or new *(why, RN-1)*.

### The runtime and how it is started — CTO

- **RT-3** *(restated)*: **The tracker runs on macOS and Linux, and Windows is not supported.** As
  tracker17's RT-3, with its two pointers landing in this document. Only macOS is checked: the
  owner's machine is macOS (tracker17's SDD § 11 R-9, where `uname -s` printed `Darwin` on
  2026-10-06), and nothing in the finish line's check runs the tracker or its suite on Linux (§ 11
  R-10). Linux stays named because the tracker needs no code of its own for it. The tracker runs on
  any Linux with Python 3.11 or later. The end-to-end suite runs on fewer Linux systems than the
  tracker, and RT-4 says which. Nothing is built or tested for Windows. An unsupported operating
  system is a missing prerequisite, and UXD UX-F1 gives that failure to the setup instructions.
  Their prerequisites section names macOS and Linux, says the tracker has been checked on macOS
  only, and says Windows is not supported. The tracker itself checks no operating system and carries
  no message for one. *(serves SRS FR-4, FR-44)* *(decided:
  `products/tracker18/docs/trail/sdd/cycle-2.md` § 2.1; why, RN-21)*
- **RT-4** *(restated)*: **Only the tests have dependencies, and each is fixed to an exact
  version.** As tracker17's RT-4, with the browser-driving libraries and the browsers changed. The
  suite's `dev` group in `pyproject.toml` pins pytest, ruff, mypy, `selenium` and `playwright`, and
  `uv.lock` locks them. The end-to-end layer has three legs (TS-1). Two drive released browsers
  through WebDriver, which each browser's own driver speaks, with Selenium's Python bindings. The
  third drives headless WebKit, with Playwright's Python bindings. **Chrome and Firefox run in
  containers**, from images built on the machine at setup. One command, run with the network on, builds both. Each build starts from a
  base image named by an exact tag committed in the repository, which SRS C-8 fixes and a change
  moves. It installs the vendor's current Linux release of the browser from the vendor's signed
  package repository, with the driver of the same release: Chrome for Testing's chromedriver for
  Chrome, and the geckodriver release that supports that Firefox. A build that cannot pair the
  browser with a matching driver fails and leaves the previous image in place. Which base image,
  Selenium's own at a dated tag or a plain Linux image, is `development-design`'s choice. A run
  never builds or pulls. A leg whose image is not built fails, naming the build command. The browser
  is current on the day its image was built, not on every later day: the run's release line (TS-1)
  names what each leg drove, and the operator re-runs the build to catch up. So SRS NFR-11 is met as
  it reads, by an operator who rebuilds before the run. The browsers and their drivers stay outside
  SRS C-8, as the operator's installs did under this condition's earlier form. The driver fetch,
  `tests/e2e/fetch_drivers.py`, the driver cache under the home folder, the driver manager's offline
  switch and the vendors' Linux install pages leave the design. **The WebKit leg runs on the machine
  itself, not in a container, from the WebKit build the pinned Playwright release bundles.**
  Playwright builds its own WebKit from WebKit's main branch, with its own patches, and runs it with
  no window. It does not drive the branded Safari, and nothing here does (SRS NFR-11;
  `https://playwright.dev/python/docs/browsers`, read 2026-11-23). One setup command,
  `uv run playwright install webkit`, run with the network on, fetches that build into Playwright's
  browser folder under the home: `~/Library/Caches/ms-playwright` on macOS, `~/.cache/ms-playwright`
  on Linux, or the folder `PLAYWRIGHT_BROWSERS_PATH` names (the same page, "Managing browser
  binaries"). The folder is the machine's, not the copy's, as the driver cache was under this
  condition's earlier form: a second copy on the same machine fetches nothing, and a fresh machine
  fetches once. The pin fixes the build, because each Playwright release runs one set of browser
  builds (the same page: "Each version of Playwright needs specific versions of browser binaries to
  operate"). So SRS § 5.3's rule holds as it reads: the build arrives with a declared dependency,
  and C-8 fixes it through `playwright`'s pin. NFR-11 asks for no particular WebKit release, so a
  run never fetches, and the build moves only when a change moves the pin. A leg whose build is not
  in the folder fails, naming the install command. Playwright's release notes name the WebKit each
  release bundles, so the pin says which WebKit the suite drives before any run. The pin is chosen
  at the first slice from the release current then. Playwright's Python package stood at 1.65.2,
  released 2026-11-14, on its index as read 2026-11-23 (`https://pypi.org/project/playwright/`),
  and the 1.65 release's notes list WebKit 27.2 (`https://github.com/microsoft/playwright/releases`,
  v1.65.1, read the same day). On a Mac the leg runs the build Playwright's own page says to run
  "for the closest-to-Safari experience" (the browsers page above). So the Mac, where the gate runs,
  is where this leg stands in for Safari most closely. On Linux the build needs system libraries
  the distribution does not ship by default, and the same one-time step fetches them. For Linux the
  instructions give `uv run playwright install --with-deps webkit` in place of
  `uv run playwright install webkit`. They say that the command runs the distribution's package
  manager and asks for administrator rights, and that the tracker and `uv run pytest tests/` need
  none of this, as tracker17's SDD § 4 RT-4 has them say of Chromium. Those libraries are the operating
  system's, as Python is, and are not declared dependencies under C-8. The WebKit leg runs where the
  pinned library does. For `playwright==1.65.2` that is macOS 14 or later, and Debian 12 or 13 or
  Ubuntu 22.04, 24.04 or 26.04 on x86-64 or arm64 (`https://playwright.dev/python/docs/intro`,
  "System requirements", read 2026-11-23). The list is the pin's and moves only when the pin does.
  The gate tool's empty home already carries Playwright's browser folder across, by setting
  `PLAYWRIGHT_BROWSERS_PATH` to where the folder resolves on the machine
  (`<CORE>/tools/empty_home.py` version 1.2.0, `toolchain_dirs`). The shared testing rule already
  reads that folder as toolchain, on a ground of its own apart from the end-to-end exception
  (`<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test reads nothing of the
  machine it runs on*, its last two paragraphs). So the WebKit leg asks nothing of shared core, and
  § 11 R-11 stays about the two image-started legs alone. `safaridriver`, `safaridriver --enable`,
  the released Safari and the two claims about its driver leave the design. **The suite's
  prerequisites beyond uv are two.** The first is a container runtime that runs Linux images for the
  machine's own architecture, asks for no account (SRS C-2), and answers the Docker Engine API at
  one socket. The second, on Linux only, is the WebKit build's system libraries, which the install
  command above fetches. That socket is the one `DOCKER_HOST` names, or, when `DOCKER_HOST` is
  not set, `/var/run/docker.sock`. That is the owner's answer of 2026-11-20
  (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2), which ADR-0008 § Decision and
  NFDR QC-88 carry. A machine whose runtime offers no such socket makes one, and the instructions say
  how; the step's wording is the FDR's, raised on `products/tracker18/docs/fdr_open_issues.md` § 3.1
  for the Principal PM. The gate tool's empty home needs no change for it: `<CORE>/tools/empty_home.py`
  version 1.2.0 moves `HOME`, drops the `XDG_*` folders and passes `DOCKER_HOST` through, and neither
  socket path is under the home. **The build command reaches the runtime the same way the run
  does**, so the two images land in the store of the runtime that answers at that socket. This
  condition is the CTO's own, added because the owner's answer and ADR-0008 leave it open. A client
  that resolves its own context can build into a different runtime than the one the run reaches. On
  the owner's Mac the client's context pointed at a runtime that was not running while
  `/var/run/docker.sock` answered (ADR-0008 § Context, read 2026-11-20). A run whose images are not
  in that store fails, naming the build command, as this condition already says. The runtime is the
  operator's install and not a declared dependency, so SRS C-8 does not reach it, as it did not
  reach the browsers before. The
  instructions' test section names the runtime and its socket, the build command, and the WebKit
  install command with its Linux form. It says that the build command is run again to bring a
  browser up to its vendor's current release. It says that the end-to-end run names the release of
  Chrome and of Firefox and the WebKit build each leg drove (SRS FR-44), and how a machine whose
  runtime offers no such socket makes one. They name no driver fetch, no driver cache, no
  `safaridriver` and no Edge. **On Linux the Chrome and Firefox legs run wherever such a runtime runs
  amd64 or arm64 Linux images, and the WebKit leg runs where the pinned library does.** The WebKit
  leg runs on every machine the suite runs on, a Mac or not (SRS NFR-11). The dated list of four Linux families
  and the vendors' pages are gone from this condition, and arm64 Linux joins the bound, because Edge
  was what kept it out. Both vendors' Linux package repositories serve amd64 and arm64, as the
  answering run recorded on 2026-11-20 (`products/tracker18/docs/trail/sdd/self_answer-3.md`
  § Sources re-read): Chrome 158.0.8127.36-1 on both, Firefox 160.0.1 on both, a chromedriver for
  `linux64` and `linux-arm64` at 158.0.8127.36, and geckodriver 0.37.1 for `linux64` and
  `linux-aarch64`. Everything in this condition is the suite's, so SRS C-7's bound on the tracker's
  setup is untouched; the minutes a build takes are the suite's setup, not the tracker's.
  *(serves SRS C-2, C-8, NFR-11, NFR-13, FR-44)* *(confirmed: `products/tracker18/docs/trail/sdd/cycle-1.md`
  § 2.1; why, RN-4; the Linux bound decided: `products/tracker18/docs/trail/sdd/cycle-2.md` § 2.1;
  why, RN-21; the images and the browser set decided: `products/tracker18/docs/trail/sdd/cycle-3.md`
  § 5.1; why, RN-23; the socket and the build command's reach decided:
  `products/tracker18/docs/trail/sdd/cycle-4.md` § 5.1; why, RN-25; the WebKit leg folded:
  `products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1, with the library, where the leg runs and how
  its build is fetched decided by the CTO; why, RN-33)*
- **RT-5** *(restated)*: **The tracker listens on one loopback address and on no other.** The
  address is `127.0.0.1:8018`, fixed in one constant, `ADDRESS` in `main.py`. It differs from
  tracker17's `127.0.0.1:8017`, so both run at once (SRS FR-42). `main` passes it to `web`, so a test
  can start a tracker on another port. *(serves SRS FR-2, FR-3, FR-42)* *(why, RN-5)*
- **RT-12: The saved data is one file in `data/` under tracker18's product root.** That is SD-6,
  carried, and it is what keeps tracker18's saved data its own: the location is worked out from
  where tracker18's code is, so it is never tracker17's, and tracker17's one-running-tracker lock
  never reaches it (SRS FR-43). *(serves SRS FR-43, FR-6)*

### The surface — CTO

- **SF-1: Every value the browser draws comes from the design language, through `tokens.css`.**
  `web/surface/tokens.css` is the design system's file, copied as it stands, and `tracker18.css`
  reads every colour, duration, easing, depth, angle, blur, shadow, glow, radius, spacing and type
  level from it as a custom property. No other stylesheet exists, and no style attribute is written
  into a page. A value that is a number per element, a tower's height, is carried as one class per
  whole percent of the plate's height, and the number under the tower carries the exact value
  (DESIGN § Components, the towers). A slab's lane is its `data-status`, read by an attribute
  selector into `grid-column` (DESIGN § Layout). *(serves SRS FR-45, C-9; UXD § 9)* *(why, RN-7)*
- **SF-2: The surface's files are served by `web` from `web/surface/` at `/surface/<path>`, and a
  page refers to nothing anywhere else.** The stylesheet is linked in the page's head before any
  content, so the page is drawn in its styles from its first frame (SRS FR-63). The script is loaded
  with `defer`. The fonts are declared with `@font-face` rules whose sources are the shipped files,
  with `font-display: block`, and every font stack in `tracker18.css` names the one shipped family
  and no fallback (FT-1). *(serves SRS FR-60, FR-62, FR-63, NFR-5)*
- **SF-3: The page's source order is the reading order.** The board's slabs are one list in the
  board's sort, placed into lanes by CSS grid without reordering (DESIGN § Layout). The display
  controls are last in the source and placed by grid area. No element carries a `tabindex` above 0.
  *(serves SRS NFR-12, FR-56; UXD UX-I6, UX-I14)*

### Motion — CTO

- **MO-1: Every long motion is a CSS animation on an element `tracker18.css` names, and it has a
  still form.** The six long motions are DESIGN § Motion's table: the ambient ground's lights, the
  floor's sway, the tower plate's turn, the turning arc, the overdue breath and the focused field's
  beam. Each is stilled, to the still form that table gives it, by two selectors and nothing else:
  the root's `data-motion="paused"` attribute (DC-1) and the `prefers-reduced-motion: reduce` media
  query. Stilled means the animation is removed and the still form is drawn, never a frame frozen
  mid-way, so a stilled overdue border is solid `alarm` and a stilled beam is a solid ion ring (SRS
  FR-51, FR-53). A slice that adds a long motion adds its row to that table and its still form to
  both selectors. *(serves SRS FR-49, FR-51, FR-52, FR-53, FR-54; UXD UX-I12, UX-I13)*
- **MO-2: Every move is a CSS transition or animation, or a view transition, and ends within five
  seconds.** The moves are DESIGN § Motion's table. An entrance ends within 1.5 seconds however long
  the board, by capping the stagger at the tenth sibling with `nth-child` selectors. A move animates
  `transform` and `opacity`, and `filter` or `box-shadow` only on one small element. No move changes
  layout on the stage. Under reduced motion every move is replaced by an opacity fade of at most
  `dur-fast`, or by nothing. *(serves SRS FR-50, FR-54; UXD UX-I10, UX-I13)*
- **MO-3: One script, `web/surface/motion.js`, and it adds nothing a person needs.** It does eight
  things and no ninth: turns the floor toward the pointer and tips a slab, within the angles
  DESIGN § Elevation & Depth sets; positions a slab's and a button's sheen at the pointer; leans a
  button toward the pointer; draws a ripple from a press; draws the burst on one canvas after a saved
  move to `done`; ends a page's entrance at the operator's first input by setting one attribute on
  the root that the stylesheet reads; and skips a running view transition at the first input so the
  live page takes it (MO-4). The eighth marks the slab whose move form is being submitted, or the
  theme segment whose form is, as departing: it sets one attribute on it at the form's `submit`
  event, which `tracker18.css` reads into the transition name (MO-4). It reads the machine's
  reduced-motion setting and does nothing that moves while it is on. It reads `data-motion` and lets
  paused motion stay paused. It makes no request, stores nothing in the browser, changes no text, and
  changes nothing a page says about the operator's work. With the script absent the page is whole and
  every function works: the stage rests at `tilt-rest`, no sheen or magnet plays, the entrance plays
  to its capped end, and a move to `done` shows the word "Done." and the go border with no burst.
  Nor is a travel or a theme cross-fade drawn then, because nothing names the departing element, so
  the slab appears in its new lane in MO-5's form. *(serves SRS FR-55, NFR-10; UXD UX-I8, UX-I9, UX-I11;
  `system/experience/visual_restrictions.md`, `effects-never-block`)* *(the departing mark decided
  by the CTO; why, RN-3, RN-17, RN-18)*
- **MO-4: The travel is a cross-document view transition, and input reaches the live page while it
  runs.** Both pages opt in with `@view-transition { navigation: auto }`. The root element carries
  no transition name, so a navigation does not cross-fade the whole page. The slab the script marked
  as departing on the page being left (MO-3) and the slab the landing page marks as the one the last
  action moved share one transition name. So the browser draws the first as travelling to the
  second's place, rising to `z-4` at mid-flight (DESIGN § Motion, Travel). The mark is set at the
  move form's `submit` event, so a pointer press and a keyboard press name the slab alike. That holds
  in Safari too, which does not focus a button on a click
  (`https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button`, § Clicking and
  focus, read 2026-11-17). Each lane's count carries its own
  transition name, and its old and new snapshots roll over `dur-base`, delayed by `dur-slow`, so the
  count changes as the slab lands. The `::view-transition` pseudo-element is given
  `pointer-events: none`, so a press during the travel reaches the live landing page, which already
  shows the task's new status and the moves it allows; the press acts on the saved state and starts
  the next travel from the slab's landing place (UXD UX-F4, UX-I11). The script also skips the
  running transition at that press (MO-3), so nothing drawn stands between the operator and the
  page. The theme change is the one navigation that names the root. When the script marked a theme
  segment as departing on the page being left, and the landing page marks the theme as changed, the
  whole page cross-fades over `dur-base` (UXD UX-F13). Under reduced motion a navigation plays a root
  cross-fade of at most `dur-fast` and nothing else moves. *(serves SRS FR-50, FR-55; UXD UX-F4,
  UX-I10, UX-I11)* *(confirmed: `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.2; the departing
  mark decided by the CTO; why, RN-8, RN-18)*
- **MO-5: A browser that does not draw view transitions shows the reduced-motion form of the
  move.** The landing page marks the slab the last action moved, and `tracker18.css` fades that slab
  in over `dur-fast` from its first frame, so a browser that ignores `@view-transition` shows the
  slab appearing in its new lane with a short fade, as UXD UX-I13 asks (SRS NFR-16). Firefox is that
  browser today: cross-document view transitions are drawn by Chrome from release 126 and
  Safari from 18.2, and not by Firefox, which draws same-document transitions from release 144
  (`https://developer.chrome.com/docs/web-platform/view-transitions/cross-document`, read
  2026-11-17). When Firefox draws them, it draws the travel with no change here. The WebKit leg is
  expected to draw them, because Playwright builds its WebKit from WebKit's main branch (§ 4 RT-4),
  which is past the WebKit Safari 18.2 shipped. `slab-travel`'s travel tests check it, and a WebKit
  leg that draws none takes Firefox's path here, which § 11 R-5 names. The theme change
  takes the same form there: the page changes theme with no cross-fade, which is one change of
  brightness and no flash (UXD UX-A10). *(serves SRS NFR-16; UXD UX-I13)* *(confirmed:
  `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.2; why, RN-8, RN-19)*

### The display choices — CTO

- **DC-1: A page opens with the saved display choices in effect, carried on its root element.**
  `web` writes `data-theme="night"` or `data-theme="day"` on the root when a theme is picked, and
  no `data-theme` when none is. It writes `data-motion="paused"` when motion is paused, and no
  `data-motion` when it is playing. `tokens.css` keys both themes on `data-theme`, as the design
  system does, and `tracker18.css` adds one rule: with no `data-theme`, the root takes Day's tokens
  under `prefers-color-scheme: light` and Night's otherwise, so an unpicked theme follows the
  machine's setting without a reload, and a machine with no setting shows Day (SRS FR-58). Because
  the stylesheet is in the head (SF-2), no other theme shows before the page is drawn, and no long
  motion plays while paused (SRS FR-63). *(serves SRS FR-52, FR-57, FR-58, FR-59, FR-63; UXD
  UX-F12, UX-F13, UX-S11)* *(why, RN-9)*
- **DC-2: Each display control's words are complete strings `web` writes, and the strings the
  machine's settings choose between are both in the page.** The pause control's label and name for
  the saved setting are `CONTENT` § Message patterns, Display controls'. Where the machine's
  reduced-motion setting changes the label, `web` writes both the playing form and the reduced form,
  and `tracker18.css` shows one of them under `prefers-reduced-motion` and hides the other with
  `display: none`, which also removes it from the accessible name. The theme caption works the same
  way while no theme is picked: both machine-following captions are written, and `prefers-color-scheme`
  shows one. Once picked, one caption is written. A control's accessible name is its own text, the
  visible label and a visually hidden continuation, so the name contains the label (UXD UX-A5).
  *(serves SRS FR-48, FR-59; UXD UX-S11, UX-A5)* *(why, RN-9)*
- **DC-3: A display choice is a form submission, saved like every action, and the page it lands on
  opens at the control pressed.** The press is a `post` form (RT-8, carried), `application` saves
  the whole state (SD-2, carried), and the redirect lands on the same page address with the pressed
  control as the place the page opens at (RT-9, carried). The control's new name is then what
  assistive technology reads, without a line and without focus moving elsewhere (UXD UX-A5; CONTENT
  § Message patterns, Display controls). A save that fails shows UX-I5's message beside the control
  and leaves the choice as it was. Two browsers that change the same choice in turn each save the
  whole state, so the change saved last is the one kept (SRS FR-64). *(serves SRS FR-52, FR-59,
  FR-64; UXD UX-F12, UX-F13, UX-I4, UX-I5)* *(why, RN-10)*
- **DC-4: The page for unreadable saved data carries neither attribute and neither control.** It is
  built by `web`'s unreadable-data site with no `data-theme` and no `data-motion`, so it follows the
  machine's light or dark setting and honours its reduced-motion setting by DC-1. It carries no
  pause control and no theme control, and `tracker18.css` holds its ambient lights still by its
  `data-page` value, so nothing on it is still moving five seconds after it started (SRS FR-63; UXD
  UX-F11, UX-S9). *(serves SRS FR-48, FR-57, FR-59, FR-63, NFR-15)*

### The fonts — CTO

- **FT-1: The three type families are files inside the copy, served only from the tracker.**
  `web/surface/fonts/` holds Unbounded, Manrope and JetBrains Mono in the weights DESIGN
  § Typography names, as the files are distributed under the SIL Open Font License 1.1, unmodified.
  Each family's directory holds the font files, the family's copyright notice and its `OFL.txt`
  (SRS FR-61). The files are not converted to another format, so no question of a modified version
  under the licence arises. `tracker18.css` declares each with `@font-face` whose `src` is a
  `/surface/fonts/` address, and no font stack names a second family, so every character a shipped
  family carries is drawn in it or the face fails to load, and never falls back unseen. *(serves SRS
  FR-60, FR-61, FR-62)* *(why, RN-11)*
- **FT-2: Text the tracker itself writes uses only characters the three families carry.** The
  wording is `CONTENT`'s, and the test below holds it: an end-to-end test reads every text node the
  tracker writes and checks each character against the families' coverage. *(serves SRS FR-62)*

### Identity, authorization and data protection — CTO

- **SEC-3** *(restated)*: **No part opens an outbound connection, and no page refers to an address
  outside the tracker.** Every page is served with a policy that tells the browser to load only
  from the tracker's own address: `default-src 'self'; script-src 'self'; style-src 'self';
  font-src 'self'; img-src 'self'; form-action 'self'; frame-ancestors 'none'`. The one script is
  a file at the tracker's address and no script is inline. No style is inline (SF-1). The policy
  travels as a response header on every response. An integration test reads the directive from the
  header of every page. *(serves SRS NFR-5, NFR-4, FR-60)* *(changed from tracker17's SEC-3, which
  allowed no script; why, RN-3)*

### Tests and the trace — CTO

- **TS-1** *(restated)*: **Every slice is built test-first and leaves all three layers passing, in
  all three legs.** Unit tests cover `domain` with no file and no clock. Integration tests cover
  `persistence` against real files, and `web` with `application` in one process with no socket.
  End-to-end tests, under `tests/e2e/`, drive three legs against a tracker started by `main` on a
  location and a port of the test's own. The legs are the released Chrome and the released Firefox
  through WebDriver, with Selenium, and headless WebKit through Playwright's own protocol (RT-4). `uv run
  pytest tests/e2e/` runs every test that drives a browser once in Chrome, once in Firefox and once
  in WebKit, and a test that drives no browser once (SRS § 8, its first rule), on every machine the
  suite runs on; no leg is conditional on the machine being a Mac. The mechanism is the harness's
  `browser` fixture in `tests/e2e/conftest.py`, which is session-scoped and takes one parameter per
  leg. A test that asks for it is collected once per leg, and a test that does not is collected once
  with no browser id. On 2026-11-23 two tests are of the second kind: `test_start_command.py`'s one
  test, which starts the real start command, and `test_first_project.py`'s first, which reads the
  started tracker's console line. Each still runs when a browser cannot start, because neither asks
  for one. A leg whose browser
  cannot start fails and does not skip, because the bar needs all three legs (SRS NFR-11). No
  container runtime, an image not built, or the WebKit build not in Playwright's browser folder each
  fails its leg, naming the step that is missing. The run prints one line per leg naming what it
  drove (SRS NFR-11). For Chrome and Firefox the line names the release, read from the driver's
  reported browser version. For WebKit it names the version the build reports through the library
  and the library's own pinned release, which together name the build. **The two libraries sit behind one
  port of the harness's own.** A test sees a started browser, the page it opened and what the
  browser says about it, and no Selenium or Playwright type. Each library has one adapter module,
  and replacing either touches its adapter and nothing above it (NFDR QC-74). The WebKit leg starts
  no container, reads no socket and needs no way across. The build is a process on the machine, and
  it opens the tracker at `127.0.0.1` and its port as an operator's browser does. The whole suite
  passes again with the machine's network turned off, because the built images are already in the
  runtime's store and the WebKit build is already in its folder (RT-4). A browser in a container opens the tracker at
  `127.0.0.1` and its port, as an operator's browser does, and the harness changes neither the
  tracker's listener nor its `Host` check to make it reachable (RT-5; SEC-2, carried; NFDR QC-86).
  How the harness carries the way across is the change design's. **The harness reaches the
  container runtime through one socket, and never through the home.** Every request it makes of the
  runtime goes to the Docker-compatible socket `DOCKER_HOST` names, or, when `DOCKER_HOST` is not
  set, to `/var/run/docker.sock` (RT-4). The harness resolves that itself. It reads no runtime
  client's settings, no `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`, and starts no `podman`
  client, because Docker's own client lets a context override `DOCKER_HOST` and Podman's client finds
  its machine through the home (NFDR QC-88; Docker's CLI reference and Podman's
  `podman system service` manual, read 2026-11-20 by the answering run,
  `products/tracker18/docs/trail/sdd/self_answer-4.md` § Sources re-read). A leg that finds no socket
  there, is refused by it, or gets no answer fails and does not skip, naming `DOCKER_HOST` and the
  instructions' step for making a socket. How the harness speaks to the socket is the change
  design's, as the way across to `127.0.0.1` is. *(serves SRS C-6, NFR-11, NFR-13, NFR-16)* *(the
  three legs decided: `products/tracker18/docs/trail/sdd/cycle-3.md` § 5.1; why, RN-23; the socket
  decided: `products/tracker18/docs/trail/sdd/cycle-4.md` § 5.1; why, RN-25; the WebKit leg folded:
  `products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1; the one port and the release line decided by
  the CTO; why, RN-33; the tests that drive no browser decided:
  `products/tracker18/docs/trail/sdd/cycle-8.md` § 5.1; why, RN-36)*
- **TS-3** *(restated)*: **Each Core Feature has one entry point in the code, named in the table
  below.** As tracker17's TS-3, for the eleven features tracker18 carries. For the four surface
  features PRD § Core Features adds, the entry point is the file the table names, whose opening
  comment or docstring names the SRS requirements it realizes, every module that takes part, and the
  test modules that check it. *(serves SRS NFR-9)*
- **TS-4** *(restated)*: **A test checks the pointers.** As tracker17's TS-4, and it reads the
  opening comment of a CSS file and the README of the fonts directory as it reads a module's
  docstring, so the four surface rows are checked the same way. *(serves SRS NFR-9)*
- **TS-7: The end-to-end layer checks the surface's four promises on every screen, in every
  browser, in both themes, with reduced motion off and on.** The screens are UXD § 6's: UX-S3 to
  UX-S10, with UX-S11's controls on each but UX-S9. On each, once every effect has ended: each task
  shown carries its status word and each overdue task the word "Overdue" (SRS AC-28); every font
  face the page declares reports loaded, every element with text has a shipped family first in its
  computed font stack, and every character the tracker wrote is one those families carry (AC-23;
  FT-2); every resource the page fetched, read from the browser's resource timing entries, is at
  the tracker's own address (AC-11); and with motion paused, and again with reduced motion on, no
  animation on the page is running five seconds after the page opened (AC-25, AC-27). A test sets
  the browser's light-or-dark and reduced-motion settings through the driver where the browser
  allows it, and through the saved theme pick where it does not. *(serves SRS FR-47, FR-49, FR-54,
  FR-62, NFR-5, NFR-15, AC-11, AC-23, AC-25, AC-27, AC-28)* *(why, RN-12)*

| PRD Core Feature | Entry point | SRS requirements |
|---|---|---|
| Projects | `domain/projects.py` | FR-10 to FR-14, FR-40 |
| Tasks | `domain/tasks.py` | FR-15 to FR-17, FR-40 |
| Status workflow | `domain/workflow.py` | FR-18, FR-19 |
| Priorities | `domain/priorities.py` | FR-15, FR-16, FR-36 |
| Assignees | `domain/assignees.py` | FR-20 to FR-22, FR-33, FR-40 |
| Labels | `domain/labels.py` | FR-23, FR-40 |
| Due dates | `domain/due_dates.py` | FR-24 to FR-26 |
| Comments | `domain/comments.py` | FR-27 to FR-30, FR-40 |
| Filtering | `domain/filtering.py` | FR-31 to FR-35 |
| Sorting | `domain/sorting.py` | FR-36 |
| Project summary | `domain/summary.py` | FR-38 |
| The tracker18 design surface | `web/surface/tracker18.css` | FR-45, FR-46, FR-47, FR-54, FR-55, FR-56 |
| A control that pauses motion | `domain/display.py` | FR-48 to FR-53, FR-63, FR-64, DR-7, DR-8 |
| Two themes | `domain/display.py` | FR-57 to FR-59, FR-63, FR-64, DR-7, DR-8 |
| Its fonts ship with it | `web/surface/fonts/README.md` | FR-60 to FR-62 |

A reader tracing a feature goes from its PRD Core Feature to the SRS section of the same name, from
there to this table, and from the table to the entry point, whose opening names the rest. The
features tracker18 carries trace through tracker17's PRD and SRS and still end here, at tracker18's
own code (SRS NFR-9). "Tested throughout" is not a feature the operator uses and has no row.

### The experience conditions — CDO

Each condition restates a UXD entry as something a slice could break. The UXD entry is the source,
and where the two differ the UXD is right. EX-1, EX-3 to EX-9 and EX-11 to EX-14 are carried from
tracker17's SDD § 4 as this section's opening says. The conditions below are restated or new, and
every one of them was drafted by the CTO from the UXD and confirmed by the owner in the CDO's seat
*(confirmed: `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.3; why, RN-13)*.

- **EX-2** *(restated)*: **A page is complete without its script.** Every interaction is a link or a
  form submission answered by a whole page. The script draws and never decides: it changes no text,
  moves no focus, fetches nothing and keeps nothing. *(UXD UX-I8, UX-I9, UX-I11)*
- **EX-10** *(restated)*: **One stylesheet, written for this product, styles every page, in two
  complete themes.** Its values are `DESIGN`'s, through `tokens.css`. The browser's own controls
  render in the theme shown, through `color-scheme` and `accent-color` (DESIGN § Colors). Nothing is
  fetched from outside the machine. *(UXD § 9, UX-F13)*
- **EX-15: Every state is a word, drawn first.** Each slab carries its status word, its priority
  word, its assignee or "unassigned", its labels and its due date with "Overdue" where it applies,
  at rest and from the page's first frame. Every move is drawn between two states the page already
  shows in words, and every word stays after every effect has ended. The word "Done." appears only
  on a slab the last saved move took to `done`. *(UXD UX-I10, UX-I15, UX-A4, UX-S4; CONTENT
  § Message patterns, Completed)*
- **EX-16: The display controls are on every page but UX-S9, in view when the page opens at its
  top, last in the source, and never fixed over content or a focused control.** They sit at the
  right end of the header row, or on a row of their own under it, as DESIGN § Layout places them.
  Each says in words what is in effect now. *(UXD UX-I14, UX-S11, UX-F12, UX-F13)*
- **EX-17: Long motion stays behind content, and the overdue breath is the one long motion in front
  of a board's content.** The floor and the ambient lights sit behind every slab and glass, never
  cross text, and the ambient ground appears only where DESIGN § Layout lists it. The turning arc
  turns on the task page only. *(UXD UX-I12, UX-I15; UXD § 9)*
- **EX-18: Depth never hides focus or text.** A focused control draws above every slab, sheet, plate
  and effect near it. A focused slab rises to `z-3` and turns flat to the reader. Text rests at
  `tilt-rest` or flatter, never blurred, and never on the stage's floor. At 400% zoom of a
  1280-pixel window the lanes stack and the stage flattens to 0 degrees, and every page reads
  without scrolling in two directions. *(UXD UX-A7, UX-A8; UXD § 9)*
- **EX-19: Reduced motion is a full design.** With the machine's setting on, nothing travels,
  enters, sways, bursts, tips or follows the pointer; a change of state is a fade of at most
  `dur-fast`; the depth stays as a still scene; every long motion shows its still form; the pause
  control stays shown and working with the words CONTENT gives it for that case; and every function
  works as it does with motion on. *(UXD UX-I13, UX-A11, UX-F12)*
- **EX-20: Text over an effect keeps its contrast at every moment, in both themes.** The four pairs
  DESIGN § Colors names as failing are never used. Text on glass is `ink`. A closed slab fades its
  surface and not its text. *(UXD UX-A12; UXD § 9)*
- **EX-21: Nothing flashes more than three times in any one second**, the burst, the breath, the
  glow and a theme change included. *(UXD UX-A10)*

---

# Part B — How to cut it

## 5. The cut, step by step

This section is the method. It is written once, here, so that § 6 carries slices and no method.
This product's cut does not depart from it. One thing about this product bears on how the steps
were applied: tracker17's code is the preferred starting point (SRS C-5), so a slice that delivers
a carried feature carries working code onto the new surface, and the new work in it is the surface.
The steps were applied to what is observably different for a person, which is what step 1 asks,
and never to how much code moves.

### Step 1 — List what becomes observably different

Before any slicing, list the things that would be **observably different** about the running product
between where it is now and its finish line. Write each as one sentence in the form *after this, <someone>
can <do something they could not>*.

The list is made from behaviour, never from the architecture's boxes. "Set up the database", "build
the API layer" and "add the design system" are parts of the shape, not entries on this list. If an
entry cannot be finished in that sentence form, it is not yet a candidate.

### Step 2 — Strike the fragments

Strike every entry whose only value is that a later entry needs it, and fold it into the entry that
gives it value. A cut that needs a later cut to be worth anything is not a slice but a fragment of
one — `<CORE>/roles/loaders/principal_pm_global.md` owns that rule, and this step is where it is
applied to a design rather than to a program.

This is the step that catches infrastructure built ahead of its subject. A checker with nothing to
check is not a step forward, however finished it looks.

### Step 3 — Separate dependency from preference

For every remaining pair, ask **can the later one be built at all without the earlier one?** — not
whether building it first would be tidier. A stated order is often a preference wearing a
dependency's clothes, and the two behave differently the moment the build slips: a real dependency
blocks, a preference reorders for free.

Record each answer as a typed edge in § 7, with the reason on the same row. An edge with no reason
is a preference that has been written down as a fact.

### Step 4 — Size each one against a reached-when

A slice is the right size when someone who **did not build it** can check it is finished from the
outside. Write the *Reached when* before deciding the slice is settled — the size follows the
checkable bar, not the other way round.

- **Too broad** when a plausible intermediate result could change the slice's direction or its
  acceptance. Two answers are hiding inside one slice.
- **Too narrow** when its result cannot change what happens next. Nothing is learned by finishing
  it, so it is a task inside a slice rather than a slice.

Cut where the decision changes, not where the size is convenient.

### Step 5 — Order by what each slice falsifies

**The first slice is the smallest reversible one that proves the shape** — not the foundation the
rest will need. A first slice sized to the whole architecture cannot be wrong cheaply, and being
wrong cheaply is the one thing a first slice is for.

After the first, every slice's place in the order carries a reason: what an earlier slice must have
settled for it, or what it de-risks for the later ones. A slice that could sit anywhere in the order
says so plainly; a number is not a reason.

### The four tests one slice passes

Apply all four to every block in § 6. A slice that fails one is not yet a slice.

1. **It delivers something observable.** After it, something works that did not work before, and a
   person can watch it happen.
2. **Its inputs already exist when it starts.** Nothing it needs is still being built beside it.
3. **It states what it does not include** — the adjacent work a reader would assume is inside, and
   the slice that owns that instead.
4. **Its place in the order is a reason**, not a number.

### Six cuts that look like slices and are not

Hunt these by name before § 6 is settled. The first five are the Principal PM's, at
`<CORE>/roles/loaders/principal_pm_global.md` § *You are not a scheduler*, applied here to a design;
the sixth is what a plan drifts into when it has a monitor in it.

- **A dependency stated as an ordering preference** — a fact and a habit are not the same thing.
- **A slice whose only value is that a later slice needs it.**
- **A slice no finish line claims.**
- **A slice no project would own any of** — which project owns which seed is settled at the cut,
  not here, and a slice may well split across two.
- **A milestone that only restates its last task's completion.**
- **A slice whose completion evidence is that someone kept watching.** Observation is not delivery;
  a poll that reports no change keeps a plan alive without advancing it
  (`huangruiteng/loopx`, `skills/loopx-pr-program/SKILL.md`: "Quiet monitor polls keep liveness but
  do not count as delivery progress").

---

# Part C — The cut

## 6. The slices

In every block, the behaviour lines of *Reached when* and the UXD entries of *Traces to* are the
CDO's clauses, drafted by the CTO from the UXD and confirmed *(confirmed:
`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.3; why, RN-13)*. *Slug*, *Delivers*, *Moves
toward*, *Not in this slice* and the PRD entries of *Traces to* are the CPO's, drafted by the CTO
from the PRD and the finish line. The three cut boundaries the CPO could have drawn another way were
kept as drawn *(confirmed: `products/tracker18/docs/trail/sdd/cycle-1.md` §§ 3.1 to 3.3; why,
RN-14)*.

Every suite command is typed from the product root through `uv run`, after the `uv sync --locked`,
the image build and the WebKit install the setup instructions give for the test dependencies (§ 4
RT-4). "Both suites pass" means `uv run pytest tests/` exits 0 and `uv run pytest tests/e2e/` exits
0, the second in all three legs § 4 TS-1 names, Chrome, Firefox and headless WebKit, and both again
with the machine's network turned off. "In every browser" in a command line means in all three
legs. Every
end-to-end check in a bar runs in both themes and with reduced motion off and on, as § 4 TS-7 says,
once the slice that delivers the theme control has landed; before it, in the theme the machine's
setting gives.

**Screens arrive in steps.** Until the slice that delivers a control or an area, no page shows it,
links to it, or carries words that point to it (§ 4 EX-12, carried). Until `long-motion-and-pause`,
no long motion plays: the floor rests at `tilt-rest` without swaying, the ambient lights hold still,
a focused field shows a solid ion ring, an in-progress mark is a still arc, and an overdue slab's
border is solid `alarm` with the word "Overdue". So no screen carries motion that runs past five
seconds before the control that pauses it exists
(`system/experience/visual_restrictions.md`, `motion-can-pause`). Until `two-themes`, the theme
follows the machine's setting with no control and no caption. The setup instructions describe the
tracker as it stands after each slice. *(confirmed: `products/tracker18/docs/trail/sdd/cycle-1.md`
§ 2.3; why, RN-13)*

### S-1 — A board of slabs on the stage, from a fresh copy

- **Slug:** `first-board`
- **Delivers:** After this, a reader can follow the written setup instructions from a fresh copy to
  tracker18 open in their browser at its own address, create a project, add tasks to it, and see
  them as slabs in lanes on the tilted stage, in the shipped fonts, with tracker17 running beside
  it.
- **Reached when:**
  - *Behaviour.* A person following only the setup instructions reaches the Projects page in its
    first-run state, an invitation on a glass sheet over still ambient lights with the create form
    under it (UXD UX-F1, UX-S3; DESIGN § Layout). The console names tracker18's own address and its
    saved-data location (UX-S2). Creating a project lands on its Tasks view, which says it has no
    tasks and invites a first one with the add-task form in view (UX-S4). Adding tasks with a
    priority, a due date, labels and an assignee from the People list places each as a slab in the
    `todo` lane, with its title, status word, priority word, assignee or "unassigned", labels and due
    date on it at rest, its thickness by priority, and "Overdue" with a solid `alarm` border on a
    task due before today (UX-S4, UX-I15, UX-A4). The four lanes stand in workflow order, each headed
    by its word and count, and an empty lane says in words that no task is in it (UX-F5, UX-S4).
    Tab moves through the slabs in the board's sort across all four lanes, and a focused slab rises
    and turns flat to the reader (UX-I6, UX-A8). The pointer turns the floor and tips a slab within
    the angles DESIGN sets, and the stage does not sway. The page enters from depth and the entrance
    ends at the first input (UX-I10, UX-I11). Below 1040px the lanes stack and the stage flattens,
    and at 400% zoom every page reads without scrolling in two directions (UX-A7). The theme follows
    the machine's light or dark setting, and a change of that setting changes the open page (UX-F13,
    first step). With reduced motion on, nothing enters, tips or follows the pointer, and every
    function works (UX-I13). Every page's text is drawn in the three shipped families. The task
    page shows a task's fields and lets the operator edit any field but its status, each field with
    a still ion focus ring (UX-S6, UX-F9). The People page shows the assignee list (UX-S8). An
    address for a project or task that does not exist shows the not-found page over still lights
    (UX-S10). With saved data that cannot be read, every address shows the one page that says so,
    with still lights, no header links and no display controls, in the theme the machine's setting
    gives (UX-S9, UX-F11). A second start on the same saved data is refused with one plain message,
    and tracker17 running does not stop tracker18 from starting (UX-S2).
  - *Command.* `python3 main.py` prints `http://127.0.0.1:8018` as the address to open and the
    saved-data location, and serves until stopped. With tracker17 started first, tracker18 starts;
    with tracker18 started first, tracker17 starts; and each tracker's saved file is unchanged by
    the other's run (SRS AC-22). Both suites pass, in all three legs, and they hold at least one
    unit, one integration and one end-to-end test, including: the tests SRS AC-9, AC-10 and AC-18
    describe, and AC-6 for a project and a task; one test per kind of break SRS DR-6 names, each
    asserting the saved data's bytes are unchanged and the page shows no display control (AC-7, its
    DR-6 half); and § 4 TS-7's four checks on every screen this slice delivers. The run prints one
    line per leg naming what it drove (§ 4 TS-1). In the network-off run, every resource each page fetched
    is at the tracker's address (AC-11), and every font face reports loaded with no fallback face
    on any text the tracker wrote (AC-23). An end-to-end test seeds a project with 1,000 tasks, 20
    comments each, opens its Tasks view in each browser, and finds the page's load event within
    1 second of the navigation's start, read from the browser's navigation timing (SRS NFR-1, AC-15;
    § 11 R-3). An end-to-end test confirms that the entrance ends at the first key press and that
    the pressed control did what it was for (§ 4 MO-3). `python3 tests/timed_run.py` exits 0. The
    integration layer reads § 4 SEC-3's policy from every page's header.
  - *Artifact.* `products/tracker18/README.md` holds the setup instructions with every section UXD
    UX-S1 lists and the way to run the suite (SRS FR-4, FR-44): the prerequisites, Python 3.11 or
    later on macOS or Linux as tracker17's SDD § 4 RT-1 and this document's § 4 RT-3 give them, with
    the tracker checked on macOS only and Windows not supported, and for the suite only: uv, a
    container runtime that runs Linux images for the machine's own architecture and answers at the
    socket `DOCKER_HOST` names or else `/var/run/docker.sock`, that the WebKit leg runs on macOS 14
    or later and on the Linux systems the pinned library lists, with the system libraries its Linux
    install form fetches, that the Chrome and Firefox legs run on Linux wherever such a runtime runs
    amd64 or arm64 Linux images (§ 4 RT-4), and a network connection needed once; the two commands that start the
    tracker; what the start
    prints, with `http://127.0.0.1:8018`; where the saved data is kept and that it also keeps the
    theme and the pause setting; starting again; setting the data aside; running the suite with
    `uv sync --locked`, the one command that builds the Chrome and Firefox images,
    `uv run playwright install webkit` with its Linux form, `uv run pytest tests/` and
    `uv run pytest tests/e2e/`, that the build command is run again to bring a browser up to its
    vendor's current release, that the run names the release of Chrome and of Firefox and the WebKit
    build each leg drove, and that the suite runs again with the network off (§ 4 RT-4), and how a machine whose runtime offers no
    such socket makes one, with the Linux case ADR-0008 § Consequences names, rootless Podman keeping
    its socket under `XDG_RUNTIME_DIR` so the operator sets `DOCKER_HOST` (§ 4 RT-4; the step's
    wording is the FDR's), with no driver fetch, no driver cache, no `safaridriver` and no Edge named
    anywhere in it; and, last and marked optional, running
    tracker17 beside it. `pyproject.toml` declares `requires-python =
    ">=3.11"` and pins `selenium` and `playwright` in its `dev` group, and `uv.lock` locks them. `main.py` holds
    `ADDRESS = ("127.0.0.1", 8018)`. `domain/`, `application/`, `persistence/` and `web/` exist with
    tracker17's modules carried, `web/surface/tokens.css`, `web/surface/tracker18.css`,
    `web/surface/motion.js` and `web/surface/fonts/` exist, and each family's directory under
    `fonts/` holds its font files, its copyright notice and `OFL.txt` (SRS AC-24).
    `web/surface/fonts/README.md` and the opening comment of `tracker18.css` name what § 4 TS-3
    asks. The build definition for each of the two browser images is committed in the repository
    under `images/`, its base image named by an exact tag, with the one command that builds both
    beside them (§ 4 RT-4; § 3, the units). `tests/e2e/` holds no driver fetch. The project card's
    `Languages:` line reads `Python, JavaScript, Shell` (§ 3, the units).
- **Rests on:** § 2; § 3, all six parts and all eight seams; § 4, every condition but MO-4, MO-5
  and DC-2 to DC-3, which `slab-travel`, `long-motion-and-pause` and `two-themes` first exercise.
  No earlier slice.
- **Traces to:** PRD § Purpose, § Key Use Cases 1, 2 and 3, § Core Features The tracker18 design
  surface, Its fonts ship with it and Tested throughout, § UX Notes tracker17's experience stays,
  Where people use it, Under reduced motion, Every state is also a word, The screen holds up when
  enlarged, § Success Metrics Simple to set up and Works, § Data & Privacy, tracker18's saved data
  is its own. SRS FR-1 to FR-11, FR-15, FR-16, FR-20 to FR-26, FR-37, FR-39, FR-40, FR-42 to FR-47,
  FR-54, FR-55, FR-56, FR-60 to FR-62, NFR-1 to NFR-5, NFR-8, NFR-9, NFR-11, NFR-13, NFR-15, NFR-16,
  DR-1, DR-2, DR-4, DR-6, C-2, C-5, C-6, C-7, C-8, C-9. UXD UX-F1, UX-F2, UX-F3, UX-F5, UX-F9,
  UX-F11, UX-S1 to UX-S4, UX-S6, UX-S8 to UX-S10, UX-I1, UX-I6, UX-I8, UX-I10, UX-I11, UX-I13,
  UX-I15, UX-A4, UX-A7, UX-A8, UX-A12, UX-A13.
- **Moves toward:** the finish line's second bar, Simple to set up, in full. The first step of its
  first bar, Works: the suite in all three legs, the network-off run and its two checks. The
  first step of its fourth bar, Shows the design: the stage, the slabs, the depth and the fonts.
  The first step of its third bar, Simple to read, for every carried feature's code and the
  surface's.
- **Not in this slice:** moving a task, the slab's travel, the burst and the status marks' morph —
  `slab-travel`; the slab offers no move button until then. Every long motion, the pause control and
  the saved motion setting — `long-motion-and-pause`. The theme control, the saved theme pick and the
  Day theme as a pick — `two-themes`; until then the theme follows the machine, with no caption.
  The filter and sort controls, All tasks and the hidden-lane words — `narrow-and-sort`. The
  project summary and the Summary link — `summary-towers`. Comments and the operator's name —
  `comments-and-name`. Deleting a task or a project and renaming a project — `delete-and-rename`.
- **Why here in the order:** first. It is the smallest slice that exercises the surface layer end
  to end on real content: tokens, the stage, slabs, fonts served from the tracker, the script's
  pointer motion and skip, and the three-leg suite with its network-off checks. Every one of
  those is new, and every one is where this design could be wrong: a browser or an engine build one
  library cannot reach, a font that falls back, a 3D board that misses the one-second bar. A failure here costs one
  page's worth of surface and no rule. It also puts the whole Simple-to-set-up bar in front of the
  owner before anything is built on a setup that might fail it. The carried code it brings is
  finished and costs the slice nothing to prove.

### S-2 — A slab travels to its new lane

- **Slug:** `slab-travel`
- **Delivers:** After this, the operator can move a task through its status workflow from its slab
  or from the task page, watch the slab fly to its new lane and the counts roll as it lands, see a
  finished task burst and say "Done.", and have a move the workflow does not allow refused with its
  reason.
- **Reached when:**
  - *Behaviour.* Every slab and the task page offer exactly the moves tracker17's rules allow from
    the task's status, as buttons shown at rest, and a `done` or `cancelled` slab offers none and
    never "Reopen" (UXD UX-I1, UX-F4). A press saves the move. In Chrome and Safari the slab
    flies from its old lane to its new one, rising toward the reader at mid-flight with a trail,
    and settles at its new depth; the two lanes' counts roll to their new values as it lands; the
    confirmation line and the new status word are on the page from its first frame (UX-F4, UX-I10).
    The status mark redraws into its new shape. A move to `done` adds the burst from the pressed
    button, the slab pops and settles, its border turns go, and "Done." appears on it in the display
    face and stays (UX-F4; CONTENT § Message patterns, Completed). A press on a travelling slab
    reaches it: the press acts on the task's saved status, and the slab travels from its landing
    place toward the lane the second move leads to (UX-F4, UX-I11). In Firefox the slab appears in
    its new lane with a short fade, with the same words, counts and "Done." (UX-I13; § 4 MO-5). A
    move to `cancelled` first shows the in-place confirmation in the cancel move's place on the slab,
    with its words as CONTENT carries them, and backing out restores the button (UX-I2; DESIGN
    § Components). A refused or failed move does not travel, and its reason sits beside the slab's
    status word (UX-I3). Under reduced motion the slab appears in its new lane with a fade, and the
    pop and the burst do not play (UX-I13). A task moved to `done` or `cancelled` loses its "Overdue"
    and its alarm border.
  - *Command.* Both suites pass, in all three legs, including a test for every allowed move,
    every refused move and a move to the status a task already has (SRS FR-18), the overtaken move
    (NFR-3), and AC-26's `done` and `cancelled` cases. In Chrome and WebKit an end-to-end test
    presses a move, and during the travel presses a second move on the same slab, and finds the
    second move saved (AC-29); the test first finds that the leg drew the travel, and a WebKit leg
    that drew none takes Firefox's path (§ 4 MO-5; § 11 R-5). In every browser an end-to-end test finds the status word, the
    confirmation line and "Done." on the landing page's first frame and still there after one
    second (AC-28). An integration test finds the moved slab marked on the landing page. In every
    browser an end-to-end test holds a move form's submission with a one-time listener, presses its
    button by pointer, and finds the pressed slab the only element carrying the departing mark (§ 4
    MO-4). The same test records whether the pressed button holds focus at that moment, in each leg,
    and asserts nothing about it: the mark is set at the submission and not read from focus, so the
    mechanism holds whichever way a browser answers (§ 4 MO-4; Open Questions). `python3
    tests/timed_run.py` exits 0 and covers a move.
  - *Artifact.* `domain/workflow.py` exists. `tracker18.css` holds the `@view-transition` rule, the
    travel's and the counts' transition names and keyframes, and `::view-transition { pointer-events:
    none }`. `motion.js` draws the burst on one canvas, skips a running transition at the first
    input, and sets the departing mark at a move form's submission.
- **Rests on:** § 4 MO-2, MO-3, MO-4, MO-5, EX-15; `first-board`.
- **Traces to:** PRD § Key Use Cases 3, § Core Features A control that pauses motion ("a task
  travelling to its new status"), § UX Notes What must stay effortless, Motion never holds the
  operator back and The design source and tracker17's rules. SRS FR-18, FR-19, FR-25, FR-39, FR-46,
  FR-47, FR-50, FR-55, FR-56, NFR-3, NFR-16, AC-28, AC-29. UXD UX-F4, UX-S4, UX-S6, UX-I1, UX-I2,
  UX-I3, UX-I10, UX-I11, UX-I13, UX-A4.
- **Moves toward:** the finish line's first bar, Works, completing Key Use Case 3. Its fourth bar,
  Shows the design, for the signature move. Its third bar, Simple to read, for the Status workflow
  feature.
- **Not in this slice:** a moved slab leaving a board that is filtered by status —
  `narrow-and-sort`. The turning arc on an `in-progress` status, which is a long motion —
  `long-motion-and-pause`; until then the arc is still. The confirmations on deleting a task and a
  project — `delete-and-rename`.
- **Why here in the order:** second. The travel is the one move the product is named for (DESIGN
  § Overview) and the one with the most browser dependence: a cross-document view transition, input
  reaching the live page through the transition's overlay, a second press mid-flight, and Firefox's
  fallback (§ 11 R-1). A failure found here costs the travel's CSS and nothing in the shape, and it
  is found before any long motion or filter is built around moves. It also needs only what
  `first-board` left.

### S-3 — Long motion, and the control that pauses it

- **Slug:** `long-motion-and-pause`
- **Delivers:** After this, the operator sees the surface alive, the floor swaying, the lights
  drifting, an overdue slab breathing, a focused field's beam turning and an in-progress arc turning
  on the task page, and can pause all of it with one control that holds across pages and restarts.
- **Reached when:**
  - *Behaviour.* With no pointer over the board the floor sways slowly and hands back to the sway
    when the pointer leaves (DESIGN § Elevation & Depth). The ambient lights drift where DESIGN
    § Layout places them. Every overdue slab's border breathes in step, and the word "Overdue" stays
    beside its due date (UXD UX-I15). A focused text field's frame becomes the beam turning round
    it, and the text inside never moves (UX-S6). On the task page an `in-progress` status's arc
    turns; on a board it is still (UX-S6; DESIGN § Motion). The pause control sits with the header
    on every page but UX-S9, in view when the page opens, last in the Tab order, and says "Motion
    playing" (UX-F12, UX-S11, UX-I14; CONTENT § Message patterns, Display controls). A press stills
    every long motion at once to its still form: the floor at `tilt-rest`, the lights at rest, a
    solid alarm border with "Overdue", a solid ion ring, a still arc beside its word (UX-I12). The
    control then says "Motion paused", and assistive technology reads its new name without focus
    leaving it (UX-A5). A travel and a burst still play while paused (UX-I12). The pause holds on
    every other page, after a reload, and after a stop and a start, and a page opened while paused
    plays no long motion at any point while it opens (UX-F12). Pressing again turns motion back on.
    With reduced motion on and motion playing, the control says "Motion reduced by your machine" and
    still works (UX-F12; CONTENT § Message patterns, Display controls). The page for unreadable
    saved data has no pause control, and nothing on it is still moving after five seconds, even when
    a pause was saved before the data broke (UX-F11, UX-S9). A save that fails leaves the label as
    it was and shows UX-I5's message.
  - *Command.* Both suites pass, in all three legs, including: AC-25 in full, with each long
    motion's element found with no running animation five seconds after the page opened while
    paused, and a travel found playing while paused; AC-26's paused and reduced-motion cases; AC-7's
    DR-8 half for a broken motion setting, with the page showing no pause control and nothing moving
    after five seconds; AC-35 for the motion setting across two browsers; and § 4 TS-7's checks on
    every screen with motion paused. An end-to-end test finds the pause control last in the Tab
    order on every page but UX-S9, and finds that moving a task and reaching the overdue filter take
    no more Tab stops than before the control existed (SRS FR-56). `python3 tests/timed_run.py`
    exits 0 and covers the motion setting.
  - *Artifact.* `domain/display.py` exists with the motion setting and its refusal. The six long
    motions are rows of DESIGN § Motion's table, and `tracker18.css` stills each under both § 4
    MO-1 selectors. `products/tracker18/README.md` says the saved data also keeps the pause setting
    and that setting it aside resets it (SRS FR-44).
- **Rests on:** § 3, `domain/display.py`, the two display-choice actions and `SM-8`'s `data-motion`;
  § 4 MO-1, DC-1 to DC-4, EX-16, EX-17, EX-19; `first-board`.
- **Traces to:** PRD § Core Features A control that pauses motion, § UX Notes The design source and
  the limits, § Data & Privacy, display choices, § Success Metrics Shows the design. SRS FR-44,
  FR-48 to FR-53, FR-56, FR-63, FR-64, NFR-6, NFR-15, DR-7, DR-8, AC-7, AC-25, AC-26, AC-35. UXD
  UX-F11, UX-F12, UX-S6, UX-S9, UX-S11, UX-I9, UX-I12, UX-I14, UX-I15, UX-A5, UX-A9.
- **Moves toward:** the finish line's fourth bar, Shows the design, both parts: the motion the
  owner judges, and the `motion-can-pause` and `reduced-motion-honoured` limits on every screen. Its
  first bar, Works, for AC-25 and AC-26. Its third bar, Simple to read, for the pause-control
  feature.
- **Not in this slice:** the theme control and the saved theme pick — `two-themes`. The tower
  plate's turn, the one long motion this slice does not deliver — `summary-towers`, which adds it to
  the table. The comment form's beam — `comments-and-name`, where that field arrives.
- **Why here in the order:** third. It is the first saved display choice, so it builds DR-7's path
  from a press through `application` into the saved file and back onto the root element, which
  `two-themes` then reuses. It is also the first long motion, and the stilled forms it proves are
  what `summary-towers`' plate, the largest long motion, is checked against. Placing it before
  `narrow-and-sort` and `summary-towers` means every later screen is born with its long motion
  pausable, so no slice ever ships a screen that breaks the `motion-can-pause` limit.

### S-4 — Night and Day

- **Slug:** `two-themes`
- **Delivers:** After this, the operator can pick Night or Day, see the whole tracker in either,
  and have the pick hold across pages and restarts, where before the tracker only followed the
  machine.
- **Reached when:**
  - *Behaviour.* The theme control sits with the pause control on every page but UX-S9: two
    segments, Night and Day, and a caption (UXD UX-F13, UX-S11; DESIGN § Components). On the first
    visit no segment is filled, the shown theme's segment carries an ion border, and the caption
    says the page shows Night or Day following the machine's setting (CONTENT § Message patterns,
    Display controls). A change of the machine's setting changes the open page and the caption. A
    press on a segment cross-fades the whole page into that theme, fills the picked segment ion,
    and the caption says the page shows that theme, which the operator picked (UX-F13, UX-A10). In
    Firefox, which draws no cross-document view transition today, the page changes theme with no
    cross-fade and the same words (§ 4 MO-5; SRS NFR-16). The pick holds over a later change of the machine's setting, on every other page, after a reload and
    after a stop and a start, and a page opened with a pick shows no other theme at any point before
    it is drawn (UX-F13). The control offers no way back to following the machine. In Day every
    surface, text, control, glow and state colour takes Day's value; the browser's date picker,
    select lists and scrollbars render in the theme shown; and the glows become coloured drop shadows
    (DESIGN § Colors). After the saved data is set aside, the tracker follows the machine again. The
    unreadable-data page shows the theme the machine's setting gives, with no theme control, even
    when a pick was saved (UX-S9). A save that fails leaves the theme as it was and shows UX-I5's
    message.
  - *Command.* Both suites pass, in all three legs, including: AC-31 in full, with the first
    frame's theme read before any script runs; AC-7's DR-8 half for a broken theme pick, with a pick
    opposite to the machine's setting saved before the break and the page showing the machine's
    theme; AC-35 for the theme pick; and § 4 TS-7's checks on every screen in both themes. An
    integration test finds every token the design system defines given a value under both
    `data-theme` values. A unit test finds the four pairs DESIGN § Colors names as failing used
    nowhere in `tracker18.css`.
  - *Artifact.* `domain/display.py` holds the theme pick and its refusal. `tracker18.css` holds the
    no-pick rule § 4 DC-1 states and the theme change's root transition, keyed on the departing mark
    the script sets at the theme form's submission (§ 4 MO-4). `products/tracker18/README.md`
    says the saved data keeps the theme and that setting it aside resets it (SRS FR-44).
- **Rests on:** § 3, `domain/display.py` and `SM-8`'s `data-theme`; § 4 DC-1 to DC-4, MO-4's theme
  clause, EX-10, EX-20; `first-board`.
- **Traces to:** PRD § Core Features Two themes, § Data & Privacy, display choices, § Success
  Metrics Shows the design, its both-themes condition, § Risks Some colour pairs fail the contrast
  floor. SRS FR-44, FR-57 to FR-59, FR-63, FR-64, NFR-15, DR-7, DR-8, AC-7, AC-31, AC-35. UXD
  UX-F11, UX-F13, UX-S9, UX-S11, UX-I9, UX-I14, UX-A5, UX-A10, UX-A12.
- **Moves toward:** the finish line's fourth bar, Shows the design, second part: every limit
  checked in both themes on every screen. Its first bar, Works, for AC-31. Its third bar, Simple to
  read, for the two-themes feature.
- **Not in this slice:** the pause control and the saved motion setting — `long-motion-and-pause`.
  Any screen that does not exist yet; each later slice checks its own screens in both themes.
- **Why here in the order:** fourth, and it could sit anywhere after `first-board`. It is placed
  here so that every later slice, `narrow-and-sort` onward, is checked in both themes from its
  start, and no screen is built in Night alone and re-checked later. It reuses DR-7's saved path
  from `long-motion-and-pause` but does not depend on it: the path could be built here first.

### S-5 — Narrowing and sorting a board

- **Slug:** `narrow-and-sort`
- **Delivers:** After this, the operator can narrow a board by status, priority, assignee, label,
  due-date range or overdue, sort it, and see every project's tasks on one board, with each lane
  showing what the filter leaves in it.
- **Reached when:**
  - *Behaviour.* The filter and sort controls sit above the board with tracker17's defaults,
    refusals and address rules (UXD UX-F5, UX-I7). A filter narrows every lane, the match count
    above the board counts every lane, and each lane shows its own count. The sort orders the slabs
    within each lane, and Tab follows the sort across all four lanes (UX-I6). A status filter keeps
    all four lanes, and a lane it hides shows no slabs and says in words that the status filter
    hides it, naming Clear (UX-F5; CONTENT § Message patterns, Empty). A lane the filter leaves
    empty says so in the second form CONTENT gives. A filter that matches nothing shows the no-match
    state in place of the board, with Clear in view (UX-S4). The overdue filter shows the overdue
    slabs, each breathing with "Overdue", in one action from any board (UX-F5, UX-I15). A task
    moved to a lane the status filter hides leaves the board with a small drop and a fade, and the
    confirmation names the task and its new status (UX-F4). All tasks shows UX-S4's board across
    every project, each slab naming its project as a link, with no add-task form, and its two
    empty states (UX-S7). Narrowing a board takes no more inputs than in tracker17, by pointer and
    by keyboard (SRS FR-56).
  - *Command.* Both suites pass, in all three legs, including: AC-14 for each filter field, the
    AND combination, both sort directions and the undated-last rule; AC-13's filter case; AC-30's
    keyboard count for narrowing a board; the exit move under a status filter (AC-29); and § 4
    TS-7's checks on the Tasks view under a filter and on All tasks. `python3 tests/timed_run.py`
    exits 0 and covers a filtered All tasks board at SRS NFR-1's volume.
  - *Artifact.* `domain/filtering.py` and `domain/sorting.py` exist.
- **Rests on:** § 4 SF-3, EX-15, EX-17; `first-board`, `slab-travel`.
- **Traces to:** PRD § Key Use Cases 4, § Core Features The tracker18 design surface, § UX Notes
  What must stay effortless, seeing which tasks are overdue and narrowing a list. SRS FR-31 to
  FR-36, FR-37, FR-47, FR-56, NFR-1, NFR-12, AC-13, AC-14, AC-29, AC-30. UXD UX-F4, UX-F5, UX-S4,
  UX-S7, UX-I6, UX-I7, UX-I15.
- **Moves toward:** the finish line's first bar, Works, for Key Use Case 4's narrowing and sorting.
  Its third bar, Simple to read, for the Filtering and Sorting features. Its fourth bar, Shows the
  design, for a board under a filter.
- **Not in this slice:** the project summary and its linked counts — `summary-towers`. Filter or
  sort choices remembered between sittings, which the UXD places out of scope.
- **Why here in the order:** fifth. The exit move under a status filter is a move, so it needs
  `slab-travel`, and the summary's towers link to a filtered board, so `summary-towers` needs this.
  It is the first slice that shows the board with lanes hidden and with slabs leaving, which is
  where the board's fixed shape (UX-F5, "the board's shape does not change") is first tested.

### S-6 — The project summary as towers

- **Slug:** `summary-towers`
- **Delivers:** After this, the operator can open a project's summary and read its counts, six of
  them as towers on a slowly turning plate, each linked count opening the board narrowed to it.
- **Reached when:**
  - *Behaviour.* The Summary view shows tracker17's counts in tracker17's order (UXD UX-F6). Six
    stand as towers on one plate: the four statuses, overdue and due today, each as tall as its
    count scaled to the largest of the six, a zero as a thin tile, with its number and word under
    it flat to the reader from the first frame (UX-F6, UX-S5). Only the `done`, `in-progress` and
    overdue towers take a state colour (UX-F6). The towers rise when the page opens and the plate
    turns slowly; the pause control stills the plate and the towers stand at full height (UX-I12).
    The status towers and the overdue tower are links to the project's board narrowed to that
    value, with the whole column as the target; the due-today tower is not a link (UX-F6). The
    plate is hidden from assistive technology and the numbers and words are the content (UX-A13).
    With no tasks, every tower is a thin tile and the page invites a first task, with no ambient
    ground (UX-S5; DESIGN § Layout). The Tasks and Summary links switch the two views (UXD § 4).
  - *Command.* Both suites pass, in all three legs, including AC-13's summary case, AC-14's
    summary rows, a test that each linked tower opens the board narrowed to exactly its value, and
    AC-25's check that the plate is still while paused. An integration test finds each tower's
    height class equal to its count's whole percent of the largest count. `python3
    tests/timed_run.py` exits 0 and covers the summary.
  - *Artifact.* `domain/summary.py` exists. The plate's turn is a row of DESIGN § Motion's table
    and is stilled under both § 4 MO-1 selectors.
- **Rests on:** § 4 SF-1, MO-1, EX-15, EX-17; `narrow-and-sort`, `long-motion-and-pause`.
- **Traces to:** PRD § Key Use Cases 4, § Core Features A control that pauses motion ("the turning
  count display"). SRS FR-38, FR-47, FR-49, FR-51, NFR-12, AC-13, AC-14, AC-25. UXD UX-F6, UX-S5,
  UX-I12, UX-A4, UX-A13.
- **Moves toward:** the finish line's first bar, Works, completing Key Use Case 4. Its third bar,
  Simple to read, for the Project summary feature. Its fourth bar, Shows the design, for the one
  screen built on 3D blocks.
- **Not in this slice:** a summary across projects, which the PRD places out of scope.
- **Why here in the order:** sixth. Its linked towers need the narrowed board `narrow-and-sort`
  delivers, and its plate is a long motion that needs `long-motion-and-pause`'s control before it
  may play. Nothing later needs it.

### S-7 — Comments under the operator's name

- **Slug:** `comments-and-name`
- **Delivers:** After this, the operator can set their own name and comment on a task, and each
  comment appears under the name as it stood and the time it was written.
- **Reached when:**
  - *Behaviour.* The People page lets the operator set and change their name, and refuses a blank
    one (UXD UX-F8, UX-S8). The task page carries a comment form whose field shows the beam on
    focus, and comments as one flat list, oldest first, each with its author and time in the data
    face (UX-F7, UX-S6). A comment with no name set is refused with the reason beside the field.
    Changing the name leaves every earlier comment as written. The page opens with the new comment
    in view after a save (UX-I4).
  - *Command.* Both suites pass, in all three legs, including AC-6 for a comment, AC-12's
    comment refusals, AC-20's comment half, and § 4 TS-7's checks on the task page with comments.
    `python3 tests/timed_run.py` exits 0 and covers a comment at SRS NFR-1's 20 per task.
  - *Artifact.* `domain/comments.py` and `domain/operator_name.py` exist.
- **Rests on:** § 4 EX-15; `first-board`.
- **Traces to:** PRD § Key Use Cases 5, § Data & Privacy, the names the operator types. SRS FR-27 to
  FR-30, FR-40, NFR-6, NFR-14, AC-6, AC-12, AC-20. UXD UX-F7, UX-F8, UX-S6, UX-S8, UX-I3, UX-I4.
- **Moves toward:** the finish line's first bar, Works, completing Key Use Case 5. Its third bar,
  Simple to read, for the Comments feature.
- **Not in this slice:** threaded replies, which the UXD places out of scope.
- **Why here in the order:** seventh, and it could sit anywhere after `first-board`. It is placed
  after the board slices because its screens, the task page and People, gain their long motion and
  their themes from slices three and four, so it is born checked under both. Nothing waits on it.

### S-8 — Deleting, and renaming a project

- **Slug:** `delete-and-rename`
- **Delivers:** After this, the operator can rename a project, delete a project with its tasks, and
  delete a task with its comments, each deletion confirmed in place first.
- **Reached when:**
  - *Behaviour.* Below the board the project's rename and delete controls sit as tracker17 places
    them (UXD § 4, UX-F10). A rename follows tracker17's name rules and keeps the project's
    address. A delete press shows the in-place confirmation, naming the project's number of tasks,
    with its words as CONTENT carries them; confirming lands on Projects with one line naming what
    changed, and backing out restores the control (UX-I2, UX-I4). On the task page a delete press
    shows the confirmation in place, and confirming lands on the project's Tasks view with the
    slab gone and the line naming it (UX-F9). The address of a deleted task or project shows the
    not-found page (UX-S10).
  - *Command.* Both suites pass, in all three legs, including AC-12's deletion refusals, the
    deleted-target refusals of SRS NFR-3, a test that a deleted identity is never reused (DR-2),
    and the history tests tracker17's SDD § 4 RT-11 names for both deletions.
  - *Artifact.* No new feature module; the actions live in `domain/projects.py` and
    `domain/tasks.py`.
- **Rests on:** § 4 RT-11 (carried), EX-6 (carried); `first-board`.
- **Traces to:** PRD § Key Use Cases 3, § Core Features tracker17's features, § UX Notes the
  refusals that say why. SRS FR-12, FR-13, FR-17, FR-39, NFR-3, DR-2, AC-12. UXD UX-F9, UX-F10,
  UX-S4, UX-S6, UX-S10, UX-I2, UX-I4.
- **Moves toward:** the finish line's first bar, Works, for the last of tracker17's features. Its
  third bar, Simple to read, for the Projects and Tasks features' deletion paths.
- **Not in this slice:** moving a task between projects, which tracker17's rules leave out.
- **Why here in the order:** last, and it could sit anywhere after `first-board`. It reuses the
  in-place confirmation `slab-travel` builds for the cancel move, so placing it after that slice
  saves building the confirmation twice, and nothing waits on it.

## 7. The order, and why

This table is a projection of § 6. Where the two disagree, § 6 is right and this table is stale.

| From | Relation | To | Why — the reason this holds |
|---|---|---|---|
| `slab-travel` | `depends_on` | `first-board` | A travel is drawn between two lanes on the board, and a move is offered on a slab; neither exists before `first-board`. |
| `long-motion-and-pause` | `depends_on` | `first-board` | The six long motions sit on elements `first-board` builds, the floor, the slab, the field and the status mark, and the control is saved in the file `first-board`'s persistence writes. |
| `two-themes` | `depends_on` | `first-board` | A theme is a set of values for surfaces `first-board` builds, and the pick is saved in its file. |
| `narrow-and-sort` | `depends_on` | `first-board` | A filter and a sort act on the board's slabs. |
| `narrow-and-sort` | `depends_on` | `slab-travel` | Its bar includes a moved slab leaving a board the status filter narrows, which is a move. |
| `summary-towers` | `depends_on` | `narrow-and-sort` | The status and overdue towers link to the board narrowed to that value (UXD UX-F6), and the narrowed board does not exist before `narrow-and-sort`. |
| `summary-towers` | `depends_on` | `long-motion-and-pause` | The plate's turn runs past five seconds, and `motion-can-pause` forbids it on a screen with no pause control. |
| `comments-and-name` | `depends_on` | `first-board` | A comment belongs to a task and its form sits on the task page. |
| `delete-and-rename` | `depends_on` | `first-board` | It deletes tasks and projects `first-board` lets the operator make. |
| `slab-travel` | `validates` | `first-board` | Its tests show whether input reaches the live page through a view transition and whether Firefox's fallback holds, which is the surface layer's one untested promise after `first-board`. |
| `two-themes` | `validates` | `first-board` | Its token test shows that every value `first-board`'s stylesheet reads has a Day value too. |
| `two-themes` | `validates` | `long-motion-and-pause` | The second saved display choice shows the DR-7 path carries more than one field. |
| `slab-travel` | `hands_off_to` | `delete-and-rename` | The in-place confirmation on a slab, as built and tested for the cancel move, is reused for the two deletions. |
| `long-motion-and-pause` | `hands_off_to` | `summary-towers` | The long-motion table and both stilling selectors, as built, take the plate's turn as one more row. |

## 8. Slice → seeds

Stated once, here, so that cutting a slice is reading rather than re-deriving. A slice is **not a
seed**: the Principal PM draws one and cuts it into **one or more** 根回し Nemawashi seeds, authored
to `<CORE>/templates/journey-templates/nemawashi_template.md`. How many, and when a slice is drawn
at all, are that seat's — `<CORE>/roles/loaders/principal_pm_global.md` owns the round, and this
section neither restates it nor constrains it. What this section owns is the other half:
where a slice's fields land once the cut is made. Leave this table as written.

Because a slice can yield several seeds, a field does one of three things, and the third column
says which. **Repeats** — the fact binds every seed cut from the slice, and each carries its own
copy, because each is read cold with no sibling beside it. **Divides** — the slice's whole is split
and each seed states only its share; copied whole instead, every seed would claim the slice's full
delivery. **Stays here** — a fact about this slice's place among slices, which no seed carries.

| Slice field | Seed section | Across the seeds |
|---|---|---|
| **Slug** | recorded in `## Source` as the slice this seed came from | repeats |
| **Delivers** | `## What it is` | divides — each share must be worth something on its own, or it is a fragment (§ 5 step 2) |
| **Rests on**, the SDD sections it realizes | `## What it is` | repeats |
| **Moves toward** | `## What it is` | repeats — a seed that advances no finish line is a finding |
| **Traces to**, and this SDD's path | `## Source` | repeats, narrowed to what the seed's share touches |
| **Rests on**, the slices it names by slug | `## Relation to existing work` | repeats — the order *among* these seeds is decided at the cut and is not in this SDD |
| **Not in this slice** | `## Out (later / elsewhere)` | repeats, and grows — each seed also fences off its siblings' shares, naming the seed that owns each |
| **Reached when** | the bar each 宿場 Shukuba opened from that seed is closed against | divides — the slice's own bar is met when the last of its seeds closes |
| **Why here in the order** | — | stays here |

**A seed's `## Stations — dynamic checklist` is not in this table, and that is a decision.** No
field of a slice maps to it: the route a seed is walked by is the PM's, drawn at the cut and after
it, and nothing in this document proposes one. An SDD that named the change units a slice should
break into would be writing the PM's checklist under another name — and a route written by the seat
that designed the thing anchors the seat that has to walk it, however plainly it is labelled a
suggestion. The owner's call, 2026-08-26.

**No field lands in exactly one of the seeds.** Where one looks as though it should — a dependency
in *Rests on* that only one seed turns out to consume — the edge in § 7 was drawn coarser than the
work it constrains. That is a finding about § 7, not a call to be made at the cut.

**A slice that cannot fill one of these fields is not yet a slice — go back to § 5.** The rule
survives the cut being one-to-many and binds harder for it: an unfillable field is no longer one gap
in one seed, it is the same gap in every seed the slice yields. A slice whose *Delivers* is vague
cannot be divided into shares that each stand on their own, and a slice with no fence leaves every
one of its seeds without one.

---

# Part D — What the cut costs, and what it cannot reach

## 9. Trade-offs taken

- **TO-1: One script in every page, where tracker17 had none.** The design gives up one language
  for the reader and the guarantee by construction that a page cannot change after it loads. — *buys*
  the pointer-driven motion, the entrance's skip and the burst the UXD and the design language ask
  for, and the departing mark the travel and the theme cross-fade are keyed on (§ 4 MO-3, MO-4),
  with the page still whole without it. — *undoing it costs* deleting `motion.js`, one line in § 4
  SEC-3's policy, those three motions, and the travel and the theme cross-fade in every browser,
  which then take their MO-5 form; no rule, page or test above the surface changes.
- **TO-2: The travel is a cross-document view transition, not a script-drawn move.** The design
  gives up the travel in Firefox until Firefox draws such transitions, and a second press that
  redirects a slab from mid-air: the second travel starts from the landing place (§ 4 MO-4, MO-5),
  which DESIGN § Motion states as its own rule at version 4 (its RN-24). — *buys* a travel drawn with no state held in the browser and no script in the path, a fallback
  every browser takes by ignoring one at-rule, and a Firefox that gains the travel with no change
  here. — *undoing it costs* a script that measures the pressed slab, carries its position across
  the page load in the browser's storage, and animates it on the landing page, which is browser
  state tracker17's RT-7 forbids and a second place that knows where a slab is.
- **TO-3: The end-to-end layer drives the released Chrome and Firefox through WebDriver, with
  Selenium's Python bindings, from images built on the machine at setup, and headless WebKit through
  Playwright's Python bindings, from the build that library bundles, where tracker17 drove a fetched
  Chromium through Playwright alone.** The design gives up one library: two libraries, two adapters
  and two protocols sit behind the harness's one port, and the reader reads both. It gives up the
  released Safari in the gate: no automated check shows what only the released Safari does, so a
  Safari-only defect reaches the owner's own run-through first (§ 11 R-5). It gives up Edge's leg
  and the operator's browser installs. It gains a container runtime to install, reached through one
  socket and never through the home (§ 4 TS-1). It gains a build of minutes at setup and after each
  vendor release, a WebKit build fetched once into the library's folder, and a suite that runs three
  times (§ 4 RT-4). On Linux it gives up a bound that moved only with a pin for two legs and keeps
  one for the third. The Chrome and Firefox legs run wherever a container runtime runs amd64 or
  arm64 Linux images, and the WebKit leg where the pinned library runs. — *buys* SRS NFR-11 as the
  owner's ruling of 2026-11-23 reads it: the released Chrome and Firefox themselves, current on the
  day the image was built, and a third leg that runs unattended on every machine. The released
  Safari stopped whenever its window lost focus. It also buys the owner's earlier ruling that nobody
  who runs the suite installs a browser for it, and, on a Mac, the WebKit build Playwright's own
  page says to run for "the closest-to-Safari experience". — *undoing it costs* the harness's two adapters and the image
  build. Going back to installed browsers brings back the installs the owner ruled out. Going back to
  the released Safari brings back a leg that cannot run unattended on a Mac, which the owner ruled
  out. Bringing Edge back needs an Edge image that sets up on Apple-silicon Macs, or the owner's
  acceptance of an Edge leg on amd64 machines only. Dropping the Firefox or the WebKit leg is what
  the SRS does not allow.
- **TO-4: The display choices are two fields of the one saved state, not a setting in each
  browser.** The design gives up a choice that survives setting the saved data aside, and one that
  could differ per browser. — *buys* SRS DR-7 and the PRD's deletion rule by construction, the
  last-saved-wins rule of FR-64 for free, and a page that opens in the right theme with no script.
  — *undoing it costs* a script that reads browser storage before first paint, which no page can do
  without a flash, and a rewrite of DR-7 upstream.
- **TO-5: tracker17's code is copied into tracker18, not imported from it.** The design gives up
  one home for the rules: the two products hold two copies, and a fix in one does not reach the
  other. — *buys* a tracker18 whose every running line is in its own copy, a trace that ends at
  tracker18's code (SRS NFR-9, RN-18), and tracker17 left as the finished record the instance keeps
  it as. — *undoing it costs* a shared package both products import, which couples the finished
  product to the live one; this document rules it out.
- **TO-6: A tower's height is one class per whole percent of the plate, not a value written per
  element.** The design gives up a height exact to the pixel: a tower is drawn to the nearest
  percent, at most 2.4 pixels off on a 240-pixel plate. — *buys* a policy with no inline style
  (§ 4 SEC-3), and a page whose every style is in one file. — *undoing it costs* one allowance in
  the policy for style attributes, and the number under the tower already carries the exact value.
- **TO-7: The fonts ship as distributed, unconverted.** The design gives up smaller font files: the
  files are the ones the licence travels with, not a compressed conversion. — *buys* no question of
  a modified version under the Open Font License, and nothing to rebuild when a font updates. —
  *undoing it costs* a conversion step and a reading of the licence's reserved-name clause.
- **TO-8: Every end-to-end test that drives a browser runs in three legs.** The design gives up a
  short end-to-end run: the layer takes about three times tracker17's for those tests, and a test
  that drives no browser runs once (§ 4 TS-1). — *buys* the PRD's promise for every automated
  check, as the owner's rulings of 2026-11-20 and 2026-11-23 shaped the set, checked on every run
  rather than on the day of the finish line. — *undoing it costs* nothing in the code: a leg
  selection flag in the harness, which the bar then no longer meets. *(the count decided:
  `products/tracker18/docs/trail/sdd/cycle-8.md` § 5.1; why, RN-36)*
- **TO-9: The WebKit leg runs on the machine from the library's own build, not in a third
  container.** The design gives up one shape for the three legs: two start in containers through
  the runtime's socket and the way across, and one starts as a process on the machine from a folder
  under the home. — *buys* on a Mac, where the gate runs, the WebKit build Playwright's page says to
  run for "the closest-to-Safari experience" (§ 4 RT-4). It buys no third image to build, no way
  across for it and no server for the library inside a container, and a folder the gate tool's empty
  home and the shared testing rule already carry. — *undoing it costs* a third image carrying the
  library's Linux WebKit build and a server for it, a connection from the harness to that server,
  and the Mac build's nearness to Safari. In a container on a Mac the build is the Linux one.

## 10. Re-cut record

A cut meets a reality that contradicts it, and the contradiction is recorded here before the cut is
redrawn. Each entry names the seat whose ground moved, as § *Who decides what* says. Versions 4 and 5
folded two upstream changes, the browsers moving into built images and Edge leaving, with no entry
here. RN-23 and RN-25 hold those records, and this section opens with the first contradiction that
met a slice's bar as written (RN-34).

### RC-1 — 2026-11-23 — The third end-to-end leg: headless WebKit in place of the released Safari

- **Prior assumption:** `first-board`'s command half, "Both suites pass, in every supported
  browser", with the third leg the released Safari driven through `safaridriver` where the machine is
  a Mac (§ 4 RT-4 and TS-1 at version 7). The ground that moved is the CTO's: the command half of a
  *Reached when*, and the SRS, which changed upstream to version 5 on the same ruling. The PRD
  changed to version 5 too, on the CPO's side.
- **Observed reality:** on the owner's Mac the Safari leg passed only while Safari's window stayed in
  front and nobody touched the machine: "whenever safari loses focus, the test stops". The owner
  ruled on 2026-11-23, "Use WebKit.", choosing headless WebKit through a browser-engine library. Two
  other ways were offered and not taken: keeping the released Safari outside the gate, and running
  it in a separate session or virtual machine. The PM recorded the ruling in the companion's answer slot, quoting the owner
  (`products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1; the same words are in
  `products/tracker18/docs/trail/prd/cycle-5.md` § 4.1). A bar under a gate has to be met unattended,
  and this one could not be.
- **Retained:** the Chrome and Firefox legs from images built on the machine, the socket and the way
  across; every slice's *Delivers*; every behaviour bar; the order in § 7; § 2's shape and § 3's
  seams. Safari stays a supported browser on a Mac, and the owner may make their own calls in it
  (PRD § Success Metrics).
- **Changed:** the third leg is headless WebKit through Playwright's Python bindings, from the build
  the pinned release bundles, fetched once at setup and run on every machine the suite runs on (§ 4
  RT-4, TS-1). § 1's browser bullet, § 2's forces, § 4 MO-5, § 6's preamble and every "Both suites
  pass" line follow. So do `first-board`'s command and artifact lines, `slab-travel`'s command line,
  § 9 TO-3 and TO-9, § 11 R-1, R-5, R-10 and R-12, § 12 and the Open Questions. RN-33 holds the
  reasoning.
- **Stopped:** driving the released Safari in the end-to-end layer; `safaridriver --enable` in the
  setup instructions; the two claims about `safaridriver` the Open Questions carried.
- **Still unresolved:** whether the WebKit build the suite drives on a Mac focuses a button on a
  click as the released Safari does not, and whether it draws cross-document view transitions as
  Safari does from 18.2. `slab-travel`'s tests settle both, and nothing in the design depends on the
  first (Open Questions; § 11 R-5).

This re-cut moves no shape and no seam, so it is not itself an ADR. It does reverse ADR-0008's
Safari-on-the-Mac decision and the alternative ADR-0005 and ADR-0008 ruled out, and recording that
is the Principal Architect's (§ 12). When this revision was written, on 2026-11-23, the owner's
ruling stood unfolded on that seat's companion, `products/tracker18/docs/architecture_open_issues.md`
§ 3.1, and on the Principal PM's, `products/tracker18/docs/fdr_open_issues.md` § 3.1, which waits on
this fold for where the WebKit leg runs.

## 11. Technical risks

- **R-1: A press during a travel does not reach the live page in a browser that draws view
  transitions.** The evidence that `pointer-events: none` on `::view-transition` lets
  clicks through is from same-document transitions (`https://www.bram.us/2025/01/29/view-transitions-page-interactivity/`,
  read 2026-11-17), and the same source says the animated snapshots themselves never take a hit.
  — *shows up as* `slab-travel`'s second-press test failing in Chrome or WebKit, or the owner's
  second press in the released Safari not reaching the page. — *response*
  the script skips the running transition at the first input (§ 4 MO-3, MO-4), so the live page is
  all that is there to press; the test then checks the skip, and the travel is cut short at a press
  as `effects-never-block` allows.
- **R-2: Firefox ships cross-document view transitions with timing or capture rules that differ
  from Chrome's and Safari's.** — *shows up as* `slab-travel`'s travel tests failing in a new
  Firefox release that drew nothing before. — *response* nothing in the design moves; the Firefox
  leg joins the two that check the travel, and a difference in how it draws is a `DESIGN` item.
- **R-3: A board of 1,000 slabs on the 3D stage misses the one-second bar in one browser.** Each
  slab carries its own 3D transform and thickness shadows. — *shows up as* `first-board`'s 1,000-task
  load test exceeding 1 second in any browser. — *response* the slab's thickness and depth are drawn
  flat as shadows past a count the test finds, which is a change to DESIGN § Elevation & Depth and
  so a CDO item on `DESIGN`'s companion, recorded here under § 10 before the bar moves.
- **R-4: An image trails the vendor's current release.** A browser is current on the day its image
  was built, and the vendors release on their own schedules (§ 4 RT-4). — *shows up as* the run's
  release line naming a release behind the vendor's current one, which NFDR QC-40's review reads as
  not meeting SRS NFR-11. — *response* the instructions say to run the build command again with the
  network on, and the harness's release line is what makes the gap visible.
- **R-5: The WebKit build the suite drives differs from the released Safari.** Playwright builds
  its WebKit from WebKit's main branch with its own patches and does not drive the branded Safari
  (`https://playwright.dev/python/docs/browsers`, read 2026-11-23). So the gate shows what headless
  WebKit does, and nothing only the released Safari does (PRD § Success Metrics). Two differences are
  known to matter here. Safari does not focus a button on a click, which is why the departing mark
  is set at the submission and not read from focus (§ 4 MO-4; RN-18). Whether the build shares that
  is an Open Question, and nothing in the design depends on the answer. And Safari draws
  `backdrop-filter` and `preserve-3d` with its own rules, which the build may or may not share.
  — *shows up as* the owner's run-through or an inspected check in the released Safari failing where
  all three legs pass. Or as the WebKit leg failing where Chrome and Firefox pass, on a test that
  passes by hand in Safari. — *response* the owner may make every run-through and every inspected
  check in the released Safari (SRS § 8, its second and third rules), which is the one check that
  reaches it. A difference in how either draws falls under SRS NFR-16: the reduced-motion form of
  that move, as an item on `DESIGN`'s companion. A WebKit leg that draws no cross-document view transition takes
  Firefox's path (§ 4 MO-5), and `slab-travel`'s travel tests say so.
- **R-6: No container runtime, no socket where the harness looks, or an image not built, on the
  machine on the day of the check.** The socket is the one `DOCKER_HOST` names or else
  `/var/run/docker.sock` (§ 4 TS-1). On Linux with rootless Podman the runtime's socket sits under
  `XDG_RUNTIME_DIR`, which the gate tool's empty home drops. A gate that runs the suite inside a
  container or a macOS guest has no runtime socket by default; that does not reach tracker18 today,
  because its gates run on the owner's Mac (ADR-0008 § Consequences; NFDR § 8). — *shows up as* the
  Chrome or Firefox leg failing before any test runs. — *response* the leg fails rather than skips
  (§ 4 TS-1), naming the install step, `DOCKER_HOST` and the instructions' step for making a socket,
  or the build command, so the gap is visible; the instructions name the runtime and its socket as
  the suite's prerequisite and the build as its setup (§ 4 RT-4).
- **R-7: A check no machine can decide is read differently by the owner in two browsers.**
  Contrast over a moving effect at every moment, and focus beside a tilted slab at 400% zoom, are
  AC-32's inspected checks. — *shows up as* the owner failing one browser's inspection. — *response*
  the inspected checks are listed per screen in the suite's report so the owner walks the same list
  in each browser, and a failure is a `DESIGN` item.
- **R-8: The script's absence is a mode no bar checks.** With the script absent an entrance plays to
  its capped end rather than ending at the first input (§ 4 MO-3). — *shows up as* the owner using
  a browser with scripts disabled, which no supported configuration is. — *response* the design
  states the mode and promises nothing in it; every function still works there.
- **R-9: The design system's tokens change upstream.** `tokens.css` is a copy (§ 4 SF-1). — *shows
  up as* a difference between the copy and
  `system/projects/tracker18/material/tracker18-design-system/tokens.css`. — *response* a unit test
  compares the two files byte for byte, and a change reaches the product only through `DESIGN`.
- **R-10: Linux is named as supported, and the end-to-end suite has not passed there.** The owner's
  machine is macOS (tracker17's SDD § 11 R-9), and no run in the finish line's check uses Linux. No
  run of tracker18 on Linux has happened. When this revision was written, on 2026-11-20,
  `products/tracker18/` held tracker17's code copied in, and `tests/e2e/` held a driver fetch and no
  test. tracker17's one Linux run found a missing library for the browser build its pinned library
  fetched, and not a defect of the tracker (tracker17's SDD § 11 R-9). tracker18 fetches no browser
  build, so that finding does not carry: its Chrome and Firefox come from images built on the
  machine, and a Linux machine needs a container runtime that runs amd64 or arm64 Linux images
  (§ 4 RT-4). On Linux the WebKit leg also needs the build's system libraries, which
  `uv run playwright install --with-deps webkit` installs with administrator rights, and no run has
  shown that step on Linux either (§ 4 RT-4). — *shows up as* `uv run pytest tests/e2e/` failing on a
  Linux machine with such a runtime, both images built and the WebKit build installed; or any other
  setup or suite failure on Linux. — *response* § 4 RT-3
  has the setup instructions say the tracker has been checked on macOS only, and RT-4 has them name
  the runtime the suite needs. One green run of `uv run pytest tests/e2e/` on such a Linux machine
  would settle what remains, and no slice requires that run. A Linux failure that needs code of its
  own is a re-cut under § 10.
- **R-11: The pinned testing rule does not yet cover a browser started from an image.** The shared
  core's testing rule, `<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test
  reads nothing of the machine it runs on*, names an installed browser and its driver folder as the
  end-to-end layer's one exception, and no browser a test starts from an image through a socket. The
  owner's answer of 2026-11-20 widens the exception, and the widening is shared core's to write
  (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2; ADR-0008 § Consequences). Until
  the pinned core carries it, the Chrome and Firefox legs rest on the owner's answer and not on the
  rule's text. The finding
  `docs/findings/2026-11-20_the-end-to-end-exception-names-no-browser-started-from-an-image.md`
  carries the gap to the machinery owner. — *shows up as* the integrity pass or the commit-time
  isolation check raising the harness's reach to the runtime as a read of the machine. —
  *response* the owner's answer, cited: § 4 TS-1 and NFDR QC-88 state the one reach the answer
  allows, and nothing in the design moves when the rule's text catches up.
- **R-12: The WebKit build's folder is under the home, and a run that looks elsewhere fails every
  WebKit test.** The install command and the run read the same setting, `PLAYWRIGHT_BROWSERS_PATH`,
  and the gate tool's empty home sets it to where the folder resolves on the machine (§ 4 RT-4). A
  shell that sets it to another folder for one of the two moves where that one looks. — *shows up
  as* the WebKit leg failing and naming the install command on a machine where the install ran. —
  *response* the leg's failure names the folder it looked in and the setting, so the gap is visible,
  and the instructions say to run the install and the suite from the same shell.

## 12. What this design is not

**Above.** It never changes product goals or scope: tracker18 has exactly tracker17's features and
rules, and this document adds none and drops none (PRD § Core Features). It never changes a system
requirement: the SRS holds every requirement this document traces to, and a gap in the SRS found
here, such as the address this document chose for FR-42 or the screens FR-45 ranges over, is
settled here as a design fact or raised as a companion item, never written into the SRS. It never
changes the experience: every behaviour bar in § 6 restates a UXD entry, and where this document
and the UXD differ the UXD is right.

**Below.** It authors no ADR. The architecturally significant decisions are **surfaced**; the
Principal Architect records them, and this SDD references those records once they exist. It designs
no individual change: that is the delivery-tier Architect's `change_design.md`, one change at a time
against the system defined here. It makes no call on Behave: whether tracker18's behaviour is tested
with Behave is the Principal Architect's, per the project card, and nothing here depends on the
answer. It supersedes no ADR. The owner's ruling of 2026-11-23 reverses ADR-0008's Safari-on-the-Mac
decision and the alternative ADR-0005 and ADR-0008 ruled out (§ 10 RC-1). The Principal Architect
recorded it on the same day as ADR-0009, Accepted, which supersedes ADR-0008
(`products/tracker18/docs/adr/README.md`, read 2026-11-23). This document and ADR-0009 agree on the
design. One sentence of ADR-0009 § Decision still says every test runs once in each leg. The
companion's item says the PM has raised it on the architecture companion
(`products/tracker18/docs/trail/sdd/cycle-8.md` § 5.1). That correction is the Principal
Architect's, as § 4 TS-1's was this seat's (RN-36).

**What "surfaced" means, exactly:** the Principal Architect reads three surfaces of this document
and no fourth — **§ 2's shape table** (each alternative's *right when / wrong when / taken?* row),
**§ 9's trade-offs**, and **the SDD Review Notes**. That is the set, not a sample: a run that has
written those three has surfaced everything the recorder will look for. What earns a record, how one
is written, and what to do with a decision visible in the design but argued in none of the three are
`<CORE>/../skills/principal-architect/.claude/skills/product-architecture/prompts/rich.md`'s, not
this section's.

---

## SDD Review Notes

- **RN-1:** *(CTO)* *(added)* § 3 and § 4 carry tracker17's parts, seams and conditions by reference
  to tracker17's SDD at version 23, under the same IDs, and restate only what tracker18 changes —
  *because* SRS C-5 names tracker17's working code as the preferred starting point and pins its
  rules, and tracker17's SDD is where that code's design is stated. A copy here would be a second
  statement of each condition, free to drift from the one the code was built against. Keeping the
  IDs lets a reader put the two documents side by side, which PRD § Why This names as the point.
  The pin is version 23; a later change to tracker17's SDD reaches tracker18 only when this document
  says so. *(re: § 3, § 4; source: SRS C-5, § 3.1)*
- **RN-2:** *(CTO)* *(added)* This run opened six inputs the `product-sdd` skill's list does not
  name, and says so here so the next round can reproduce it: `DESIGN` and `CONTENT`, because the
  surface's components, motion table and the controls' words are theirs and the UXD defers to them
  (UXD UX-I6, "How the page is built to keep this order is for `DESIGN.md` and the SDD"); the two
  limit files, because SRS NFR-15 binds every one of their entries; tracker17's SDD, ADRs, NFDR, code
  and README, because they are the design of the code SRS C-5 carries; and the design system, because
  SRS FR-45 names it as the source of every token. None was read as a source of a requirement.
  Version 2 opened DESIGN again, at version 4, for its header and § Motion, because the owner's
  answer to cycle-1 § 2.2 sent the travel's second press to `DESIGN`'s companion and the re-cut
  landed there (DESIGN RN-24); and the design system's `components/LaneMove/README.md`, for the
  same item. It did not open CONTENT, the two limit files, or tracker17's documents and code again:
  no answer touched what this document derived from them, and every statement so derived stands as
  version 1 wrote it. Version 3 opened tracker17's SDD again, for § 4 RT-3 and RT-4 and § 11 R-9,
  because the answer to cycle-2 § 2.1 restates the first two and models the new risk on the third.
  It opened the heading of `products/tracker18/docs/fdr_open_issues.md` § 2.4, to confirm that the
  item RN-21 points at exists. And it opened the four vendor pages § 4 RT-4 names, to check the
  answer's reading against the pages on the same day; each read as the answer says. It did not open
  DESIGN, CONTENT, the two limit files or the design system: no answer touched what this document
  derived from them. Version 4 opened the records the answer to cycle-3 § 5.1 rests on, to check it
  against them on the same day: ADR-0008 and the ADR index; the architecture companion, its trail
  cycle 12 § 3.1 and its self-answer report 22; the NFDR's header and QC-86; the PRD, SRS, UXD and
  FDR companions, for the Edge items the Principal Architect raised there; tracker18's
  `pyproject.toml`; and the product tree's listing, for § 11 R-10. It did not open the vendors'
  repositories or Docker Hub: the figures RT-4 carries are the answering run's readings of
  2026-11-20, cited as such. It did not open DESIGN, CONTENT, the two limit files, the design system
  or tracker17's documents: no answer touched what this document derived from them. Version 5
  opened the records the answer to cycle-4 § 5.1 rests on, to check it against them on the same day:
  ADR-0008, now Accepted, and the ADR index; the architecture trail cycle 14 § 1.2, the owner's
  answer; the NFDR's header, § 9 and QC-88; `products/tracker18/docs/fdr_open_issues.md` § 3.1; the
  version lines of `<CORE>/doctrine/engineering/testing_doctrine.md` and
  `<CORE>/tools/empty_home.py`; the listing of `tests/e2e/`, for RN-25; and the listing of
  `docs/findings/`, for the finding R-11 names. It opened the PRD, the SRS and the UXD whole, at
  versions 4, 4 and 3, because the companion's item 2.1 says § 1's bullet lags them. It did not open
  Docker's or Podman's documentation: TS-1's reading of them is the answering run's, of 2026-11-20,
  cited as such. It did not open DESIGN, CONTENT, the two limit files, the design system or
  tracker17's documents: no answer touched what this document derived from them. Version 6 opened
  the fifth companion and its self-answer report 5, to read the round's two items. It opened the ADR
  index with each record's header, and the NFDR's header and headings, because the skill's list
  names them, and the listing of `trail/sdd/`, for the cycle number. It opened the PRD, the SRS and the
  UXD whole, at versions 4, 4 and 3, as the skill's list requires. It did not open the architecture
  trail, the FDR companion, the two shared-core files, `tests/e2e/` or `docs/findings/`: no item of
  this round touched what version 5 derived from them. It did not open DESIGN, CONTENT, the two
  limit files, the design system or tracker17's documents: no item touched what this document
  derived from them. Version 7 opened the sixth companion and its self-answer report 6, to read the
  round's one item. It opened the records the answer rests on, to check it against them on the same
  day: the product tree's listing, with `images/`'s and `.behave/`'s; the NFDR's header and QC-1; the
  architecture companion's § 3.1, the sibling item on the same folder; the project card; the root
  listing test, `tests/architecture/test_shapes.py`; and the Python skeleton tree's listing under
  `<CORE>/templates/skeleton-templates/python/`. In
  `<CORE>/doctrine/engineering/languages/README.md` it opened the registry's `Shell` row, § The
  resolution chain and § Conflict and polyglot, with the shell packet's listing beside it. It opened
  the ADR index with each record's header, because the skill's list names them, and the listing of
  `trail/sdd/`, for the cycle number. It opened the PRD whole at version 4. It opened the SRS at
  version 4 and the UXD at version 3 for their headers and headings, and SRS § 7 for C-5, because
  the item touches § 3 alone and no requirement moved. It did not open DESIGN, CONTENT, the two
  limit files, the design system or tracker17's documents: no item touched what this document
  derived from them. Version 8 opened the seventh companion and its self-answer report 7, to read
  the round's one item, and the PRD's trail cycle 5, which carries the same ruling. It opened the PRD and the SRS whole, at version 5 each, because both folded the ruling before this document
  did. It opened the UXD at version 3 for its header and every line that names a browser (UX-U1,
  UX-I13, § 9, RN-11, RN-15), because the ruling could have moved an experience condition and did
  not. It opened ADR-0003, ADR-0005 and ADR-0008 whole, with the ADR index, because the ruling
  reverses two of them. It opened the NFDR's header and every line of it that names Safari, and the
  architecture and FDR companions' § 3.1, the sibling items on the same ruling. It opened the end-to-end harness, because the WebKit
  leg's seam is drawn against a harness that exists: the listing of `tests/e2e/` and six of its
  modules, `conftest.py`, `drivers.py`, `legs.py`, `releases.py`, `failures.py` and
  `test_smoke.py`, with `pyproject.toml` and `images/`'s listing. It opened
  `<CORE>/tools/empty_home.py` version 1.2.0 and `<CORE>/doctrine/engineering/testing_doctrine.md`
  version 2.12.0 § *A test reads nothing of the machine it runs on*, to check what the gate and the
  rule already carry for Playwright's folder. It opened tracker17's SDD § 4 RT-4 and RN-80, with
  `products/tracker17/README.md`'s test section and `products/tracker17/pyproject.toml`, for how
  tracker17 fetched Playwright's build and worded its Linux step. It read five pages on 2026-11-23:
  `https://pypi.org/project/playwright/`, `https://playwright.dev/python/docs/intro`,
  `https://playwright.dev/python/docs/browsers`,
  `https://playwright.dev/python/docs/api/class-browser` and
  `https://github.com/microsoft/playwright/releases`, each cited where RT-4 and RN-33 use it. For the
  WebKitGTK alternative RN-33 weighs, it read
  `https://web-platform-tests.org/running-tests/webkitgtk_minibrowser.html` and the Ubuntu manual
  page for `WebKitWebDriver`, through a web search of the same day. It did not open DESIGN, CONTENT,
  the two limit files, the design system or the rest of tracker17's documents: no item touched what
  this document derived from them. Version 9 opened the eighth companion and its self-answer report
  8, to read the round's one item, and the seventh cycle beside them. It opened the records the
  answer rests on, to check it against them on the same day: the listing of `tests/e2e/`,
  `tests/e2e/conftest.py`'s module docstring, `tests/e2e/test_start_command.py`'s docstring, and the
  names of the tests in that file and in `tests/e2e/test_first_project.py`; SRS § 8's first rule;
  ADR-0009 whole, with the ADR index; and the NFDR's header. It did not run the suite's collection:
  the count of 50 ids, 16 per leg and 2 with none, is the answering run's measurement of 2026-11-23,
  cited as such. It opened the PRD, the SRS and the UXD whole, at versions 5, 5 and 4, as the skill's
  list requires. It did not open DESIGN, CONTENT, the two limit files, the design system or
  tracker17's documents: no item touched what this document derived from them. *(re: the header,
  § 2, § 3, § 4)*
- **RN-3:** *(CTO)* *(changed)* tracker18 runs one script in every page, where tracker17's SDD § 4
  EX-2 and § 9 TO-2 ran none — *because* three things the UXD and the design language require cannot
  be drawn by CSS: the floor and a slab turning toward the pointer and the sheen following it (UXD
  UX-I10; DESIGN § Elevation & Depth), an entrance that ends at the operator's first input (UXD
  UX-I11; `effects-never-block`), and the burst drawn on one canvas (DESIGN § Motion). The script is
  bounded to eight jobs, keeps nothing and changes no text, so UXD UX-I8 and UX-I9 hold by
  construction as they did; the eighth job, the departing mark, is RN-18's. SEC-3's policy allows
  the one file at the tracker's address and nothing inline. *(re: § 2, § 4 MO-3, SEC-3, EX-2; § 9
  TO-1; source: UXD UX-I10, UX-I11; DESIGN § Motion)*
- **RN-4:** *(CTO)* *(added)* The end-to-end layer drives the four released browsers through
  WebDriver with Selenium's Python bindings — *because* SRS NFR-11 requires "the released browser
  itself" in each of the four, and tracker17's library drives its own builds of Firefox and of
  Safari's engine, not the branded releases (`products/tracker18/docs/trail/srs/self_answer-1.md`
  § 2.6, which read Playwright's browser page). Each released browser speaks WebDriver through its
  own driver, and Selenium's driver manager finds the installed Chrome, Edge and Firefox and fetches
  the matching driver, with an offline mode for runs (`https://www.selenium.dev/documentation/selenium_manager/`,
  read 2026-11-17). Safari's driver ships with macOS and is enabled once with `safaridriver --enable`
  (`https://www.selenium.dev/documentation/webdriver/browsers/safari/`, read 2026-11-17). This closes
  the SRS's first open question. The pin is chosen at the first slice from the release current then;
  Selenium's Python package stood at 4.52.0 on its index as read 2026-11-17. The owner confirmed it
  with three additions (`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.1): the offline mode is
  the driver manager's own switch, `SE_OFFLINE`, set by the harness for its own process and not
  through a browser option; the driver cache is the machine's, `~/.cache/selenium`, so a fresh copy
  on the same machine fetches nothing and a fresh machine fetches once; and the administrator-password
  and one-session claims about Safari's driver rest on the record, because Apple's page could not be
  read, which § 11 R-5 and the Open Questions carry. Version 4 moves Chrome and Firefox into images
  built on the machine at setup and drops Edge, on the owner's ruling (RN-23). The driver manager,
  its offline switch and the cache under the home folder leave the design with that change, and the
  rest of this note stands as the record of versions 1 to 3. Version 8 keeps Selenium for the two
  released browsers and adds Playwright for the third leg, headless WebKit, on the owner's ruling of
  2026-11-23 (RN-33); the Safari sentences above are the record of versions 1 to 7. *(re: § 4 RT-4,
  TS-1; § 6 `first-board`; § 9 TO-3; § 11 R-5; source: SRS NFR-11, § Open Questions)*
- **RN-5:** *(CTO)* *(added)* tracker18's address is `127.0.0.1:8018` — *because* SRS FR-42 asks for
  an address of its own and leaves the number to this document (SRS RN-3). The port one above
  tracker17's reads as the next tracker and collides with nothing the instance runs. *(re: § 4 RT-5;
  source: SRS FR-42)*
- **RN-6:** *(CTO)* *(added)* The surface is its own part, `surface`, in its own unit, `web/surface`,
  and the project card's `Languages:` line must read `Python, JavaScript` — *because* § 3's units
  table names a language per unit from the card, the card is blank, and the template says the author
  decides which file is at fault. The card is: the units table states the design fact, and the card
  lists the languages. The CSS and the fonts have no packet, so the row names the one language that
  has one, JavaScript, which governs `motion.js`. The owner answered `Python, JavaScript`
  (`products/tracker18/docs/trail/sdd/cycle-1.md` § 1.1). The card still read `<blank>` on 2026-11-17,
  when this revision was written; the answer names a `product-card` run to write it, and this
  document does not edit the card. Version 7 adds `Shell` to the line, for `images/build.sh`, which
  no unit row carries; the two languages this note settles stand (RN-30). *(re: § 3, the units; § 6
  `first-board`, the artifact half)*
- **RN-7:** *(CTO)* *(added)* No style attribute is written into a page: a slab's lane is an
  attribute selector and a tower's height is one class per whole percent — *because* a policy that
  allows inline styles loosens § 4 SEC-3 for every page to serve one screen, and the number under
  each tower already carries the exact value (UXD UX-F6). The rounding is at most one percent of the
  plate's height. *(re: § 4 SF-1, SEC-3; § 9 TO-6; source: UXD UX-F6; DESIGN § Components)*
- **RN-8:** *(CTO)* *(added)* The travel is a cross-document view transition, with the slab under
  the pressed move button and the slab the landing page marks sharing one name, and Firefox takes
  the reduced-motion form — *because* the design system itself says "In a server-rendered app, do
  this with a cross-document view transition" (`components/LaneMove/README.md`), the pages stay
  whole and stateless, and SRS NFR-16 lets a browser that cannot draw a motion show the change as
  reduced motion would. Two things a person sees follow from it and are the CDO's to confirm: no
  travel in Firefox today, and a second press that starts the next travel from the landing place
  rather than from mid-air, which DESIGN § Motion at version 3 worded as "turns from where it is".
  The owner confirmed both (`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.2), checking the
  browser facts at their source the same day, and sent that DESIGN sentence to `DESIGN`'s companion
  as the CDO's to re-cut. The re-cut landed: DESIGN at version 4 states that the next travel starts
  from the lane the slab landed in (DESIGN RN-24), so the two documents agree. How the page being
  left names the departing slab was raised apart, as cycle-1 § 2.4, and RN-18 records it. *(re: § 4
  MO-4, MO-5; § 9 TO-2; § 11 R-1; source: UXD UX-F4, UX-I13; SRS NFR-16; DESIGN § Motion)*
- **RN-9:** *(CTO)* *(added)* An unpicked theme follows the machine through a media query in CSS,
  and the display controls' setting-dependent words are both written into the page and chosen by a
  media query — *because* the tracker cannot know the machine's light-or-dark or reduced-motion
  setting: it is read through the browser and changes without a request (SRS § 5.1, FR-58; UXD
  UX-I9). A string hidden with `display: none` leaves the accessible name, so the name matches the
  shown label (UXD UX-A5). Every string is one of CONTENT's complete strings; none is built from
  parts. *(re: § 4 DC-1, DC-2; source: SRS FR-58, FR-63; CONTENT § Message patterns, Display
  controls)*
- **RN-10:** *(CTO)* *(added)* After a display-choice press the page opens at the control pressed —
  *because* CONTENT asks for the new label to be announced as a status message without moving
  focus, and a live region does not announce content present at load. tracker17's RT-9, carried,
  already opens a page at the place of its action, so the pressed control is that place, its new
  name is what assistive technology reads, and focus stays where it was. DESIGN § Components leaves
  "how the announcement is built" to this document. *(re: § 4 DC-3; source: CONTENT § Message
  patterns, Display controls; DESIGN § Components; UXD UX-A5)*
- **RN-11:** *(CTO)* *(added)* The font files ship as distributed, unconverted, and every font stack
  names one family and no fallback — *because* the Open Font License attaches conditions to a
  modified version, and shipping the files unchanged with their notices meets SRS FR-61 with no
  reading of those conditions; and because a stack with no fallback is what lets the test tell a
  loaded face from a fallen-back one (SRS FR-62). *(re: § 4 FT-1; § 9 TO-7; source: SRS FR-60 to
  FR-62)*
- **RN-12:** *(CTO)* *(added)* The screens "every screen" ranges over are UXD § 6's UX-S3 to UX-S10,
  with UX-S11's controls on each but UX-S9, and the surface's four promises are checked on each by
  one end-to-end routine in every browser — *because* the SRS's second open question asks the UXD to
  name the screens and the tests to enumerate them, and UXD § 6 names them. The font check reads
  the browser's font set and each element's computed stack, and the outbound check reads the
  browser's resource timing entries, because both are standard in all three browsers where a
  browser-specific inspection is not. The count read four until version 6 (RN-28). *(re: § 4 TS-7; source: SRS § Open Questions, AC-11, AC-23,
  AC-28; UXD § 6)*
- **RN-13:** *(CTO)* *(added)* § 4's experience conditions and every behaviour bar in § 6 are the
  CTO's draft of the CDO's clauses — *because* the UXD describes each screen finished and says
  nothing about screens arriving in steps, and the no-long-motion rule before `long-motion-and-pause`
  is this document's reading of `motion-can-pause`. The owner confirmed every behaviour line and the
  three arrive-in-steps rules (`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.3): the lines
  restate their UXD entries, the rules keep every screen inside `motion-can-pause` and
  `reduced-motion-honoured` on the day it lands, and the still forms shown before
  `long-motion-and-pause` are the ones DESIGN § Motion's table gives the pause control, so nothing
  is designed twice. *(re: § 4 EX-2, EX-10, EX-15 to EX-21; § 6, every behaviour line and the
  preamble)*
- **RN-14:** *(CTO)* *(added)* The cut is eight slices, and three of its boundaries could reasonably
  have gone another way — *because* the carried code makes a slice cheap to widen, so where the
  boundary sits is appetite, which is the CPO's. `first-board` carries projects, tasks, the assignee
  list and the unreadable-data page in one slice where tracker17 took three; the six long motions
  land with the pause control in one slice; and the two themes are their own slice. Each was raised
  for the CPO, and the owner kept all three (`products/tracker18/docs/trail/sdd/cycle-1.md` §§ 3.1
  to 3.3): `first-board` because the first slice is where the surface is most likely to be wrong,
  and the Simple-to-set-up bar is met whole before anything is built on it; `long-motion-and-pause`
  because the alternative either ships long motion with no pause control or a control with nothing
  to pause; `two-themes` because two bars are each checkable alone and the slice stays free to move.
  *(re: § 6, S-1, S-3, S-4)*
- **RN-15:** *(CPO)* *(added)* § 1 is drafted from the PRD and the finish line and raises no item —
  *because* every sentence in it restates a PRD section or a finish-line bar, and nothing in it is
  this document's own call. It is the CPO's to overrule, and the companion stands open for that.
  *(re: § 1; source: PRD § Purpose, § Goals, § Core Features, § Why This; the finish line)*
- **RN-16:** *(CTO)* *(added)* The 1,000-task board's one-second bar is checked in the browser, in
  `first-board` — *because* UXD § Open Questions asks this document to settle how a board of up to
  1,000 slabs on the 3D stage meets the carried bar. The how is DESIGN RN-4's floor-and-angle stage,
  which keeps the 3D cost to one floor and a transform per slab, and the check is the load event
  within one second in each browser. What moves if it fails is § 11 R-3's. *(re: § 6 `first-board`,
  the command half; § 11 R-3; source: UXD § Open Questions; SRS NFR-1, AC-15)*
- **RN-17:** *(CTO)* *(added)* With the script absent the entrance plays to its capped end rather
  than ending at the first input, and the design promises nothing in that mode — *because* no
  supported configuration disables scripts, and `effects-never-block`'s skip clause needs the
  script. The entrance is capped at 1.5 seconds and never blocks input, so the limit's main clause
  holds with or without it. *(re: § 4 MO-3; § 11 R-8; source: `system/experience/visual_restrictions.md`,
  `effects-never-block`)*
- **RN-18:** *(CTO)* *(changed)* The page being left names the departing slab, or the theme segment,
  by a mark the script sets at the form's `submit` event, where version 1 read it from the move
  button's focus — *because* "Most browsers do give focus to a button being clicked, but Safari does
  not, by design" (`https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button`,
  § Clicking and focus, read 2026-11-17). Under the focus rule a pointer press in Safari named no
  element, so no pair formed and no travel was drawn, and the theme cross-fade failed the same way,
  in one of the three browsers § 4 MO-5 names and `slab-travel`'s bar requires. A keyboard press still
  worked, which is how the hole hid. The `companion-self-answer` run raised it as cycle-1 § 2.4 in
  the CTO's seat, with an empty slot, and this run decides it as the seat the item names: the call is
  a mechanism inside § 4, and nothing a person sees moves. A CSS-only form, `:active` on the button,
  does not hold through the navigation. A mark written by `web` cannot work, because the page being
  left was built before the press. The `submit` event fires for a pointer press and a keyboard press
  alike, so one mechanism names the slab in every browser. So `motion.js` takes an eighth job
  (MO-3), MO-4's two focus sentences are rewritten, and § 2's first two rows and its undoing
  paragraph, § 9 TO-1, `slab-travel`'s and `two-themes`'s command and artifact lines and § 11 R-5
  follow. With the script absent no travel is drawn, which MO-3's no-script mode and § 11 R-8
  already promise nothing of. *(re: § 2; § 4 MO-3, MO-4; § 6 `slab-travel`, `two-themes`; § 9 TO-1;
  § 11 R-5; source: `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.4, and
  `products/tracker18/docs/trail/sdd/self_answer-1.md` § Raised on this document)*
- **RN-19:** *(CTO)* *(added)* In Firefox the theme change is drawn with no cross-fade — *because*
  the theme cross-fade is a cross-document view transition on the root (§ 4 MO-4), and Firefox
  draws none today (MO-5). SRS NFR-16 and UXD UX-I13 let a browser that cannot draw a motion show
  the change as reduced motion would, and the owner confirmed that policy for the travel
  (`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.2); the theme change is the same mechanism in
  the same browser. One change of brightness is not a flash under UXD UX-A10. *(re: § 4 MO-5; § 6
  `two-themes`; source: SRS NFR-16; UXD UX-I13, UX-A10)*
- **RN-20:** *(CTO)* *(added)* Version 2 removed the companion and set Status to Settled —
  *because* the owner's seven answers resolve every item version 1 raised, and the one item raised
  since, cycle-1 § 2.4, is the CTO's and is decided in RN-18. The answered companion is kept whole at
  `products/tracker18/docs/trail/sdd/cycle-1.md`, and its absence beside this document is the done
  signal. *(re: the header)*
- **RN-21:** *(CTO)* *(changed)* § 4 RT-3 is restated under its own ID, and RT-4 bounds the
  end-to-end suite on Linux by where the browser vendors publish Chrome, Edge and Firefox, where
  tracker17's RT-4 bounded it by its pinned library's list — *because* the carried RT-3 pointed at
  two things this document did not hold. Its sentence "RT-4 says which" pointed at a list of Linux
  systems that tracker18's RT-4 dropped with Playwright. Its "(§ 11 R-9)" landed on this document's
  design-tokens risk, because § 4's carry rule reaches review notes and trail paths and not section
  pointers. The FDR could state no Linux rule until this document did, and a `companion-self-answer`
  run raised it as cycle-2 § 2.1 in the CTO's seat, with no draft. The same skill decided it in that
  seat, and this run folds the decision as written. The suite does run on fewer Linux systems than
  the tracker. The tracker runs on any Linux with Python 3.11 or later, and the suite needs Chrome,
  Edge and Firefox installed, because a missing browser fails its leg (TS-1). Where those are
  published for Linux is the vendors' call, and SRS NFR-11 asks for the release current on the day,
  so the bound is the vendors' and not a pin's. Their pages, read 2026-11-17 by the answering run
  and again by this one, give the same four families, 64-bit, and Selenium's page says Microsoft
  publishes no Edge for Linux arm64. The other branch, dropping the "fewer Linux systems" sentence
  because the suite runs wherever the browsers install, was true and told a Linux reader nothing
  they could act on. So RT-3 is restated with its pointers landing here, RT-4 states the rule and
  the dated list, and § 11 gains R-10. `first-board`'s artifact line cites this document's RT-3 and
  RT-4, and § 9 TO-3 names the bound's new source. The FDR's side, a rule in the shape of
  tracker17's R-120, is raised on `products/tracker18/docs/fdr_open_issues.md` § 2.4 and is the
  Principal PM's. Version 4 replaces the vendors' Linux lists with the container-runtime bound, because
  the browsers no longer install on the machine (RN-23). RT-3's sentence that the suite runs on fewer
  Linux systems than the tracker stands, and RT-4 still says which. *(re: § 4 RT-3, RT-4; § 6 `first-board`, the artifact half; § 9 TO-3; § 11 R-10;
  source: `products/tracker18/docs/trail/sdd/cycle-2.md` § 2.1, and
  `products/tracker18/docs/trail/sdd/self_answer-2.md` § 2.1)*
- **RN-22:** *(CTO)* *(added)* Version 3 folds the second companion, cycle-2, and removes it,
  and the document stays Settled — *because* the one item it carried was decided in the CTO's seat
  (RN-21) and nothing else was raised. The answered companion is kept whole at
  `products/tracker18/docs/trail/sdd/cycle-2.md`. RN-20's first words now read "Version 2", because
  a second removal made "this revision" ambiguous there; nothing else in it moved. *(re: the header;
  RN-20)*
- **RN-23:** *(CTO)* *(changed)* The end-to-end layer drives three browsers, Chrome and Firefox
  from images built on the machine at setup and Safari on the Mac, where versions 1 to 3 drove the
  machine's installed Chrome, Edge, Firefox and Safari — *because* the owner ruled on 2026-11-20
  that a stranger should not be forced to install browsers
  (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1). The ruling has three parts: the
  browsers come from a container image, Safari stays the Mac's own, and Edge is dropped if its image
  does not set up without trouble on Apple-silicon Macs. The Principal Architect measured that it
  does not, in ADR-0008, and raised the correction on this document's companion from downstream
  (`products/tracker18/docs/trail/sdd/cycle-3.md` § 5.1). A `companion-self-answer` run decided it
  in the CTO's seat, and this run folds the decision as written
  (`products/tracker18/docs/trail/sdd/self_answer-3.md` § 5.1). The images are built, not pulled,
  because Selenium's published images trail both vendors. That is the owner's-seat answer to the
  architecture companion's § 1.1 (`products/tracker18/docs/trail/architecture/self_answer-22.md`
  § 1.1), and it is what lets SRS NFR-11 stand as it reads. What moved: § 4 RT-4 and TS-1 state the
  design. § 2's forces, § 4 MO-5, § 6's command and artifact lines, § 9 TO-3 and TO-8, § 11 R-1, R-4,
  R-6 and R-10 and the first three Open Questions follow. A new Open Question carries the one point
  still the owner's, how a test reaches the container runtime (the architecture companion's § 1.2),
  which this design does not pick. Three things this fold records as they stood on 2026-11-20. First,
  ADR-0008 is Proposed, and its Decision still says Chrome and Firefox run from Selenium's published
  images; the built-image design reaches it when the architecture fold of § 1.1 lands. Where this
  document and that record disagree today, this document follows the answer the record will carry.
  Second, the SRS, at version 3, still names four browsers in NFR-11, NFR-13 and § 8, and narrows on
  its own companion (`products/tracker18/docs/SRS_open_issues.md` § 3.1). Where this document cites
  those requirements for the browser set, it says the set is as the owner's ruling narrowed it.
  Third, `tests/e2e/fetch_drivers.py` was on disk, with no test beside it. Its removal is the
  delivery tier's, through a change, and not this document's. Two kinds of line this fold narrows
  are not the CTO's. § 1's browser line and § 6's *Moves toward* lines are the CPO's, and
  `slab-travel`'s behaviour lines that named Edge are the CDO's. They narrow on the owner's ruling,
  which outranks every seat, and not on this seat's call. The PRD and the UXD they restate narrow on
  their own companions (`products/tracker18/docs/PRD_open_issues.md` § 4.1;
  `products/tracker18/docs/UXD_open_issues.md` § 3.1). The FDR's side is raised on
  `products/tracker18/docs/fdr_open_issues.md` § 3.1 and is the Principal PM's. Version 5 closes the
  new Open Question this note names: the owner answered it on 2026-11-20, and RN-25 records the
  fold. The three inputs this note records as they stood have each moved since, and RN-25 and RN-26
  say where they stand at version 5. *(re: § 1; § 2; § 4
  RT-4, TS-1, MO-5; § 6, every command line, `first-board`'s artifact half, `slab-travel`; § 9 TO-3,
  TO-8; § 11 R-1, R-4, R-6, R-10; Open Questions; source: `products/tracker18/docs/trail/sdd/cycle-3.md`
  § 5.1; `products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1;
  `products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1; ADR-0008)*
- **RN-24:** *(CTO)* *(added)* This revision folds the third companion, cycle-3, and removes it,
  and the document stays Settled — *because* the one item it carried was decided in the CTO's seat
  (RN-23) and nothing else was raised. The answered companion is kept whole at
  `products/tracker18/docs/trail/sdd/cycle-3.md`. RN-22's first words now read "Version 3", as
  RN-20's read "Version 2", because a third removal made "this revision" ambiguous there; nothing
  else in it moved. *(re: the header; RN-22)*
- **RN-25:** *(CTO)* *(changed)* The end-to-end layer reaches the container runtime through one
  socket, the one `DOCKER_HOST` names or else `/var/run/docker.sock`, and never through the home,
  where version 4 left the reach unpicked — *because* the owner answered the architecture
  companion's § 1.2 with option (b) on 2026-11-20
  (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2). ADR-0008, now Accepted, carries
  it in its Decision, and NFDR version 18 QC-88 makes it checkable. The PM raised on this document's
  companion that its Open Questions still called the point the owner's
  (`products/tracker18/docs/trail/sdd/cycle-4.md` § 5.1). A `companion-self-answer` run decided it
  in the CTO's seat, and this run folds the decision as written
  (`products/tracker18/docs/trail/sdd/self_answer-4.md` § 5.1). What moved: the Open Question is
  removed. § 4 TS-1 states the socket rule, and that a leg with no socket fails naming
  `DOCKER_HOST`. § 4 RT-4 names the socket as part of the suite's prerequisite, says a machine
  without one makes one, and binds the build command to the same socket. § 6 `first-board`'s
  artifact line names the socket in the README's prerequisites and the step for making one in its
  test section. § 9 TO-3 says how the runtime is reached. § 11 R-6 gains the socket among its
  causes, and § 11 gains R-11. One condition is this seat's own addition, inside its own part: the
  build command's reach. The owner's answer binds the run to the socket and says the build runs with
  the operator's own runtime client. Docker's client resolves a context before `DOCKER_HOST`, and on
  the owner's Mac that context pointed at a runtime that was not running while the socket answered
  (ADR-0008 § Context). Without the condition, setup can exit 0 and every leg then fail. The owner
  can override that one sentence, and the rest of the fold stands. Two things the answer touches are
  not this seat's and are not decided here. The instructions' words for making a socket are the
  FDR's (`products/tracker18/docs/fdr_open_issues.md` § 3.1, the Principal PM's). The testing rule's
  widening is shared core's (R-11). Of the three inputs RN-23 recorded as they stood: ADR-0008 is
  Accepted and its Decision names the built images; the SRS at version 4 names three browsers
  (RN-26); and `tests/e2e/fetch_drivers.py` was still on disk when this revision was written, on
  2026-11-20, its removal still the delivery tier's. *(re: § 4 RT-4, TS-1; § 6 `first-board`, the
  artifact half; § 9 TO-3; § 11 R-6, R-11; Open Questions; source:
  `products/tracker18/docs/trail/sdd/cycle-4.md` § 5.1;
  `products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2; ADR-0008; NFDR QC-88)*
- **RN-26:** *(CPO)* *(changed)* § 1's browser bullet cites the PRD and the SRS at version 4 for
  the three browsers, and no longer says the SRS names four or that the PRD narrows on a companion —
  *because* both documents moved after version 4 of this document was written. SRS NFR-13 at
  version 4 names Chrome, Firefox and Safari (SRS RN-22). PRD version 4 says the same (PRD § UX
  Notes, "Where people use it"; § Out of Scope, "Edge"). And `PRD_open_issues.md` is folded and
  gone, so the bullet's pointer led nowhere: `ls products/tracker18/docs/*_open_issues.md` listed
  `fdr_open_issues.md` and `SDD_open_issues.md` only, read 2026-11-20. § 1 is the CPO's by § *Who
  decides what*, so the redraft was this seat's best-effort text, and at version 5 it awaited that
  seat's confirmation on the companion's item 2.1. A `companion-self-answer` run raised that item on
  2026-11-20 (`products/tracker18/docs/trail/sdd/self_answer-4.md` § Raised on this document). The
  same kind of run confirmed the bullet in the CPO's seat on the same day, as written, having read
  each thing it cites (`products/tracker18/docs/trail/sdd/cycle-5.md` § 2.1; the reasoning is in
  `products/tracker18/docs/trail/sdd/self_answer-5.md` § 2.1). Version 6 folds the confirmation: the
  bullet's words are unchanged, and its awaiting-the-CPO marker is replaced by the confirmed marker.
  Nothing in § 2 to § 12 depends on the bullet's wording. RN-23's dated record of how the inputs
  stood is history and stays. *(re: § 1; source: PRD § Success Metrics, the
  supported-browsers paragraph; SRS NFR-11, NFR-13, NFR-16, RN-22)*
- **RN-27:** *(CTO)* *(added)* Version 5 folds the fourth companion's answered item and keeps the
  companion on disk with one item, so this document is Draft — *because* item 5.1 was answered and
  item 2.1 was not, and the skill sets Status from the companion's presence, never from a tally of
  answers. The answered companion is kept whole at `products/tracker18/docs/trail/sdd/cycle-4.md`.
  The PM opened that companion in a `shukuba-refine` run of 2026-11-20, not a run of this skill,
  and this run rewrites it to the companion template with item 2.1 alone. Settled returns when that
  item is answered and the companion is removed, and version 6 is that return (RN-28, RN-29).
  *(re: the header)*
- **RN-28:** *(CTO)* *(changed)* Three browser counts move to three browsers — *because* version 4
  narrowed the browsers to three (RN-23) and these counts did not move with it. § 11 R-5 now says
  the Safari leg fails where the other two pass. § 11 R-2 now says the Firefox leg joins the two
  that check the travel. RN-12 now says the font check and the outbound check are standard in all
  three browsers. A `companion-self-answer` run found two of them on 2026-11-20 while answering item
  2.1 in the CPO's seat. It measured them with
  `grep -n -E 'all four|other three' products/tracker18/docs/SDD.md`, which printed R-5's line and
  RN-12's. It raised them as the fifth companion's item 2.2 in the CTO's seat, with an empty slot
  (`products/tracker18/docs/trail/sdd/cycle-5.md` § 2.2;
  `products/tracker18/docs/trail/sdd/self_answer-5.md` § Raised on this document). This run decides
  the item as the seat it names. § 11 and the review notes are the CTO's by § *Who decides what*, the
  change is a count catching up with a call the owner already made, and no design moves. The third
  count, R-2's, the item did not name, and its search did not reach: R-2 said the Firefox leg "joins
  the three that check the travel". Those three were Chrome, Edge and Safari, the browsers other than
  Firefox that draw a view transition, and they are now Chrome and Safari, as § 11 R-1 already says.
  This run found it while reading § 11 for the item, and fixes it in the same place. The standing
  rule is that a small defect found while walking is fixed where it stands
  (`<CORE>/doctrine/governance/found_while_walking.md` § The rule, clause 1). RN-12 keeps a live
  count rather than marking it the record of version 1. Its reason, that both checks use interfaces
  every supported browser carries, holds for three browsers as it did for four. RN-4 and RN-21 keep
  their counts of four, because each says in its own words that it records an earlier version. Every
  other present-tense browser count in this document already read three, checked 2026-11-20 with
  `grep -n -E '\bfour\b|other three|all three' products/tracker18/docs/SDD.md`. *(re: § 11 R-2,
  R-5; RN-12; source: `products/tracker18/docs/trail/sdd/cycle-5.md` § 2.2;
  `products/tracker18/docs/trail/sdd/self_answer-5.md` § Raised on this document)*
- **RN-29:** *(CTO)* *(added)* Version 6 folds the fifth companion, cycle-5, and removes it, and
  this document returns to Settled — *because* nothing in it is left for the owner. Its item 2.1 was
  answered in the CPO's seat (RN-26), its item 2.2 was decided in the CTO's seat (RN-28), and
  nothing else was raised. The answered
  companion is kept whole at `products/tracker18/docs/trail/sdd/cycle-5.md`, as intake read it, so
  item 2.2's slot there is still at its placeholder. The decision on that item is RN-28's, as
  version 2 decided cycle-1 § 2.4 in RN-18 rather than in a slot. The PM opened the fourth
  companion in a `shukuba-refine` run (RN-27), and the fifth is version 5's rewrite of it, so the
  two cycles share one origin. *(re: the header; RN-27)*
- **RN-30:** *(CTO)* *(changed)* § 3's units paragraph places `images/` at the product root outside
  both units, with no unit row, and says the project card's `Languages:` line reads
  `Python, JavaScript, Shell` — *because* the product root held a folder § 3 did not place, with a
  file no declared language governs. `images/` holds `build.sh`, `chrome/Dockerfile` and
  `firefox/Dockerfile`, and nothing else (`find products/tracker18/images -type f`, run 2026-11-21).
  They are what § 4 RT-4 and § 6 `first-board`'s artifact line ask for, so the folder is there by
  design. The PM raised the gap from downstream in a `shukuba-refine` run of 2026-11-21
  (`products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1). A `companion-self-answer` run decided it
  in the CTO's seat, the seat the item names and § *Who decides what* gives § 3 to; its reasoning is
  `products/tracker18/docs/trail/sdd/self_answer-6.md` § 5.1. This run checked each thing the answer
  rests on and folds it. Outside both units, because the root unit's frame is the Python packet's
  layout for a package root, and that layout holds no folder of image build definitions. The Python
  skeleton tree holds `main.py`, `errors.py`, `pyproject.toml`, `tests/`, a `README.md` and a
  `.gitignore` (`<CORE>/templates/skeleton-templates/python/`, listed 2026-11-21). NFDR QC-1 already
  places `.behave/` the same way. The architecture companion's § 3.1 drafts QC-1 to say the same of
  `images/`, so the two records will agree once that item is folded. No unit row, because the units
  table is one row per distinct `Lives in` value and no part lives in `images/`. A seventh part for
  the image build would move QC-1's six parts, ADR-0002 and the root listing test, and nothing asked
  for that. That test reads the Python parts (`tests/architecture/test_shapes.py`,
  `test_the_top_level_parts_are_the_five_the_sdd_names`), and `images/` holds no Python module, so it
  passes with the folder there. `Shell` on the card, because the language registry governs `.sh`
  files through the shell packet, and a polyglot product applies each declared packet by the
  extensions of the files a task touches. Under `Python, JavaScript` alone, a `.sh` file is governed
  by no declared packet (`<CORE>/doctrine/engineering/languages/README.md` § The language registry,
  § Conflict and polyglot). The template's rule runs one way: a language a unit row names must be on
  the card, and the card may name a language no unit row carries
  (`<CORE>/templates/product-templates/sdd_template.md` § 3, the units). § 6 `first-board`'s
  artifact line restated § 3's card fact and left the images' home to the change design, so it now
  follows § 3 on both. RN-6's two languages stand, and RN-6 says so. The card read
  `Python, JavaScript` when this revision was written, on 2026-11-21. A `product-card` run writes
  the card, and this document does not. This run added no check to the card's `Test command:`, such
  as a shell parse of `images/build.sh`: the suite that gates the product is pytest, and the card's
  command is the card's. *(re: § 3, the units; § 6 `first-board`, the artifact half; RN-6; source:
  `products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1;
  `products/tracker18/docs/trail/sdd/self_answer-6.md` § 5.1)*
- **RN-31:** *(CTO)* *(added)* Version 7 folds the sixth companion, cycle-6, and removes it, and
  this document stays Settled — *because* nothing in it is left for the owner. Its one item, 5.1,
  was decided in the CTO's seat (RN-30), and nothing else was raised. The PM opened the sixth
  companion in a `shukuba-refine` run of 2026-11-21, not a run of this skill, as it opened the
  fourth (RN-27). The answered companion is kept whole at
  `products/tracker18/docs/trail/sdd/cycle-6.md`. *(re: the header; RN-29)*
- **RN-33:** *(CTO)* *(changed)* The end-to-end layer's third leg is headless WebKit, through
  Playwright's Python bindings, from the build the pinned release bundles, run on the machine itself
  on every machine the suite runs on, where versions 4 to 7 drove the released Safari through
  `safaridriver` on a Mac — *because* the owner ruled on 2026-11-23, "Use WebKit." On the owner's
  Mac the Safari leg passed only while Safari's window stayed in front and nobody touched the
  machine, so it could not run unattended. Of three ways offered, the owner chose headless WebKit
  through a browser-engine library. The PM raised it from downstream in a `shukuba-refine` run of
  that day and recorded the ruling in the item's answer slot, quoting the owner
  (`products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1). The ruling outranks every seat. The PRD
  at version 5 and the SRS at version 5 folded it first, and this document reads the bar from them
  (PRD § Success Metrics; § Out of Scope, "Automated checks in the released Safari"; SRS NFR-11,
  NFR-16, § 5.3, RN-23). The automated checks run in the released Chrome and Firefox and in headless
  WebKit, and no automated check runs in the released Safari. The WebKit leg runs on every machine
  the suite runs on, each run names the WebKit build it drove, and no particular WebKit release is
  required. Four calls the ruling left to this seat are decided here, inside § 4, § 9 and § 11, which
  § *Who decides what* gives the CTO. None changes what the product promises or shows, so none is
  routed to the owner. **The library is Playwright.** Three alternatives were weighed. WebKitGTK's
  own WebDriver, `WebKitWebDriver`, through Selenium in a third container would keep one protocol
  and one shape for all three legs. It lost on three counts. WebKitGTK has no headless mode of its
  own and runs under a virtual display
  (`https://web-platform-tests.org/running-tests/webkitgtk_minibrowser.html`, read 2026-11-23). It
  is WebKit's GTK port and not the engine Safari runs. And the owner's ruling names a browser-engine
  library's headless build. Playwright's WebKit in a third container would keep one shape. It lost
  because on a Mac the build in the container is the Linux one, where Playwright's own page says to
  run WebKit on a Mac "for the closest-to-Safari experience". It also needs a server for the library
  inside the container and a connection to it (§ 9 TO-9). Playwright for all three legs would keep
  one library. It lost because its Firefox is its own build and not the released Firefox SRS NFR-11
  requires, and because it does not speak to the chromedriver and geckodriver the two images run
  (RN-4). So two libraries sit behind one port of the harness, which NFDR QC-74 already requires of
  it. The harness as built hides Selenium behind one adapter module and one session type, read
  2026-11-23 in `tests/e2e/drivers.py`, and the WebKit leg takes a second adapter of the same shape. **Where the
  leg runs** is the SRS's, not this seat's: on every machine (SRS RN-23), and this document only
  drops the Mac condition `legs_for` in `tests/e2e/legs.py` carries today. **How the build is
  fetched:** `uv run playwright install webkit` at setup, with the network on, into Playwright's
  folder under the home. The folder is the machine's and not the copy's, as the owner ruled for the
  driver cache in `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.1, and as tracker17 fetched its
  Chromium (tracker17's SDD § 4 RT-4). The pin fixes the build, which is how SRS § 5.3's "where the
  build arrives with a declared dependency, C-8 fixes it" is met. The figures RT-4 carries, 1.65.2
  on 2026-11-14 and WebKit 27.2 in the 1.65 notes, are this run's readings of 2026-11-23. The pin
  itself is chosen at the slice. The gate needs no change for it: `<CORE>/tools/empty_home.py`
  version 1.2.0 sets `PLAYWRIGHT_BROWSERS_PATH` to where the folder resolves. The shared testing
  rule at version 2.12.0 already reads Playwright's folder as toolchain on a ground of its own, so
  R-11 stays about the image-started legs. On Linux the build's system libraries are a prerequisite
  the install command's `--with-deps` form fetches with administrator rights, as tracker17's
  instructions say of Chromium. That is the one browser-related install the suite asks of a Linux
  operator. R-10 carries it, because the owner's machine is a Mac and no run on Linux has happened.
  **What the release line names** for the leg: the version the build reports through the library,
  which Playwright's `browser.version` returns as a string
  (`https://playwright.dev/python/docs/api/class-browser`, read 2026-11-23), and the library's pinned
  release, in one line. Together they name the build where either alone does not. **How MO-4's
  dependence on Safari's focus behaviour is checked now:** by nothing automated, and that is a
  decision. The departing mark is set at the form's submission and never read from focus, so the
  mechanism does not depend on whether a browser focuses a pressed button. Safari's behaviour is why
  the mechanism exists, not something it needs shown (RN-18; ADR-0003 § Consequences, *Dependence*).
  `slab-travel`'s departing-mark test keeps its assertion on the mark in every leg and records
  whether the button held focus. So the answer for the WebKit build is read rather than guessed, and
  the Open Questions carry it. The released Safari's own behaviour is reached by the owner's
  calls and inspections in Safari, which SRS § 8's second and third rules allow, and by no gate.
  Two of this document's parts that other seats decide moved, and each is settled by an input, not
  by this seat. § 1's browser bullet and `first-board`'s *Moves toward* line are the CPO's, and they
  restate PRD version 5 § Success Metrics. `slab-travel`'s behaviour line still reads "In Chrome and
  Safari the slab flies", and it stands. It is the CDO's clause about what a person sees in a
  supported browser, and the ruling moved where the automated checks run, not what Safari draws.
  One sibling fact is recorded and not acted on: the UXD at version 3 cites the PRD's "three-browser
  paragraph" in UX-I13's trace and RN-11, which PRD version 5 reworded. No UXD entry this document
  derives from moves with it, and the UXD is the CDO's. What moved here: RT-4 and TS-1 state the
  design. § 1, § 2's forces 2, 4 and 6 and its closing paragraphs, § 4 MO-5, § 6's preamble and
  every "Both suites pass" line follow. So do `first-board`'s command and artifact lines,
  `slab-travel`'s command line, § 9 TO-3, TO-8 and TO-9, § 11 R-1, R-5, R-10 and R-12, § 12 and the
  Open Questions. § 10 opens with RC-1 (RN-34). Three things this fold records as they stood on
  2026-11-23. `pyproject.toml`'s `dev` group pins `selenium==4.53.0` and no `playwright`.
  `tests/e2e/` holds a Selenium adapter, a Safari leg through `/usr/bin/safaridriver`, a
  `legs_for(on_mac)` that adds Safari on a Mac only, and a smoke test. The WebKit adapter and the
  dropped Mac condition are the delivery tier's, through a change, and not this document's. And the
  owner's ruling stood unfolded on the architecture companion and the FDR companion, each § 3.1, so
  ADR-0008 still decides Safari on the Mac and the FDR's R-138 to R-140 still name `safaridriver`.
  Where this document and those records disagree today, this document follows the ruling they will
  carry. *(re: § 1; § 2; § 4 RT-4, TS-1, MO-5; § 6, the preamble, every command line,
  `first-board`'s artifact half and *Moves toward*, `slab-travel`; § 9 TO-3, TO-8, TO-9; § 10 RC-1;
  § 11 R-1, R-5, R-10, R-12; § 12; Open Questions; source:
  `products/tracker18/docs/trail/sdd/cycle-7.md` § 5.1; PRD § Success Metrics, § Out of Scope; SRS
  NFR-11, NFR-16, § 5.3, RN-23)*
- **RN-34:** *(CTO)* *(added)* § 10 opens at version 8 with RC-1, where versions 4 and 5 folded
  upstream changes without a re-cut record — *because* the template re-cuts when a slice's *Reached
  when* cannot be met as written, or when the PRD, SRS or UXD changed upstream, and this is the
  first fold whose trigger is the first kind. The PM found that `first-board`'s command half could
  not be met unattended with the released Safari, and the owner ruled on it. Versions 4 and 5 moved
  on upstream changes alone, the browsers into images and Edge out, and recorded them in RN-23 and
  RN-25 with no entry here. That was a gap against the template's second trigger, and it is said
  here rather than repaired: writing those two records now would date them to a day they were not
  written. RC-1 names the CTO as the seat whose ground moved, because the command half of a bar and
  the SRS are both this seat's; the PRD moved on the CPO's side, and RC-1 says so. *(re: § 10;
  source: `<CORE>/templates/product-templates/sdd_template.md` § 10)*
- **RN-35:** *(CTO)* *(added)* Version 8 folds the seventh companion, cycle-7, and removes it, and
  this document stays Settled — *because* nothing in it is left for the owner. Its one item, 5.1,
  holds the owner's own ruling, as the PM recorded it. The four calls the ruling left to this seat
  are decided in RN-33, inside the parts § *Who decides what* gives the CTO. The PM opened the
  seventh companion in a `shukuba-refine` run of 2026-11-23, not a run of this skill, as it opened
  the fourth and the sixth (RN-27, RN-31). The answered companion is kept whole at
  `products/tracker18/docs/trail/sdd/cycle-7.md`. *(re: the header; RN-31)*
- **RN-36:** *(CTO)* *(changed)* § 4 TS-1 and § 9 TO-8 now count a test that drives a browser once
  per leg, and a test that drives no browser once — *because* version 8's "every test once in each
  leg" was false of the suite. `tests/e2e/` holds two tests that drive no browser:
  `test_start_command.py`'s one test, which starts the real start command against a held address,
  and `test_first_project.py`'s first, which reads the started tracker's console line. Neither asks
  for the `browser` fixture, so each is collected once with no browser id. The answering run
  measured the collection on 2026-11-23: 50 ids, 16 under `chrome`, 16 under `firefox`, 16 under
  `webkit` and 2 with none (`products/tracker18/docs/trail/sdd/self_answer-8.md` § 5.1). The PM
  raised the defect from downstream in a `shukuba-refine` run of that day
  (`products/tracker18/docs/trail/sdd/cycle-8.md` § 5.1). A `companion-self-answer` run decided it in
  the CTO's seat, the seat the item names and the seat § *Who decides what* gives § 4 and § 9 to.
  This run checked each thing the answer rests on and folds it. The item's draft said "opens a page"
  and "opens no page". The answer takes the SRS's term, "drives no browser", because SRS § 8's first
  rule already draws the line in those words, and three documents saying it one way is what
  `<CORE>/doctrine/governance/single_source.md` asks. The mechanism is named so a reader can predict
  the count for a test not yet written: the `browser` fixture is session-scoped and takes one
  parameter per leg, as `tests/e2e/conftest.py`'s docstring states. Nothing else in TS-1 moves. A
  leg whose browser cannot start still fails and does not skip, and the two tests that drive no
  browser still run then. SRS NFR-11 holds as it reads: every run drives all three legs, and a test
  with no browser id is not a leg. TO-8's heading carried the same overstatement, which the item did
  not name and the answer did, so the fold corrects both; that is the shape RN-28 records for R-2.
  This run found one more sentence while reading § 12 for the fold. It said no record yet held the
  ruling of 2026-11-23, and ADR-0009 does, Accepted and superseding ADR-0008
  (`products/tracker18/docs/adr/README.md`, read 2026-11-23). § 12 now says so, under the standing
  rule that a small defect found while walking is fixed where it stands
  (`<CORE>/doctrine/governance/found_while_walking.md` § The rule, clause 1). ADR-0009 § Decision
  carries the sentence TS-1 carried, and the item says the PM has raised it on the architecture
  companion. The correction there is the Principal Architect's, and this document does not make it.
  *(re: § 4 TS-1; § 9 TO-8; § 12; source: `products/tracker18/docs/trail/sdd/cycle-8.md` § 5.1;
  `products/tracker18/docs/trail/sdd/self_answer-8.md` § 5.1; SRS § 8, NFR-11)*
- **RN-37:** *(CTO)* *(added)* Version 9 folds the eighth companion, cycle-8, and removes it, and
  this document stays Settled — *because* nothing in it is left for the owner. Its one item, 5.1,
  was decided in the CTO's seat by a `companion-self-answer` run, and its answer slot says so: the
  answer is a stand-in's, not the owner's (RN-36). Nothing else was raised. The PM opened the eighth
  companion in a `shukuba-refine` run of 2026-11-23, not a run of this skill, as it opened the
  fourth, the sixth and the seventh (RN-27, RN-31, RN-35). The answered companion is kept whole at
  `products/tracker18/docs/trail/sdd/cycle-8.md`. *(re: the header; RN-35)*

---

## Open Questions

- [OPEN: Whether `pointer-events: none` on `::view-transition` lets a press reach the live landing
  page during a cross-document travel in Chrome and WebKit, as it does for a same-document
  transition, and in the released Safari where the owner uses it. `slab-travel`'s second-press test
  settles it for the two legs, and § 11 R-1 names the response if not.]
- [OPEN: Whether a board of 1,000 slabs, each with its own 3D transform and thickness, meets the
  one-second bar in all three legs. `first-board`'s load test settles it, and § 11 R-3 names what
  moves if not.]
- [OPEN: Which releases of Chrome and Firefox the first suite run drives, and which WebKit build.
  The two releases are read on the day `first-board`'s images are built; the build is the one the
  `playwright` pin names, chosen at the slice; and the run names all three (§ 4 TS-1). The Selenium
  half of this question is closed: `pyproject.toml` pinned `selenium==4.53.0` when this revision was
  written, and held no `playwright` pin on 2026-11-23.]
- [OPEN: Whether the WebKit build the suite drives on a Mac focuses a button on a click, as the
  released Safari does not, and whether it draws cross-document view transitions, as Safari does
  from 18.2. `slab-travel`'s departing-mark test records the first and its travel tests settle the
  second. Nothing in the design depends on the first (§ 4 MO-4), and § 4 MO-5 and § 11 R-5 hold
  either way on the second.]
