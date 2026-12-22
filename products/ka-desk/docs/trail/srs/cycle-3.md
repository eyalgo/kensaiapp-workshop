# SRS open issues — ka-desk

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-12-03, while
> it answered the FDR's open-issues file (`products/ka-desk/docs/fdr_open_issues.md`). The FDR is the
> behaviour document the Principal PM writes from the PRD and this SRS. Item 2.1 here comes from that
> file's item 1.1: starting and stopping the owner's own launchers read in the owner's voice. The
> PRD's own open-issues file carries the same change (`products/ka-desk/docs/PRD_open_issues.md`
> § 2.1), answered by a stand-in and not yet folded into the PRD. Once the PRD takes it, this SRS's
> FR-42, FR-44 and AC-9 still say every move names a role, and nothing else would tell the SRS. The
> item is not the CTO's own draft, and the SRS carries no text for it yet. The run's reasoning is
> `products/ka-desk/docs/trail/fdr/self_answer-2.md`.

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

### 2.1 Starting and stopping the owner's own launchers read in the owner's voice, not as asking a role
- **Drafted into the SRS:** nothing yet. This run wrote no SRS text. It proposes these changes, to be
  made only once the PRD states the change itself (`PRD_open_issues.md` § 2.1 folded into the PRD).
  FR-42 keeps "Ask the <role> to <move>" for a move a role owns, and adds that starting or stopping one
  of the owner's own launchers, such as the walk, reads in the owner's voice, such as "Stop the walk".
  FR-44 names the owner, in place of a role, after a start or stop of a launcher pressed in ka-desk,
  and names no one for a launcher started or stopped anywhere else. While a launcher runs, the screen
  names the role of the step that is running. AC-9 tests the owner's launchers that way, and tests
  every other move as it does now. If the PRD read at the fold still words every move as asking a
  role, FR-42, FR-44 and AC-9 stay as they are.
- **Rationale:** The journey server starts and stops five of the owner's launchers: walk, change,
  build-idea, product-docs and prd-and-finish-line. It offers those start and stop tools only to a
  client that names no role, because no one role runs a launcher: each runs many steps, each under its
  own role (the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module
  description and the function that picks the tools a role is served, read 2026-12-03). So "Ask the
  PM to stop the walk" names a role that does not stop it. The approved look's running and waiting
  screens carry "Stop the walk", in the owner's voice
  (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html`
  and `project-view-waiting.html`). The UXD already words these moves so (`UXD.md` UX-I1, UX-I2). The
  PRD's open-issues item 2.1 makes the change in the PRD, and its stand-in answer reaches every place
  the PRD says a move names its role. FR-42 copies the PRD's rule as it stands at version 6, and FR-44
  and AC-9 trace to the places that item changes. The FDR's R-40 and R-42 take the same change once the
  PRD does (`fdr_open_issues.md` § 1.1). Left alone, this SRS would then be the one document still
  asking for a role on a launcher's start or stop.
- **If overridden:** FR-42, FR-44 and AC-9 keep "every move names its role". Once the PRD folds its
  item 2.1, this SRS contradicts the PRD, the FDR and the UXD on the owner's launchers, and AC-9 tests
  a role the journey server has no way to name.
- **Confirm or override:** confirm, with three additions. First, the change reaches every place this
  SRS has a move name its role, not FR-42, FR-44 and AC-9 alone: § 1 Purpose ("each move is carried
  out by the role that owns it"), FR-47 (a move whose run is going shows "with its role"), FR-49
  ("after every move, the screen must name the role"), DR-6 (a started move holds "the role carrying
  it out") and NFR-14 (a move's log line names "the role"). For a start or stop of one of the owner's
  launchers pressed in ka-desk, each names the owner in place of a role. A launcher found running when
  a project opens, started anywhere else or before ka-desk opened, shows as running with no one named,
  because ka-desk keeps no record of a press (FR-47). NFR-15 adds that which moves are a launcher's
  start or stop comes from the journey server, by the tool it offers, never from ka-desk. Second, a
  start shows only that it was asked for, as FR-44 has for every move: the launcher shows as running
  only once the server reads it running, a stop shows done only once the server reads it ended, and a
  refused start or stop is FR-48's. Third, naming the role of the running step is *(gated)*. The
  server gives each running step only its name and its run, not its role (the shared core's
  `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, the `read_walk_states` description, read
  2026-12-03), and NFR-15 forbids working the role out from the step's name. Until the server gives
  it, the screen names the step and its place in the chain, as FR-25 does now. Its trace is the PRD's
  gate list, and that change is raised on `products/ka-desk/docs/PRD_open_issues.md` § 2.3. If the PRD
  read at the fold has not taken its item 2.1, nothing here changes, and a review note and an
  `[OPEN]` line record that FR-42, FR-44, FR-49 and AC-9 wait on that PRD item, so the change is not
  lost when this item is dropped. The reasoning is in
  `products/ka-desk/docs/trail/srs/self_answer-3.md`. (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the SRS

None.
