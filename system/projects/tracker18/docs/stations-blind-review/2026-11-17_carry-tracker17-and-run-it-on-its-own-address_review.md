# Blind review: the route of 2026-11-17_carry-tracker17-and-run-it-on-its-own-address

Read at `3ccd947dd118d5efcc892683de5b9f6911439df6`, by a fresh run that did not cut the route. Line
numbers (L…) refer to the seed unless another file is named. Product paths are relative to
`products/`. S1 = `carry-the-code` (L36), S2 = `own-state-and-address` (L37), S3 =
`setup-instructions` (L38).

**Rulings.** The seed records none. No call in it is attributed to the owner with a date. `## Source`
(L26-32) names documents only, which is provenance. The two divergence lines (L18-20, L22) are the
PM's, and they are checked in § 5. So the map below covers each sentence of `## What it is` that
says what the work does, and the parts of the finish-line bar that L15 says the seed moves "in full".

## 0. Coverage map

| # | Item (seed or finish line) | Station | The bar's words |
|---|---|---|---|
| W1 | L5-7: the frame is empty, "`domain/`, `application/`, `persistence/` and `web/` do not exist" | — | A statement of the starting state, not a decision. At this commit it is not quite true: `tracker18/web/surface/.gitkeep`, `tracker18/errors.py` and `tracker18/tests/conftest.py` exist. No bar depends on it. |
| W2 | L7-9: "a reader follows the written setup instructions from a fresh copy and has the carried tracker open in the browser at `http://127.0.0.1:8018`" | S3 | "following it from a fresh clone reaches the Projects page at `http://127.0.0.1:8018`" |
| W3 | L9: "beside tracker17 on 8017" | S2, in part | "a test starts tracker17 and tracker18 in either order and finds each saved file byte-identical after the other's run (SRS AC-22)". Whether this proves "beside" is § 6, item 3. |
| W4 | L9: "with its own saved data" | S2 | "tracker18's own saved-data location (UX-S2)"; "each saved file byte-identical after the other's run" |
| W5 | L9-10: "Looks are tracker17's" | unmapped | S1 lists "`web/`" among the things "copied in", and no bar says what a page looks like. § 1, item 5. |
| W6 | L10: "the new surface is later seeds" | — | A fence. No bar builds any of the surface, so the route keeps to it. |
| W7 | L10-11: "copying tracker17's code, its rules and the tests that go with it" | S1 | "tracker17's `domain/`, `application/`, `persistence/`, `web/`, `errors.py`, `main.py`, its unit, integration and architecture tests, `tests/fakes.py` and `tests/timed_run.py` copied in" |
| W8 | L11: "and nothing imported from it (ADR-0007)" | S1 | "nothing imported from tracker17"; "the import test [is] among those passing". § 3, item 4. |
| W9 | L11-12: "then the start, the address, the lock file and the README" | S1, S2, S3 | start: S2 "start prints `http://127.0.0.1:8018` and tracker18's own saved-data location"; address: S1 "`ADDRESS = ("127.0.0.1", 8018)`"; lock file: S1 "`uv.lock` made; `uv lock --check` … exit 0"; README: S3 "`products/tracker18/README.md` holds every UXD UX-S1 section" |
| W10 | L14-15: serves `show-it-real`, "a stranger clones the public instance and runs a working product from written instructions alone" | S3 | "following it from a fresh clone reaches the Projects page" |
| W11a | L15 → `finish_line.md` L27: "starts from a fresh copy" | S3 | "from a fresh clone" |
| W11b | `finish_line.md` L27-28: "on a machine with only the stated prerequisites" | unmapped | § 1, item 3. |
| W11c | `finish_line.md` L28: "follows only the written setup instructions" | S3 | "following it" |
| W11d | `finish_line.md` L28: "reach the tracker open in the browser" | S3 | "reaches the Projects page at `http://127.0.0.1:8018`" |
| W11e | `finish_line.md` L28-29: "in no more than three commands" | S3, as changed | "with the three-command path". § 2, item 1. |
| W11f | `finish_line.md` L29: "and within ten minutes" | unmapped | § 1, item 1. |
| W11g | `finish_line.md` L29-30: "Nothing along the way asks for an account, a key or a sign-up" | unmapped | § 1, item 2. |
| W12 | L16: "the first steps of Works" | S1, in part | "`uv run pytest tests/` exit 0" |
| W13 | L16: "and Simple to read" | unmapped | § 1, item 4. |

