# ADR-0005: Follow the journey by asking the journey server again, on a short fixed interval

**Status:** Superseded by ADR-0011
**Date:** 2026-11-24

## Context

A change to a project's journey on disk must appear on the screen without a reload (`fdr.md` R-48),
within 2 seconds of the file changing, on the largest project as well as on tracker18 (PRD § Success
Metrics, *Live*). The journey server offers tools, and nothing that tells a client a journey changed:
"Each call reads the files as they stand when it is made, so a later call sees what was written since"
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description). ka-desk reaches the journey only
through the server (ADR-0002).

## Decision

The core follows the open project by calling the server's reading tools for it again and again, on a
fixed interval short enough that a change shows within the 2-second bar. It watches no journey file and
no journey folder. Only the open project is read on the interval. The interval's value is a change's
design, held to the bar by `nfdr.md` QC-32.

## Alternatives ruled out

- **Watch the journey's files and ask the server when one changes** — ka-desk would have to know where
  each project's journey files live, a rule of the journey's it would hold a copy of (`fdr.md` PD-1).
- **Ask the server for a way to be told of changes** — the server offers none, and this project cannot
  change it (PRD § Gates & External Dependencies, its owner line).
- **Re-read every listed project on the interval** — the screen shows one project (`fdr.md` R-15), and
  reading the others costs the server work no one sees.

## Consequences

- The server is called several times a second for as long as ka-desk is open, and each call reads the
  project's files; on the largest project, one tool also runs git (same description, `read_walk_states`).
- A change shows on the next reading after it, so the bar rests on the server answering in time on the
  largest project, which ka-desk does not control.
- If the server ever offers a way to be told of changes, moving to it touches the journey-server
  adapter and the following loop only (`nfdr.md` QC-14).

## Traces to

- `architecture_decisions.md` D-3 (this decision, not stated by any document read).
- `fdr.md` R-15, R-48; RN-4, which leaves the 2-second bar to the NFDR.
- PRD § Success Metrics, *Live*.
- `<CORE>/tools/kensaiapp_journey/server.py`, its module description, read 2026-11-24.
- The owner confirmed this record, and left how ka-desk notices a change to the architect: "what I need is to see the journey move live, within 2 seconds" (`trail/architecture/cycle-1.md` § 2.5, the owner's answer).

## Binds

QC-32, QC-33, QC-34
