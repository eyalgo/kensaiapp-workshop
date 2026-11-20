# SDD open issues — tracker18

> Companion to `SDD.md`. The CTO wrote the SDD; this file holds what that run could not settle from
> its inputs (the PRD, the SRS, the UXD, and any context or constraints), and the calls that are the
> CPO's or the CDO's to make. An item whose call is the CPO's or the CDO's carries that seat's
> `Seat:`; an item whose call is the CTO's carries `cto` or no `Seat:` field.
>
> **Answer inline** — fill each **Answer** / **Confirm or override** / **Keep or re-cut** /
> **Your call** slot — **commit this file**, then re-run `product-sdd`. It folds your answers into
> the SDD and drops the resolved items. When nothing is left open, `product-sdd` **deletes this
> file**: no file = the SDD is done.
>
> Your answers are never thrown away. Each time `product-sdd` folds them in, it first copies this
> file whole to `docs/trail/sdd/` — so what you decided, and why, stays readable and citable for good.
>
> **An item may name the seat that answers it.** Any item in any section carries an optional
> `- **Seat:** <seat>` field beside its other fields. Its value is the name of the agent whose posture
> answers the item — `cto`, `cpo` or `cdo`. An item with no usable value is answered in the seat of
> the skill that produced this file.
>
> **§ 5 names a raiser from outside the SDD's lanes entirely.** It is a seat that never held a lane
> in the SDD, reading it after it settled and finding something only the SDD can fix.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-20, to carry item 5.1, because the SDD is Settled and nothing else beside it would
> bring it back to the CTO. The SDD itself was not edited.

---

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 The SDD still asks the owner how a test reaches the container runtime, which the owner has answered
- **Raised by:** PM — 2026-11-20
- **Seat:** cto
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing is blocked outright. But the SDD's Open Questions still say the point
  waits on the owner, and § 4 TS-1 binds "whichever is picked". So a design read against the SDD
  alone finds no answer for how the end-to-end harness reaches the runtime, and none for what the
  setup instructions say about making a socket.
- **Where it shows:** `SDD.md` Open Questions, the item that opens "How a test reaches the container
  runtime under the house testing rule" (line 1668), and RN-23 (line 1623), which call the question
  still the owner's. The owner answered it as option (b): the runtime is reached only through the
  Docker-compatible socket `DOCKER_HOST` names, or else `/var/run/docker.sock`, never through the home
  or a runtime client's settings, and a machine whose runtime offers no such socket makes one, as the
  instructions say (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2). ADR-0008 (now
  Accepted) and NFDR version 18 QC-88 carry it, and ADR-0008's *Traces to* says folding it into the
  SDD is the CTO's.
- **If a document has to be written:** none. The fold is `product-sdd`'s: the Open Question is
  closed, § 4 RT-4 or TS-1 names the socket, and § 6 `first-board`'s *Artifact* line names the
  instructions' step for making one.
- **Answer:** <the owner fills this in>
