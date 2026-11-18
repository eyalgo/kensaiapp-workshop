# 宿場 Shukuba — tracker18's setup instructions, proved from a fresh clone

*Item 2 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`. Slug: `setup-instructions`.*

## What it is

The carried tracker runs on 8018, but its README still holds only two setup sections. This station
completes the written setup instructions in `products/tracker18/README.md`, in UXD UX-S1's order, and
adds the integration test that proves a stranger can follow them: a fresh clone, the README's commands,
the tracker answering. It is one station because the instructions are only true once the test has run
them. The seed (`tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`)
holds the route and logs each divergence.

## Reached when

1. `products/tracker18/README.md` holds, in UXD UX-S1's order, these setup parts: what tracker18 is; the prerequisites (Python 3.11 or later on macOS or Linux, checked on macOS only, Windows not supported; for the suite only, uv and a network connection once); the commands from a fresh copy to the tracker, no more than three, the last `python3 main.py`; what the start prints, with `http://127.0.0.1:8018`, and that the reader opens that address in a browser; where the saved data is kept; starting again; setting the data aside; running the suite with `uv sync --locked` and `uv run pytest tests/`; and last, marked optional, running tracker17 beside it at `http://127.0.0.1:8017`.
2. Any other README section stays only where every sentence in it describes what exists now (ruling 1 of 2026-11-18; ruling 5). The `web/surface/` sentence naming the design system's tokens, stylesheet, script and type families, and the sentence naming Selenium and the browsers it drives, are already gone and stay gone.
3. The README holds no text about the browsers the tests drive, their drivers, the end-to-end tests, the themes or the pause (ruling 2 of 2026-11-18).
4. A new integration test makes a fresh `git clone` of the repository at the commit under test and runs the README's fresh-copy commands in it, its own clone standing for a clone command the README holds, with standard input closed, an empty `HOME` and a `PATH` holding only `python3`'s directory and the system's own. It fails when anything answers at `http://127.0.0.1:8018` before the first command. It passes only when the clone's own `python3 main.py` prints the start line naming `http://127.0.0.1:8018` and is still running, and the Projects page in its first-run state answers at that address, within ten minutes of the first command.
5. `uv run --locked pytest tests/`, run from `products/tracker18`, exits 0 with that test among the passes.

## Guardrail

- Tracker17's rules and look stay as they are; nothing is imported from tracker17 (ADR-0007).
- The README names only what exists now: no browsers the tests drive, no end-to-end text, no themes, no pause.
- The test's clone is a copy of the repository at the commit under test, made in a disposable directory and removed from outside; it never runs in the product's main checkout.
- **Not here:** the carried code and the AC-22 check — `tracker18 · shukuba · 2026-11-18_carry-the-code`, already closed. The four-browser suite, `tests/e2e/` and the network-off run — `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Tokens, fonts, the stylesheet and `motion.js` — `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`. The stage and slabs — `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`. The theme and pause text — the seeds the Principal PM cuts for slices `two-themes` and `long-motion-and-pause`.
