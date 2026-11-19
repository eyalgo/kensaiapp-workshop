# Blind review: the route of 2026-11-17_run-the-suite-in-four-browsers-offline

Read at `44a3358c02465073ea218b2af733702545fb5682`, by a fresh run that did not cut the route. Line
numbers (L…) refer to the seed unless another file is named. S1 = `drivers-and-pins` (L35),
S2 = `four-browser-harness` (L36), S3 = `carried-e2e-through-browsers` (L37), S4 = `network-off-run`
(L38), S5 = `setup-text` (L39).

**Route digest:** 9fc66d00a2a678bb
**Findings:** 3

The seed has no rulings heading and quotes no owner's line under `## Source`, so by the definition
in `stations-from-seed`'s prompt it records no ruling. One owner's call is recorded, dated, in a
divergence line (L16). This review maps it as a ruling and checks it as a divergence line too. See
§ 6, reading 1. The parts `## Source` cites (L24-29) are where the seed was cut from. They are not
rulings, so this review does not count a gap against them as a finding. Bars that name them are not
read as adding terms. Parts no bar names are left to the owner in § 6, reading 4.

## 0. Coverage map

**`## What it is`**

- "`uv run pytest tests/e2e/` drives the carried tracker in Chrome, Edge, Firefox and Safari through
  Selenium" (L7-8) → S1 "`selenium` pinned in the `dev` group and locked"; S2 "one e2e fixture that
  … starts the tracker and drives each of the four browsers"; S3 "tracker17's e2e tests that apply
  (first project, tasks, start command, unreadable data) run in all four browsers and pass".
- "prints one line per browser naming its release" (L9) → S2 "one release line per browser".
- "passes with the machine's network off" (L9) → S4 "the same suite passes with the network off".
  See finding 2.
- "fails plainly when a browser is missing" (L9-10) → S2 "a missing browser fails with a plain
  message". See finding 1.
- "It is the suite layer of the finish line's first bar, Works" (L10-11) → no bar on its own. It
  places the seed, and it is carried by S2 to S4 together, which build the end-to-end layer that
  `system/projects/tracker18/finish_line.md:21-26` requires ("with its unit, integration and
  end-to-end layers all present … The same suite also passes with the machine's network turned
  off").
- "it lands before any surface is built" (L11) → unmapped. This is a claim about the seed's place
  among seeds, not about a station. It holds as the seed stands: `products/tracker18/web/surface/`
  is an empty directory (listed in this run), and the two surface seeds wait in `unpicked/`. Nothing
  for a bar to prove, so no finding.
- "Serves the Way `design-to-the-edge` … also `show-it-real`, since a stranger can rerun it"
  (L13-14) → no bar. This is the seed's purpose, not a state. S5's README lines are what let a
  stranger rerun the suite.

**The owner's instruction recorded at L16**

- "`four-browser-harness` gains a bar that puts the end-to-end run back into the project card's Test
  command" → S2 "the project card's **Test command** (`system/projects/tracker18/project.md`) again
  ends with `&& uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`".
  That is the exact suffix commit `3ccd947` removed. The diff, read in this run, shows the old line
  ending `&& uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`.
- "It sits on that station, not on a station of its own" → the card clause is on S2's line and on no
  other.
- "can only be checked by a run that collects a test in `tests/e2e/`" → S2 "the whole command exits
  0 with a test collected in `tests/e2e/`".

**Notes read in passing.** These are not findings, because each bar can be met by its own station's
work:

- S1. Pinning `selenium` in the `dev` group makes an existing test fail.
  `products/tracker18/tests/architecture/test_pins.py:66-73`,
  `test_the_dev_group_names_exactly_mypy_pytest_and_ruff`, asserts the group holds "the three
  checking tools and nothing else … no browser-driving library, Playwright or Selenium among them".
  NFDR QC-39 (`products/tracker18/docs/nfdr.md:292-295`) says the set is "pytest, ruff, mypy and
  `selenium`". S1's bar does not ask for the suite to pass, so the bar can be met while the card's
  command fails. The seal would then refuse.
- S2. The card's first run, `pytest products/tracker18/tests/`, does not collect `tests/e2e/`.
  `products/tracker18/tests/conftest.py:14-16` says "The collection rule keeps the product-local
  `pytest tests/` from collecting `tests/e2e/`". So the suffix S2 restores is the only run of the
  end-to-end layer. The gate runs on the owner's Mac (`products/tracker18/docs/nfdr.md:441-444`,
  "the product's gates run on the owner's Mac"). Its empty home carries the driver cache across
  (`<CORE>/tools/empty_home.py:47-49`, `"SE_CACHE_PATH": home / ".cache" / "selenium"`). The
  dependency ADR-0005 recorded as not yet landed has landed, so S2's command can pass under the gate
  once S1 has filled the cache.
