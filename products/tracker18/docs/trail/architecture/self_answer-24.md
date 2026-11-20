# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` (ADR-0008, Proposed) and `products/tracker18/docs/nfdr.md`, version 17
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:**
  - The testing rule, `doctrine/engineering/testing_doctrine.md`, § *A test reads nothing of the
    machine it runs on*, read 2026-11-20 in both the pinned core and the host instance's live core.
    Both are version 2.12.0. The end-to-end exception still covers only a browser installed on the
    machine and the automation tool's folder under the home. It names no container runtime. The
    rule's last change in the host's history is of 2026-11-18, before this item was written.
  - `tools/gate_suite.py` 2.0.1 and `tools/empty_home.py` 1.2.0, in both the pinned core and the
    host's live core. Unchanged since the last round.
  - On the owner's Mac, 2026-11-20. With the environment cleared and an empty home, a plain HTTP
    request for `/version` on `/var/run/docker.sock` was answered by Podman Engine 6.1.3,
    linux/arm64. The socket is still a link to the Podman machine's socket under the home folder.
    `DOCKER_HOST` is not set in this session. All three readings match the last round's.
  - Any ruling of the owner's on widening the exception, searched for in both instances' seeds and in
    this product's documents on 2026-11-20. None was found. The two seeds that mention a container
    runtime are about the sandbox and about where product gates run, not about the testing rule.

## Items worked

None this run.

## Left for the owner

### 1.2 — How does the end-to-end layer reach the container runtime under the house testing rule and the gate's empty home?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** left for the owner
- **Why:** It is still your call, for the same reasons as the last round, and nothing has moved since
  then (*Sources re-read*).

  1. **Every option changes the house testing rule, and that rule is yours.** Doctrine belongs to
     the owner, and no role may override it (`<CORE>/roles/CROSS_ROLE.md` § 3). The rule's one
     end-to-end exception was your own call of 2026-11-17, and it still names no container runtime.
     Option (c) needs the exception widened too: its tests would open WebDriver at containers the
     machine supplies and the test did not make, which the rule forbids
     (`products/tracker18/docs/trail/architecture/self_answer-23.md` § 1.2, point 3).
  2. **There is a ground I can name and cannot see.** This instance reads a shared core whose public
     copy is KensaiApp. Only you know whether a wider exception is written there for every product or
     held for this one. The driver-cache exception was left to you on the same ground
     (`products/tracker18/docs/trail/architecture/self_answer-2.md` § 1.1).
  3. **The item does not split.** How the harness reaches the runtime is the records' half. But it
     depends on which exception you write, because (a) and (b) need different harnesses. So it cannot
     be answered on its own (the prompt's first condition for a split).
  4. **The records are owed nothing new.** ADR-0008's *Consequences* and NFDR § 9's second layer-5
     bullet state the empty-home measurements as they still stand today, and both point at this item.

  I was not close to a different verdict. Either of two things would tip it: a widened exception in
  the core's testing rule, or your answer in the slot. With either, this seat can write the harness's
  half without waiting. This is the second round in a row to leave the item, so the chain now walks on
  without a records round. Until you answer, ADR-0008 stays Proposed and the NFDR stays Draft.
- **The answer I would have given:** **(b), a socket outside the home, with the harness speaking the
  runtime's API itself rather than through a client program.** This is the same answer as the last
  round, re-measured today.

  1. **What it is.** The harness reaches the runtime only through the Docker-compatible socket that
     `DOCKER_HOST` names, or else through `/var/run/docker.sock`. It sends that socket the Docker
     Engine API's plain HTTP requests, using Python's standard library. It needs no `docker` or
     `podman` program, no settings file under the home, and no new declared dependency, so SRS C-8
     gains nothing. Shared core takes one change: the testing rule's end-to-end exception also covers
     a released browser that a test starts from an image through the machine's container runtime, at
     a socket the test names outside the home. `empty_home.py` takes no change. On your Mac the gate
     tool passes a `DOCKER_HOST` you have set through to the suite as it is (`gate_suite.py` 2.0.1).
  2. **It works today on your Mac.** With the environment cleared, an empty home and no client
     program, a request to `/var/run/docker.sock` was answered by Podman Engine 6.1.3. This is the
     third time it has been measured.
  3. **Why not (a).** Carrying the runtime client's settings across the empty home means carrying
     Docker's settings file. On your Mac that file holds your registry credentials beside its chosen
     context, so every end-to-end test would run with those credentials in reach. The item's own
     measurement also shows that with your real settings, Docker's chosen context points at a runtime
     that is not running. So (a) fails on the very machine the gate runs on. It also takes two core
     changes instead of one.
  4. **Why not (c).** It needs the same kind of rule change as (b), so it saves nothing there. And a
     layer the operator must start by hand is not checked on any unattended seal, which is where most
     changes are closed (NFDR § 10).
  5. **The failure paths, and what the exception's wording has to meet.**
     - *The socket leads under the home on this Mac.* `/var/run/docker.sock` links to the Podman
       machine's socket under your home folder. The harness names no path under the home, but the
       socket it opens leads there. So the exception should say "a socket the test names outside the
       home", not "a socket outside the home". Otherwise this Mac breaks the rule as written.
     - *Linux with rootless Podman.* The socket sits under `XDG_RUNTIME_DIR`, which the empty home
       drops. There the operator sets `DOCKER_HOST`, and the README says how.
     - *A gate that runs the suite somewhere other than your Mac.* The gate tool can also run a suite
       inside a container or a macOS guest. Neither has a runtime socket by default, so there the
       Chrome and Firefox legs fail, naming `DOCKER_HOST` and the README's step. That does not reach
       tracker18 today, because its gates run on your Mac (NFDR § 8). I leave this case uncovered on
       purpose: reaching a runtime from inside a container is a separate design, and nothing needs it
       now.
     - *Absent or refused.* With no socket, or with permission to it refused, the leg fails, naming
       `DOCKER_HOST` and the README's step. It never skips.
     - *Stale.* A `DOCKER_HOST` that points at a stopped runtime fails the same way.
     - *Concurrent.* Two runs at once each give their containers unique names and ports the runtime
       assigns, and each run removes only its own containers. A run that was killed leaves containers
       behind, so the harness labels them, and the next run removes only stale ones it can prove are
       its own.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

None this run.
