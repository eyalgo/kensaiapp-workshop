# Change Spec — tracker18's written setup instructions, proved by a fresh-clone test

**Date:** 2026-11-18
**Category:** feature
**Behaviour:** changing
**Request:** "Finish tracker18's written setup instructions in `products/tracker18/README.md` and prove, with a test, that a stranger can follow them from a fresh clone. The README gets the setup parts in UXD UX-S1's order: what tracker18 is; the prerequisites (Python 3.11 or later on macOS or Linux, checked on macOS only, Windows not supported; for the suite only, uv and a network connection once); the commands from a fresh copy to the tracker, no more than three, the last `python3 main.py`; what the start prints, with `http://127.0.0.1:8018`, and that the reader opens that address in a browser; where the saved data is kept; starting again; setting the data aside; running the suite with `uv sync --locked` and `uv run pytest tests/`; and last, marked optional, running tracker17 beside it at `http://127.0.0.1:8017`. The existing `Starting the tracker again` and `Setting saved data aside` sections stay, because `test_start.py` reads them." Its four "What must be true when it lands" items, its "What must not be weakened" and its "Not in this change" lines are in `change_request.md` beside this file. Each lands in a rule or an Out of Scope line below, and the rule says which.
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## Change Summary

tracker18's README gets its full setup instructions, in the order UXD UX-S1 gives, and states only what tracker18 has today. A new integration test makes a fresh clone of the repository, runs the README's fresh-copy commands in it the way a stranger would, and passes only when the tracker is running and its first-run Projects page answers at `http://127.0.0.1:8018` within ten minutes.

Paths below are relative to the product's directory, which `project.md` `Product path:` names, unless they start with `products/`, in which case they are relative to the top of a copy of the repository.

---

## Rules

### The README's parts and their order (request item 1)

- **CP-32:** The README holds the setup parts in this order, and a reader can follow it from top to bottom without skipping a part, except the last, which is optional (UXD UX-S1; SDD § 6 S-1 *Artifact*):
  1. what tracker18 is and why it exists — the opening, under the title;
  2. the prerequisites;
  3. the commands that take a fresh copy to the tracker in the browser;
  4. what the start prints, and the address to open;
  5. where the saved data is kept;
  6. `Starting the tracker again`;
  7. `Setting saved data aside`;
  8. running the test suite;
  9. running tracker17 beside it, marked optional.

  Parts 2 to 9 are each a section under a level-two (`## `) heading. Part 9 is the last section of the README. The heading words of parts 2 to 5, 8 and 9 are per-change copy (CONTENT § UX-S1). The words of parts 6 and 7 are fixed by CP-44.
- **CP-33:** A section that is not one of the nine parts stays only where every sentence in it describes what tracker18 has today, and it sits after the opening and before the prerequisites. The base README's sentence saying that two parts of the setup instructions "are in this file so far" is removed, because the change makes it false. The sentence naming the design system's tokens, stylesheet, script and type families under `web/surface/`, and the sentence naming Selenium and the browsers it drives, are absent at the base and stay absent (request item 1).
- **CP-34:** The opening says what tracker18 is today. It is tracker17's task tracker, copied into its own directory, with the same features, the same rules and, for now, the same look. It has its own address and its own saved data, and it imports nothing from tracker17. The opening also says why tracker18 exists, as PRD § Purpose gives it, "built to show what Claude design can do" (CONTENT RN-10). It says this as the purpose and never as something the tracker already shows: no sentence says the new look exists (request, "The README names only what exists now").

### The prerequisites

