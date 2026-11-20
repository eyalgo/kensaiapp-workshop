# ADR-0005: Drive the four released browsers through WebDriver with Selenium, fetching their drivers once per machine and never during a run

**Status:** Superseded by ADR-0008
**Date:** 2026-11-17

## Context

The end-to-end layer must run in each of Chrome, Edge, Firefox and Safari, using the released browser
itself at the release current on the day it runs, and name each release it drove. The Safari leg runs
where the machine is a Mac, and the whole suite passes again with the network off (SRS NFR-11,
NFR-13). tracker17 drove a Chromium build its pinned library fetched (tracker17's ADR-0013, last
sentence of its decision). That library drives its own builds of Firefox and of Safari's engine, not
the branded releases (SDD RN-4, citing `products/tracker18/docs/trail/srs/self_answer-1.md` § 2.6).
Only the tests may have dependencies, each fixed to an exact version (SRS C-8; SDD § 4 RT-4).

## Decision

The end-to-end layer, under `tests/e2e/`, drives the machine's own installed release of each of the
four browsers through WebDriver, which each browser's own driver speaks, using Selenium's Python
bindings. `selenium` is pinned in `pyproject.toml`'s `dev` group beside pytest, ruff and mypy, and
locked in `uv.lock`.

- **Drivers.** `uv run python tests/e2e/fetch_drivers.py` fetches the driver for each of Chrome,
  Edge and Firefox that is installed, through the driver manager Selenium bundles, into the
  machine's cache under `~/.cache/selenium`, not the copy's. A second copy on the same machine
  fetches nothing; a fresh machine fetches once. Safari's driver ships with macOS and is turned on
  once with `safaridriver --enable`.
- **Offline.** Every end-to-end run sets the driver manager's own `SE_OFFLINE` for its own process,
  so a run never fetches, with the network on or off. A driver missing from the cache fails its
  leg, naming the fetch command.
- **Every browser, every test.** `uv run pytest tests/e2e/` runs every test once per browser of
  Chrome, Edge and Firefox, and once in Safari where the machine is a Mac. A browser of the four
  that is not installed fails its leg rather than skipping it. The run prints one line per browser
  naming the release it drove, read from the driver.
- **Linux.** On Linux the suite runs where the vendors publish Chrome, Edge and Firefox, a bound
  that moves on their schedule, not on a pin. As read on 2026-11-17 that is 64-bit x86 Ubuntu 18.04
  or later, Debian 10 or later, openSUSE 15.5 or later, or Fedora Linux 39 or later. On arm64 Linux
  the Edge leg fails for a missing browser (SDD § 4 RT-4).

The browsers and their drivers are the operator's installs, not declared dependencies, so SRS C-8
does not reach them, as it did not reach tracker17's system libraries.

## Alternatives ruled out

- **Keep tracker17's browser-driving library**, which fetches its own browser builds. It needs no
  browser installed and runs the same build everywhere. It lost because its Firefox and Safari are
  engine builds, not the released browsers SRS NFR-11 requires, and the SRS does not allow a suite
  without the Firefox and Safari legs (SDD § 9 TO-3; RN-4).
