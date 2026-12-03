# Self-answer report — SRS.md

## Header

- **Companion:** `products/ka-desk/docs/SRS_open_issues.md`
- **Document:** `products/ka-desk/docs/SRS.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:** The shared core's journey server, read 2026-12-03 at the core this run
  resolved. `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description, says that the
  server starts, stops and previews five of the owner's launchers (walk, change, build-idea,
  product-docs and prd-and-finish-line). It also says that the launcher tools are listed only to a
  start with no role and no seat stamp. Its `read_walk_states` description says "A step of the walk
  or the change walk has a name and a run". `mcp/kensai_mcp/domain/journey/change_step_reading.py`,
  the `PendingStep` record, holds `step` and `run` and nothing else. So the server gives no running
  step's role.

## Items worked

### 2.1 — Starting and stopping the owner's own launchers read in the owner's voice, not as asking a role

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right, and it holds for the reason it gives. No one role starts or stops a
  launcher. The journey server says so, and it offers the start and stop tools only to a client that
  names no role, which this run re-read at the source. The UXD already words these moves in the
  owner's voice (UX-I1, UX-I2). The PRD's own item 2.1 carries the change, answered by a stand-in and
  not yet folded. The draft also makes the SRS wait for the PRD rather than run ahead of it. That is
  right, because the SRS traces every requirement to the PRD, and FR-42 copies the PRD's rule as it
  stands at version 6. The FDR's answer to the same question takes the same order
  (`fdr_open_issues.md` § 1.1), so the two stay in step.

  The draft answers a smaller question than the SRS owes, in three places, and each is added.

  1. **Where the change reaches.** The draft names FR-42, FR-44 and AC-9. The PRD's answer reaches
     every place the PRD has a move name its role, and this SRS has more such places than those three.
     § 1 Purpose says "each move is carried out by the role that owns it". FR-47 shows a running move
     "with its role", and FR-49 says "after every move, the screen must name the role". DR-6 has a
     started move hold "the role carrying it out", and NFR-14 has a move's log line name "the role".
     Left alone, FR-49 alone would still ask for a role on "Stop the walk", and AC-9 covers FR-49.
     NFR-15 also says which role owns a move comes from the server. It gains that whether a move is
     a launcher's start or stop comes from the server too, by the tool the server offers, so ka-desk
     keeps no list of launchers.
  2. **The failure paths** (the prompt's check 4). *Stale:* a launcher found running when a project
     opens was started elsewhere, or before ka-desk opened. ka-desk keeps no record of a press (FR-47),
     so it shows as running with no one named, as the PRD's answer says. *Refused:* a refused start or
     stop is FR-48's, with the server's reason. *Done:* a start shows only that it was asked for. The
     launcher shows as running only once the server reads it running, and a stop shows done only once
     the server reads it ended (FR-44, FR-51).
  3. **The running step's role is gated.** The draft has the screen name "the role of the step that
     is running" while a launcher runs. The server does not give that. Its readings give each running
     step only a name and a run (Sources re-read). The only way ka-desk could name the role is to work
     it out from the step's name, which is a journey rule of its own, and NFR-15 forbids that. So the
     SRS marks that sentence *(gated)*. Until the server gives the role, the screen names the step and
     its place in the chain, as FR-25 already does. A gated requirement traces to the PRD's gate list
     (this SRS's preamble, and FR-54), and the PRD's list does not name this. That change belongs to
     the PRD, so this run raised it there (`PRD_open_issues.md` § 2.3, under Companions opened). The
     SRS marks the sentence gated whatever the PRD does with § 2.3, because NFR-15 holds either way.

  One more failure path is the fold's timing. If `product-srs` folds this answer before the PRD has
  taken its item 2.1, the draft says FR-42, FR-44 and AC-9 stay as they are. The fold then drops this
  item, and nothing would tell the SRS when the PRD moves. So the answer has the fold record the wait
  instead. A review note and an `[OPEN]` line say that FR-42, FR-44, FR-49 and AC-9 wait on that PRD
  item. This matches the FDR's answer, which records the same wait in a review note.

  I was close to plain **confirmed**. What tipped it was FR-49 and the step's role. Without the first,
  the SRS contradicts the PRD's folded wording in one place. Without the second, it asks ka-desk for
  something only a rule of its own could give.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/ka-desk/docs/PRD_open_issues.md** — **appended** — companion to `PRD.md`, item 2.3, "The
  role of each running step is something the journey server does not give yet, so it belongs on the
  gate list", landed in commit `5a9e4e16`

## Launchers owed

- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs ka-desk`
- **products/ka-desk/docs/PRD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk PRD`