## 1. Not carried

1. **Ten minutes.** L15 says the seed "Moves the finish line's second bar, Simple to set up, in full".
   That bar includes "within ten minutes" (`system/projects/tracker18/finish_line.md` L29). No bar
   times the setup. S3 says only that following the instructions "reaches the Projects page".
2. **No account, key or sign-up.** The same bar says "Nothing along the way asks for an account, a
   key or a sign-up" (`finish_line.md` L29-30). No bar says it.
3. **Only the stated prerequisites.** The same bar says "on a machine with only the stated
   prerequisites" (`finish_line.md` L27-28). S3 checks that the README holds the sections, and that
   following it "from a fresh clone" works. It does not say on what machine. A clone made on the
   machine that built the product already has `uv`, a Python and a cache, so that run does not prove
   this part.
4. **Simple to read.** L16 claims "the first steps of … Simple to read". No bar names a reading, a
   trace or a pointer that a reader follows. The seed does not say what those first steps are.
5. **Looks are tracker17's.** L9-10, "Looks are tracker17's". The only thing that touches it is the
   word "`web/`" in S1's list of what is "copied in". No bar says what a page looks like, or that it
   still looks the same after the copy.

## 2. Contradicted or added

1. **"the three-command path" drops "no more than".** S3 says "with the three-command path". The bar
   the seed moves says "in no more than three commands" (`finish_line.md` L28-29), and UXD UX-F1
   says "runs the stated commands, no more than three" (`tracker18/docs/UXD.md` L173). The SDD slice
   the seed was cut from says "the two commands that start the tracker"
   (`tracker18/docs/SDD.md` L790-791). The bar turns a limit into a count of exactly three, and it
   never says which three commands it means.

## 3. Not checkable

1. **S2's address and location clause is already met by S1.** S2: "start prints
   `http://127.0.0.1:8018` and tracker18's own saved-data location (UX-S2)". S1 already requires
   "`ADDRESS = ("127.0.0.1", 8018)`" and the copied `main.py`. That file prints the announcement from
   the address and the location (`tracker17/main.py` L106 `def start(address: tuple[str, int],
   location: Path)`, L142 `print(announcement(host, port, shown_location), flush=True)`, L199
   `return start(ADDRESS, DEFAULT_LOCATION)`). The location is worked out from the copy's own folder
   (`tracker17/persistence/saved_data.py` L25 `DEFAULT_LOCATION = Path(__file__).resolve().parent.parent / "data"`),
   so in tracker18 it is already tracker18's own. Once S1 is reached, this clause passes before S2's
   work starts. It is a guard.
2. **S2's second-start clause is already met by S1.** S2: "a second start on the same data refused
   with one message". The copied `main.py` already does this (`tracker17/main.py` L32-35
   `ANOTHER_TRACKER_LINE = ("The tracker didn't start, because another tracker is already running on
   the same saved data. …")`, L120 `print(ANOTHER_TRACKER_LINE, file=sys.stderr)`), and S1 carries
   its test (`tracker17/tests/integration/test_single_tracker.py`). This is a guard too. Only one
   clause in S2 fails before its work: the test that runs both trackers.
3. **S3's walk-through leaves no record.** S3: "following it from a fresh clone reaches the Projects
   page". That is something somebody does. The bar does not say where the result is kept, which
   commit is cloned, or on what machine, so a later session can check it only by doing the whole
   walk-through again.
