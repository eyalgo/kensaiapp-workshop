# ADR-0011: Follow what the open screen shows by asking the journey server again, on a short fixed interval

**Status:** Accepted — supersedes ADR-0005
**Date:** 2026-12-31

## Context

ADR-0005 decided that ka-desk follows the journey by calling the server's reading tools again and
again, on a fixed interval short enough for the 2-second bar, and watches no journey file. Its Decision
also said: "Only the open project is read on the interval." It ruled out re-reading every listed
project, because "the screen shows one project (`fdr.md` R-15), and reading the others costs the server
work no one sees."

PRD version 11 added a second screen, for one instance, on the owner's answers of 2026-12-30. It shows
each project of the instance with the seed the project is on and whether a walk of it runs, and opens
any of them (PRD § Core Features, *The instance screen*). That screen must be live as well: a change on
disk to a project's picked seed, or to whether its walk runs, must appear on it within 2 seconds, with
no reload (SRS FR-73, AC-32), on every instance the owner runs, whatever its number of projects
(SRS NFR-18). On that screen the other projects are what the owner sees, so ADR-0005's reason for not
reading them no longer holds there, and its Decision sentence is false while that screen is open.
ADR-0005 is Accepted, so the change is this new record.

The server still offers nothing that tells a client a journey changed: "Each call reads the files as
they stand when it is made, so a later call sees what was written since"
(`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description, L17–L18, checked
2026-12-31). It also offers no tool that lists an instance's projects, and no reading that gives each
project's seed and walk in one call. Its tool table holds three reading tools, `read_journey`,
`read_change_step` and `read_walk_states`, each for one project by name (same file, L143–L152, checked
2026-12-31).

## Decision

The core follows what the open screen shows by calling the server's reading tools again and again, on
a fixed interval short enough that a change shows within the 2-second bar. It watches no journey file
and no journey folder.

- **On a project view**, the open project is read on the interval, as ADR-0005 decided.
- **On the instance screen**, the core takes one instance reading on the interval: the server's list of
  the instance's projects, once the server gives one, and `read_journey` and `read_walk_states` for
  each listed project by name. The per-project reads are bounded in how many run at once, and no
  instance reading starts while the last one is still out.
- **What the open screen does not show is not read on the interval.** This keeps ADR-0005's reason
  for every project and instance off the screen.

The interval's value and the bound are a change's design, held to the bar by `nfdr.md` QC-32 on a
project view and QC-50 on the instance screen. The project list is never worked out from folders.

## Alternatives ruled out

- **Keep reading only the open project, and read the instance screen's projects once when it opens** —
  the screen would fall behind the disk while it stays open, and SRS FR-73 asks that a picked seed or a
  started walk appears on it within 2 seconds, with no reload.
- **Wait for one server reading that gives every project's seed and walk in one call** — the server
  gives none today (SDD Open Questions), and the instance screen would stay unbuildable until it does.
  The per-project reads need nothing from the server beyond the list it already lacks (SDD § 9 TO-8).
- **Watch the journey's files and ask the server when one changes** — ruled out by ADR-0005 for the
  same reason, which still holds: ka-desk would hold a copy of a rule of the journey's, where each
  project's journey files live (`fdr.md` PD-1).
- **Re-read every project of every listed instance on the interval** — the screens show one project
  or one instance at a time, so the rest is server work no one sees, ADR-0005's reason, kept.

## Consequences

- An instance of N listed projects costs 2N reads on each interval, plus the list once the server gives
  one. Each `read_walk_states` call reads the project's state files, so the server's work grows with
  the instance (SDD § 9 TO-8).
- The 2-second bar on the instance screen rests on the server answering in time on the owner's largest
  instance, which ka-desk does not control. If the server's own time dominates, that is the gate, and
  the bar is not weakened (SDD § 11, the row on an instance with many projects).
- The decision rests on a fact the server holds: it reads files only when called and tells no client of
  a change. If it ever offers a one-call instance reading or a way to be told of changes, moving to it
  touches the `journey_server` adapter and the following loop only (`nfdr.md` QC-14), and no view
  record changes.
- While the server lists no projects, the instance screen draws no stone and reads no project on the
  interval: it says the projects cannot be listed yet (SRS FR-72).

## Traces to

- ADR-0005, which this record supersedes. Its decision is kept here whole for the project view, with
  the instance screen added and its reason kept for everything off the screen.
- `trail/architecture/cycle-14.md` § 3.2, the owner's answer: the instance screen as PRD version 11
  states it, with each stone showing its project's seed and whether its walk runs.
- SDD § 3, *Reading, switching and recovery*, the paragraph on reading the instance screen; § 3, the
  `instance-view` part and its seam with `journey-connection`; § 9 TO-8; § 11; RN-29, RN-31; RC-3.
  The SDD's RC-3 says no ADR is superseded because no seam moved. The seams did not move, but
  ADR-0005's Decision sentence on what is read did, so this record is written in the Principal
  Architect's seat.
- That nothing off the screen is read on the interval is carried from ADR-0005's reason. The SDD's
  paragraph on the instance screen does not say whether its reading goes on while a project view is
  open, so this half rests on ADR-0005 and on no SDD sentence.
- SRS FR-67, FR-72, FR-73, NFR-1, NFR-18, DR-11, AC-32; FDR R-157, R-159, RN-39.
- PRD § Core Features, *The instance screen* and *Live*; § Success Metrics, *Every project of an
  instance is one press away* and *Live*.
- `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description and its tool table,
  read 2026-12-31.

## Binds

QC-32, QC-33, QC-34, QC-50
