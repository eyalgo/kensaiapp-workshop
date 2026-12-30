# Change Spec — write the step name on each stone

**Date:** 2026-12-30
**Category:** feature
**Behaviour:** changing
**Request:** In the project screen's scene, each stone shows the name of its own step, written on the stone. The owner's words, 2026-12-30: "I think that the step name should be on the stones. white on the blue, blue on the current white." And: "open a change to add the step name on the proper stone in the project's screen. Later the tech lead will create an ad-hoc-plan". (The whole request, with its seven numbered items, is `change_request.md` beside this file.)
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` opened; no Rust file is touched; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` and its concern files opened
**Planned by:** ad-hoc-plan — stub spec; development-specs did not run on this change.
**Brief:** none — the Request is the brief.

---

## Change Summary

Every stone in the project screen's scene carries its own step's name, whole, white on a blue (done) stone and blue on a light (running) stone, readable on every stone of the fullest real path in the two wide windows. Today the scene's only words are the gates' names on their plates; the design language's three sentences that say every scene word stands on a plate change to say what is true of the stones.

---

## Rules

### The name on its stone
- **CP-700:** Every stone the scene draws carries its own step's name, whole and exactly as the journey server gives it: never shortened, cut off, ended in an ellipsis or replaced by a number. Two stones of one step, such as two runs of it, each carry the name.
- **CP-701:** The name is white on a blue stone (a done step) and blue on a light stone (a running step). When a running step becomes done, its name stays and changes colour with the stone.
- **CP-702:** The name is on the stone it belongs to. It goes where the stone goes, including the one movement a changed step's stone makes, and leaves with the stone.
- **CP-703:** A step name that holds markup is shown as plain text and adds no element to the page.

### Every name can be read
- **CP-704:** Each name holds a contrast of at least 4.5 to 1 against what is behind it (UXD UX-A2).
- **CP-705:** Each name's letters, measured on the screen after the scene's tilt and distance, are no smaller than the smallest text size `docs/DESIGN.md` gives, 11px today.
- **CP-706:** No stone, gate, post, plate or ball covers any part of a name, and neither does another stone's name, at any moment of a ball's hop.
- **CP-707:** CP-704 to CP-706 hold in windows of 1440 by 900 and 960 by 900 CSS pixels, with motion running and with motion stopped, for the chain's longest step names, `implementation` and `code-integrity`, on near and far stones, and for the fullest path a real change walk gives. A reading panel in front of the scene may still cover part of a name, as it may cover any part of the scene, and that is not a failure of these rules (UX-A11, UX-A12).

### What stays as it is
- **CP-708:** The panels keep every step word they show today: the step's name, its run, and `done`. The scene stays hidden from assistive technology, takes no focus and no click, and shows nothing the panels do not also say (UX-S14, UX-A12). A blue stone still means done and a light stone with its ball still means running. Pause and macOS reduced motion still stop all motion, with every name kept. An old reading kept after the server is lost keeps its stones and their names. No stone and no name appears for a step still to come. The app asks for no move and writes no journey file.

### The design language
- **CP-709:** `docs/DESIGN.md` says what is true of the stones in the three places that today give every scene word an opaque plate: "Scene words always have an opaque label plate" (§ *Colors*), the *Scene plate* paragraph, which gives step labels the same upright plate as station labels, and "all words remain on opaque plates" (the *Rays* row under *Motion*). The plate rule stays for every other scene word, such as a gate's name. No readable text sits over moving water or rays, because a stone's own flat colour is behind its name. The document's version and its review notes record why. No other rule there changes.

---

## Out of Scope

- Dropping the *Running now* panel — the owner's words: "I meant only to drop *Running now*. Once the steps are there, I don't need it." A later change, which must settle where the panels say the step words then.
- The instance screen, and anything on it.
- Stones for steps not reached yet, and names on the posts.
- Any edit under `.behave/`. The Behave step "no word of the scene lies outside a plate", the two features that use it, the first one's description that calls the gate's name "the scene's only words", and `ka_desk_keeps_each_scene_object_in_its_place.feature` where stone places move, are QA's to change; the developer makes no edit there.
- The core: it already gives every stone its step's name, and no Rust file changes.

---

## Locked Answers (the divergence record — self-review 2026-12-30)

- **Gap 1 — the names stand upright:** each name stands upright on its stone's centre, facing the viewer as the ball and the gates do, rather than lying flat on the stone — because the request's own trial measured a flat 15px name at about 6px on the farthest stone, and standing up removes the tilt's foreshortening, leaving only the distance's shrink. Reversible: a later change may lay it flat if the stones grow enough.
- **Gap 2 — the type:** the name uses DESIGN's existing scene type, {typography.scene} (Space Grotesk 500, 20px), on one line — because it is the type the scene's words already use, and on the farthest place the plane has at 900 CSS pixels high a 20px upright line is drawn at about 13px, above the 11px floor. Reversible.
- **Gap 3 — the stones grow, and their places spread:** a stone becomes wide and deep enough to hold its whole name inside its own shape on the screen, and the stones' places are laid out again so that no stone overlaps another and no ball at the top of its hop reaches another stone's name. The request allows it: "Whether the words lie on the stone or stand up, and whether the stones' size, spacing or places change, is a design call." The places still depend on the kind and the position alone, each stone stands strictly farther than the one before, the kinds keep their depth bands, and every place lies inside the plane.
- **Gap 4 — what "the fullest path a real change walk gives" is:** sixteen stones: the twelve steps a full walk passes before its audit, `specs`, `spec-review`, `spec-fold`, `red-behaviour`, `design`, `plan`, `content`, `implementation`, `changelog`, `code-integrity`, `code-quality` and `security`, each done, then the audit's four runs running together. Measured against the change chain's step table on 2026-12-30, which lists those steps in that order and fans the audit out to four runs.
- **Gap 5 — how the letters are measured:** a name's drawn size is its font size multiplied by how much the screen shrinks its line, which is the name's height on the screen over its height before the scene turns it. It is compared with 11px.
- **Gap 6 — how "at any moment of a hop" and "motion running" are measured:** at motion's extremes, not by sampling frames: each ball raised by its full 36px hop, each stone at the top of its 8px lift, and the scene at rest and turned its full 7 degrees toward each corner of the window. Motion stopped is the scene at rest.
- **Gap 7 — another stone's name covers none:** CP-706 adds another stone's name to the request's list of what may not cover a name — because a name covered by another name cannot be read, which is what item 4 asks for.
- **Gap 8 — tests the request did not name change too:** `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` in `web/tests/ui/reflow-and-contrast.test.ts` goes red the moment a stone carries its name, because the scene stands inside the project view; it keeps asserting that every text outside the scene stands on an opaque panel or plate, and that inside the scene the only words are the gates' names on their plates and the stones' names on their stones. `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps` in `web/tests/ui/scene-look.test.ts` needs two stones that overlap, which spread places no longer give; it gives way to a test that no two stones overlap. The end-to-end reader in `web/tests/e2e/look-and-read.spec.ts` stays as it is, because the name carries no `data-scene-object` and no `data-scene-for` of its own.
- **Gap 9 — the design document's edit is this change's:** the owner approved on 2026-12-30 that "this change includes the small edit `products/ka-desk/docs/DESIGN.md` needs", so the edit is a task of this change, checked by reading.
