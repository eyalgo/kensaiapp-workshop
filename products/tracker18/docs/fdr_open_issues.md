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
- **Answer:** <the owner fills this in>