- **Let the driver manager fetch a missing driver during a run.** It needs no setup step. It lost
  because the suite must pass with the network off, and a run that fetches passes on the network and
  fails off it (SRS NFR-11; SDD § 4 RT-4, the owner's addition in
  `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.1).
- **Keep the driver cache inside the copy.** It keeps everything the suite needs in one tree. It
  lost to the owner's addition in the same item: the cache is the machine's, so a second copy fetches
  nothing.
- **Bound the Linux suite by a pinned library's list of systems**, as tracker17 did. It moves only
  when the pin moves. It lost because SRS NFR-11 asks for the release current on the day the suite
  runs, and where the vendors publish that release is theirs to say (SDD RN-21;
  `products/tracker18/docs/trail/sdd/cycle-2.md` § 2.1).
- **Keep the driver cache somewhere the gate tool's empty home can see, outside the home folder.**
  The gate would find the drivers with no change to shared core. It lost because it gets past the
  empty home's guard and leaves the testing rule broken, where the owner chose to state the exception
  in the rule (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1, option (b), declined).
- **A browser-selection flag, so a run takes one browser.** The end-to-end run would be a quarter of
  the length. It lost because the four-browser promise is then checked on the day of the finish line
  rather than on every run (SDD § 9 TO-8).

## Consequences

Easier: the suite checks the four released browsers themselves, Firefox and Safari included, through
one driver contract, and names the release it checked, so a pass on an old release cannot read as a
pass on the current one.

Harder: the owner installs four browsers, Edge among them on a Mac, fetches three drivers once per
machine, and runs `safaridriver --enable` once. The end-to-end layer takes about four times
tracker17's (SDD § 9 TO-8). A browser that updates itself can leave its cached driver behind, and the
leg then fails until the fetch command runs again (SDD § 11 R-4). Safari's driver may allow one
session at a time and may ask for the administrator password; the record rests on Selenium's page,
because Apple's could not be read on 2026-11-17 (SDD § 11 R-5; § Open Questions).

**The suite reads two things of the machine it runs on: its installed browsers, and a driver cache
under the home folder.** The house rule says a test reads nothing of the machine
(`<CORE>/doctrine/engineering/testing_doctrine.md` § *A test reads nothing of the machine it runs
on*). The owner accepted both as an exception for the end-to-end layer, and chose how the gate tool
meets it: its empty home carries Selenium's driver cache across, as it carries Playwright's browser
folder, and the testing rule states the exception — an end-to-end test may drive a browser installed
on the machine where the product's requirements name the released browser, and that browser's driver
cache is a toolchain folder (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1, option (a);
its corrected form is `products/tracker18/docs/trail/architecture/self_answer-3.md` § 1.1). Both
halves are changes to shared core, not to this product. As read on 2026-11-17 neither has landed: the
pinned `<CORE>/tools/empty_home.py` is version 1.1.0 and its `toolchain_dirs` names no Selenium
setting, and the rule's section states no exception. Until the tool change lands, the Chrome, Edge
and Firefox legs fail under the gate tool for a missing driver, whatever the change did. The tool's
side is the finding `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md`.

Undoing it costs the end-to-end harness and `fetch_drivers.py`, and the Firefox and Safari legs,
which the SRS does not allow (SDD § 9 TO-3).

**Dependence:** four platforms this product does not control.

- **Where the vendors publish each browser for Linux** — Chrome's and Edge's requirement pages and
  Firefox's system-requirements page, as SDD § 4 RT-4 names them, read 2026-11-17. When a list
  moves, the setup instructions change; this record does not.
- **Selenium's driver manager**: that it finds the installed Chrome, Edge and Firefox, fetches the
  matching driver, caches it under `~/.cache/selenium`, honours `SE_OFFLINE`, and runs on Linux x64
  and arm64 (`https://www.selenium.dev/documentation/selenium_manager/`, read 2026-11-17). A change
  to its offline switch or its cache un-makes the offline clause. A value in the cache's own
  `se-config.toml` outranks the same `SE_` variable, so an `offline = false` there beats the
  `SE_OFFLINE` the harness sets, and only the network-off run of SRS AC-2 would catch the fetch
  (`products/tracker18/docs/trail/architecture/self_answer-2.md` § 1.1, read at Selenium Manager's
  `rust/src/config.rs`).
- **The gate tool's empty home**: that it carries Selenium's driver cache across, by setting
  `SE_CACHE_PATH` to the home folder's `.cache/selenium` beside `PLAYWRIGHT_BROWSERS_PATH`, and that
  the testing rule states the exception the owner accepted. Both are shared core's
  (`<CORE>/tools/empty_home.py`, `toolchain_dirs`; `testing_doctrine.md` § *A test reads nothing of
  the machine it runs on*). Selenium's driver manager keeps its cache under the home folder's
  `.cache` and reads no `XDG_CACHE_HOME`, so the setting names that path, not the XDG one
  (`rust/src/files.rs`, `default_cache_folder`, read 2026-11-17). A core change that drops the entry
  or narrows the exception un-makes the gate's Chrome, Edge and Firefox legs.
- **Microsoft publishing no Edge for Linux arm64**, which keeps arm64 Linux out of the suite's
  bound.
- **Apple's `safaridriver`**: that `safaridriver --enable` turns it on, which Selenium's Safari page
  confirms, and whether it allows one session at a time, which the record does not.

## Traces to

- `products/tracker18/docs/SDD.md` § 4 RT-3, RT-4, TS-1; § 9 TO-3, TO-8; § 11 R-4, R-5, R-6, R-10;
  § Open Questions, the third and fourth items.
- `products/tracker18/docs/SDD.md` SDD Review Notes RN-4, RN-21.
- `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.1 and `products/tracker18/docs/trail/sdd/cycle-2.md`
  § 2.1 — the owner's confirmation with three additions, and the Linux bound.
- `products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1 — the owner's answer, option (a): the
  gate tool carries the driver cache, and the testing rule states the end-to-end exception. The
  reasoning and the corrected tool line are `products/tracker18/docs/trail/architecture/self_answer-3.md`
  § 1.1, which carries `self_answer-2.md` § 1.1's answer unchanged.
- `products/tracker18/docs/SRS.md` § 4.6 NFR-11, § 4.7 NFR-13, § 7 C-8; § Open Questions, the first
  item, which this decision closes.
- `products/tracker17/docs/adr/0013-standard-library-only-no-web-framework-suite-environment-made-by-uv.md`
  — its last decision sentence, which this record stands in place of for tracker18 (ADR-0001).

## Binds

QC-39, QC-40, QC-74, QC-76, QC-82, and the § 9 test strategy.
