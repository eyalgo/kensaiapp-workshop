# SRS open issues — ka-desk

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

---

## 1. Open issues — technical questions with no answer yet

### 1.1 Is the approved look of 2026-11-19 still the statement of ka-desk's experience, now that the card reads `full`?
- **Why it matters:** C-8 and AC-13 hold the running app to the approved look, as the PRD's
  § UX Notes and its *Shows the design* bar say. The PRD gives its reason as: "Under this project's
  definition there is no separate experience document". On 2026-12-03 the project card's
  `Definition:` became `full` (`system/projects/ka-desk/project.md`), so an experience document
  (the UXD) and a design language are now due beside this SRS. If they later depart from the
  approved look, C-8 and AC-13 name the wrong thing to match. This is a product call, so it is
  yours or the CPO's: the SRS only follows it. If the answer changes the PRD, `product-prd` makes
  that change, and this SRS follows it on its next run.
- **Answer:** The change belongs to the PRD, and it is now carried on its open-issues file,
  `products/ka-desk/docs/PRD_open_issues.md` § 2.1. The proposal there: the approved look stays the
  owner's approved input and the bar the owner signs off against, and the UXD and the design language
  state the experience, written from it. The PRD's sentence that there is no separate experience
  document is no longer true and goes. Whether the design run may depart from the approved look stays
  the owner's own call. Until that item is folded into the PRD, C-8 and AC-13 stay as they are,
  because the PRD still names the approved look, and this SRS follows the PRD on its next run. The
  reasoning is in `products/ka-desk/docs/trail/srs/self_answer-1.md`. (stand-in answer, not the owner's)

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

### 2.1 Carry seven of your answers on the FDR's open-issues file into the SRS
- **Drafted into the SRS:** Each line below is a call the PRD leaves open. You already made each one
  when you answered the FDR's open-issues file, and the SRS states it as you made it. The SRS cannot
  cite the FDR as a source, because the FDR is written from the SRS and not the other way round. So
  your confirmation here is what makes each one the SRS's own.
  - **(a)** FR-29: a part the journey server cannot give yet keeps its place and says it cannot be
    shown yet; it never reads as empty (your answer, `trail/fdr/cycle-1.md` § 2.1).
  - **(b)** FR-37: a walk is shown as gone when KensaiApp's own check finds its run dead, and the
    check comes from the journey server (your answer, `trail/fdr/cycle-1.md` § 2.4).
  - **(c)** FR-45: a started move is offered again once the journey server says no run for it is
    going, whether or not ka-desk restarted (your answer, `trail/fdr/cycle-4.md` § 2.4).
  - **(d)** FR-65: an unreadable setting is set aside untouched, ka-desk starts as on first use, and
    the screen says so with the old file's path (your answer, `trail/fdr/cycle-3.md` § 3.2).
  - **(e)** FR-18: a core found from the instance is used even where a core you chose is kept with
    it (your answer, `trail/fdr/cycle-4.md` § 2.5).
  - **(f)** FR-20 and FR-21: ka-desk holds its own list of the tools KensaiApp needs, which is
    Claude Code, git and uv. A tool counts as missing only when it is not on the computer, so an
    older version does not count. Each pointer leads to `https://github.com/eyalgo/kensaiapp` (your
    answers, `trail/fdr/cycle-5.md` § 2.1 and `trail/fdr/cycle-6.md` §§ 2.1 and 2.2).
  - **(g)** FR-19, with FR-7 and FR-15: there is no separate "KensaiApp is missing" screen. A
    computer without KensaiApp shows as first use, or as an instance whose core cannot be found.
    Both screens point to `https://github.com/eyalgo/kensaiapp` (your answers,
    `trail/fdr/cycle-4.md` § 1.1 and `trail/fdr/cycle-7.md` § 3.1).
- **Rationale:** The PRD does not make these calls, and each changes what you see, so none is the
  CTO's to decide. Asking each again would ask you to repeat yourself, so they come as one item.
  Two of them depart from the PRD's own words, and the SRS records each as a *changed* note: (c)
  in RN-19, and (g) in RN-18. Confirming them keeps the PRD's wording as it is, and the SRS reads
  the PRD through your answers. If you want the PRD's wording changed to match, that is a
  `product-prd` run.
- **If overridden:** Name the letters you override, and what to do instead. Each letter moves only
  its own requirements:
  - (a) moves FR-29's second sentence, AC-18 and DR-8, which say a gated part reads "cannot be shown
    yet".
  - (b) moves FR-37 and AC-8's gone-walk case.
  - (c) moves FR-45's second sentence, AC-16 and RN-19. Without it, a move whose run died stays
    unoffered until ka-desk restarts, and RN-19 is removed.
  - (d) moves FR-65, DR-10 and AC-20.
  - (e) moves FR-18 and AC-4's last sentence.
  - (f) moves FR-20, FR-21, DR-7 and AC-5. A different list, or a version check, changes what AC-5
    takes away in turn.
  - (g) moves FR-19 and RN-18, and adds a "KensaiApp is missing" screen to § 5.1, with the test that
    tells it apart from first use.
- **Confirm or override:** confirm, with two additions. All seven letters match the owner's answers
  where the item cites them. First, FR-20 should say what "on the computer" means: a tool is on the
  computer when the owner's login shell finds it, whether or not ka-desk was opened from its icon. A
  file that only offers to install the tool, as macOS's git does before Apple's developer tools are
  installed, does not count. An app opened from its icon does not get the owner's shell `PATH`, so
  without this, Claude Code or uv installed under the owner's home could read as missing. The NFDR
  already builds it this way (QC-43, QC-44). Second, the PRD still says the opposite of (c) and (g).
  That change is carried on `products/ka-desk/docs/PRD_open_issues.md` § 2.2, and RN-18 and RN-19
  stand until the PRD takes it. The reasoning is in
  `products/ka-desk/docs/trail/srs/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.2 Record each move, answer and failure in the operating system's own log
- **Drafted into the SRS:** NFR-14. Each move ka-desk asks for, each answer it sends and each
  failure it meets writes one line to macOS's own log. A move's line names the time, the instance,
  the project, the move, the role and the outcome. ka-desk keeps no log file of its own, and no line
  holds a secret from an instance's `.env` (NFR-9).
- **Rationale:** Two PRD bars are read over four weeks: *Moves go through their owner*, "for every
  move made", and *Never ahead of the disk*, "zero cases". Neither can be read back without a
  record, because the screen only shows the present. The PRD's § Data & Privacy says ka-desk "keeps
  nothing else" beyond its one setting. Writing to the operating system's log, rather than to a
  file of ka-desk's, keeps that true. The record is still new, and you would read it, so it is
  yours to confirm.
- **If overridden:** Without it, NFR-14 goes, AC-29 keeps only its first sentence, and AC-10 and
  AC-14 rest on your own notes alone. If you want a log file instead, FR-63 and NFR-10 gain it as a
  second kept thing, and the PRD's § Data & Privacy would need to say so through `product-prd`.
- **Confirm or override:** confirm, with two additions. Keep NFR-14 and the operating system's log,
  but not for the reason given. macOS keeps these lines for a few days, not four weeks, so NFR-14
  cannot be the record either four-week bar is read from. It is the record of what ka-desk asked,
  sent and met recently, for when the owner wants to see why something failed or whether a move was
  asked twice. So AC-10's and AC-14's four-week halves rest on the owner's own notes, as AC-14 already
  says. AC-9's four-week half can also be read from the instance's git history, where each move that
  writes the journey commits with a `Role:` line naming its seat. Second, each field a line names must
  show in the log as written. macOS hides a value logged from a variable, showing the word "private"
  in its place, unless it is marked public, and a line that hides its fields names nothing. NFR-9 still keeps every secret out.
  A log file of ka-desk's own stays ruled out, as the PRD's § Data & Privacy and the architecture
  record D-10 say. The reasoning is in `products/ka-desk/docs/trail/srs/self_answer-1.md`.
  (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the SRS

None.
