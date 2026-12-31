# Change Spec — write the step name on each stone

**Date:** 2026-12-30
**Category:** feature
**Behaviour:** changing
**Request:** In the project screen's scene, each stone shows the name of its own step, in plain words, written on the stone. (The whole request, with the owner's words of 2026-12-30 and its nine numbered items, is `change_request.md` beside this file.)
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` opened; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` opened
**Planned by:** ad-hoc-plan — stub spec; development-specs did not run on this change.
**Brief:** none — the Request is the brief.

---

## Change Summary

Every stone in the project screen's scene carries its own step's name in plain words, made by the core beside the name the server gave: "Code Integrity" for `code-integrity`, and "Design Audit" for a running audit of the design. The name is white on a done stone and blue on a running one, and can be read whole on every stone of the fullest path a change walk gives. The stones grow and stand in rows of about three so that nothing hides a name. The panel names the run of an audit that runs alone, and `DESIGN.md` and `CONTENT.md` say what is now true.

---

## Rules

### The words on a stone
- **CP-700:** A step's plain words are its name with each hyphen made a space and the first letter of every word made a capital; nothing else in the name changes. `spec-review` reads "Spec Review", `code-integrity` reads "Code Integrity", `red-behaviour` reads "Red Behaviour" and `specs` reads "Specs". It is one rule for every name, with no list of known steps, so a step ka-desk has never seen follows it too. The words are never shortened, cut off or replaced by a number. When the rule would leave nothing to read, the words are the name as given.
- **CP-701:** A running stone of the step `audit` whose run reads `audit-development-<step>` carries `<step>`'s plain words followed by "Audit": "Specs Audit", "Design Audit", "Plan Audit", "Content Audit", "Implementation Audit". This holds when several audits run and when only one does. A running audit whose run has another form carries the run's plain words, so `audit-other-thing` reads "Audit Other Thing". An audit with no readable run carries "Audit". The words never guess which audit it is.
- **CP-702:** A done audit is one stone with no run, and carries "Audit". Two running stones of any other step each carry that step's plain words.
- **CP-703:** The core makes the words and gives them on each stone beside the name the server gave, never in its place. The name as given stays on the scene object and in the page's `data-scene-for`. A gate and a post carry no words of this kind: a gate's plate still shows its name as given.

### How the words look
- **CP-704:** The words are white on a blue stone (a done step) and blue on a light stone (a running step). When a running step becomes done, its words stay on the stone and change colour with it; only an audit's words change then, as CP-701 and CP-702 say.
- **CP-705:** The words are on the stone they belong to. They go where the stone goes, including the one movement a changed step's stone makes, and leave with it.
- **CP-706:** Words holding markup are shown as plain text and add no element to the page.

### Every name can be read, whole
- **CP-707:** Each stone's words hold a contrast of at least 4.5 to 1 against what is behind them (UXD UX-A2). Their letters, measured on the screen after the scene's tilt and distance, are no smaller than the smallest text size `docs/DESIGN.md` gives, 11px today. Every part of them is inside their stone. Nothing in the scene hides any part of them at any moment of a ball's hop: no other stone, gate, post, plate, ball or words, and not their own stone or their own ball either.
- **CP-708:** CP-707 is proved by what is painted, not only by element boxes. At least one proof fails when part of a stone's words is not painted, and it is seen failing on sunken words: words stood upright about their stone's centre, whose lower half goes under the stone's own surface in the tilted scene.
- **CP-709:** CP-707 and CP-708 hold in windows of 1440 by 900 and 960 by 900 CSS pixels, with motion stopped and with motion running, including the scene's full turn toward the pointer (7 degrees). They are proved with the longest words, "Implementation Audit", "Implementation" and "Code Integrity", and with the fullest path a change walk gives: 12 done steps, `specs`, `spec-review`, `spec-fold`, `red-behaviour`, `design`, `plan`, `content`, `implementation`, `changelog`, `code-integrity`, `code-quality` and `security`, and the five audits of `specs`, `design`, `plan`, `content` and `implementation` running together, 17 stones.
- **CP-710:** A reading panel in front of the scene may still cover part of it, as it does today, above all in a narrower window; that is not a failure of CP-707, because the panels say the same facts (UX-A11, UX-A12). The two nearest stones and their balls stay clear of the panels, the header and the trail band in both wide windows.

### The panel
- **CP-711:** A running `audit` step names its run in *Running now* even when it is the only one, with the line the panel already uses for several: "Identified as audit-development-design". No other panel word changes: a step still reads "Step: code-integrity", as given.