4. **"the import test" names no file.** S1: "the carried `test_pins.py` and the import test are among
   those passing". tracker17 has one import test, `tracker17/tests/architecture/test_imports.py`. It
   walks "every module outside tests/" (L4-5) and checks which part imports which. It never checks
   the tests, and never checks the import path. The rule the seed points at says "No module of
   tracker18, its tests included, imports from tracker17's copy, and none adds a path in tracker17's
   copy to Python's import path" (`tracker18/docs/nfdr.md` L200-202; ADR-0007 L15-17). If the bar
   means the carried file, a pass does not prove "nothing imported from tracker17". If it means a new
   test, the bar does not ask for one. A fresh session cannot tell which is meant.

## 4. Cannot be met where it stands

1. **S1's suite needs a README heading that S3 writes.** S1 says "`uv run pytest tests/` exit[s] 0"
   with the integration tests copied in. One of them reads the product's own README:
   `tracker17/tests/integration/test_start.py` L51 `SET_ASIDE_SECTION = "Setting saved data aside"`,
   L331-336 `assert SET_ASIDE_SECTION in _readme_headings()`, and L363-365, which reads
   `PRODUCT_ROOT / "README.md"`. tracker18's README has no such heading (`tracker18/README.md`
   L1-27; L7 "The setup instructions are not here yet"). The README is S3's work, so S1's bar needs
   something that a later station delivers.
2. **The tests, as copied, check tracker17's address and name.** S1 requires the copied tests to pass
   and `ADDRESS = ("127.0.0.1", 8018)`. The copied tests say otherwise:
   - `tracker17/tests/unit/test_address.py` L22 `port == 8017` and L49 `MAIN_SOURCE.count("8017") == 1`;
   - `tracker17/tests/unit/test_start_message.py` L21-22 `PORT = 8017`,
     `ADDRESS = "http://127.0.0.1:8017"`;
   - `tracker17/tests/unit/test_unreadable_message.py` L24-28;
   - the page tests check titles that end " - tracker17", for example
     `tracker17/tests/integration/test_pages.py` L465 `assert title.endswith(" - tracker17")`.

   Copied unchanged, the suite cannot pass at 8018. The bar does not say the tests are changed to
   match (§ 6, item 1).
3. **The trace test reads tracker18's own documents, and they do not hold what it looks for.** S1
   carries `tracker17/tests/architecture/test_trace.py`. It reads `docs/SRS.md` and `docs/SDD.md`
   under the product's own folder (L20-21). It counts a requirement as defined only where a line
   reads `- **<ID>:**` (L65-68). It asserts that every ID the code and tests name is defined (L121-126),
   that `FR-10` is defined (L205-209), and that the SDD has a table headed "Feature word" with the
   tracker's words in it (L262-264, L286-289).

   tracker18's SRS does not write out FR-1 to FR-40, DR-1 to DR-6 or most of the NFRs. It carries
   them as a table that points back to tracker17's SRS (`tracker18/docs/SRS.md` L103-108). Its own
   `- **<ID>:**` lines start at FR-42. Counted in this run: tracker17's `main.py` and its unit,
   integration and architecture tests name 66 IDs, and 61 of them have no `- **<ID>:**` line in
   tracker18's SRS. tracker18's SDD has no "Feature word" heading anywhere (0 matches). No station on
   the route changes this test or those documents, so S1 cannot pass as worded.