- **CP-35:** The prerequisites name Python 3.11 or later and the command that shows the installed Python version. They also say what to do when the installed version is lower (FDR R-9, carried).
- **CP-36:** The prerequisites name macOS and Linux as supported. They say the tracker has been checked on macOS only, and that Windows is not supported (FDR R-10, carried; SDD § 4 RT-3).
- **CP-37:** The prerequisites name `git` as what makes the copy, and say that making the copy needs a network connection. They say that, once the copy is made, the tracker needs nothing else: no network connection, no `git` and no uv (FDR R-13, R-126; carried R-7).
- **CP-38:** The prerequisites name, for the test suite only, uv, and say that only the test suite needs it (FDR R-124, carried). They also say that setting up the test suite needs a network connection once, to fetch the test dependencies (FDR R-11, its test-dependency half; tracker17's SRS FR-4, carried).
- **CP-39:** No step the README gives asks for an account, a key, a sign-up or a payment: not the clone, not installing uv, and not setting up or running the suite (FDR R-14; SRS C-2, carried).

### From a fresh copy to the tracker in the browser

- **CP-40:** Part 3 holds one fenced command block. It holds exactly three commands, one to a line, and none of them is joined to another with `&&` or `;` (FDR R-13, carried; SRS C-7, carried). The commands are, in this order:
  1. `git clone` of the repository's public address, the address `kensaiapp.md` § *What this is about* names, written in the form `https://github.com/<owner>/<repository>`;
  2. `cd kensaiapp-workshop/products/tracker18`, which moves into tracker18's directory inside the clone `git` has just made;
  3. `python3 main.py`.

  None of the three uses uv (FDR R-126, carried). The part says which directory the reader types the first command in: the directory where they want the copy made.
- **CP-41:** Part 3 or part 4 says that the last command starts the tracker. It says that once the start line shows, the reader opens `http://127.0.0.1:8018` in a browser and sees the Projects page (UXD UX-F1).

### What the start prints

- **CP-42:** Part 4 says that the start prints one line that names the address to open and where the saved data is kept. It quotes that line, word for word, as tracker18 prints it, with the example location `/Users/sam/copy/products/tracker18/data`. It says the reader's own location appears in place of the example. It says the tracker runs until it is stopped, and that Ctrl-C in its terminal stops it. Every line any part of the README quotes as something tracker18 prints is, word for word, a line tracker18 prints (FDR R-2, carried).

### Where the saved data is kept

- **CP-43:** Part 5 says that the saved data is kept in `data/`, inside `products/tracker18`, in the reader's copy, whatever directory the tracker was started from (FDR R-16, carried). It says that version control ignores the saved data, so a clean of the copy that removes ignored files deletes it (FDR R-12, carried). It does not say that the saved data keeps a theme or a pause setting (Out of Scope).

### The two sections other text points to

- **CP-44:** `## Starting the tracker again` and `## Setting saved data aside` stay level-two headings, worded exactly so. Their text stays as it is at the base, word for word (request, "The existing … sections stay"; CONTENT § UX-S1, "carried from tracker17").

### Running the test suite

- **CP-45:** Part 8 says how to install uv (FDR R-125, carried). It then gives, in one fenced block, the commands typed from the top of the copy: `cd products/tracker18`, then `uv sync --locked`, then `uv run pytest tests/`. It says that `uv sync --locked` is the step that needs the network connection, once. It says that every test passes only in a copy that is a Git repository, with `git` on the path, and that the tracker itself needs neither (NFDR, tracker17's QC-47, carried, whose *verified by* calls a missing Git repository the suite's missing prerequisite).

### Running tracker17 beside it

- **CP-46:** Part 9 says, in its heading or its first sentence, that it is optional, and that the main path does not depend on it. It says how to start tracker17 in a second terminal, from the top of the copy: `cd products/tracker17`, then `python3 main.py`. It says tracker17 opens at `http://127.0.0.1:8017`. It says that the two trackers run at once, whichever starts first, and that each keeps its own saved data, which the other never reads or changes (FDR R-132 to R-135; UXD UX-F1).

### What the README never says (request item 2)

- **CP-47:** The README holds no text about the browsers the tests drive, their drivers, the end-to-end tests, the themes or the pause. It never names `web/surface/`, Selenium, Playwright, Chromium, Chrome, Edge, Firefox or Safari. The word "browser" stays, for the browser the reader opens the address in.
- **CP-48:** The existing test `tests/integration/test_start.py::test_the_readme_holds_only_what_exists_now` changes, because CP-40 and CP-46 put two addresses in the README that the test refuses today. After the change it still asserts all of these:
  - none of its three not-built-yet sentences is in the README;
  - none of the eight names it lists is in the README;
  - every `127.0.0.1` port the README names is `8018`, except inside part 9, where `8017` may appear as well;
  - every `products/<name>` path the README names is `products/tracker18`, except inside part 9, where `products/tracker17` may appear as well.

  The exact set of web addresses it asserts grows from tracker18's address alone to these four: tracker18's address; tracker17's address, inside part 9 only; the repository's public address, in the clone command only; and any address part 8 names for installing uv. The test lists the set exactly, so an address outside it fails.

### The fresh-clone test (request item 3)

- **CP-49:** A new integration test reads the README's part-3 command block. It fails when the block is not exactly three commands, when the first is not `git clone` of the repository's public address, or when the last is not `python3 main.py`.
- **CP-50:** Before its first command, the test checks `http://127.0.0.1:8018`. When anything answers there, the test fails with a message saying that something already answers at that address, and it runs nothing.
- **CP-51:** The test makes a fresh `git clone` of the repository that holds the checkout under test, at the commit under test. The clone goes in a new disposable directory outside that checkout, at the place the README's clone command would put it, relative to the directory the commands are typed in. This clone stands for the README's first command. The test fetches nothing over the network to make it (NFDR QC-76).
- **CP-52:** The test then runs the README's remaining commands, word for word and in order, from the directory the clone command was typed in, under these conditions:
  - standard input is closed, so no command can read input from a person;
  - `HOME` is an empty directory of the test's own;
  - `PATH` holds two kinds of directory and no other. First comes one directory that holds a `python3` that is Python 3.11 or later and holds no `uv`. After it come the operating system's own command directories. The domain of "the operating system's own" is the directories the operating system installs its commands into, never a directory under a home folder or one a package manager owns. Which directories those are on a machine is not fixed here;
  - no variable from the suite's own environment that names the checkout under test or the suite's environment reaches the commands. `VIRTUAL_ENV` and `PYTHONPATH` are two such variables.

  When the machine has no `python3` that is Python 3.11 or later, the test fails and says so. It does not skip.
- **CP-53:** The test passes only when both of these hold within ten minutes of the start of the first command:
  - the clone's `python3 main.py` has printed, as its first line, `The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at {location}.`, where `{location}` is a path inside the test's clone that ends in `products/tracker18/data`, and it is still running;
  - a request for `http://127.0.0.1:8018/` is answered with status 200 and the Projects page in its first-run state: no project is listed, the sentence beginning `There are no projects yet.` is shown, and so is the form that creates a project.

  When either has not held by the ten-minute mark, the test fails and names which one did not hold. It never waits past the ten minutes plus the time it takes to stop what it started.
- **CP-54:** Whether the test passes or fails, it then stops the tracker it started, so that nothing it started is still running or answering at `http://127.0.0.1:8018`. It removes its disposable directory from outside: the test's own working directory is never inside that directory. It writes nothing into the checkout under test, and that checkout's `data/` is as it was before the test (request, "What must not be weakened").

### What the records require of the new test

- **CP-55:** The new test module's docstring names the SRS requirements or acceptance criteria it checks. Each one is a requirement tracker18's SRS states, or one it carries in its § 3.1 table. Which ones is the test author's to decide, and C-7 and FR-4, both carried, are candidates (NFDR QC-11; `tests/architecture/test_trace.py`).
- **CP-56:** The new test imports nothing from tracker17's copy and adds no path to it (NFDR QC-72; ADR-0007).
- **CP-57:** The new test fetches nothing over the network, and it passes with the machine's network turned off (NFDR QC-76; SRS AC-2, its network-off half, for this test only).
- **CP-58:** The new test and every Python file the change edits pass `ruff format --check .` and `ruff check .`, run from the product's directory at the versions `pyproject.toml` pins. They use nothing Python 3.11 lacks (NFDR, tracker17's QC-62 and QC-60, carried).

