# ADR-0010: Find each instance's core in KensaiApp's own order, and run one journey server for each core in use

**Status:** Accepted — supersedes ADR-0003
**Date:** 2026-12-08

## Context

ADR-0003 decided that ka-desk finds each instance's KensaiApp core from the instance and runs one
journey server for each distinct core in use. Its Consequences say what that is for: "A move for an
instance runs on the core that instance reads, as it would from a terminal in that instance."

Its Decision also stated the order in which ka-desk finds the core: "the core the instance holds, else
the core its `CORE=` line names, else the core folder the owner chose for it". KensaiApp reads the
other way round. It takes the `CORE=` line first and uses `core/` only when the line is missing or its
value is empty. ADR-0003's own platform facts said so. So for an instance that holds a `core/` folder
and whose `.env` names another usable core, ka-desk would run that instance's moves on `core/`, while a
terminal in it would use the core the line names. The record's purpose would fail for that instance.

The Product Owner raised the conflict on 2026-12-08, while specifying a change that has to test this
order. The answer chose KensaiApp's order (`trail/architecture/cycle-5.md` § 3.1). ADR-0003 is Accepted
and states the old order in its own words, so the corrected order is this new record.

The upstream rules do not fix an order. FDR R-79 and SRS FR-13 say a host's core is the one it holds
and a satellite's is the one its `CORE=` line names. An instance that has both is each of the two.
SRS DR-9 and FDR R-110 say a `CORE=` line that names a folder that cannot serve as a core means the
instance's core is not found.

## Decision

ka-desk finds each instance's core from the instance, in KensaiApp's own order:

1. When the instance's `.env` has a `CORE=` line with a value, that line decides the core.
2. Otherwise, the `core/` folder the instance holds.
3. Otherwise, the core folder the owner chose for that instance.

A found folder is used only when it holds the entries of the selected core's supported start
contract (`nfdr.md` QC-21). A `CORE=` line that names a folder that cannot serve as a core means the
instance's core is not found (SRS DR-9). ka-desk then uses the folder the owner chose, or asks for one
(FDR R-81, R-94). It does not fall back to `core/`, because a terminal in that instance would not use
`core/` either. A `CORE=` line whose value is empty counts as no line, as KensaiApp reads it.

ka-desk runs one journey-server process for each distinct core that the instances on its list use,
started from that core by the core's own supported start contract, with no `--role`. Each instance's
readings and moves go to the server of its own core, and every call carries that instance's
`instance_root`. Instances that share a core share one process. ka-desk stores no core it found from
an instance. It finds the core again on every run and stores only a core the owner chose.

**The platform facts this rests on, and where they are held.** All are in KensaiApp's shared core,
which the owner changes in KensaiApp's development instance:

- A host holds its core in a `core/` folder at its root, and a satellite names its core on the `CORE=`
  line of its untracked `.env` (`<CORE>/doctrine/setup/shared_core_instance.md`, its opening section).
- How that line is read, and which comes first. KensaiApp's reader takes the first line that is not
  blank, not a comment and holds `=`, whose key is `CORE`. It trims the value of spaces and quotes, and
  resolves a relative value from the instance root. KensaiApp then uses that value, and uses `core/`
  only when there is no such line or the value is empty. It does not check that the named folder
  exists. This is the host's `.claude/hooks/resolve_core.py`, `_read_core_from_env` and `_resolve`,
  re-read on 2026-12-08. Before this order, the resolver takes a pin's core when the hook itself sits
  in a pin. That step belongs to a run a launcher started, not to a terminal in an instance, so
  ka-desk's order leaves it out.
- The server's supported start contract, `<core>/tools/locked_python.sh <core>/mcp/kensaiapp_server.py`
  (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description, checked
  2026-12-08), which `nfdr.md` QC-21 and QC-39 bind.

A change in where a host holds its core, how a satellite names one, or the start contract touches the
`instance_core` adapter and the `journey_server` adapter's start only (`nfdr.md` QC-42). A change in
which of the line and `core/` comes first changes the domain's order as well, because that order now
follows KensaiApp's.

## Alternatives ruled out

