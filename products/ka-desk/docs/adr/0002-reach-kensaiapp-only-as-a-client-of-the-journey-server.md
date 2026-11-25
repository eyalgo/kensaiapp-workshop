# ADR-0002: Reach KensaiApp only as a client of the journey server, over its stdio transport

**Status:** Accepted
**Date:** 2026-11-24

## Context

KensaiApp's journey reader is a Python program, and a Rust core cannot import it (the brief § *The
app is a Rust core with a web surface in a Tauri shell*). The owner ruled on 2026-11-20 that the app
reaches KensaiApp through KensaiApp's MCP server: "I liked the MCP idea", and "the MCP will replace
needs 2-4" (same section). The FDR makes it the one way in: ka-desk runs no journey reader and no
launcher of its own, holds no second copy of the journey's rules (`fdr.md` PD-1), promises no
replacement for the server (PD-2), and writes nothing inside a journey folder (PD-3).

The server is a Python program that a client starts as a process of its own. The client talks to it
over the Model Context Protocol's stdio transport, one JSON-RPC 2.0 message per line on the server's
standard input and output, and the server serves until its standard input closes
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description, read 2026-11-24 and again
2026-11-25).

## Decision

The Rust core is an MCP client of the journey server, and the server is its only way into a
journey. The core starts the server as a child process and speaks the stdio transport to it. Every
reading of a journey, every move and every launcher start or stop is a tool call to a server process.
The core reads no journey file, runs no journey reader and no launcher, and checks no launch itself.
Of an instance's own files, it reads only what finding the instance's core needs (ADR-0003).

A move is an intent: the core asks for it, and the role that owns it writes the journey. The core
reads a move's outcome `started` as the server defines it, "the run was started, not that the move was
made" (same description), so a move shows as done only when a later reading shows it done.

**The platform facts this rests on, and where they are held** — all in the server's module
description, which the owner changes in KensaiApp's development instance, not in this project:

- the stdio transport, one message per line, and the process ending when its input closes;
- the tool names and their input and output schemas;
- the meaning of `started` for a move and for a launcher start;
- that a stamped run lists no tool (the seat-stamp paragraph);
- that the server writes no file in any journey folder.

**And one fact the server does not give yet.** Whether a run for a move is still going is on the PRD's
gate (PRD § Gates & External Dependencies), and until the server gives it ka-desk offers no move
(`fdr.md` R-92). When it lands, ka-desk rests on it answering "going" from the moment the move's tool
returned `started`. If a run could read as not going in the moment after its launcher answered, one
press could start two runs (`fdr.md` R-44; RN-20). `nfdr.md` QC-3 keeps ka-desk's own share of that,
and the server's share is to be read in its description on the day it lands.

A change to any of these is a change to ka-desk's one adapter for the server (`nfdr.md` QC-14).

## Alternatives ruled out

- **Run KensaiApp's Python journey reader from the core** — the reader is Python and the core cannot
  import it; running it as a program is running a journey reader of ka-desk's own, which PD-1 forbids.
- **Read the journey folders directly from Rust** — a second copy of the journey's rules, forbidden by
  PD-1, and it drifts the first time the journey's layout moves.
- **Run the launchers from the core** — PD-1 again, and a launcher started outside the server does not
  run under the seat that owns the move.
- **Talk to the server over another transport** — the server offers stdio only (same description).

## Consequences

- ka-desk inherits the server's reach exactly: what the server does not give, ka-desk does not offer
  (`fdr.md` R-68; PRD § Gates & External Dependencies). A gap there is the server owner's work.
- The core never needs to know the journey's file layout, so a change to it in KensaiApp does not
  reach ka-desk.
- ka-desk depends on a program it does not own and cannot change. When the server changes its tools,
  the change lands in one adapter, and the day it changes the meaning of a tool, the facts above say
  which of ka-desk's promises it un-makes.
- A started move whose run dies is never shown done, because only a reading moves it to done
  (`fdr.md` R-43).
- Undoing this would mean rebuilding the journey's rules inside ka-desk, which the FDR forbids.

## Traces to

- The owner's ruling of 2026-11-20, quoted in the brief § *The app is a Rust core with a web surface
  in a Tauri shell*; the brief § *Only the PRD and the finish line are written first*, its table. The
  owner confirmed this record (`trail/architecture/cycle-1.md` § 2.2, the owner's answer).
- `fdr.md` PD-1, PD-2, PD-3, R-43, R-44, R-49, R-68, R-70, R-79, R-92; RN-20.
- PRD § Dependencies / Integrations (Conceptual); PRD § Assumptions; PRD § Gates & External
  Dependencies.
- `<CORE>/tools/kensaiapp_journey/server.py`, its module description, read 2026-11-24 and 2026-11-25.
- Revised before acceptance, to fold the FDR's version 8. The Decision no longer says the core opens
  no instance's files, because ka-desk must find each instance's core from the instance (`fdr.md`
  R-79). The fact the server does not give yet is new: the owner's answer that the server says whether
  a run is still going (`trail/architecture/cycle-1.md` § 1.1), which the FDR states as R-90 to R-92.
  The decision is the one the owner confirmed.

## Binds

QC-1, QC-3, QC-12, QC-14, QC-17, QC-27, QC-33, QC-39
