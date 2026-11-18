# Tech Lead instruction — write-setup-instructions: tracker18's written setup instructions, proved by a fresh-clone test

**Category:** feature
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, its concern files and `testing_python.md` routed from it; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened; no JavaScript file is in this change's blast radius
**Product root:** `products/tracker18` — every path below is relative to it, unless it starts with `products/`, which is relative to the top of the change worktree.
**Scope:** The README gets its nine setup parts in UXD UX-S1's order, `test_start.py` makes its address test section-aware and gains README-structure checks, and a new `test_fresh_clone.py` types the README's fresh-copy commands in a fresh clone and passes only when the tracker answers at its address. No part of the tracker changes.

---

## Project layout

```
products/tracker18/
  README.md                                  ← modified (the frame; text from change_text.md)
  tests/
    integration/
      test_start.py                          ← modified
      test_fresh_clone.py                    ← new
```

`domain/`, `application/`, `persistence/`, `web/`, `main.py` and `errors.py` are untouched. No directory or `__init__.py` is created.

No new logic enters a part: the change adds README text and test code, and neither has an owner in `docs/SDD.md` § 3's parts table. The README and `tests/` belong to the root unit's frame (§ 3's units paragraph), so there is no placement to make.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split:** the design's Sub-job C bundled two responsibilities in one file — checks written as functions over plain values, and a runner that makes a clone, starts a process and stops it. Task 2 holds the checks and the cases that feed them constructed input. Task 3 holds the runner, the real test and the stand-in cases. Each is independently testable, and Task 2 never starts a process.
- **Atomic landing kept as one task:** design §3 joins A (`README.md`) and B (`test_start.py`) with an atomic-landing edge, so they are Task 1. The task still lands test-first through its own lane.
- **Behaviour added:** `test_the_section_reader_ignores_a_heading_inside_a_fence` in Task 1. Design §4 B says a `## ` line inside a fenced block is code, and the new section reader is the code that must honour it. Its sibling, `_headings`, has a case for the same rule.
- **Behaviour added:** `test_the_environment_the_commands_get_is_built_from_nothing` also pins that the scratch `bin` directory is first on `PATH` and that `PATH` names no directory other than it and the operating system's four. Design §5 lists this as E20; the extra assertion is what makes CP-52's "no other" checkable.
- **Behaviour added:** `test_the_first_line_check_refuses_a_location_outside_the_clone` in Task 2. Design §5 covers a wrong first line only through the stand-in case. Naming the check as a case of its own lets it fail for the one reason it is there for.
- **Layer and fakes written where §5 left them implied:** every row is layer 2. Task 2's cases hand in none; the address case holds a real listening socket of its own on a free loopback port; Task 3's stand-in cases use a program the case writes into its own scratch.
- **Gate commands:** the card's `Test command:` runs the suite from the worktree root. Each task's gate narrows it to the files it touches and adds the architecture tests, so a task is judged without waiting the full suite's 948 s (`change_spec.md` § Verified Claims). The closing task runs the card's command whole and the two Ruff commands CP-58 names. The card's command was run once, narrowed, to confirm it collects: 86 tests collected in `test_start.py`.
- **No packet departure:** the new code is test code, and every function takes the values it uses as parameters. Design §4's collaborator rule is not in play (Architect Review Notes, last bullet). `deferred_decisions.md` is not added to.
- **Hints:** each design §4 hint is carried as an approach. Two were cut back to the approach: C's runner steps are described by what each step guarantees, not by the call sequence.

## Corrections owed while there

- Owed outside this change's reach: `products/tracker18/docs/nfdr.md` § 9, the bullet *Layer 5 reads two things of the machine* — it names layer 5's reads as the only exceptions to `testing_doctrine.md` § *A test reads nothing of the machine it runs on*, and a layer-2 test then reads the machine's `git` and the commit the checkout is on, `/bin/sh` and the operating system's command directories, and the fixed address `127.0.0.1:8018` → § 9 should name the fresh-clone test beside layer 5, say what it reads, say that `git` and a Git repository are carried QC-47's prerequisite under which the test fails and does not skip, and say that the fixed address is checked first and the test fails rather than skips when something answers there.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript"], "invoked": null},
  "ci": {"finding": "none",
         "inventory": "git ls-files | grep -iE '(^|/)(\\.github/workflows|\\.gitlab-ci|\\.circleci|azure-pipelines|Jenkinsfile|\\.travis|bitbucket-pipelines|\\.drone|buildkite)' returned nothing (exit 1); the only tracked files under .github/ are three ISSUE_TEMPLATE forms"},
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

### Task 1: The README's setup parts and the README checks (`README.md`, `tests/integration/test_start.py`)

**Dependencies:** None

**What to build:** The README's nine setup parts in CP-32's order, written from `change_text.md`, and the changes to `test_start.py` that check them. The README and the tests land as one task because no state of one is green without the other: the base's address test refuses every web address but tracker18's, and the new structure tests read parts only the new README holds.

The README's structure, which the tests read (design §3 A):
- The title, then the opening (part 1) as text above the first level-two heading.
- Then any section CP-33 allows (*What it is made of*, *Where the documents are*), moved above the prerequisites.
- Then exactly eight level-two sections, the last eight of the README, in this order: prerequisites, fresh-copy commands, what the start prints, where the saved data is kept, `Starting the tracker again`, `Setting saved data aside`, running the test suite, running tracker17 beside it.
- Part 2 holds `3.11`, `python3 --version`, `macOS`, `Linux`, `Windows`, `git` and `uv`.
- Part 3 holds the README's only fenced block whose first line begins `git clone`. That block is exactly three lines: `git clone` of the public address written in the form `https://github.com/<owner>/<repository>` with no `.git` suffix, `cd kensaiapp-workshop/products/tracker18`, and `python3 main.py`. The address is the one `kensaiapp.md` § *What this is about* names. It is written into the README and the test files only.
- Part 4 holds exactly one fenced block: the start line with the example location `/Users/sam/copy/products/tracker18/data`, word for word as `READY_LINE` formats it at port 8018.
- Part 5 names `data/` and `products/tracker18`.
- Part 8's first fenced block is exactly `cd products/tracker18`, `uv sync --locked` and `uv run pytest tests/`.
- Part 9 has the word "optional" in its heading or first paragraph. Its first fenced block is exactly `cd products/tracker17` and `python3 main.py`, and it names `http://127.0.0.1:8017`.
- Across the README the web addresses are exactly: tracker18's, tracker17's (part 9 only), the public address (the clone line only), and any address part 8 names for installing uv (part 8 only). Port `8017` and `products/tracker17` appear in part 9 only.
- `## Starting the tracker again` and `## Setting saved data aside` stay byte for byte. The base's sentence that two parts of the setup instructions "are in this file so far" goes.

The changes to `test_start.py`: `PUBLIC_ADDRESS`, the public address as the clone line writes it, a module constant beside `OWN_ADDRESS`, and `test_the_readme_holds_only_what_exists_now` checking addresses section by section (CP-48). Every other existing test in the module stays as it is.

#### Behaviours to verify (developer adds tests to `tests/integration/test_start.py`)

- `test_the_readme_holds_only_what_exists_now` (modified) — layer 2 — fakes: none — still refuses the three not-built-yet sentences and the eight absent names, and over the whole README the address set is exactly tracker18's, tracker17's, `PUBLIC_ADDRESS` and part 8's uv address or addresses; every other `127.0.0.1` port is 8018 and every other `products/<name>` is `products/tracker18`.
- `test_the_address_check_refuses_another_port_anywhere` — layer 2 — fakes: none — a constructed README text with an extra `http://127.0.0.1:8019` anywhere gives a finding.
- `test_the_address_check_refuses_tracker17s_address_outside_part_nine` — layer 2 — fakes: none — a constructed text with port `8017` outside part 9 gives a finding.
- `test_the_address_check_refuses_a_tracker17_path_outside_part_nine` — layer 2 — fakes: none — a constructed text with `products/tracker17` outside part 9 gives a finding.
- `test_the_address_check_refuses_an_address_outside_the_set` — layer 2 — fakes: none — a constructed text with any other web address gives a finding.
- `test_the_address_check_refuses_the_public_address_outside_the_clone_line` — layer 2 — fakes: none — a constructed text holding `PUBLIC_ADDRESS` anywhere but the clone line gives a finding.
- `test_the_address_check_accepts_a_text_built_to_the_rules` — layer 2 — fakes: none — a constructed text that follows every rule gives no finding.
- `test_the_section_reader_ignores_a_heading_inside_a_fence` — layer 2 — fakes: none — a `## ` line inside a fenced block is not read as a section start.
- `test_the_readme_gives_the_setup_parts_in_order` — layer 2 — fakes: none — the last eight level-two sections are parts 2 to 9, anchored on `Starting the tracker again` (three sections before it are parts 3, 4 and 5, preceded by part 2; three after it are parts 7, 8 and 9) and on the fenced blocks above; a constructed text with a section appended after part 9 fails.
- `test_the_opening_says_tracker18_is_tracker17s_tracker` — layer 2 — fakes: none — the text above the first level-two heading names tracker17, its name built from parts.
- `test_the_prerequisites_name_what_a_reader_needs` — layer 2 — fakes: none — part 2 holds `3.11`, `python3 --version`, `macOS`, `Linux`, `Windows`, `git` and `uv`.
- `test_the_readme_asks_for_no_account_key_or_payment` — layer 2 — fakes: none — the lowercased README holds none of `sign up`, `sign-up`, `sign in`, `account`, `password`, `payment` and `api key`.
- `test_the_start_print_part_quotes_the_line_tracker18_prints` — layer 2 — fakes: none — part 4's one fenced block equals `READY_LINE` formatted with `main.ADDRESS`'s port and `EXAMPLE_LOCATION`.
- `test_the_saved_data_part_names_where_the_data_is` — layer 2 — fakes: none — part 5 names `data/` and `products/tracker18`.
- `test_the_suite_part_gives_the_three_suite_commands` — layer 2 — fakes: none — part 8's first fenced block is exactly the three commands, and part 8 names `git`.
- `test_the_last_part_runs_tracker17_beside_tracker18` — layer 2 — fakes: none — part 9's heading or first paragraph holds "optional", its first fenced block is exactly `cd products/tracker17` and `python3 main.py`, and it names `http://127.0.0.1:8017`.

Unchanged and covering: the five CP-44 tests (`test_the_readme_has_both_fixed_headings`, `test_every_line_the_start_section_quotes_is_a_line_tracker18_prints`, `test_the_start_section_opens_with_the_two_start_commands`, `test_set_aside_then_restart_preserves_the_earlier_work`, `test_the_announcement_quotes_a_heading_the_readme_has`), `test_the_readme_says_nothing_of_drivers_end_to_end_tests_themes_or_the_pause`, and `tests/architecture/test_trace.py` and `test_copy_stands_alone.py` over this module.

#### Held by review

- The two kept sections' text is word for word the base's (CP-44) — no test compares bytes. The diff shows none of their lines changed.
- That the opening says why tracker18 exists, as PRD § Purpose gives it, and that no sentence says the new look exists (CP-34) — held by reading the diff against `change_text.md`.
- What to do when the installed Python is lower than 3.11, the "checked on macOS only" sentence, and the network sentences in part 2 (CP-35 to CP-38) — held by reading the diff.
- The sentences in parts 4 and 5 about the reader's own location, Ctrl-C, and that version control ignores `data/` so a clean deletes it (CP-42, CP-43) — held by reading the diff. `test_data_is_ignored_by_version_control` already proves the fact behind the warning.
- The uv install and Git-repository sentences in part 8, and that part 9 says the two trackers run at once and keep their own data (CP-45, CP-46) — held by reading the diff.
- Every sentence in the README is `change_text.md`'s, verbatim; the developer writes none (CP-34 to CP-47).

#### Implement

Infer from failing tests.

# Hint: Read the README into its level-two sections fence-aware, the way `_headings` reads headings, because a `## ` line inside a fenced block is code. Part 9 is the last level-two section and part 8 is the third from last. Part 2 is the section just before part 3. Anchor the order on the fixed headings and the fenced blocks named above, never on per-change heading words, which no test may read. The clone line is the first line of the one fenced block that begins `git clone`. Write each README check as a function over the README's text that returns its findings, and have the real test assert that the real README gives none, so the constructed texts exercise the same function. Build tracker17's name from parts (`"tracker" + "17"`), because the layer-6 walk in `test_copy_stands_alone.py` fails on a string literal one of whose slash-separated parts is that name. No docstring or comment names a path inside tracker17's copy (`test_trace.py`). Place `change_text.md`'s words as they stand around the facts above; move *What it is made of* and *Where the documents are* above the prerequisites without rewording them, unless `change_text.md` says otherwise.

#### Verification gate

From the worktree root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_start.py products/tracker18/tests/architecture/`

Pass criteria: every test above passes, the five CP-44 tests still pass, and the architecture tests pass. No new failures elsewhere in these two paths.

### Task 2: The fresh-clone test's checks (`tests/integration/test_fresh_clone.py`)

**Dependencies:** Task 1 (this task imports `PUBLIC_ADDRESS` from `test_start.py` and reads the part-3 block the README now holds)

**What to build:** A new test module, `test_fresh_clone.py`, holding the checks the fresh-clone test applies, each written as a function over plain values (text, a version tuple, a path, a status and a body) so a case can feed it constructed input. The module's docstring names the SRS requirements the test checks (QC-11) — C-7 and FR-4, both carried, are candidates — in words `tests/architecture/test_trace.py` accepts. The module imports nothing from tracker17's copy and adds no path to it (QC-72), and no class in it defines a method named like a contract's, such as `save` or `now` (`test_contract_fakes.py`). Its docstrings and comments name no change-spec rule number and no token shaped like an identifier the records do not state.

The checks:
- the part-3 check, over the README's text: the block is exactly three commands, the first is `git clone` of `PUBLIC_ADDRESS`, the last is `python3 main.py`, none is joined to another with `&&` or `;`, none names `uv`, and only one block begins `git clone`;
- the address check, over a port: something already answers there → a finding with the message CP-50 gives;
- the interpreter check, over a version tuple: older than 3.11 → a failure saying no Python 3.11 or later was found;
- the environment builder, over a scratch path and an interpreter path: it returns the mapping the commands run under;
- the first-line check, over the line and the clone's path;
- the page check, over a status and a body.

#### Behaviours to verify (developer adds tests to `tests/integration/test_fresh_clone.py`)

- `test_the_part_three_check_gives_no_finding_on_the_real_readme` — layer 2 — fakes: none — the real README's block passes every check above.
- `test_the_part_three_check_refuses_a_fourth_command` — layer 2 — fakes: none — a constructed text with four commands gives a finding.
- `test_the_part_three_check_refuses_a_first_command_that_is_not_the_public_clone` — layer 2 — fakes: none — a first command other than `git clone PUBLIC_ADDRESS` gives a finding.
- `test_the_part_three_check_refuses_a_last_command_that_is_not_the_start` — layer 2 — fakes: none — a last command other than `python3 main.py` gives a finding.
- `test_the_part_three_check_refuses_commands_joined_on_one_line` — layer 2 — fakes: none — `&&` and `;` each give a finding.
- `test_the_part_three_check_refuses_a_command_that_names_uv` — layer 2 — fakes: none — a command naming `uv` gives a finding.
- `test_the_part_three_check_refuses_two_blocks_that_begin_with_a_clone` — layer 2 — fakes: none — two blocks beginning `git clone` give a finding.
- `test_the_address_check_reports_an_address_something_already_answers` — layer 2 — fakes: none, a socket the case holds listening on a free loopback port of its own — the check reports that something already answers there, with the CP-50 message.
- `test_the_address_check_reports_nothing_on_a_free_port` — layer 2 — fakes: none — on a port nothing holds, the check reports nothing.
- `test_the_interpreter_check_refuses_python_3_9` — layer 2 — fakes: none — given `(3, 9)` it fails, saying no Python 3.11 or later was found; given `(3, 11)` it passes.
- `test_the_environment_the_commands_get_is_built_from_nothing` — layer 2 — fakes: none — its keys are exactly `HOME` and `PATH`; `HOME` is an empty directory; `PATH`'s first directory holds `python3` and nothing else, so no `uv`; every later directory is one of `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`; no `VIRTUAL_ENV` or `PYTHONPATH` is present.
- `test_the_first_line_check_refuses_a_location_outside_the_clone` — layer 2 — fakes: none — the start line with a location outside the given clone path, or one that does not end in `products/tracker18/data`, fails; the start line with a location inside the clone passes. The comparison is of resolved paths, because macOS prints the resolved form of a scratch directory.
- `test_the_page_check_refuses_a_page_that_is_not_the_first_run_page` — layer 2 — fakes: none — a constructed 200 body that lists a project, or lacks the sentence beginning `There are no projects yet.` or the form that creates a project, fails and names which; a non-200 status fails; a body with none of these gaps passes.

#### Implement

Infer from failing tests.

# Hint: Realize the interpreter check as a pure comparison of a version tuple, so the case needs no old interpreter on the machine. Build the environment from nothing, never by filtering the suite's environment, so a deny-list can never miss a variable: `HOME` and `PATH` and no other key. Make the `python3` the commands get as a symlink, in a `bin` directory the test makes in its scratch, to the interpreter the suite itself runs on (`sys._base_executable`, resolved) — a directory the test makes holds no `uv` by construction — and list after it only those of the four system directories that exist as directories. Detect "something answers" by connecting a socket to the address: a refused connection means nothing answers, and anything else is a finding.

#### Verification gate

From the worktree root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_fresh_clone.py products/tracker18/tests/architecture/`

Pass criteria: every test above passes and the architecture tests pass, including `test_trace.py` over the new module's docstring.

### Task 3: The fresh-clone runner and the test (`tests/integration/test_fresh_clone.py`)

**Dependencies:** Task 2 (the runner applies Task 2's checks); Task 1 (the README it types)

**What to build:** The runner that makes a clone, types the README's remaining commands under Task 2's environment, awaits the tracker's first line and its first-run page within a deadline, and stops what it started — and the real test that calls it with a deadline of 600 seconds.

The runner, as what each step guarantees:
- The address check runs first, and a finding fails the test before any clone is made.
- One deadline, read from a monotonic clock, starts as the clone starts, which is the start of the first command.
- The scratch directory is made by `tempfile.mkdtemp()` and resolved, never by `tmp_path`, because pytest keeps its last runs' `tmp_path` directories and a clone there would outlive the test.
- The clone is made from the checkout's own Git repository at the commit the checkout is on, both read at run time, so a commit no branch holds is still there. It lands at the place the README's clone command would put it: its directory is the last path segment of the README's address, less any `.git` suffix. No commit hash is written into the test.
- The README's remaining lines run word for word, in order, as one `/bin/sh` script, with the scratch root as the working directory, standard input closed to end-of-file at once, and in a session of their own.
- The first line of standard output is awaited without blocking the deadline; the page is requested again and again until it answers 200 or the deadline passes.
- A `finally` stops the tracker's process group — a polite stop first, then a forced one after a bounded wait — checks that nothing answers at `127.0.0.1:8018`, and removes the scratch directory from outside. The test never changes its own working directory, so that directory is never inside what it removes.

#### Behaviours to verify (developer adds tests to `tests/integration/test_fresh_clone.py`)

- `test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone` — layer 2 — fakes: none, the real `git`, the suite's own interpreter, a real clone and the clone's real tracker — after the address check, the clone and the remaining commands under Task 2's environment: the first line equals the start line with a location inside the clone ending in `products/tracker18/data`, the tracker is still running, and `GET /` answers 200 with `There are no projects yet.`, the `action="/projects"` create form and no `href="/projects/<n>"` link, all inside the deadline. Then nothing answers at 8018, the scratch is gone, and the checkout's `data/` — absent, or its bytes — is as it was before. It fetches nothing over the network.
- `test_a_tracker_that_ends_after_its_line_fails_the_run` — layer 2 — fakes: none, a stand-in program the case writes into its own scratch that prints the start line and exits — the run fails, naming that the tracker is not still running, and leaves nothing running and no scratch behind.
- `test_a_run_that_prints_nothing_fails_at_its_deadline` — layer 2 — fakes: none, a stand-in that prints nothing and sleeps, a deadline of a few seconds — the run fails at its deadline, naming the condition that did not hold, stops the stand-in's process group, and removes its scratch within the deadline plus the stop's bound.
- `test_a_run_that_answers_with_a_wrong_first_line_fails_the_run` — layer 2 — fakes: none, a stand-in that prints a start line whose location lies outside any clone — the run fails naming the first line, and cleans up.
- `test_a_tracker_that_is_still_running_when_the_run_fails_is_stopped` — layer 2 — fakes: none, a stand-in that prints the start line and keeps running but never serves a page — the run fails at its deadline naming the page, and nothing it started is still running.

The test passes with the machine's network turned off, because the clone's source is a path on disk and the tracker answers on loopback only.

#### Held by review

- The 600-second deadline is the real test's own value and a case with a deadline of a few seconds stands in for it; no test waits ten minutes. Held by reading the diff that the real test passes 600.
- The check that `HOME` is empty and `PATH` holds only two kinds of directory is Task 2's test over the builder; that the runner passes that same mapping to the commands is held by reading the diff.

#### Implement

Infer from failing tests.

# Hint: Read the clone's source and commit from the checkout itself at run time, and clone without checking out, then check out the commit, so a commit under test that no branch holds is still reached; a local clone copies the object store. Await the tracker's first line on a reader thread that puts standard output's lines on a queue, so the wait is bounded by the deadline rather than blocking. Start the commands in their own session so one signal stops the shell, the tracker and anything they started. After the stop, confirm by connecting that nothing answers at the address before the scratch is removed. The runner takes its deadline as a parameter, 600 seconds in the real test and a few seconds in the stand-in cases.

#### Verification gate

From the worktree root, with nothing answering at `127.0.0.1:8018`: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_fresh_clone.py products/tracker18/tests/architecture/`, then the card's full command, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`, then from `products/tracker18`: `uv run --locked ruff format --check .` and `uv run --locked ruff check .`.

Pass criteria: every test above passes; the full suite exits 0 with the fresh-clone test listed among the passes and every test that passed at the base still passing; both Ruff commands exit 0; the checkout's `data/` is as it was before.