### The suite (request item 4)

- **CP-59:** `uv run --locked pytest tests/`, typed from the product's directory, exits 0, with the new test among the passes. Every test that passes at the base still passes, the test CP-48 changes included.

---

## Examples

| Scenario | Expected behavior |
|---|---|
| A reader reads the README top to bottom (CP-32, CP-33) | They meet the opening, then any section CP-33 allows, then the prerequisites, the three commands, what the start prints, where the data is kept, `Starting the tracker again`, `Setting saved data aside` and running the suite. Running tracker17 beside it, marked optional, is last. |
| A reader reads the opening (CP-34) | It says tracker18 is tracker17's tracker in its own directory, with the same features, rules and look for now, at its own address, and why tracker18 exists. No sentence says the new look is there. |
| A reader on a Mac with Python 3.9 (CP-35, CP-36) | The prerequisites give them the command that shows the version and what to do because 3.9 is lower than 3.11. |
| A reader with no `git` (CP-37) | The prerequisites have already told them `git` makes the copy, and that making it needs a network connection. |
| A reader who never runs the tests (CP-37, CP-38, CP-40) | They never install uv. The three commands use none. |
| A reader on Windows (CP-36) | The prerequisites have told them Windows is not supported. |
| A reader follows part 3 in their projects directory (CP-40, CP-41) | `git clone …`, `cd kensaiapp-workshop/products/tracker18`, `python3 main.py`: the start line shows, and they open `http://127.0.0.1:8018` and see the Projects page. |
| The README quotes the start line (CP-42) | `The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at /Users/sam/copy/products/tracker18/data.`, with a sentence saying their own location appears in its place. |
| A reader runs `git clean -fdX` in their copy (CP-43) | Part 5 has told them that this deletes the saved data. |
| A reader signs up for nothing (CP-39) | No step in the README asks for an account, a key, a sign-up or a payment. |
| `Starting the tracker again` and `Setting saved data aside` after the change (CP-44) | Each is the same heading, with the same text, word for word, as at the base. |
| A reader sets up the tests (CP-45) | They install uv as part 8 says, then type `cd products/tracker18`, `uv sync --locked` and `uv run pytest tests/`. Part 8 says the copy must be a Git repository with `git` on the path. |
| A reader wants to compare the two (CP-46) | In a second terminal, from the top of the copy: `cd products/tracker17`, `python3 main.py`. tracker17 opens at `http://127.0.0.1:8017`, and tracker18 keeps running at `http://127.0.0.1:8018`. |
| The README is searched for "driver", "end-to-end", "theme", "pause", "Selenium", "web/surface" (CP-47) | None is found. "browser" is found. |
| The changed address test runs on the new README (CP-48) | It passes. With an extra `http://127.0.0.1:8019` anywhere, or `8017` outside part 9, or an address outside its exact set, it fails. |
| The README's part 3 gains a fourth command (CP-49) | The fresh-clone test fails. |
| The owner's own tracker18 is running at 8018 when the suite runs (CP-50) | The fresh-clone test fails, saying something already answers at that address, and runs nothing. |
| The fresh-clone test runs on a machine that is offline (CP-51, CP-57) | It clones from the repository on disk, fetches nothing, and passes. |
| The only `python3` on the machine is 3.9 (CP-52) | The fresh-clone test fails and says no Python 3.11 or later was found. |
| `uv` sits beside the chosen `python3` (CP-52) | That directory is not used for `PATH`. |
| The clone's tracker starts and the first-run page answers within seconds (CP-53) | The test passes, then stops the tracker and removes its directory (CP-54). |
| The clone's tracker exits right after printing its line (CP-53) | The test fails: the tracker is not still running. |
| Nothing has answered by the ten-minute mark (CP-53, CP-54) | The test fails, naming what did not hold, stops what it started and removes its directory. |
| After the test, the checkout's `data/` (CP-54) | It is byte for byte as it was before the test. |
| The new test module's docstring (CP-55) | It names, for example, SRS C-7 and FR-4, and `test_trace.py` passes. |
| The new test's imports (CP-56) | None reaches `products/tracker17`. The layer-6 walk of QC-72 passes. |
| `ruff format --check .` and `ruff check .` after the change (CP-58) | Both exit 0. |
| `uv run --locked pytest tests/` after the change (CP-59) | It exits 0, and the fresh-clone test is listed among the passes. |

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| CP-44: `Starting the tracker again` and `Setting saved data aside` exist as level-two headings at the base | `tests/integration/test_start.py::test_the_readme_has_both_fixed_headings`, run by itself in the product worktree | base `cb89f25`: 1 passed |
| CP-44: the lines the start-again section quotes are lines tracker18 prints | `tests/integration/test_start.py::test_every_line_the_start_section_quotes_is_a_line_tracker18_prints`, run by itself | base `cb89f25`: 1 passed |
| CP-44: the start-again section's first block is `cd products/tracker18` and `python3 main.py` | `tests/integration/test_start.py::test_the_start_section_opens_with_the_two_start_commands`, run by itself | base `cb89f25`: 1 passed |
| CP-44: the set-aside section's own commands work | `tests/integration/test_start.py::test_set_aside_then_restart_preserves_the_earlier_work`, run by itself | base `cb89f25`: 1 passed |
| CP-44: the set-aside heading is the one the unreadable-data announcement names | `tests/integration/test_start.py::test_the_announcement_quotes_a_heading_the_readme_has`, run by itself | base `cb89f25`: 1 passed |
| CP-47: the base README says nothing of drivers, end-to-end tests, themes or the pause, and it says "browser" | `tests/integration/test_start.py::test_the_readme_says_nothing_of_drivers_end_to_end_tests_themes_or_the_pause`, run by itself | base `cb89f25`: 1 passed. The test stays unchanged. |
| CP-33, CP-47: the `web/surface/` and Selenium sentences are absent at the base | `tests/integration/test_start.py::test_the_readme_holds_only_what_exists_now`, run by itself | base `cb89f25`: 1 passed |
| CP-48: that test, as it stands, refuses a README that holds tracker17's address and a clone address | A disposable clone at `cb89f25`, with a section appended to its `products/tracker18/README.md` that holds a `git clone https://example.invalid/repo.git` line and `http://127.0.0.1:8017`. The test was run there by itself, and the clone was then removed. | 1 failed, at `assert addresses == {OWN_ADDRESS}`. So the test must change. |
| CP-45: the base suite already holds a test that needs a Git repository | `tests/integration/test_start.py::test_data_is_ignored_by_version_control`, run by itself | base `cb89f25`: 1 passed |
| CP-52, CP-53: at the base, a fresh clone started under the conditions CP-52 fixes prints the ready line, keeps running and serves the first-run Projects page | A disposable directory `<scratch>` held a `git clone` of the repository, checked out at `cb89f25` as `<scratch>/kensaiapp-workshop`. From `<scratch>`, `/bin/sh -c 'cd kensaiapp-workshop/products/tracker18 && exec python3 main.py'` ran with standard input from `/dev/null`, under `env -i`, with `HOME=<scratch>/home` (empty) and `PATH=<home>/.local/share/uv/python/cpython-3.11-macos-aarch64-none/bin:/usr/bin:/bin:/usr/sbin:/sbin`. That first directory holds `python3` and no `uv`. The test then ran `curl http://127.0.0.1:8018/`. Before the start, `curl` exited 7, meaning nothing answered. Afterwards SIGINT was sent, and `<scratch>` was removed in a command of its own. | First line on standard output: `The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at /private<scratch>/kensaiapp-workshop/products/tracker18/data.` The process was still running after 3 s. The page held `There are no projects yet. Type a name for your first project and press Create.` 4 s passed from the clone to the page. After SIGINT nothing was listening on 8018, and no `python3 main.py` process was left. On macOS the location is the resolved form of `<scratch>`, which is why CP-53 says "a path inside the test's clone that ends in `products/tracker18/data`". |
| CP-53: the first-run sentence is the product's own | `web/pages.py:529` | `'<p class="empty">There are no projects yet. '` |
| CP-40, CP-46: tracker18's and tracker17's addresses | `main.py:31`; `products/tracker17/main.py:31` | `ADDRESS = ("127.0.0.1", 8018)`; `ADDRESS = ("127.0.0.1", 8017)` |
| CP-55: a test module whose docstring names no SRS requirement fails the suite | `tests/architecture/test_trace.py:339-345`, `unnamed_test_modules`; and `test_every_test_module_names_a_requirement_or_acceptance_criterion` at `:432` | The check exists and reads every test module's docstring. |
| CP-55: C-7 and FR-4 are requirements tracker18's SRS carries | `products/tracker18/docs/SRS.md` § 3.1 table | It carries FR-1 to FR-40 and C-1 to C-4 and C-6 to C-8. |
| CP-33: the README's "What it is made of" sentence on Behave scenarios describes something tracker18 has | `ls -a` of the product's directory | `.behave/` holds `features/`, `pyproject.toml`, `uv.lock` and `README.md`. |
| CP-59: the suite passes at the base | `uv run --locked pytest tests/`, typed from the product's directory in the product worktree | base `cb89f25`: 3435 passed, 2 skipped, in 948 s. The worktree was clean afterwards. |
| Out of Scope: the product has no end-to-end tests, no browser-driving dependency, and no theme or pause today | `git ls-files tests/e2e web/surface`; `pyproject.toml:15-19`; `grep -rIl -i -E "theme\|pause" domain application persistence web main.py` | Only `tests/e2e/.gitkeep` and `web/surface/.gitkeep`. The `dev` group pins `mypy`, `pytest` and `ruff`, and no `selenium`. The grep matched nothing (exit 1). |

