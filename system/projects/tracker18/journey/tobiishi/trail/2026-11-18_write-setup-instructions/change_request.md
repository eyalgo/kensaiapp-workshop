# Change request — 2026-11-18_write-setup-instructions

*The PM-minted intake for one 飛び石 Tobiishi. Opened from the 宿場 Shukuba station `2026-11-18_setup-instructions`, items 1 to 5 of its reached-when.*

---

**Request:** Finish tracker18's written setup instructions in `products/tracker18/README.md` and prove, with a test, that a stranger can follow them from a fresh clone. The README gets the setup parts in UXD UX-S1's order: what tracker18 is; the prerequisites (Python 3.11 or later on macOS or Linux, checked on macOS only, Windows not supported; for the suite only, uv and a network connection once); the commands from a fresh copy to the tracker, no more than three, the last `python3 main.py`; what the start prints, with `http://127.0.0.1:8018`, and that the reader opens that address in a browser; where the saved data is kept; starting again; setting the data aside; running the suite with `uv sync --locked` and `uv run pytest tests/`; and last, marked optional, running tracker17 beside it at `http://127.0.0.1:8017`. The existing `Starting the tracker again` and `Setting saved data aside` sections stay, because `test_start.py` reads them.

What must be true when it lands:

1. The README holds those setup parts in that order. Any other section stays only where every sentence in it describes what exists now. The `web/surface/` sentence naming the design system's tokens, stylesheet, script and type families, and the sentence naming Selenium and the browsers it drives, stay gone.
2. The README holds no text about the browsers the tests drive, their drivers, the end-to-end tests, the themes or the pause.
3. A new integration test makes a fresh `git clone` of the repository at the commit under test and runs the README's fresh-copy commands in it, its own clone standing for a clone command the README holds. It runs with standard input closed, an empty `HOME` and a `PATH` holding only `python3`'s directory and the system's own. It fails when anything answers at `http://127.0.0.1:8018` before the first command. It passes only when the clone's own `python3 main.py` prints the start line naming `http://127.0.0.1:8018` and is still running, and the Projects page in its first-run state answers at that address, within ten minutes of the first command.
4. `uv run --locked pytest tests/`, run from `products/tracker18`, exits 0 with that test among the passes.

What must not be weakened: tracker17's rules and look stay as they are, and nothing is imported from tracker17 (ADR-0007). The README names only what exists now. The test's clone is a copy of the repository at the commit under test, made in a disposable directory and removed from outside, and it never runs in the product's main checkout.

Not in this change: the carried code and the AC-22 check (already closed); the four-browser suite, `tests/e2e/` and the network-off run; tokens, fonts, the stylesheet and `motion.js`; the stage and slabs; the theme and pause text.

**Sizing decision** (`<CORE>/prompts/pm_right_size.md`): the acceptance boundary is one capability, a stranger going from a fresh clone to the running tracker by following the README. Its source is the station's reached-when, items 1 to 5. The README text and the test that runs it are one capability, because the instructions are only true once the test has run them, and neither is worth merging alone. It is one flow's worth: one document and one new test over code that already runs. No case is left red for a later change.

**Category:** feature
**Behaviour:** changing
**Classified because:** the station's reached-when, items 1 and 3, adds setup instructions a reader acts on and a new test that decides pass or fail on a fresh clone, and a new document a reader acts on adds to the contract.

**Sealed:** 2026-11-18 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
