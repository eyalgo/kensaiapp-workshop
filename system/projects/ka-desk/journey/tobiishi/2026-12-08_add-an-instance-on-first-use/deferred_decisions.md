# Deferred Decisions — add-an-instance-on-first-use

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry below is a record gap handed on by `development-specs`. Paths are relative to the product's folder, which `system/projects/ka-desk/project.md` `Product path:` names.

---

## The "Project name" field and opening a named project — record gap, handed on by development-specs (2026-12-09)
**Record:** UXD UX-F5 (*While the journey server cannot list an instance's projects*), UX-S9; SDD § 6 S-1, *Reached when*; FDR R-7
**Product today:** no screen at all: `web/src/main.ts` lines 14–16 only log "web started"
**Why not this change:** the request rules it out: "Not in this change … the "Project name" field, opening a project on `read_journey`"
**Owner:** none — for shukuba-refine
**Status:** open

## The journey server, its three readings, and its word on whether a folder is an instance — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-10, R-11 (a folder that is not an instance marked missing); UXD UX-F6 step 7, UX-S10 (Error: "The folder is not an instance, as the journey server says"); SDD § 3, *Reading, switching and recovery*
**Product today:** no server is started: `crates/ka-desk-app/src/main.rs` lines 3–5 return at once
**Why not this change:** the request rules it out: "the journey server connection and its three readings"
**Owner:** none — for shukuba-refine
**Status:** open

## The project view, the header's project and state words, live updates and the timing proof — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-15 to R-26, R-48; UXD UX-S1 to UX-S7, UX-S14, UX-I11, UX-I17; NFDR QC-32
**Product today:** no view is drawn: `web/src/main.ts` lines 14–16
**Why not this change:** the request rules it out: "the project view in the approved look with its scene, panels and trail band, live updates and the timing proof"
**Owner:** none — for shukuba-refine
**Status:** open

## Motion and the pause control — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-57, R-58, R-59, R-61, R-126, R-127; UXD UX-I7, UX-I8, UX-I16 (the header's "Pause motion", "reachable on every screen"), UX-I19; NFDR QC-13's motion tests
**Product today:** nothing is drawn or moves: `web/src/main.ts` lines 14–16
**Why not this change:** the request rules it out: "motion and its pause". FDR R-60 is kept by this change (CP-41), and QC-13's structural half binds it (CP-47).
**Owner:** none — for shukuba-refine
**Status:** open

## Reopening on the last-open project — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-2, R-3; SDD § 6 S-1, *Reached when* ("On reopening, ka-desk returns to the same project from its one setting")
**Product today:** no setting is read: `crates/ka-desk-app/src/main.rs` lines 3–5
**Why not this change:** the request rules it out: "reopening on the last-open project … restoring a project from it is the next unit's". This change keeps the saved selection as read (CP-34).
**Owner:** none — for shukuba-refine
**Status:** open

## "Add an instance…" on the project list — record gap, handed on by development-specs (2026-12-09)
**Record:** UXD UX-S9, Success ("and "Add an instance…""); UXD UX-F5, Decision points ("The owner adds an instance from the same list"); FDR R-5
**Product today:** no list exists: `web/src/main.ts` lines 14–16
**Why not this change:** the request asks for this change to "let the owner get one KensaiApp instance onto its list", and SDD § 6 S-1, *Not in this slice*, gives several instances to `switch-and-continue`. Adding a second instance therefore waits for the unit that takes on several instances. The first-use screen adds the first one (CP-13), and every instance in a valid setting is listed (CP-25).
**Owner:** none — for shukuba-refine
**Status:** open
