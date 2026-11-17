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

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `first-board` (*Command*: "Both suites pass, in all four
browsers"; "The run prints one line per browser naming its release"; "`SE_OFFLINE`"; *Artifact*:
`tests/e2e/fetch_drivers.py`), § 4 RT-4 and TS-1, § 11 R-4, and
`products/tracker18/docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`.
NFDR § 2 (the pinned test set), QC-76, QC-82, QC-39; SRS AC-2, AC-9, AC-10, AC-18, AC-11 (the
request-address check). Existing e2e layout to copy from: `products/tracker17/tests/e2e/`.

## Stations — dynamic checklist

- [ ] drivers-and-pins — `selenium` pinned in the `dev` group and locked; `tests/e2e/fetch_drivers.py`; the harness sets `SE_OFFLINE` for its own process; the driver cache is the machine's
- [ ] four-browser-harness — one e2e fixture that starts the tracker and drives each of the four browsers; a missing browser fails with a plain message; one release line per browser
- [ ] carried-e2e-through-browsers — tracker17's e2e tests that apply (first project, tasks, start command, unreadable data) run in all four browsers and pass
- [ ] network-off-run — the same suite passes with the network off; every resource a page fetched is at the tracker's address (SRS AC-11)
- [ ] setup-text — README gains the browser prerequisites, `safaridriver --enable`, the Linux bound with its source and date, and the suite commands (SDD § 6 `first-board` *Artifact*)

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
