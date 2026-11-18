# Deferred Decisions — 2026-11-18_carry-tracker17-code

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry below is a
record gap, handed on by development-specs: a behaviour tracker18's documents state that this change's
request explicitly rules out. Where a seed already holds the behaviour, the entry names it so the route
can be confirmed rather than re-derived.

---

## The written setup instructions — record gap, handed on by development-specs (2026-11-18)
**Record:** `products/tracker18/docs/fdr.md` R-11, R-136 to R-142, R-200, R-201, and the carried setup-instruction rules beyond the README's `Starting the tracker again` and `Setting saved data aside` sections
**Product today:** the README at the base says "The setup instructions are not here yet" (`products/tracker18/README.md` L7). After this change it holds only the two sections CP-25 and CP-26 pin
**Why not this change:** the request's words: "Not in this change: the written setup instructions and their fresh-clone test (seed item 2, `setup-instructions`)". Held by the next station of `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`. CP-27 already removes the README's `web/surface/` and Selenium sentences (change spec, Locked Answers, Gap 1), so that station finds them gone
**Owner:** none — for shukuba-refine
**Status:** open

## The instructions' theme and pause sentence — record gap, handed on by development-specs (2026-11-18)
**Record:** `products/tracker18/docs/fdr.md` R-137
**Product today:** the carried code saves no display choice (tracker17's `persistence/saved_data.py` L28-31, the state keys the copy carries), so setting the saved data aside resets nothing of the kind
**Why not this change:** the request's words: "The README holds only what exists now". The seed says the theme and pause text belongs to the seeds the Principal PM cuts for slices `two-themes` and `long-motion-and-pause`, and no such seed exists yet
**Owner:** none — for shukuba-refine
**Status:** open

## The four-browser end-to-end layer — record gap, handed on by development-specs (2026-11-18)
**Record:** `products/tracker18/docs/nfdr.md` QC-39 (the `selenium` pin in the suite's `dev` group), QC-74, QC-76, QC-79, QC-80, QC-82 to QC-85 (their layer-5 and `tests/e2e/` checks), § 9 layer 5; ADR-0005; SDD § 4 RT-4, TS-1; `fdr.md` PD-12; QC-11's entry docstrings naming the end-to-end modules that check each feature
**Product today:** after this change `tests/e2e/` holds only `.gitkeep`, and the `dev` group is exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10` (change spec CP-21)
**Why not this change:** the request's words: "Not in this change: … the four-browser suite, `tests/e2e/` and the network-off run", and "Playwright, the e2e tests and the Selenium pin stay out of the product's own `pyproject.toml`". Held by `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
**Owner:** none — for shukuba-refine
**Status:** open

## The surface, the stage and the slabs — record gap, handed on by development-specs (2026-11-18)
**Record:** `products/tracker18/docs/nfdr.md` QC-1 (the sixth part), QC-7 and QC-23 as restated (serving `/surface/<path>` in both states), QC-34 restated (the page policy allowing one script), QC-65 to QC-71, QC-73, QC-75, QC-77, QC-78, and QC-11's surface rows (a CSS opening comment and the fonts README read as docstrings); SDD § 4 SF-1 to SF-3, SEC-3, FT-1, FT-2 and § 3 `SM-8`; `fdr.md` R-143, R-144, R-147 to R-151, R-178 to R-184, PD-18
**Product today:** the carried code serves `/style.css` (tracker17's `web/routes.py` L155, L384), links it from every page (`web/pages.py` L72, L492), and sends `default-src 'self'; script-src 'none'; form-action 'self'; frame-ancestors 'none'` (`web/routes.py` L59). After this change `web/surface/` holds only `.gitkeep`
**Why not this change:** the request's words: "tracker17's rules and look stay as they are", item 1's syntax-tree identity for every carried `.py` file, and "Not in this change: … tokens, fonts, the stylesheet and `motion.js`; the stage and slabs". Held by `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page` and `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`
**Owner:** none — for shukuba-refine
**Status:** open

## The display choices, the pause and the two themes — record gap, handed on by development-specs (2026-11-18)
**Record:** SDD § 3 (`domain/display.py`, the two actions, DR-7's two fields); `products/tracker18/docs/fdr.md` R-29 restated, R-152 to R-177, R-185 to R-197, PD-21; `products/tracker18/docs/nfdr.md` QC-46 restated (the two added fields), QC-81; ADR-0006
**Product today:** the carried code holds no display choice in its saved state (tracker17's `persistence/saved_data.py` L28-31) and draws no pause or theme control on any page
**Why not this change:** the request's words: "tracker17's rules and look stay as they are, with no change to behaviour". SDD § 6 places these in slices `long-motion-and-pause` and `two-themes`, and no seed holds either yet
**Owner:** none — for shukuba-refine
**Status:** open

## The timed-run test's patched measurements — packet departure, handed on by development-design (2026-11-18)
**Packet line:** `<CORE>/doctrine/engineering/testing_python.md` § Rules, "The seam is a hand-written fake passed to the constructor — not `monkeypatch.setattr` on the module under test."
**Code:** the carried `tests/integration/test_timed_run.py`, at tracker17's L3357, L3740, L4591 and L5319: `monkeypatch.setattr(harness, …, rejected)`, standing a rejected measurement in for one that `tests/timed_run.py`'s `main` calls by name. The fifth site, the midnight test's `_local_today` at L4506, is fixed in this change by the day reader it hands in (change design, Architect Review Notes)
**Why not this change:** the fix makes `main` take its measurements as collaborators, which reshapes the harness's entry and every test of it. This change carries the tests "changed only to fit tracker18" (the request), and the four sites reach no real resource and build no collaborator, so the packet's always-fix rule does not take them in
**Owner:** none — for shukuba-refine
**Status:** open
