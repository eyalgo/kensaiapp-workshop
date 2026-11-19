# Change request — 2026-11-19_pin-selenium-and-fetch-drivers

**Request:** Put the browser-driving library into the product's test dependencies and add the one step that needs a network, so the four-browser harness that follows has a library and drivers to stand on.

1. `selenium` joins the `dev` group in `products/tracker18/pyproject.toml` at an exact pin (`==`, as the group's others are), and `uv lock` moves `products/tracker18/uv.lock` in the same change so the lock names it (SDD § 4 RT-4).
2. A new script, `products/tracker18/tests/e2e/fetch_drivers.py`, finds which of Chrome, Edge and Firefox are installed and fetches each one's driver through Selenium's own driver manager into its cache under `~/.cache/selenium`. Safari's driver ships with macOS and nothing fetches it, so Safari is never named as fetched. It prints one line per installed browser saying whether it fetched the driver or found it already cached. A browser that is not installed is named as not installed and is not an error.

How it is shown: `grep -c '^    "selenium==' products/tracker18/pyproject.toml` and `grep -c '^name = "selenium"$' products/tracker18/uv.lock` each print `1`; `uv lock --check --project products/tracker18` exits 0; `uv run --locked --project products/tracker18 python products/tracker18/tests/e2e/fetch_drivers.py` exits 0 on a machine with Chrome installed, prints the lines above and leaves a driver for each installed browser among the three under `~/.cache/selenium`; run again straight after it exits 0 and every line says cached, none says fetched; the product's whole suite (`uv run --locked --project products/tracker18 pytest products/tracker18/tests/`) still exits 0.

What must not be weakened: the script fetches drivers only. It starts no browser session, writes no test and sets no `SE_OFFLINE`, which the harness sets for its own process. The pin is exact, not a floor. `tests/e2e/` gains the one script and nothing a test run would collect, so pytest still collects no test there. The harness, the release lines, the Test command edit, the README text and the later seeds' work stay out.

Sizing: one capability, setting up the end-to-end suite's dependency and drivers (SDD § 4 RT-4, § 6 `first-board` *Artifact*), with its proof kept together; it fits one flow. It turns no red case green, because none is red when it opens.

**Category:** nfdr
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's reached-when adds a new dependency pin and a new command with observable output (`fetch_drivers.py`'s per-browser lines and exit code), which is tooling for the suite (`nfdr`) and a new observable (`changing`); it is full because it adds a new script in an area with no code yet (small-lane clause 4) and leaves the pinned version to be chosen against the lock (clause 2).

**Sealed:** 2026-11-19 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
