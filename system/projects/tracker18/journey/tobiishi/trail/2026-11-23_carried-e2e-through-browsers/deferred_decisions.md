# Deferred Decisions — carried-e2e-through-browsers

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design, Step 7);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design Pre-flight, development-plan Step 2, development-implementation Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## The display controls on the not-found page — record gap, handed on by development-specs (2026-11-23)
**Record:** `products/tracker18/docs/fdr.md` R-152, R-172 and R-175 (SRS FR-48, FR-57, FR-59): the pause control and the theme control on every page but the one shown when the saved data cannot be read, the not-found page included.
**Product today:** both not-found pages carry a heading and the links back, and no control (`products/tracker18/web/pages.py` lines 2642 to 2655).
**Why not this change:** the change adds end-to-end tests and harness methods, and adds or alters no page. The request does not ask for the controls. tracker17's one end-to-end test of the not-found page asserts that it holds no control, so the change spec leaves that test out (change spec CP-805) rather than pin the controls' absence. The page's 404 status and its links then have no end-to-end check in tracker18 until a change gives it one. The change that adds the display controls is the natural owner.
**Owner:** none — for shukuba-refine
**Status:** open

## The surface's stylesheets in place of tracker17's — record gap, handed on by development-specs (2026-11-23)
**Record:** `products/tracker18/docs/nfdr.md` QC-69's first clause, that a page's stylesheet links name only `/surface/tokens.css` and `/surface/tracker18.css`; `products/tracker18/docs/fdr.md` R-144, that no visual choice of tracker17's appears on any page.
**Product today:** every page links tracker17's stylesheet at `/style.css` (`products/tracker18/web/pages.py` line 72), which `GET /style.css` serves (`products/tracker18/web/routes.py` line 155).
**Why not this change:** the change adds or alters no page, and the request does not ask for the surface. The carried unreadable-data test checks that the load of `/style.css` answered 200, by that address (change spec CP-800). So the change that moves the stylesheets under `/surface/` names that test as changing, and keeps its other checks.
**Owner:** none — for shukuba-refine
**Status:** open

## The board's words for a task's place — record gap, handed on by development-specs (2026-11-23)
**Record:** `products/tracker18/docs/CONTENT.md` line 175 ("number {position} on the board", in place of "on the task list") and § *Accessibility of text*, line 310 (the ending ", number {position} on the board").
**Product today:** a project's tasks are tracker17's list, and each task link's name ends ", number {position} on the task list" (`products/tracker18/web/pages.py` line 1215).
**Why not this change:** the change adds or alters no page, and the request says the carried tests "keep tracker17's texts". The carried markup-title test expects the link's name ending `, number 1 on the task list` (change spec CP-799). The slice that builds the board (SDD § 6 S-1, `first-board`) names that test as changing.
**Owner:** none — for shukuba-refine
**Status:** open

## The entry points naming the carried test modules — record gap, handed on by development-specs (2026-11-23)
**Record:** `products/tracker18/docs/nfdr.md` QC-11: each landed feature's entry point names "the test modules that check it".
**Product today:** `domain/projects.py` and `domain/tasks.py`, the entry points of the Projects and Tasks features (SDD § 4 TS-3), name test modules under `tests/unit` and `tests/integration` and none under `tests/e2e/` (`products/tracker18/domain/projects.py` lines 14 to 23). QC-11's pointer test needs only some path under `tests/`, so it passes either way.
**Why not this change:** naming the carried modules means editing `domain/`, which the request rules out: "The tracker's own code (`main.py`, `domain`, `application`, `persistence`, `web`) and `images/` must not change". The next change that edits those two entry points is the natural owner.
**Owner:** none — for shukuba-refine
**Status:** open
