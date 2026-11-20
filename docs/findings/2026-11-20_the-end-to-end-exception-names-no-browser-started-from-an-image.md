# Finding — the testing rule's end-to-end exception names no browser started from an image, 2026-11-20

*Found while the owner settled how tracker18's end-to-end layer gets its browsers. A finding is never
the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/engineering/testing_doctrine.md` § *A test reads nothing of the machine it runs on*,
  version 2.12.0. Its one end-to-end exception covers a browser installed on the machine, where the
  product's requirements name the released browser, and that browser's driver cache.
- tracker18's ADR-0008 and NFDR version 18, QC-88 (1c617e46), which rest on a wider exception that
  shared core does not state yet.

## What is wrong

1. **The owner moved tracker18's browsers off the machine, and the rule doesn't cover where they
   went.** On 2026-11-20 the owner ruled that "a stranger should not be forced to install browsers".
   Chrome and Firefox now run from images built on the machine at setup. Safari stays the Mac's own.
   Edge was dropped, because its image is published for amd64 only and under emulation on an
   Apple-silicon Mac it ran only in an unsupported single-process mode.
2. **A test that starts a browser from an image reads the machine's container runtime.** The
   exception names an installed browser and its driver folder, not a runtime. So the new design
   breaks the rule as written, though it installs less on the machine than the old one did.
3. **The owner chose how it should read** (architecture item 1.2, option (b)). The harness reaches
   the runtime only through the Docker-compatible socket that `DOCKER_HOST` names, or else
   `/var/run/docker.sock`, and never through the home folder or a runtime client's settings. The
   gate tool's empty home needs no change, because neither socket lives under the home and
   `empty_home.changes` drops only `HOME`, `USERPROFILE` and `XDG_*`.

## Why it matters

Any product whose requirements name released browsers and that doesn't want each person who runs its
suite to install them meets the same wall. Until the rule says otherwise, tracker18's records state a
dependence on shared core that the pinned core doesn't meet.

## Not repaired here

The machinery owner's call. The change the owner's answer asks for is one sentence in the exception:
an end-to-end test may also start a released browser from an image through the machine's container
runtime, reached only through the socket `DOCKER_HOST` names, or else `/var/run/docker.sock`. The
earlier finding on the empty home's Selenium cache
(`docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md`) is moot for
tracker18 once ADR-0008 holds, because no driver cache is read.
