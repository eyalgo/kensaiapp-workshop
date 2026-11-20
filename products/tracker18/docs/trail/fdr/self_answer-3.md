# Self-answer report — fdr.md

## Header

- **Companion:** `products/tracker18/docs/fdr_open_issues.md`
- **Document:** `products/tracker18/docs/fdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:**
  - Docker's page *Understand permission requirements for Docker Desktop on Mac*
    (`https://docs.docker.com/desktop/setup/install/mac-permission-requirements/`), read 2026-11-20.
    It says Docker Desktop offers to install the `/var/run/docker.sock` link from Settings → Advanced,
    that the link points at `~/.docker/run/docker.sock`, and "If you don't enable this option, the
    symlink and the startup task is not created". A default install leaves the option off.
  - Red Hat Enterprise Linux 10, *Enabling the Podman API using systemd in rootless mode*
    (`https://docs.redhat.com/…/enabling-the-podman-api-using-systemd-in-rootless-mode`), reached
    through a search on 2026-11-20 and read from its summary, not opened whole. It says the rootless
    socket is turned on with `systemctl --user enable --now podman.socket`, Podman does not turn it
    on by default, and a client reaches it at `unix://$XDG_RUNTIME_DIR/podman/podman.sock`. That
    matches ADR-0008 § Consequences.

## Items worked

### 3.1 — The FDR names no instruction for reaching the container runtime through its socket

