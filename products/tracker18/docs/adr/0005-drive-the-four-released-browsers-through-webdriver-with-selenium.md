# ADR-0005: Drive the four released browsers through WebDriver with Selenium, fetching their drivers once per machine and never during a run

**Status:** Proposed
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

**The suite now reads two things of the machine it runs on: its installed browsers, and a driver
cache under the home folder.** The house rule says a test reads nothing of the machine
(`<CORE>/doctrine/engineering/testing_doctrine.md` § *A test reads nothing of the machine it runs
on*), and the gate tool runs a product's suite on the owner's Mac with an empty home that carries
Playwright's browser folder across but not Selenium's cache (`<CORE>/tools/empty_home.py`,
version 1.1.0, `toolchain_dirs`). Read that way, the Chrome, Edge and Firefox legs would find no
driver under the gate tool and fail. This record states what the SDD decided and does not resolve
the tension; it reaches the owner in `products/tracker18/docs/architecture_open_issues.md` § 1.1, and
the finding `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md` records
the tool's side.

Undoing it costs the end-to-end harness and `fetch_drivers.py`, and the Firefox and Safari legs,
which the SRS does not allow (SDD § 9 TO-3).

**Dependence:** four platforms this product does not control.

- **Where the vendors publish each browser for Linux** — Chrome's and Edge's requirement pages and
  Firefox's system-requirements page, as SDD § 4 RT-4 names them, read 2026-11-17. When a list
  moves, the setup instructions change; this record does not.
- **Selenium's driver manager**: that it finds the installed Chrome, Edge and Firefox, fetches the
  matching driver, caches it under `~/.cache/selenium`, honours `SE_OFFLINE`, and runs on Linux x64
  and arm64 (`https://www.selenium.dev/documentation/selenium_manager/`, read 2026-11-17). A change
  to its offline switch or its cache un-makes the offline clause.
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
- `products/tracker18/docs/SRS.md` § 4.6 NFR-11, § 4.7 NFR-13, § 7 C-8; § Open Questions, the first
  item, which this decision closes.
- `products/tracker17/docs/adr/0013-standard-library-only-no-web-framework-suite-environment-made-by-uv.md`
  — its last decision sentence, which this record stands in place of for tracker18 (ADR-0001).

## Binds

QC-39, QC-40, QC-74, QC-76, QC-82, and the § 9 test strategy.
