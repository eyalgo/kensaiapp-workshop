# 根回し Nemawashi seed — run the end-to-end suite in the four browsers, with the network off

## What it is

The SDD names a browser one driver cannot reach as a place the design could be wrong (`first-board`
"Why here in the order"; § 11 R-4 for a driver that stops matching its browser). Today `products/tracker18/tests/e2e/` holds only `.gitkeep`
(checked 2026-11-17: `ls products/tracker18/tests/e2e`). After this seed, `uv run pytest tests/e2e/` drives
the carried tracker in Chrome, Edge, Firefox and Safari through Selenium, prints one line per browser naming
its release, passes with the machine's network off, and fails plainly when a browser is missing. It is
the suite layer of the finish line's first bar, Works, and it lands before any surface is built so a browser
that cannot be reached costs one seed, not four.

Serves the Way `design-to-the-edge`: the showcase has to be shown in every released browser, and this is
where that is first proved; also `show-it-real`, since a stranger can rerun it.

Divergence from the proposal (owner's instruction, 2026-11-17): `four-browser-harness` gains a bar that puts the end-to-end run back into the project card's Test command, which commit 3ccd947 cut because pytest exits 5 on a `tests/e2e/` that holds no test (`docs/findings/2026-11-17_the-card-gates-on-a-test-folder-no-test-has-reached.md`). It sits on that station, not on a station of its own, because that station's release-line bar can only be checked by a run that collects a test in `tests/e2e/`, so it is where the folder first holds one, and a station that only edited the card would deliver nothing on its own.

Divergence from the proposal (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-18_write-setup-instructions`, 2026-11-18): `setup-text` now names every README line that change handed on with no owner — the driver fetch command, the end-to-end command, the network-off run, the driver cache and what the tests need in each browser, with the FDR, SRS and UXD rows that state them. Its old line named only the prerequisites, `safaridriver`, the Linux bound and "the suite commands", so the rest had no station. The change left the README's setup parts in place and its tests hold them, so the station adds and does not rewrite.

Divergence from the proposal (PM, stations-from-seed, 2026-11-19): `SE_OFFLINE` moves from `drivers-and-pins` to `four-browser-harness`, because the harness is the process that sets it and nothing runs in that process before the harness exists; `drivers-and-pins` now names the fetch's own checks, which the proposal left as a list of parts.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `first-board` (*Command*: "Both suites pass, in all four
browsers"; "The run prints one line per browser naming its release"; "`SE_OFFLINE`"; *Artifact*:
`tests/e2e/fetch_drivers.py`), § 4 RT-4 and TS-1, § 11 R-4, and
`products/tracker18/docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`.
NFDR § 2 (the pinned test set), QC-76, QC-82, QC-39; SRS AC-2, AC-9, AC-10, AC-18, AC-11 (the
request-address check). Existing e2e layout to copy from: `products/tracker17/tests/e2e/`.

## Stations — dynamic checklist

**Route:** cut 2026-11-19 — 9fc66d00a2a678bb

- [ ] drivers-and-pins — `selenium` pinned in the `dev` group and locked (`uv lock --check` exits 0, the lock names it); `uv run python tests/e2e/fetch_drivers.py` exits 0 on a machine with the four browsers and leaves a driver for each under the machine's driver cache, a second run fetching nothing
- [ ] four-browser-harness — one e2e fixture that sets `SE_OFFLINE` for its own process, starts the tracker and drives each of the four browsers; a missing browser fails with a plain message; one release line per browser; the project card's **Test command** (`system/projects/tracker18/project.md`) again ends with `&& uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`, and the whole command exits 0 with a test collected in `tests/e2e/`
- [ ] carried-e2e-through-browsers — tracker17's e2e tests that apply (first project, tasks, start command, unreadable data) run in all four browsers and pass
- [ ] network-off-run — the same suite passes with the network off; every resource a page fetched is at the tracker's address (SRS AC-11)
- [ ] setup-text — README gains the browser prerequisites and what the tests need in each browser (UXD UX-S1), `safaridriver --enable`, the Linux systems the end-to-end suite runs on with their source and date, `uv run python tests/e2e/fetch_drivers.py`, `uv run pytest tests/e2e/`, the network-off run and the driver cache under `~/.cache/selenium` (SDD § 6 `first-board` *Artifact*; SRS FR-44, its second and third bullets; FDR R-11's driver half, R-136, R-138 to R-142, R-200, R-201); the README's other parts stay as they are, and `tests/integration/test_start.py`'s check that the README says nothing of drivers, end-to-end tests, themes or the pause keeps only its themes-and-pause half

## Relation to existing work

Needs the running tracker from `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`;
a suite has nothing to drive before it. The two design seeds, `tracker18 · nemawashi ·
2026-11-17_put-the-design-system-on-every-page` and `tracker18 · nemawashi ·
2026-11-17_draw-the-board-as-slabs-on-the-stage`, are checked by it.

## Out (later / elsewhere)

The font-face check (SRS AC-23), the checks on every screen in both themes (§ 4 TS-7) and the 1,000-task
timing — the design seeds, which own the surface they check. The pause, theme and travel tests —
their later slices. Behave scenarios and `.behave/`, which the chain's QA step writes per change
(`products/tracker18/docs/nfdr.md` § 9), not a seed.
