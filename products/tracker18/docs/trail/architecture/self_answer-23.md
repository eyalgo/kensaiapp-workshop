# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` (ADR-0008, Proposed) and `products/tracker18/docs/nfdr.md`, version 17
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:**
  - The pinned core's `doctrine/engineering/testing_doctrine.md`, still version 2.12.0, § *A test
    reads nothing of the machine it runs on*, read 2026-11-20. Its end-to-end exception still covers
    only a browser installed on the machine and the automation tool's folder under the home. It
    names no container runtime. Nothing in the rule has moved since the last round.
  - The pinned core's `tools/gate_suite.py`, still version 2.0.1, read 2026-11-20. On the owner's
    Mac, `mac_argv` runs the suite under `env` with the empty home's changes and nothing else, so a
    `DOCKER_HOST` the caller has set reaches the suite unchanged. The same tool can also run a
    suite in a container (`container_argv`, through `podman run`) or in a macOS guest (`guest_argv`,
    through `tart exec`). tracker18's gates run on the owner's Mac (NFDR § 8), so neither of those
    applies to it today.
  - On the owner's Mac, 2026-11-20. The environment was cleared and given an empty home. A plain
    HTTP request for `/version` on `/var/run/docker.sock` was answered by Podman Engine 6.1.3,
    linux/arm64. The socket is still a link to the Podman machine's socket under the home folder.
    `DOCKER_HOST` is not set in this session. Both readings match the last round's.

## Items worked

None this run.

## Left for the owner

### 1.2 — How does the end-to-end layer reach the container runtime under the house testing rule and the gate's empty home?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** left for the owner
- **Why:** It is still your call, for the same reason as last round, and nothing has moved since
  then that would change that.

  1. **Every option changes the house testing rule, and that rule is yours.** Doctrine belongs to
     the owner, and no role may override it (`<CORE>/roles/CROSS_ROLE.md` § 3). The rule's one
     end-to-end exception was your own call of 2026-11-17. The rule is unchanged today (*Sources
     re-read*).
  2. **There is a ground I can name and cannot see.** This instance reads a shared core whose public
     copy is KensaiApp. Only you know whether a wider exception is written there for every product
     or held for this one. The driver-cache exception was left to you on the same ground
     (`products/tracker18/docs/trail/architecture/self_answer-2.md` § 1.1).
  3. **Option (c) does not get around this, which corrects the last round.** Last round's report
     said (c) "keeps the rule unchanged". It does not. Under (c), the test opens WebDriver at
     containers the operator started by hand. That makes the test depend on something the machine
     supplies and the test did not make, which is what the rule forbids. The exception only covers a
     browser *installed* on the machine. So (c) needs the exception widened too, as the item's own
     text says ("Each option below also changes shared core"). That puts all three options in your
     seat, with nothing left that this seat could pick on its own.
  4. **The item does not split.** How the harness reaches the runtime is the records' half. But it
     depends on which exception you write, because (a) and (b) need different harnesses. It cannot be
     answered alone (the prompt's first condition for a split).

  I was not close to a different verdict. What would tip it: a widened exception in the core's
  testing rule, or your answer in the slot. With either, this seat can write the harness's half
  without waiting.
- **The answer I would have given:** **(b), a socket outside the home, with the harness speaking the
  runtime's API itself rather than through a client program.** This is the same answer as last round,
  re-measured today, with one correction and one case added.

  1. **What it is.** The harness reaches the runtime only through the Docker-compatible socket that
     `DOCKER_HOST` names, or else through `/var/run/docker.sock`. It sends that socket the Docker
     Engine API's plain HTTP requests, using Python's standard library. It needs no `docker` or
     `podman` program, no settings file under the home, and no new declared dependency, so SRS C-8
     gains nothing. Shared core takes one change: the testing rule's end-to-end exception also covers
     a released browser that a test starts from an image through the machine's container runtime, at
     a socket the test names outside the home. `empty_home.py` takes no change. On your Mac the gate
     tool passes a `DOCKER_HOST` you have set through to the suite as it is (`gate_suite.py` 2.0.1,
     `mac_argv`).
  2. **It works today on your Mac, measured twice.** With the environment cleared, an empty home and
     no client program, a request to `/var/run/docker.sock` was answered by Podman Engine 6.1.3.
  3. **Why not (a).** Carrying the runtime client's settings across the empty home means carrying
     Docker's settings file. On your Mac that file holds your registry credentials (`auths`) beside
     `currentContext`, so every end-to-end test would run with those credentials in reach. The item's
     own measurement also shows that with your real settings, Docker's chosen context points at a
     runtime that is not running. So (a) fails on the very machine the gate runs on. It also takes
     two core changes instead of one.
  4. **Why not (c).** It needs the same kind of rule change as (b) (point 3 of the *Why*), so it saves
     nothing on that side. And a layer the operator must start by hand is not checked on any
     unattended seal, which is where most changes are closed (NFDR § 10).
  5. **The failure paths, and what the exception's wording has to meet.**
     - *The socket resolves under the home on this Mac.* `/var/run/docker.sock` links to the Podman
       machine's socket under your home folder. The harness names no path under the home, but the
       socket it opens leads there. So the exception should say "a socket the test names outside the
       home", not "a socket outside the home". Otherwise this Mac breaks the rule as written.
     - *Linux with rootless Podman.* The socket sits under `XDG_RUNTIME_DIR`, which the empty home
       drops. There the operator sets `DOCKER_HOST`, and the README says how.
     - *A gate that runs the suite somewhere other than your Mac (added this round).* The gate tool
       can also run a suite inside a container or a macOS guest. Neither has a runtime socket by
       default, so there the Chrome and Firefox legs fail, naming `DOCKER_HOST` and the README's step.
       That does not reach tracker18 today, because its gates run on your Mac (NFDR § 8). It would
       reach it if that moved. I leave this case uncovered on purpose: reaching a runtime from inside
       a container is a separate design, and nothing needs it now.
     - *Absent or refused:* with no socket, or with permission to it refused, the leg fails, naming
       `DOCKER_HOST` and the README's step. It never skips.
     - *Stale:* a `DOCKER_HOST` that points at a stopped runtime fails the same way.
     - *Concurrent:* two runs at once each give their containers unique names, and ports the runtime
       assigns, and each run removes only its own containers. A run that was killed leaves containers
       behind, so the harness labels them, and the next run removes only stale ones it can prove are
       its own.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

None this run.