### What stays as it is
- **CP-712:** The panels keep every step word they show today: the step's name, its run and `done`. The scene stays hidden from assistive technology and takes no focus and no click. A blue stone still means done, and a light stone with its ball still means running. A stone's place still depends only on its position among the stones, so one that appears or goes moves no other, and each further step's stone still stands farther away. Every stone still stands nearer than the gate, and the gate nearer than the posts. Pause and macOS reduced motion still stop all motion with every word kept. An old reading kept after the server is lost keeps its stones and their words. The scene draws only the steps ka-desk was given, so no stone and no words appear for a step still to come. The app asks for no move and writes no journey file.

### The two documents
- **CP-713:** `docs/DESIGN.md` says what is true of the stones in the three places that today give every scene word an opaque plate: "Scene words always have an opaque label plate" (§ *Colors*), the *Scene plate* paragraph, which gives step labels the same plate as station labels, and "all words remain on opaque plates" (the *Rays* row under *Motion*). The plate rule stays for every other scene word, such as a gate's name. No readable text sits over moving water or rays, because the stone's own flat colour is behind its words. Where the document describes the stones' size or path, it says the new one. No other rule in it changes unless CP-707 needs it. Its version and notes record why.
- **CP-714:** `docs/CONTENT.md` gives one stated exception to three rules: "Authored labels, headings and status words must use sentence case", "Preserve the spelling of product names, role names and names supplied by a project" (both § *Grammar and mechanics*) and "Names, file paths, quoted questions and returned reasons must remain faithful to their source" (above the banned-word table). A step's name on a stone of the project screen takes the plain form of CP-700 and CP-701, with a capital on every word. Every other authored label keeps sentence case, and every other name, and every step name outside the scene, stays as given. Its version and notes record why.

---

## Out of Scope

- Dropping the *Running now* panel, or changing its step words beyond CP-711. The owner's words: "I meant only to drop *Running now*. Once the steps are there, I don't need it." `docs/PRD.md` version 11 says what replaces it, and that is a later change.
- The instance screen, and anything on it.
- Stones for steps not reached yet, and names on the posts.
- Any edit under `.behave/`. The step "no word of the scene lies outside a plate" (`features/steps/approved_scene_plate_steps.py`), the two features that use it, and `ka_desk_keeps_each_scene_object_in_its_place.feature`, which pins the winding line and 13 stones to the reference's places, are QA's to change; the developer makes none there.
- Readers of `data-scene-for` in the web tests, `tests/e2e/look-and-read.spec.ts` and QA's folder: they keep reading the name as given and need no change.

---

## Locked Answers (the divergence record — self-review 2026-12-30)

- **Gap 1 — what a word is, for the capital:** a word is a run of characters that are not spaces, after the hyphens are made spaces. Its first character is made a capital by Unicode's upper-case mapping, and every other character is left as it is, so `spec-reVIEW` reads "Spec ReVIEW" and `x_y` reads "X_y". Each hyphen becomes exactly one space, so two hyphens in a row leave two spaces: "Nothing else in the name changes" rules out folding them. Reversible.
- **Gap 2 — "nothing to read":** the rule leaves nothing to read when its result is empty or holds only spaces, as for an empty name or `---`; the words are then the name as given. Reversible.
- **Gap 3 — "a readable run":** an audit's run is readable when its plain words (CP-700) hold something other than spaces. A run of the form `audit-development-` with nothing after the prefix, or after it only hyphens, takes the run's own plain words, "Audit Development", by the "another form" clause, because the prefix names no step. Reversible.
- **Gap 4 — where the words travel:** the scene object gains one field beside `name`, absent on a gate and a post, present on every stone. The page draws a stone's words from that field and derives none (NFDR QC-2). The field's name is the design's.
- **Gap 5 — the fullest path:** the 12 done steps are the change chain's steps before its audit, in its order, read from `core/tools/chain_development.py`'s step table on 2026-12-30; the request names "`specs` to `security`" and the five audits.
- **Gap 6 — the direction the owner accepted:** larger stones in rows of about three, with the words standing upright, lifted off the stone's surface before they are stood up so they do not sink. The request: "Correct with some adjustments, so that direction stands: larger stones, rows of about three, names upright. The exact sizes, places and stance are the design's to settle and record with their reason." Each further stone still stands strictly farther than the one before (CP-712), so a row of three is a slight slant, not a level line.
- **Gap 7 — the words' type:** the scene's type, {typography.scene} (Space Grotesk 500), sized so CP-707's 11px floor holds on the farthest stone of CP-709's path. The size is recorded in `DESIGN.md` by CP-713.