- S3. tracker17's `test_start_command.py` drives no browser.
  `products/tracker17/tests/e2e/test_start_command.py:1-2` reads "End-to-end test of the real start
  command with its address held by another program". "run in all four browsers" therefore runs the
  same check four times for that test.
- S5. The README check the bar names is as it says.
  `products/tracker18/tests/integration/test_start.py:690-697` holds
  `NOT_YET_HELD_SUBJECTS = ("driver", "end-to-end", "theme", "pause")`.
  `test_start.py:670-678` also holds the suite part's first fenced block to exactly
  `cd products/tracker18`, `uv sync --locked`, `uv run pytest tests/`. That fits "the README's other
  parts stay as they are" only if the new commands go into a block after it.

## 1. Not carried

None found.

## 2. Contradicted or added

None found.

## 3. Not checkable

1. **S2's missing-browser clause has no evidence a fresh session can produce.** The bar reads "a
   missing browser fails with a plain message" (L36). The same bar requires "the whole command exits
   0", which needs all four browsers installed on the machine it runs on. On that machine no browser
   is missing, so the failure never happens. The bar names no test that makes the case happen, and
   no record of a run where it did. A fresh session could check it only by uninstalling a browser,
   which it cannot do without asking. The product's own documents name a way to check it.
   `products/tracker18/docs/nfdr.md:428-433`, QC-82, is "verified by: layer 6, a walk of
   `tests/e2e/` that fails on a `skip`, `skipif` or `xfail` marker or call keyed to a browser … and a
   test of the harness, run under pytest's own `pytester`". The bar requires neither.