**Language rendering:** no rule pins output that renders a language-level fact. Every output pinned here is product-chosen: the start line, the first-run sentence, the README's commands and its addresses. The README's Python version command is named, and CP-35 pins no rendering of what it prints.

---

## Out of Scope

- **The browsers, drivers and end-to-end tests in the README.** That covers FDR R-11's driver half and R-136, R-138, R-139, R-140, R-141, R-142, R-200 and R-201. It covers SRS FR-44's second and third bullets, UXD UX-S1's "what the tests need in each browser", and the lines of SDD § 6 S-1 *Artifact* that name the four browsers, `safaridriver --enable`, the Linux systems the end-to-end suite runs on, `uv run python tests/e2e/fetch_drivers.py`, `uv run pytest tests/e2e/`, the network-off run and the `~/.cache/selenium` driver cache. The request rules these out: "The README holds no text about the browsers the tests drive, their drivers, the end-to-end tests", and "Not in this change: … the four-browser suite, `tests/e2e/` and the network-off run". The product has none of them today: `tests/e2e/` holds only `.gitkeep`, and `pyproject.toml:15-19` pins no `selenium`. This is parked in `deferred_decisions.md` as a record gap.
- **The theme and the pause in the README.** That covers FDR R-137, SRS FR-44's first bullet, and the clauses of UXD UX-S1 and SDD § 6 S-1 *Artifact* saying that the saved data also keeps the theme and the pause setting, and that setting it aside resets them. The request rules these out: "The README holds no text about … the themes or the pause", and "Not in this change: … the theme and pause text". The product has neither today: no module under `domain/`, `application/`, `persistence/` or `web/`, and not `main.py`, names a theme or a pause. This is parked in `deferred_decisions.md` as a record gap.
- **Running the Behave scenarios in part 8.** SDD § 6 names the suites as `uv run pytest tests/` and `uv run pytest tests/e2e/`. The Behave run needs a browser installed that the scenarios drive, which CP-47 keeps out of the README. The close runs the scenarios itself (NFDR § 9).
- **The tracker's own behaviour.** No change to `main.py`, `domain/`, `application/`, `persistence/`, `web/` or `errors.py`. The start line, the pages and the saved data stay as they are at the base (Verified Claims, the fresh-clone run).
- **tracker17.** Its code, README, rules and look stay as they are (request, "What must not be weakened").
- **What the request lists as not in this change:** the carried code and the AC-22 check, which are closed; tokens, fonts, the stylesheet and `motion.js`; the stage and the slabs.
- **The README's wording.** The words are per-change copy (CONTENT § UX-S1, UX-F1). This spec fixes what each part says, the quoted lines and the commands, and not the sentences.
- **Where the fresh-clone test sits, and how it squares with `testing_doctrine.md` § *A test reads nothing of the machine it runs on*.** That is development-design's to settle. The request fixes the conditions the test runs under (CP-50 to CP-53), and these read the machine's `python3`, its `git` and the address `127.0.0.1:8018`.

