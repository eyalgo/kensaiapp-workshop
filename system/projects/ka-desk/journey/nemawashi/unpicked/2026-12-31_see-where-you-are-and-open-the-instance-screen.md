# 根回し Nemawashi seed — see where you are, and open the instance's screen

## What it is

Today ka-desk's header shows "KensaiApp" as a plain heading. The instance and the project beside it are two buttons, and both open the project list (`products/ka-desk/web/src/view/header.ts`, `createControls`; `products/ka-desk/web/src/view/renderer.ts`, the `createHeader` call; checked 2026-12-31). There is no screen for one instance.

After this seed, the path at the top reads KensaiApp, the instance and the project on every project view, and each name leads somewhere. Choosing the instance opens that instance's own screen. KensaiApp's journey server, the program ka-desk reads journeys through, can't list an instance's projects yet. So the screen says that, and offers "Open the project list". It draws no project stones.

**All of this can be built now.** It needs nothing the server lacks (`products/ka-desk/docs/SDD.md` § 6 S-3, *Rests on*). The project stones wait on the server, and `ka-desk · nemawashi · 2026-12-31_see-each-project-of-an-instance-as-a-stone` holds them.

It rests on SDD §§ 2–4, and builds the first states of § 3's `instance-view` part.

Serves the Way `show-it-real`: the screen says what the server can't give yet, rather than looking empty. It moves toward the PRD bar *Every project of an instance is one press away*: the way in and the way back (`system/projects/ka-desk/finish_line.md`; `products/ka-desk/docs/PRD.md` § Success Metrics).

## Source

Cut from `products/ka-desk/docs/SDD.md` § 6 S-3, slug `see-the-instance`: its path at the top and its no-list state. S-3 says "Entry for the path and for the no-list state requires nothing the server does not give today".

- The owner's words, 2026-12-30: "The breadcrumbs should not be forgotten." (`products/ka-desk/docs/trail/prd/cycle-9.md` § 4.1). KensaiApp opens the existing list (`products/ka-desk/docs/trail/prd/cycle-10.md` § 2.1).
- `products/ka-desk/docs/fdr.md` R-140, R-142, R-143, R-156, and R-152 to R-154 for what the screen never shows.
- Read against SRS FR-72, FR-74 and AC-33; UXD UX-F10, UX-S15, UX-I14 and UX-I23; `DESIGN.md` RN-19 and RN-20; `CONTENT.md` RN-13 and RN-16.

## Stations — dynamic checklist

A proposed route; the PM re-cuts it when the seed is picked. It is one station because the instance's name in the path has nowhere to lead until the screen exists (SDD RN-30).

- [ ] path-and-no-list-screen — the path stands on every project view and leads where it says, and the instance screen says its projects can't be listed yet.
  On a project view, KensaiApp and the project open the project list, with focus on the project open now. The instance opens its screen.
  There the path ends at the instance, the header has no state words, and the window title names the instance.
  The screen says a project is opened from the project list, offers "Open the project list", draws no stone, and shows no on-call and no word "Resting".
  With the server unreachable, the screen says the projects can't be shown for that reason, and every name in the path still works.
  It all works by keyboard, in a narrow window, at 200% text and with motion stopped.
  S-3's test commands pass, and `web/tests/e2e/see-the-instance.spec.ts` exists and covers the path and this state.
  A development build on a real Mac shows both on one of the owner's real projects and its real server.

## Relation to existing work

- Depends on `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, which delivered the app, the header and the scene. It is retired, so this is met.
- `ka-desk · nemawashi · 2026-12-31_see-each-project-of-an-instance-as-a-stone` depends on this seed, for the screen it fills and the path that leads back.
- `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` comes before this slice in the SDD's order (§ 7). That is an order, not a dependency: neither needs the other.
- It needs neither `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` nor `ka-desk · nemawashi · 2026-12-29_the-app-tests-take-the-checked-log-mock`.

## Out (later / elsewhere)

- The project stones, the lines in words and their live reading: `ka-desk · nemawashi · 2026-12-31_see-each-project-of-an-instance-as-a-stone`.
- Removing the *Running now* panel from the project view, and the header saying both "waiting on you" and "Walk running". They belong to SDD S-1 as re-cut. This seed doesn't depend on them, and they don't depend on it.
- Projects from the server in the project list, and switching among several instances (`switch-and-continue`). The "Project name" field stays.
- Working the project list out from folders, which the SDD rules out (§ 3). The server's own listing tool is built in KensaiApp's development instance.
- A main screen over all instances, and who is on call, which the PRD leaves out.