- **Bucket:** 3. Raised from downstream — an item raised against the FDR after it settled
- **Verdict:** answered
- **Why:** The FDR takes the step. R-138 is restated so the runtime it names also answers at the
  socket the tests reach. A new rule beside it (R-204) has the instructions say how a machine with no
  socket there makes one. The slot spells out both, plus two lines that follow from them (R-200 and
  PD-8's "such a container runtime", and RN-14).

  *Seat.* The change goes into the FDR, which is this seat's document. The owner already made the
  call that binds people: option (b), "A machine with no such socket makes one, and the README says
  how" (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2). What is left is how the
  instructions behave, and the SDD gives that to the FDR in so many words. RT-4 says "the step's
  wording is the FDR's", and § 6 `first-board` *Artifact* says the same. So nothing in the item is
  the owner's alone.

  *Is it a widening with no occurrence?* This is the closest call in the run. The item sits under
  `Raised from downstream`. It asks the FDR to state something it does not state now. It cites no
  product site and no measured failure. Only a document grep and the ADR's claim back it. Read on its
  own, that would be answered "not until it occurs". Two things tipped it the other way:
  1. **Half of it is a correction.** R-138 says what the one thing beyond the tracker's setup *is*:
     a container runtime that runs Linux images for the machine's architecture and asks for no
     account. SDD version 6 § 4 RT-4 now makes a third condition part of that thing: it "answers the
     Docker Engine API at one socket". A runtime that meets R-138 as written can fail every Chrome
     and Firefox leg. A statement the upstream has made false is corrected, not widened.
  2. **The other half is already a requirement, not a possible form.** The owner's answer, ADR-0008
     § Decision (Accepted), SDD § 4 RT-4 and § 6 `first-board` *Artifact*, and NFDR QC-88 all require
     the instructions to carry this step. The seed's `setup-text` station already lists it
     (`system/projects/tracker18/journey/nemawashi/2026-11-17_run-the-suite-in-four-browsers-offline/seed.md`
     line 47). The bar exists so a document does not state forms nobody uses. Here four settled
     records name the form and the next station writes it. Without an FDR rule, the README's words
     for it would have no owner, though the SDD says they are the FDR's.

  It would have gone the other way if the step existed only in the ADR's *Consequences*, with no
  owner answer and no SDD artifact line requiring it.

  *Check 2.* There is no draft. "product-fdr adds the rule beside R-138" says where the rule goes,
  not what it says. So the answer is built from scratch. The heading hides two questions, both this
  seat's: whether the prerequisite names the socket, and what the step for making one says. The slot
  answers both.

  *Check 3.* The rule names `DOCKER_HOST`, because the operator types it. It traces the default
  socket's path to SDD § 4 RT-4 instead of copying it. That follows the document's own *Keep the how
  out* header and RN-9's practice of naming a design value without copying it. R-138 keeps "one
  thing", because the socket is a condition on the runtime and not a second prerequisite. Nothing in
  R-11, R-142 or R-202 moves. Making a socket needs no network, and the build and the run already
  share one runtime under SDD RT-4. RN-14 is false as it stands. It says the socket question "waits
  on the owner at `products/tracker18/docs/architecture_open_issues.md` § 1.2". The owner answered
  in cycle-14, and that file is no longer on disk (`ls products/tracker18/docs/*open_issues*` prints
  only this companion). So the fold restates it. The two outside claims the answer leans on were
  re-read at their sources (§ Header, *Sources re-read*), and both agree with the record.

  *Check 4.*
  - **Empty:** a machine with no runtime at all. Nothing changes. PD-8 already says the tracker and
    the tests that drive no browser still run, and SDD § 11 R-6 has the legs fail naming the install
    step.
  - **Absent:** `DOCKER_HOST` unset and no default socket. QC-88's failure message names
    `DOCKER_HOST` and "the instructions' step for making a socket". This rule is what makes that step
    exist, so the message points at something real. The empty home drops the `XDG_*` folders, so the
    step tells the operator to set the socket's **full path**. That holds whether or not a variable
    is visible when the tests run.
  - **Stale and concurrent:** `DOCKER_HOST` set in one shell and not in another, or two runtimes on
    one machine. Either way the images get built into one runtime's store and the run reaches
    another. So the rule says the same setting covers both the build command and the run (SDD § 4
    RT-4, "The build command reaches the runtime the same way the run does").
  - **Refused:** the runtime's own client settings. The step never sends the operator to a Docker
    context or a Podman machine connection, because the tests never read them (QC-88). An answer that
    pointed there would look right and fix nothing.

  *Named and not covered:*
  1. **A socket the tests reach but may not use**, such as a rootful socket that needs group
     membership. The leg fails naming `DOCKER_HOST` (QC-88, "is refused by it"), and the rule does
     not have the instructions cover granting access.
  2. **Docker Desktop on a Mac at its defaults.** Docker's own page says a default install creates
     no `/var/run/docker.sock`, and its socket sits at `~/.docker/run/docker.sock`, under the home
     folder. That machine is covered by the rule's general form, so the rule does not name it.
     Whether `DOCKER_HOST` may name a socket under the home is a separate question. It belongs to the
     testing rule and the Principal Architect, not to this document. ADR-0008 § Consequences already
     says the exception has to cover "a socket the test names outside the home". Nothing in the
     product meets this case yet: the owner's Mac answers at `/var/run/docker.sock`. So this run
     raises no item on it, and the `setup-text` station meets it if it has to.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.1 — RN-18 and the Inputs read line describe inputs that have since moved

- **What the document is owed:** two records need to catch up with their inputs. RN-18's bullet *Two
  inputs still name Edge* says the PRD's companion § 4.1 is unanswered and that the finish line names
  Edge. The **Inputs read** line names the PRD at version 3, the SDD at version 4, and the
  architecture companion's § 1.2 as open. No rule moves.
- **Why it is worth a cycle:** *A fact in it is now false*
  (`<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` § The items are
  not the whole of what a document is owed).
  - `products/tracker18/docs/PRD.md` line 5 is version 4, and its § Out of Scope *Edge* (lines
    258-262) says tracker18 does not support Edge.
  - `ls products/tracker18/docs/PRD_open_issues.md` finds no file.
  - `system/projects/tracker18/finish_line.md` lines 49-50 say "Edge was one of the four until the
    PRD dropped it".
  - `products/tracker18/docs/SDD.md` line 5 is version 6.

  The fold of § 3.1 already reopens the FDR, so this rides the same revision. It was raised rather
  than left to the fold because a fold scoped to its items is not obliged to re-read RN-18.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr tracker18`
