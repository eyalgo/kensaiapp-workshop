# 根回し Nemawashi seed — see each project of an instance as a stone, and open it

## What it is

After this seed, the instance screen shows every project of the instance as a stone on the water. Each stone carries the project's name and the seed it is on, and a ball while a walk of the project runs. A panel says the same in words. One press on a stone or a name opens that project, and the instance in the path at the top leads back.

**Not startable yet.** KensaiApp's journey server, the program ka-desk reads journeys through, has no tool that lists an instance's projects. Checked 2026-12-31: the tool table in `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L143-L204` holds none. The running server's own `tools/list` answer gave 22 tools, and every one requires a `project` name.

What this seed waits on, all of it in KensaiApp's development instance:

1. **The list of an instance's projects.** ka-desk never works it out from folders (`products/ka-desk/docs/SDD.md` § 3). The tests' scripted list copies the server's schema once that schema is checked (`products/ka-desk/docs/nfdr.md` QC-50), so the stones aren't built on a guessed one.
2. **A way to tell "no journey yet" from "can't be read".** The stone must say which (`products/ka-desk/docs/fdr.md` R-145, R-146). Today `read_journey` refuses both, and only the wording of the refusal differs (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server_read_tools.py`, `read_journey`). Settle this with the list's contract. The SDD's *Rests on* doesn't name it.

Given a project's name, the server already gives its picked seed (`read_journey`) and its walks (`read_walk_states`).

It rests on SDD §§ 2–4: § 3's `instance-view` part, its instance-reading port and the project-discovery port, and § 9 TO-8.

Serves the Way `design-to-the-edge`: the instance is drawn as the same place as the project view, and every fact in the drawing also stands in words. It moves toward the PRD bar *Every project of an instance is one press away* (`system/projects/ka-desk/finish_line.md`; `products/ka-desk/docs/PRD.md` § Success Metrics).

## Source

Cut from `products/ka-desk/docs/SDD.md` § 6 S-3, slug `see-the-instance`: its stones and its panel's lines. S-3 says "Entry for the stones and the panel's lines requires the server listing an instance's projects".

- The owner's words, 2026-12-30: "The instance screen circles can show the seed that the project is on." and "It should include the UI and the clickable projects." (`products/ka-desk/docs/trail/prd/cycle-9.md` § 4.1). A stone also shows a running walk (`products/ka-desk/docs/trail/prd/cycle-10.md` § 2.2).
- `products/ka-desk/docs/fdr.md` R-141, R-144 to R-155 and R-157 to R-159; `products/ka-desk/docs/adr/0011-follow-what-the-open-screen-shows-by-asking-the-server-again-on-a-short-interval.md`; `products/ka-desk/docs/nfdr.md` QC-33 and QC-50.
- Read against SRS FR-67 to FR-73, NFR-18, DR-11 and AC-32; UXD UX-F10 and UX-S15; `DESIGN.md` RN-19; `CONTENT.md` RN-16.
- The missing list is item 8 of `docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md`.

## Stations — dynamic checklist

A proposed route; the PM re-cuts it when the seed is picked.

- [ ] every-project-one-press-away — against a scripted server that copies the real list's schema, every project shows as a stone and as a line in words, and each opens with one press.
  Each shows its seed, "No seed is picked" or "No journey yet", and "Walk running" or "No walk is running". What can't be read says so, and never reads as none.
  The panel opens with the line saying that what waits shows on each project's own view. An instance with no projects says so.
  Focus starts on the first name, and the stones are not keyboard stops. The instance in the path leads back to the name the owner came from.
- [ ] instance-screen-stays-live — a seed picked or a walk started on disk shows within 2 seconds, with a movement and a word beside the project's line.
  The timing test passes for an instance of one project and one as large as the owner's largest, with one instance reading at a time and its per-project reads bounded (QC-50).
  With the server stopped, the last reading stays, marked old. Pause and macOS reduced motion stop all motion and keep every word.
- [ ] shown-on-the-real-server — a development build on a real Mac shows the stones and the lines of one of the owner's instances through its real server, and opens a project from each.
  S-3's test commands pass, and `web/tests/e2e/see-the-instance.spec.ts` covers both seeds' shares. With this, S-3's whole bar is met.

## Relation to existing work

- Depends on `ka-desk · nemawashi · 2026-12-31_see-where-you-are-and-open-the-instance-screen`, for the screen and the path. This edge is hard.
- Depends on `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, which is retired, so this is met.
- `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` waits on other server contracts. Neither seed needs the other.
- It needs neither `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` nor `ka-desk · nemawashi · 2026-12-29_the-app-tests-take-the-checked-log-mock`.

## Out (later / elsewhere)

- The path at the top, and the screen while the list is missing: `ka-desk · nemawashi · 2026-12-31_see-where-you-are-and-open-the-instance-screen`.
- The listing tool itself, which this project can't change.
- Removing the *Running now* panel from the project view. This seed doesn't depend on it.
- Projects from the server in the project list, removing the "Project name" field, and switching among instances (`switch-and-continue`). That slice extends the project-discovery port this seed builds, or the reverse if it lands first.
- Whether a walk that reads as running still has a live run, which waits on its own server contract (SRS FR-69).
- What waits on the owner, who is on call, and any move from this screen, none of which the PRD offers there.