2. **S4's network-off clause leaves its evidence nowhere.** The bar reads "the same suite passes with
   the network off" (L38). A fresh session cannot turn the machine's network off without the owner.
   The bar names no file where a network-off run's result is kept. The runs the chain does make
   (the card's command at the seal) run with the network on. The SRS verifies this criterion by
   hand: `products/tracker18/docs/SRS.md:448-452`, AC-2, "Verified by running the suite as FR-4
   instructs, once with the network on and once with it off". So `shukuba-retire` can close S4 only
   on a confirmation given in a session. The bar also gives no way to tell what S4 adds over S2 and
   S3. S2 already has the harness set `SE_OFFLINE`, which per `products/tracker18/docs/SDD.md:315-317`
   means "a run never fetches during a test, with the network on or off". So before S4's work, the
   suite may already pass with the network off. The one clause that is new work is the AC-11 check.

## 4. Cannot be met where it stands

3. **S1's driver-cache clause names a driver that is never in the cache.** The bar reads
   "`uv run python tests/e2e/fetch_drivers.py` exits 0 on a machine with the four browsers and leaves
   a driver for each under the machine's driver cache" (L35). Read with "each" meaning each of the
   four browsers, the clause cannot be true. `products/tracker18/docs/SDD.md:306-311`, RT-4, says
   the fetch gets "the driver for each of Chrome, Edge and Firefox that is installed" and "Safari's
   driver ships with macOS and is fetched by nothing". `products/tracker18/docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md:23-27`
   says the same. A Safari driver under `~/.cache/selenium` is not something any station on the
   route lands. The clause can be met only if "each" means the three fetched browsers, and the bar
   does not say so. A fresh session checking it cannot tell which reading `shukuba-retire` is to
   close on.

## 5. Divergence lines

None found. Each claim was checked against the station line it names:

- L16 says `four-browser-harness` gains the card's end-to-end run and the collected-test condition.
  S2's line holds both (L36).
- L18 says `setup-text` names "the driver fetch command, the end-to-end command, the network-off
  run, the driver cache and what the tests need in each browser, with the FDR, SRS and UXD rows that
  state them". S5's line (L39) holds each of the five, and cites UXD UX-S1, SRS FR-44 and FDR R-11,
  R-136, R-138 to R-142, R-200 and R-201. All of these exist and say what the line uses them for
  (`products/tracker18/docs/fdr.md:93-117`; `products/tracker18/docs/SRS.md:129-134`;
  `products/tracker18/docs/UXD.md:323`). L18's "the station adds and does not rewrite" matches S5's
  "the README's other parts stay as they are".
- L20 says `SE_OFFLINE` sits on `four-browser-harness` and `drivers-and-pins` names the fetch's
  checks. S2 holds "sets `SE_OFFLINE` for its own process", and S1 holds the fetch's exit, cache and
  second-run checks. Neither holds the other's.

## 6. Readings left open

1. **Whether L16 is a ruling.** It is dated and attributed to the owner ("owner's instruction,
   2026-11-17"), but it is written as a divergence line, not under a rulings heading or as a quote
   under `## Source`. Reading (a): it is a ruling, and S2 must carry it. Reading (b): it is only the
   cutter's logged departure. S2 follows both, because its line carries the instruction in full, so
   the answer changes no finding here.
2. **What "tracker17's e2e tests that apply" covers (S3, L37).** Reading (a): the four the
   parenthesis names, "first project, tasks, start command, unreadable data". S3's bar follows (a).
   Reading (b): every tracker17 end-to-end test whose feature the carried tracker serves in this
   slice. Under (b), labels and the People page are included, because the slice's behaviour bar
   delivers both ("Adding tasks with a priority, a due date, labels and an assignee from the People
   list"; "The People page shows the assignee list (UX-S8)", `products/tracker18/docs/SDD.md:748-762`),
   and `products/tracker17/tests/e2e/test_labels.py` and `test_people.py` exist. The seed's L8
   ("drives the carried tracker") supports either reading.
3. **Whether S4's request-address check is fenced out.** S4 reads "every resource a page fetched is
   at the tracker's address (SRS AC-11)" (L38). `## Out` fences "the checks on every screen in both
   themes (§ 4 TS-7)" (L50-51), and TS-7's four checks include "every resource the page fetched …
   is at the tracker's own address (AC-11)" (`products/tracker18/docs/SDD.md:527-535`). Reading (a):
   the seed owns AC-11 on the pages its own tests open, and the design seeds own it on every screen
   in both themes. S4 follows (a), and `## Source` names "AC-11 (the request-address check)" (L28-29).
   Reading (b): AC-11 is one of TS-7's checks, so it is fenced out, and S4 builds what the fence
   gives to the design seeds.
4. **Whether the parts `## Source` cites bind the bars.** Several are named by no bar:
   - The tests "SRS AC-9, AC-10 and AC-18 describe". The slice's command bar requires them
     (`products/tracker18/docs/SDD.md:771-773`), and the seed cites them at L28.
   - RT-4's "a driver missing from the cache fails the leg with the fetch command named"
     (`products/tracker18/docs/SDD.md:316-318`), and R-4's "the harness's failure message names that
     command" (`SDD.md:1287-1291`). The seed's L5-6 names R-4 "for a driver that stops matching its
     browser".
   - QC-76's layer-6 walk, which "fails when the harness module that creates drivers does not set
     `SE_OFFLINE` before its first driver" (`products/tracker18/docs/nfdr.md:330-336`). S2 says only
     "sets `SE_OFFLINE` for its own process".
   - QC-82's walk and its `pytester` test (`nfdr.md:428-433`).

   Reading (a): `## Source` is provenance, these are the delivery tier's to build against the NFDR,
   and the bars need not name them. The route follows (a). Reading (b): the seed cut these parts as
   its own, so a station closed without them closes on less than was cut. Under (b), each would be
   a "Not carried" finding.

## What this review could not read

- What L18 says the change `2026-11-18_write-setup-instructions` "handed on with no owner", and
  "Its old line". Checking either means reading that unit's record and the route's earlier text,
  which explain how the route was cut, and a blind read does not open those. L18 was checked only
  against S5's line as it stands.
- Whether the four browsers are installed on the owner's Mac today, and whether
  `safaridriver --enable` has been run. Neither is a file. Both bear on whether S1's and S2's
  commands can exit 0 on the day they are checked (`products/tracker18/docs/SDD.md:1301-1303`, R-6).
