# FDR open issues — tracker18

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively; this file holds what the
> run could not settle from its inputs — the PRD, the SRS and the SDD.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-fdr`. It folds your answers into the FDR and drops the resolved items. When nothing is
> left open, `product-fdr` **deletes this file**: no file = the FDR is done.
>
> Your answers are never thrown away. Each time the Principal PM folds them in, it first copies this
> file whole to `docs/trail/fdr/` — so what you decided, and why, stays readable and citable for good.
>
> **§ 3 is the odd one, and worth reading twice.** The Principal PM writes the FDR *and* is the seat
> most likely to raise an item against it later, cutting the same product's documents into seeds. The
> two are different acts at different times, and § 3 keeps the later one visible instead of letting
> it be quietly folded back into § 1 as though the authoring run had asked it.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-20, to carry item 3.1, because the FDR is Settled and nothing else beside it would
> bring it back to the Principal PM. The FDR itself was not edited.

---

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 RN-18 and the Inputs read line describe inputs that have since moved

> **No producing run wrote this item.** A `companion-self-answer` run of 2026-11-20, answering § 3.1
> in the Principal PM's seat, raised it after reading the FDR whole against its inputs as they stand
> now. No item asked for it. The FDR itself was not edited.

- **Drafted into the FDR:** nothing yet. The draft is that the fold of § 3.1 also brings two
  records up to date. RN-18's bullet *Two inputs still name Edge* says the PRD narrows on its own
  companion, `PRD_open_issues.md` § 4.1, "which is unanswered", and that the finish line names
  Chrome, Edge, Firefox and Safari. Neither holds now. The PRD is at version 4 and says tracker18
  does not support Edge (PRD.md line 5, § Out of Scope *Edge*, lines 258-262; folded from
  `products/tracker18/docs/trail/prd/cycle-4.md` § 4.1). The finish line says "Edge was one of the
  four until the PRD dropped it" (`system/projects/tracker18/finish_line.md` lines 49-50). The
  bullet is restated as a record of version 3 and says both inputs have since dropped Edge. The
  header's **Inputs read** line names the PRD at version 3, the SDD at version 4, and the
  architecture companion's § 1.2 as open. The PRD is at 4, the SDD at 6, and that companion is
  answered and gone. The fold re-reads them and names what it read.
- **Rationale:** A fact the document states is now false, which is the strongest ground for
  reopening a document. A cold reader who follows RN-18 to the PRD's companion finds no companion,
  and a reader who trusts the header thinks this FDR was checked against an SDD two versions old.
  No rule moves. Both lines are records, and both have a precedent for being kept current: RN-16
  and RN-19 restate what an earlier note said once a later version made it point at the wrong
  thing.
- **If overridden:** nothing behavioural moves. The two records stay as they read at version 3, and
  RN-18 keeps pointing at a companion that no longer exists.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

---

## 3. Raised from downstream — an item raised against the FDR after it settled

### 3.1 The FDR names no instruction for reaching the container runtime through its socket
- **Raised by:** PM — 2026-11-20
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** the setup instructions' line for a machine whose container runtime offers no
  socket where the end-to-end tests look for one. ADR-0008 says "A machine whose runtime offers no
  such socket makes one, and the instructions say how", and NFDR QC-88 has a leg that finds no socket
  name "the instructions' step for making a socket once the instructions carry it". No FDR rule
  states that step, so the instructions' contents rest on the ADR and the NFDR alone.
- **Where it shows:** `fdr.md` R-138 names the container runtime as the suite's one extra
  prerequisite and says nothing of its socket. `grep -n -i -E 'DOCKER_HOST|socket' fdr.md` prints
  nothing. The owner's answer is `products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2,
  option (b): the tests reach the runtime only through the socket `DOCKER_HOST` names, or else
  `/var/run/docker.sock`. ADR-0008's *Traces to* says the FDR's instructions name no step for making
  a socket, and that folding the answer in is the Principal PM's. The ADR's *Consequences* name one
  machine that has to make one: Linux with rootless Podman, whose socket sits under
  `XDG_RUNTIME_DIR`, so the operator sets `DOCKER_HOST`.
- **If a document has to be written:** none. `product-fdr` adds the rule beside R-138.
- **Answer:** Add the step, and restate R-138 with it. (1) R-138 says the one thing the suite needs
  beyond setting up the tracker is a container runtime that runs Linux images for the machine's own
  architecture, asks for no account, key or sign-up, **and answers at the socket the tests reach**:
  the one the `DOCKER_HOST` setting names, or, when it is not set, the system's default socket. The
  instructions name that socket. The default's path is SDD § 4 RT-4's and is traced, not restated.
  (2) A new rule beside R-138, the next free ID (R-204): for a machine whose runtime offers no socket
  there, the instructions say how to make one, in a form that works for any such machine. The
  operator turns on the runtime's own socket and sets `DOCKER_HOST` to its full path in the shell
  that runs both the build command R-202 names and the end-to-end run, because the build reaches the
  runtime the same way the run does (SDD § 4 RT-4). They name Linux with rootless Podman as one such
  machine: its socket sits under `XDG_RUNTIME_DIR`, not where the tests look, so the operator sets
  `DOCKER_HOST` (ADR-0008 § Consequences). The step asks for no account, key or sign-up (SRS C-2).
  It never sends the operator to a Docker context or a Podman machine connection, which the tests
  never read (NFDR QC-88). The instructions also say that a run that reaches no socket fails, naming
  `DOCKER_HOST` and this step. (3) "Such a container runtime" in R-200 and PD-8 means the runtime
  R-138 now names, socket included. (4) RN-14 follows. It says the socket question waits on the
  owner at the architecture companion, and the owner has answered it
  (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2), and that companion is gone. The
  rule traces to SDD § 4 RT-4 and § 6 `first-board` *Artifact*, ADR-0008 § Decision, NFDR QC-88
  and that answer. No document has to be written. The reasoning is in
  `products/tracker18/docs/trail/fdr/self_answer-3.md` § 3.1.
