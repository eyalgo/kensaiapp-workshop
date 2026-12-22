# ADR-0003: Run one journey server for each KensaiApp core in use, found from each instance

**Status:** Superseded by ADR-0010
**Date:** 2026-11-25

## Context

ka-desk lists every instance the owner adds, and switches between projects across them (`fdr.md` R-5,
R-7). Each instance reads a KensaiApp core. A host holds its own, and a satellite names a host's core on
the `CORE=` line of its `.env` file (`fdr.md` R-79; PRD, the note on hosts and satellites above its
Blurb). ka-desk must find each instance's core from the instance itself, ask the owner only when it
cannot, and keep a core the owner chose with that instance (`fdr.md` R-79 to R-83, R-94 to R-96). It is
opened from its icon, so nothing is handed to it when it starts (R-72, R-73).

The journey server lives in a core. A move tool runs the skill launcher of the core that holds the
server, and a launcher tool runs that core's launchers
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description). Every tool takes an optional
`instance_root`, and a call that gives it "answers for the root it names, whatever the working
directory" (same description). The server lists every move and launcher tool when it is started with
no `--role` and no seat stamp (same description, the paragraph on which tools a start lists).

## Decision

ka-desk finds each instance's core from the instance, by the order `nfdr.md` QC-41 states: the core
the instance holds, else the core its `CORE=` line names, else the core folder the owner chose for it.
It runs one journey-server process for each distinct core that the instances on its list use, started
from that core by the core's own start line, with no `--role`. Each instance's readings and moves go to
the server of its own core, and every call carries that instance's `instance_root`. Instances that
share a core share one process. ka-desk stores no core it found from an instance; it finds it again on
every run, and stores only a core the owner chose.

**The platform facts this rests on, and where they are held** — all in KensaiApp's shared core, which
the owner changes in KensaiApp's development instance:

- a host holds its core in a `core/` folder at its root, and a satellite names its core on the `CORE=`
  line of its untracked `.env` (`<CORE>/doctrine/setup/shared_core_instance.md`, its opening section);
- how that line is read: the first line whose key is `CORE`, its value trimmed of spaces and quotes, a
  relative value resolved from the instance root, and `core/` when there is no such line
  (`.claude/hooks/resolve_core.py` in the host, `_read_core_from_env` and `_resolve`);
- the server's start line, `<core>/tools/locked_python.sh <core>/tools/kensaiapp_journey`
  (`<CORE>/doctrine/setup/kensaiapp_structure.md` § *Shared-tools layer*, the entry for
  `core/tools/kensaiapp_journey/`), which needs uv (`<CORE>/tools/locked_python.sh`, its usage section).

A change to any of these touches the `instance_core` adapter and the journey server's start line only
(`nfdr.md` QC-42).

## Alternatives ruled out

- **One server for the whole run, from one core** — the first round's proposal, which the owner
  confirmed (`trail/architecture/cycle-1.md` § 2.3). It took its core from a start command that no
  longer exists (`fdr.md` R-73), and it ran every instance's moves on that one core, even where the
  instance reads another. Once ka-desk finds each instance's own core (R-79), running its moves on a
  different one would make that finding pointless.
- **One server per instance** — the same behaviour, with one more process for every instance that
  shares a core with another.
- **Ship a copy of the server inside ka-desk** — a second copy of the journey's rules (`fdr.md` PD-1),
  and it falls behind the server the owner builds.
- **Start each server with a seat's `--role`** — a seat's listing holds only that seat's moves and no
  launcher tool, so ka-desk could not offer every move (`fdr.md` R-39).

## Consequences

- A move for an instance runs on the core that instance reads, as it would from a terminal in that
  instance.
- ka-desk holds a copy of three facts of KensaiApp's layout: where a host's core is, how a satellite
  names one, and the server's start line. They are KensaiApp's, not the journey's, so PD-1 still
  holds, but the day KensaiApp moves one of them, ka-desk stops finding cores until its adapter follows.
- ka-desk reads one line of a file that may hold secrets, an instance's `.env`, and keeps nothing else
  from it (`nfdr.md` QC-22).
- With several cores in use, ka-desk runs several server processes, and a server that fails takes down
  the readings of its own instances only (`nfdr.md` QC-33).
- If ka-desk is itself started inside a stamped run, each server lists no tool, and ka-desk offers no
  move (`fdr.md` R-68). ka-desk sets no stamp and strips none.
- Undoing this means going back to one process for every instance, which touches the journey-server
  adapter and the composition root only (`nfdr.md` QC-14).

## Traces to

- `architecture_decisions.md` D-1 (this decision, not stated by any document read; derived).
- `fdr.md` R-5, R-7, R-39, R-68, R-72, R-73, R-79 to R-83, R-94 to R-96; PD-1.
- PRD § Core Features, *Finding KensaiApp*; PRD § Data & Privacy.
- `<CORE>/tools/kensaiapp_journey/server.py`, its module description, read 2026-11-25.
- Revised before acceptance. This record was first proposed as "Run one journey server, from the
  shared core the start command names", and the owner confirmed that proposal
  (`trail/architecture/cycle-1.md` § 2.3, the owner's answer). The PRD's version 3, from the owner's
  own answers, removed the start command and had ka-desk find each instance's core (`fdr.md` RN-13;
  `trail/prd/cycle-3.md` §§ 4.1 and 4.2). This record states the decision those later answers leave,
  under the same number, and its file was renamed to match its title.

## Binds

QC-1, QC-12, QC-21, QC-22, QC-27, QC-33, QC-39, QC-41, QC-42
