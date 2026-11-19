# 宿場 Shukuba — selenium pinned and the browser drivers fetched

*Item 1 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Slug: `drivers-and-pins`.*

## What it is

Puts the browser-driving library into the product's test dependencies and adds the one step that needs a network: `tests/e2e/fetch_drivers.py`. `selenium` joins the `dev` group in `products/tracker18/pyproject.toml` at an exact pin, and `uv lock` moves `uv.lock` with it (SDD § 4 RT-4). The script finds which of Chrome, Edge and Firefox are installed and fetches each one's driver through Selenium's own driver manager into its cache under `~/.cache/selenium`. Safari's driver ships with macOS and nothing fetches it. The script prints one line per installed browser saying whether it fetched or found the driver already cached. It is its own station because the harness after it can only be built on a library and drivers that exist, and a missing driver costs one seed rather than four.

## Reached when

1. `grep -c '^    "selenium==' products/tracker18/pyproject.toml` prints `1`, and `grep -c '^name = "selenium"$' products/tracker18/uv.lock` prints `1`. Both print `0` before this station.
2. `uv lock --check --project products/tracker18` exits 0.
3. `uv run --locked --project products/tracker18 python products/tracker18/tests/e2e/fetch_drivers.py` exits 0 on a machine with Chrome installed. It prints one line per installed browser among Chrome, Edge and Firefox, and after it a driver for each of those sits under `~/.cache/selenium`. A browser that is not installed is named as not installed and is not an error. Safari is never named as fetched.
4. Run again straight after, it exits 0 and every line it prints says the driver was cached and none says fetched.
5. `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` still exits 0.

## Guardrail

- The script fetches drivers only. It starts no browser session, writes no test and sets no `SE_OFFLINE`; the harness sets that for its own process.
- The pin is exact (`==`), as the group's others are; a floor is not a pin.
- `tests/e2e/` gains the one script and nothing a test run would collect.
- **Not here:** `tracker18 · shukuba · four-browser-harness` is not yet a dated station; its seed item, `four-browser-harness`, owns the fixture, the release lines and the Test command edit. The README's setup text is the seed's item `setup-text`.
