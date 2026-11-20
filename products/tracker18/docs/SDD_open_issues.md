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

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

### 2.1 § 1's browser bullet says the SRS still names four browsers and the PRD narrows on its companion, and neither is so now
- **Raised by:** CTO — a `companion-self-answer` run, 2026-11-20
- **Seat:** cpo
- **Drafted into the SDD:** nothing yet; this run may not edit the SDD. The draft the fold writes: § 1's
  bullet reads "Every automated check passes in the current release of Chrome, Firefox and Safari, with
  Safari where the machine is a Mac (PRD § Success Metrics, the supported-browsers paragraph; SRS NFR-13,
  NFR-16)", and its two sentences after that go: the one that says SRS NFR-11, NFR-13 and NFR-16 still
  name four and the line reads the set as the owner's ruling narrowed it, and the one that says the PRD's
  own line narrows on its companion § 4.1.
- **Rationale:** The bullet was true on 2026-11-20 when version 4 was written, and is false now. The SRS
  at version 4 names three browsers in NFR-13 and counts them in NFR-11 and NFR-16 (`SRS.md` lines 346
  to 350, 362 to 366). The PRD at version 4 says the same (`PRD.md` line 5, line 88). Their companions
  are folded and gone: `ls products/tracker18/docs/*_open_issues.md` lists only `fdr_open_issues.md` and
  this file, so the path the bullet points a reader at does not exist. The bullet's words no longer
  cite anything; the documents themselves now carry what the bullet said they would. § 1 is the CPO's
  part by § *Who decides what*, so the item carries that seat, though the owner's ruling and PRD version
  4 have already made the call and the change is a citation catching up. RN-23's dated record of how the
  inputs stood is history and stays.
- **If overridden:** § 1's bullet keeps pointing at a companion that is not there, and a reader who
  follows it finds nothing. Nothing in § 2 to § 12 depends on the bullet's wording.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

> **No producing run wrote this item.** A `companion-self-answer` run raised it on 2026-11-20 while
> answering item 5.1, having read the SDD whole: § 1's bullet states as present fact what the SRS and the
> PRD said at version 3, and names a companion file that has since been folded and removed. The SDD
> itself was not edited.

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
- **Answer:** The SDD takes the owner's answer of 2026-11-20, option (b) (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2), as ADR-0008 (Accepted) and NFDR version 18 QC-88 already carry it, and closes the question in this seat's parts. (1) **The Open Question goes.** The item that opens "How a test reaches the container runtime under the house testing rule" is removed: the owner has answered, and the design now picks (b). (2) **§ 4 TS-1 states how the harness reaches the runtime.** The end-to-end layer reaches the container runtime through one socket and never through the home: every request it makes of the runtime goes to the Docker-compatible socket that `DOCKER_HOST` names, or, when `DOCKER_HOST` is not set, to `/var/run/docker.sock`. The harness resolves that itself; it reads no runtime client's settings, no `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`, and starts no `podman` client, because Docker's own client lets a context override `DOCKER_HOST` and Podman's client finds its machine through the home (NFDR QC-88). A leg that finds no socket there, is refused by it, or gets no answer fails and does not skip, naming `DOCKER_HOST` and the instructions' step for making a socket. How the harness speaks to the socket is the change design's, as the way across to `127.0.0.1` already is. (3) **§ 4 RT-4 names the socket as part of the prerequisite.** The container runtime the suite needs answers the Docker Engine API at that socket. A machine whose runtime offers no such socket makes one, and the instructions say how (the FDR's rule, raised on `products/tracker18/docs/fdr_open_issues.md` § 3.1, is the Principal PM's). The gate tool's empty home needs no change: it moves `HOME` and drops the `XDG_*` folders and passes `DOCKER_HOST` through, and neither socket path is under the home. One condition this seat adds, because the owner's answer and ADR-0008 leave it open: **the build command reaches the runtime the same way the run does**, so the two images land in the store of the runtime that answers at that socket. A client that resolves its own context can build into a different runtime than the one the run reaches; on the owner's Mac the client's context pointed at a runtime that was not running while `/var/run/docker.sock` answered. A run whose images are not in that store fails naming the build command, as RT-4 already says. (4) **§ 6 `first-board`'s artifact line.** The README's prerequisites name a container runtime that runs Linux images for the machine's own architecture and answers at the socket `DOCKER_HOST` names or else `/var/run/docker.sock`, and its test section says how a machine whose runtime offers no such socket makes one, with the Linux case the ADR names (rootless Podman keeps its socket under `XDG_RUNTIME_DIR`, so the operator sets `DOCKER_HOST`). The build definitions, the build command and the rest of the line stand. (5) **§ 11 R-6** gains the socket among its causes: no container runtime, no socket where the harness looks, or an image not built, each failing the leg before any test runs and naming the step. **§ 11 gains one risk**: the pinned core's testing rule, version 2.12.0, still names an installed browser and its driver folder as the end-to-end layer's one exception, and no browser started from an image through a socket; until the shared core widens it, as the owner's answer says it does, the Chrome and Firefox legs rest on the owner's answer and not on the rule's text, and a finding carries it to the machinery owner (`docs/findings/2026-11-20_the-end-to-end-exception-names-no-browser-started-from-an-image.md`). It shows up as the integrity pass or the commit-time isolation check raising the harness's reach to the runtime; the response is that answer, cited. (6) **§ 9 TO-3** says the runtime it gains is reached through one socket, and nothing else in it moves. (7) **The notes.** RN-23's sentence that a new Open Question carries the one point still the owner's gains a sentence that the next version closes it, and a new review note says why, as RN-4 and RN-21 were handled at version 4. Nothing here is the CPO's or the CDO's; the socket's wording in the instructions is the FDR's, and the widened rule is shared core's. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-4.md` § 5.1.
