# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the SRS, the SDD
> and the FDR.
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

### 1.2 How does the end-to-end layer reach the container runtime under the house testing rule and the gate's empty home?
- **Lands in:** both — `adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`
  (its Consequences and Dependence), and `nfdr.md` § 9's second layer-5 bullet. Each option below
  also changes shared core, which these records only name.
- **Why it matters:** The house rule says a test reads nothing of the machine it runs on. Its one
  end-to-end exception, your call of 2026-11-17, covers a browser installed on the machine and its
  driver folder (`testing_doctrine.md` § *A test reads nothing of the machine it runs on*). Safari's
  leg still fits it. Chrome's and Firefox's don't: a test that starts a browser from an image goes
  through the machine's container runtime, which the exception doesn't name.

  The gate tool runs the suite with an empty home. Measured on 2026-11-20 on your Mac:
  - With an empty home, Podman's own client found no machine at all.
  - With an empty home, Docker's client reached the runtime only through the system socket
    `/var/run/docker.sock`, which this Mac happens to link to the Podman machine.
  - With the real home, Docker's chosen context pointed at a runtime that wasn't running, so it
    failed.

  So whether the Chrome and Firefox legs can run at the gate depends on how each machine happens to
  be set up. Three ways to answer:
  - **(a) As you answered for the driver cache.** Shared core widens the end-to-end exception to a
    browser a test starts from an image through the machine's container runtime. The empty home
    carries the runtime client's settings across, Docker's contexts and Podman's machine connection,
    as it carries Selenium's driver cache. This needs two changes to shared core, raised there.
  - **(b) A socket outside the home.** The harness talks to the runtime only through the
    Docker-compatible socket that `DOCKER_HOST` names, or else `/var/run/docker.sock`. Neither lives
    under the home, so the empty home needs no change. The exception is still widened, which is one
    change to shared core. Its cost: a machine whose runtime offers no such socket has to make one,
    and the README says how.
  - **(c) The operator starts the browsers.** A setup step, run by hand, starts the two browser
    containers before the suite. The harness only opens WebDriver at their addresses, so no test
    starts a process or reads the runtime. Its cost: the gate's `Test command:` can't run layer 5
    unless something starts the containers first, so a change's seal would not check the browsers
    unattended.
- **Answer:** (b). The owner, 2026-11-20: "answer: (b)". The harness reaches the runtime only through the Docker-compatible socket `DOCKER_HOST` names, or else `/var/run/docker.sock`; the empty home is unchanged, and the end-to-end exception in shared core's testing rule is widened to a browser a test starts from an image through that socket. A machine with no such socket makes one, and the README says how.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

None.