- **Keep `core/` ahead of the `CORE=` line, as ADR-0003 stated it.** For an instance that has both,
  ka-desk would run moves on a core its terminal sessions do not read. That is the drift ADR-0003 was
  written to prevent. `nfdr.md` RN-12 already has ka-desk read the line as KensaiApp reads it, and
  ranking it differently is the same disagreement one step later.
- **Keep `core/` first, and state that ka-desk departs from a terminal for an instance that has both.**
  No input gives a reason for the departure. FDR R-79, R-96 and SRS DR-9 do not rank `core/` first, so
  the stated reason would be invented.
- **Fall back to `core/` when the line names a folder that cannot serve as a core.** It would forgive
  more than KensaiApp does. SRS DR-9 says the core is then not found, and a terminal in that instance
  would not use `core/`. If the owner wants this, the change belongs to DR-9 in the SRS, not to this
  record.
- **One server for the whole run, from one core** (ADR-0003's first alternative). It runs every
  instance's moves on one core, even where an instance reads another, and its start command no longer
  exists (FDR R-73).
- **One server per instance** (ADR-0003). The same behaviour, with one more process for every instance
  that shares a core with another.
- **Ship a copy of the server inside ka-desk** (ADR-0003). It would be a second copy of the journey's
  rules (FDR PD-1), and it would fall behind the server the owner builds.
- **Start each server with a seat's `--role`** (ADR-0003). A seat's listing holds only that seat's
  moves and no launcher tool, so ka-desk could not offer every move (FDR R-39).

## Consequences

- A move for an instance runs on the core that instance reads, as it would from a terminal in that
  instance, including an instance that both holds `core/` and names another core.
- An instance that holds `core/` but whose `CORE=` line names a folder that is gone or cannot serve as
  a core asks the owner for its core, or uses the one they chose, even though `core/` is there. A
  terminal in that instance would not find a usable core either.
- ka-desk holds a copy of four facts of KensaiApp's layout: where a host's core is, how a satellite
  names one, which of the two comes first, and the server's start contract. They are KensaiApp's, not
  the journey's, so PD-1 still holds. The day KensaiApp moves one of them, ka-desk finds cores wrongly,
  or not at all, until it follows.
- ka-desk reads one line of a file that may hold secrets, an instance's `.env`, and keeps nothing else
  from it (`nfdr.md` QC-22).
- With several cores in use, ka-desk runs several server processes, and a server that fails takes down
  the readings of its own instances only (`nfdr.md` QC-33).
- ka-desk finds a core when it opens. An instance whose `.env` changes while ka-desk is open keeps the
  core found at that run's start until the next run. A terminal session also reads the line only when
  it starts.
- If ka-desk is itself started inside a stamped run, each server lists no tool, and ka-desk offers no
  move (FDR R-68). ka-desk sets no stamp and strips none.
- Undoing the process model means going back to one process for every instance, which touches the
  journey-server adapter and the composition root only (`nfdr.md` QC-14). Undoing the order means
  ka-desk again disagrees with a terminal for an instance that has both.

## Traces to

- ADR-0003, which this record supersedes. Its decision is kept here whole, with the order corrected.
- `trail/architecture/cycle-5.md` § 3.1: the item the Product Owner raised on 2026-12-08, and its
  answer. The answer is the stand-in's, not the owner's. Its reasoning is in
  `trail/architecture/self_answer-4.md`.
- `architecture_decisions.md` D-1, the derivation ADR-0003 was recorded from. It names the order only
  by pointing at `nfdr.md` QC-41.
- FDR R-79, R-80, R-81, R-82, R-94, R-96, R-110; PD-1; R-39, R-68, R-73.
- SRS FR-13, DR-9, AC-3, NFR-9.
- PRD, the note on hosts and satellites above its Blurb; PRD § Core Features, *Finding KensaiApp*.
- KensaiApp's `.claude/hooks/resolve_core.py`, `_read_core_from_env` and `_resolve`, re-read
  2026-12-08.
- `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description, checked 2026-12-08.

## Binds

QC-1, QC-12, QC-21, QC-22, QC-27, QC-33, QC-39, QC-41, QC-42