---

## Locked Answers (the divergence record — self-review 2026-11-18)

- **Gap 1 — carried FDR setup rules the request did not list (b):** CP-35 states R-9's version command and what to do when the version is lower. CP-43 states R-12's clean warning and R-16's location. CP-39 states R-14. CP-38 states R-124. CP-45 states R-125. CP-40 states R-126. — Each is a rule of tracker18's FDR, carried from tracker17's, on the written setup instructions. The README is what this change writes, so each binds what the change adds, and leaving one out would ship instructions that break the FDR.
- **Gap 2 — `git` and a network connection to make the copy (a, b):** CP-37 has the prerequisites name `git` and a network connection for making the copy. The request's list has a network connection "for the suite only". — The request also has the README hold a clone command (item 3, "a clone command the README holds"), and a clone needs both. FDR R-13 counts the commands from "a machine with only the stated prerequisites", so the prerequisites must name what the first command needs. The request's "for the suite only" is kept where it applies: once the copy exists, the tracker needs no network connection, no `git` and no uv.
- **Gap 3 — where other sections sit (b):** CP-33 places any section outside the nine parts after the opening and before the prerequisites. — UXD UX-S1 has the optional part last. A section placed after it would no longer leave it last, and one placed inside the main path would break the reader's top-to-bottom run between the prerequisites and the start.
- **Gap 4 — the quoted example location (b):** CP-42 keeps the base README's example location, `/Users/sam/copy/products/tracker18/data`. — It is the location the start-again section already quotes, and a test pins it there (Verified Claims). One example across the README reads as one.
- **Gap 5 — the test checks the README's clone command (b):** CP-49 has the test read part 3 and fail unless it is three commands, the first a clone of the public address and the last `python3 main.py`. — The test's own clone stands for the README's first command. If the test never read that command, the README could name a wrong address or a fourth command and the test would still pass.
- **Gap 6 — which `python3`, and what else reaches the commands (b):** CP-52 has the `python3` directory hold no `uv`, keeps the suite's own variables away from the commands, and states "the operating system's own" directories as a domain, not as a list. — With no `uv` on `PATH`, a pass shows that the three commands work without uv (FDR R-126). A stranger's terminal carries no `VIRTUAL_ENV` naming the checkout. Which system directories exist differs between macOS and Linux, so the members are the design's to find.
- **Gap 7 — a missing Python 3.11 fails, not skips (b):** CP-52. — Python 3.11 or later is the one stated prerequisite of the tracker. A skip would let the suite exit 0 without ever proving item 3. That matches how tracker17's QC-47, carried, treats a missing Git repository: as a failure that names the missing prerequisite.
- **Gap 8 — what "first-run state" is observably (b):** CP-53 pins status 200, no project listed, the sentence beginning `There are no projects yet.` and the create form. — These are what the Projects page shows today with no saved data (`web/pages.py:529`; Verified Claims), so the page is identified from its output alone.
- **Gap 9 — the test cleans up whether it passes or fails (b):** CP-54. — The request has the clone made in a disposable directory and removed from outside. A failed run that left a tracker on 8018 would make the next run fail at CP-50 for a reason the change did not cause.
- **Gap 10 — checks the records require of the new test (e):** CP-55 comes from NFDR QC-11, CP-57 from QC-76 and SRS AC-2, CP-58 from tracker17's QC-62 and QC-60, carried, and CP-45's Git-repository sentence from tracker17's QC-47, carried. CP-56 from QC-72 is in the request already ("nothing is imported from tracker17 (ADR-0007)"). — Each check binds every test module, or every Python file a change edits, and the new test is one. The request lists "the network-off run" as not in this change. That line is read as the network-off run of the whole four-browser suite. CP-57 binds only the new test: it must fetch nothing, which QC-76 requires of every test whatever the request says.
- **Gap 11 — an existing test changes (f):** `tests/integration/test_start.py::test_the_readme_holds_only_what_exists_now` changes, as CP-48 says, and keeps asserting what CP-48 lists. — The request asks for tracker17's address in part 9 and a clone command in part 3. At the base the test refuses any web address but tracker18's (Verified Claims, 1 failed on a constructed README), so the request cannot be met with the test unchanged. Every other README test stays as it is.
