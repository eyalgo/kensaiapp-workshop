# Deferred Decisions — write-setup-instructions

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design, Step 7);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design Pre-flight, development-plan Step 2, development-implementation Step 1b, development-code-integrity § *When to STOP*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## The README's browser, driver and end-to-end instructions — record gap, handed on by development-specs (2026-11-18)
**Record:** `fdr.md` R-11 (its driver half), R-136, R-138, R-139, R-140, R-141, R-142, R-200 and R-201; `SRS.md` FR-44, its second and third bullets; `UXD.md` UX-S1, "what the tests need in each browser"; `SDD.md` § 6 S-1 *Artifact*, the lines naming the four browsers, `safaridriver --enable`, the Linux systems the end-to-end suite runs on, `uv run python tests/e2e/fetch_drivers.py`, `uv run pytest tests/e2e/`, the network-off run and the driver cache under `~/.cache/selenium`.
**Product today:** the product has no end-to-end tests and no browser-driving dependency. `tests/e2e/` holds only `.gitkeep`, and `pyproject.toml:15-19` pins `mypy`, `pytest` and `ruff` in the `dev` group, and no `selenium`. The README names none of it, and `tests/integration/test_start.py::test_the_readme_says_nothing_of_drivers_end_to_end_tests_themes_or_the_pause` holds it so.
**Why not this change:** the request rules it out: "The README holds no text about the browsers the tests drive, their drivers, the end-to-end tests", and "Not in this change: … the four-browser suite, `tests/e2e/` and the network-off run". `SDD.md` § 6 also says the setup instructions describe the tracker as it stands after each slice. These lines belong with the change that builds the end-to-end layer.
**Owner:** none — for shukuba-refine
**Status:** open

## The README's theme and pause lines — record gap, handed on by development-specs (2026-11-18)
**Record:** `fdr.md` R-137; `SRS.md` FR-44, its first bullet; `UXD.md` UX-S1, "where the saved data is kept, and that it also keeps the theme and the pause setting" and "setting the saved data aside … which also resets the theme and the pause"; `SDD.md` § 6 S-1 *Artifact*, "that it also keeps the theme and the pause setting".
**Product today:** the product has no theme choice and no pause. No module under `domain/`, `application/`, `persistence/` or `web/`, and not `main.py`, names a theme or a pause (a case-insensitive grep matched nothing at `cb89f25`).
**Why not this change:** the request rules it out: "The README holds no text about … the themes or the pause", and "Not in this change: … the theme and pause text". These lines belong with the changes that build the two display choices, `long-motion-and-pause` and `two-themes` in `SDD.md` § 6.
**Owner:** none — for shukuba-refine
**Status:** open