4. **Two architecture tests need a `.behave/` folder that nothing on the route brings in.**
   - `tracker17/tests/architecture/test_behave_imports.py` L291-295 asserts the product's own
     `.behave/` holds modules. With no folder, the walk returns nothing
     (`tracker17/tests/conftest.py` L183-190), so the assertion fails.
   - The `product_copy` cases in `tracker17/tests/architecture/test_pins.py` write into
     `.behave/pyproject.toml` (L149-157), delete `.behave` (L237-239), and edit
     `playwright==1.65.1` and `httpx==0.28.1` in that file (L273, L285). Those are the exact pins in
     tracker17's `.behave/pyproject.toml` (L5-9).

   S1's list of what is copied does not include `.behave/`. The sibling suite seed fences it out:
   "Behave scenarios and `.behave/`, which the chain's QA step writes per change … not a seed"
   (`journey/nemawashi/unpicked/2026-11-17_run-the-suite-in-four-browsers-offline.md` L46-47). No
   station lands the folder. If the QA step writes one, the carried `test_pins.py` passes only when
   that folder pins `playwright==1.65.1`, and L22 says Playwright is left out.

## 5. Divergence lines

1. **L22, why lock-and-floor was merged.** L22 says the carried `test_pins.py` "asserts exact pins, a
   locked `uv.lock` and `>=3.11`". That much is true (`tracker17/tests/architecture/test_pins.py`
   L39-43, L113-124, L127-129). But the same file also asserts the pins of the `.behave/` folder
   (§ 4, item 4), and S1's line does not mention that.
2. **L22, what is left out of the carry.** L22 says "Playwright, the e2e tests and the Selenium pin
   are left out of the carry". S1's line says none of this. It lists "unit, integration and
   architecture tests", which leaves out the e2e tests only by not naming them, and it says "exact
   pins" without saying which packages are pinned or left out.
3. **L18-20, the Python version.** L19 names "`requires-python = ">=3.13"` (and ruff/mypy at 3.13)".
   S1's line sets only "`requires-python = ">=3.11"`". It says nothing about ruff's `target-version`
   or mypy's `python_version` (`tracker18/pyproject.toml` L20, L26). The part about checking QC-59
   matches S1: the carried test is `test_requires_python_is_3_11` (`test_pins.py` L127-129).
4. **L22, the new S3 clause.** L22 says S3 "gains a bar that a fresh clone reaches the Projects page".
   S3 says this. No finding.

## 6. Readings left open

1. **"copied in" (S1), "copying tracker17's code … and the tests that go with it" (L10-11).**
   - Reading A: the files are copied byte for byte.
   - Reading B: the files are copied and then changed to fit tracker18: its port, its name and its
     own documents.

   S1 does not say which. Under A, its bar cannot be met (§ 4, items 2 and 3). Under B, the bar does
   not say what may change. The Out line "Any change to tracker17's rules or look" (L52-53) rules
   out neither.
2. **What name the carried pages show.**
   - Reading A: "Looks are tracker17's" (L9-10) keeps the pages saying "tracker17" in their titles
     and header, as the carried tests expect.
   - Reading B: the pages say "tracker18".

   No bar follows either reading.
3. **"beside tracker17" (L9), and SRS AC-22.**
   - Reading A: both trackers run at the same moment. AC-22 says "With tracker17 running, tracker18
     starts … With tracker18 running, tracker17 starts" (`tracker18/docs/SRS.md` L473-474).
   - Reading B: one runs after the other.

   S2's "in either order … after the other's run" reads closer to B.
4. **"the tests that go with it" (L11).**
   - Reading A: this includes tracker17's Behave scenarios in `.behave/`.
   - Reading B: it means `tests/` only.

   S1 follows B, but S1's carried architecture tests need A (§ 4, item 4).
5. **"every UXD UX-S1 section for the tracker as it stands" (S3).**
   - Reading A: the README holds only the sections and parts that describe what exists now. That
     drops the browser prerequisites and the theme and pause notes.
   - Reading B: every UX-S1 section is present, with its content limited to what exists.

   UX-S1 names "what the tests need in each browser" and "the theme and the pause setting" in its
   sections (`tracker18/docs/UXD.md` L323). The Out line, "Setup text for the browsers … added by the
   suite seed" (L52-53), supports A for the browser text and says nothing about theme or pause.

## What this review could not read

None. This run did not run the product's suite. § 4 rests on reading the files cited there.
