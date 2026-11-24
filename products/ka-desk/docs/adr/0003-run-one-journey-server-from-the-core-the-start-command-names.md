# ADR-0003: Run one journey server, from the shared core the start command names

**Status:** Proposed
**Date:** 2026-11-24

## Context

ka-desk lists every instance the owner adds, and switches between projects across them (`fdr.md` R-5,
R-7). The journey server lives in a shared core, and each instance reads some core: its own, or a host
instance's (this workshop reads a host's). ka-desk must keep exactly two things between runs, the list
of instances and the project last open (`fdr.md` R-13), so where the server lives cannot be a third
stored setting.

The server answers for any instance root a call names: every tool takes an optional `instance_root`,
and a call that gives it "answers for the root it names, whatever the working directory"
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description). It lists every move and launcher
tool when it is started with no `--role` and no seat stamp (same description, the paragraph on which
tools a start lists).

## Decision

ka-desk runs one journey-server process for the whole run, for every instance on its list. The start
command names the shared core folder whose server ka-desk starts. ka-desk starts that server with no
`--role`, so it lists every tool, and every call ka-desk makes carries the `instance_root` of the
instance it is about. ka-desk stores no core path; the start command gives it each time.

## Alternatives ruled out

- **One server per instance, each started from that instance's own core** — moves would run on the
  core each instance reads, but ka-desk would have to open each instance's files to find that core,
  which is a rule about instances ka-desk would hold a copy of (`fdr.md` PD-1), and a satellite names
  its core in an untracked environment file that may hold other values. It also runs one process per
  instance listed.
- **Store the core's path in the settings** — a third thing kept between runs, which `fdr.md` R-13
  forbids.
- **Ship a copy of the server inside ka-desk** — a second copy of the journey's rules (PD-1), and it
  falls behind the server the owner builds.
- **Start the server with a seat's `--role`** — a seat's listing holds only that seat's moves and no
  launcher tool, so ka-desk could not offer every move (`fdr.md` R-39).

## Consequences

- A move for any instance runs on the one core ka-desk was started with, the way the owner's coding
  sessions already reach every instance through one server.
- An instance whose own core has moved ahead of, or behind, that core is driven by the core ka-desk
  started, not its own.
- A wrong or missing core folder means no server, and the screen shows that the server cannot be
  reached (`fdr.md` R-50).
- If ka-desk is itself started inside a stamped run, the server lists no tool, and ka-desk offers no
  move (`fdr.md` R-68). ka-desk does not strip the stamp.
- Undoing this means managing several server processes and finding each instance's core, which is
  bounded to the journey-server adapter and the composition root (`nfdr.md` QC-14).

## Traces to

- `architecture_decisions.md` D-1 (this decision, not stated by any document read).
- `fdr.md` R-5, R-7, R-13, R-39, R-50; PD-1.
- `<CORE>/tools/kensaiapp_journey/server.py`, its module description, read 2026-11-24.

## Binds

QC-27, QC-38
