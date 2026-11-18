# Change Design — tracker18's written setup instructions, proved by a fresh-clone test

**Date:** 2026-11-18
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the setup instructions in tracker18's README, every part of them a reader reads: the opening, the prerequisites, the fresh-copy commands and what they do, what the start prints, where the saved data is kept, running the test suite, and running tracker17 beside it
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, and its six concern files beside it read, with `testing_python.md`; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened and its seven concern files read, and no JavaScript file is in this change's blast radius

Paths are relative to the product's directory, `products/tracker18/`, unless they start with `products/`, in which case they are relative to the top of a copy of the repository. The repository's public address is written here, as in every record, as `https://github.com/<owner>/<repository>`. The README and the test files, which are not records, carry the real address that `kensaiapp.md` § *What this is about* names.

---

## 1. Change Summary

The change touches no part of the tracker. `domain`, `application`, `persistence`, `web`, `main` and `errors` stay as they are at the base. Three files change, all of them in the product root's frame. `README.md` gets its nine setup parts in UXD UX-S1's order. Its two kept sections stay word for word, and every other section moves above the prerequisites. `tests/integration/test_start.py` changes its address test as CP-48 says, and gains the README-structure checks the spec's Examples need. The new `tests/integration/test_fresh_clone.py` clones the repository at the commit under test and types the README's fresh-copy commands in that clone, with a closed input, an empty home and a narrow `PATH`. It passes only when the clone's own tracker prints its start line, keeps running and serves the first-run Projects page at `http://127.0.0.1:8018` within ten minutes. Whatever happens, it then stops the tracker and removes its directory from outside.

---

## 2. Blast Radius

No new logic enters a part. The change adds README text and test code, and neither has an owner in `docs/SDD.md` § 3's parts table. The README and `tests/` are the root unit's frame, which § 3's units paragraph places at the product root beside `main.py`. So Step 2 has no placement to make.

| Module | Status | What changes |
|---|---|---|
| `domain/` | Unchanged | — |
| `application/` | Unchanged | — |
| `persistence/` | Unchanged | — |
| `web/` (and `web/surface/`) | Unchanged | — |
| `main.py` | Unchanged | — |
| `errors.py` | Unchanged | — |
| `README.md` (frame) | Modified | The nine setup parts in CP-32's order, as level-two sections after the opening. The sections outside the nine, *What it is made of* and *Where the documents are*, move to sit after the opening and before the prerequisites, where CP-33 allows them. The "Two parts of its setup instructions are in this file so far" sentence goes. `## Starting the tracker again` and `## Setting saved data aside` stay byte for byte. |
| `tests/integration/test_start.py` (frame) | Modified | `test_the_readme_holds_only_what_exists_now` checks addresses section by section (CP-48). New README-structure tests follow from the Examples (§ 5). A module constant holds the repository's public address. |
| `tests/integration/test_fresh_clone.py` (frame) | New | The fresh-clone test (CP-49 to CP-57), its checks written as functions over plain values, and the cases that exercise those checks on constructed inputs. |

No module of `docs/nfdr.md` § 1.2's set changes, so the transitive check of the forbidden-imports graph has nothing to follow. The two test modules import nothing from tracker17's copy and add no path to it (QC-72). `.behave/` is untouched: QA's four scenarios are this change's red and stay as committed.

---

## 3. Sub-jobs

This is one unit, the root's frame, with three seams in separate files. Each changes for its own reason, and ordering edges run between them, so the sub-jobs are cut below module granularity (Step 3, the single-module case). The edges:

- **A + B — no green point between them.** At the base, `test_the_readme_holds_only_what_exists_now` refuses every web address but tracker18's (Verified Claims: 1 failed on a constructed README). The new README holds tracker17's address and the clone address, so A without B fails B's unchanged test. B's changed tests read README parts that only A writes, so B without A fails too.
- **C after A.** C's checks read the README's part-3 block, which A writes. C is red until A lands.
- **C after B.** C imports the repository's public address from B's module, where it is defined once.

### Sub-job A — `README.md`
**Scope:** The README's text, from the Content Editor's `change_text.md`, placed around the facts below, which the spec and this design fix. Their words are not copy.
**Exposes:** The structure the tests read:
- The title, then the opening (part 1), as text above the first level-two heading.
- Then any section CP-33 allows. Then exactly eight level-two sections, the last eight of the README, in this order: prerequisites, fresh-copy commands, what the start prints, where the saved data is kept, `Starting the tracker again`, `Setting saved data aside`, running the test suite, running tracker17 beside it.
- **Part 2** holds `3.11`, the command `python3 --version`, `macOS`, `Linux`, `Windows`, `git` and `uv`.
- **Part 3** holds the README's only fenced block whose first line begins `git clone`. That block is exactly these three lines: `git clone https://github.com/<owner>/<repository>` (no `.git` suffix), `cd kensaiapp-workshop/products/tracker18` and `python3 main.py`.
- **Part 4** holds exactly one fenced block. It is the start line with the example location `/Users/sam/copy/products/tracker18/data`, word for word as `READY_LINE` in `test_start.py` formats it at port 8018.
- **Part 5** names `data/` and `products/tracker18`.
- **Part 8's** first fenced block is exactly `cd products/tracker18`, `uv sync --locked` and `uv run pytest tests/`. The part may name one address, or more, for installing uv, which `change_text.md` gives.
- **Part 9** has the word "optional" in its heading or its first paragraph. Its first fenced block is exactly `cd products/tracker17` and `python3 main.py`, and it names `http://127.0.0.1:8017`.
- **Words and addresses.** Across the README, the web addresses are exactly these: tracker18's, tracker17's (in part 9 only), the public address (in the clone line only), and part 8's uv address or addresses (in part 8 only). Port `8017` and the path `products/tracker17` appear only in part 9. The README contains none of the words the existing absence tests refuse.
**Depends on:** none. Atomic-landing edge with B.

### Sub-job B — `tests/integration/test_start.py`
**Scope:** CP-48's change to `test_the_readme_holds_only_what_exists_now`, and the README-structure tests § 5 lists. Every other test in the module stays as it is.
**Exposes:** `PUBLIC_ADDRESS`, the repository's public address as the README's clone line writes it, a module constant beside `OWN_ADDRESS`.
**Depends on:** none to write. It goes green only with A (atomic landing, above).

### Sub-job C — `tests/integration/test_fresh_clone.py`
**Scope:** The fresh-clone test and the cases that exercise its checks.
**Exposes:** nothing. No other module imports it.
**Depends on:** Sub-job B, for `PUBLIC_ADDRESS`, and Sub-job A, for the part-3 block it reads and runs.

**Build sequence:**
```
Start: Sub-job B (its tests red on the base README)
With B, landing together: Sub-job A (B goes green)
After A + B: Sub-job C (red until it runs on A's README, then green)
Atomic: A + B — no green point between them: B's unchanged address test refuses A's README, and B's new structure tests fail on the base README.
```

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `README.md` | Place `change_text.md`'s words as they stand, around the facts § 3 A fixes. The clone line's address is not copy. It is the public address `kensaiapp.md` § *What this is about* names, written into the README and the test files only, and never into a record (`records_name_no_machine.md`). Move *What it is made of* and *Where the documents are* above the prerequisites without rewording them, except where the Content Editor's text says otherwise. Copy the two kept sections byte for byte: the base's four README tests and QA's two kept scenarios read them. |
| B — CP-48 address test, section by section | Read the README into its level-two sections fence-aware, the way `_headings` already reads headings, because a `## ` line inside a fenced block is code. Part 9 is the last level-two section and part 8 is the third from last. The clone line is the first line of the one fenced block that begins `git clone`. Write each README check as a function over the README's text that returns its findings, and have the test assert that the real README gives none. The constructed READMEs in § 5 then exercise the same function. Build tracker17's name from parts (`"tracker" + "17"`), because QC-72's walk in `test_copy_stands_alone.py` fails on a string literal one of whose slash-separated parts is that name. No docstring or comment may name a path inside tracker17's copy (`test_trace.py`). |
| B — README-structure tests | The part order is read from structure, never from per-change heading words. Anchor on the fixed headings and the fenced blocks § 3 A names. Find the section index of `Starting the tracker again`, and check that the three sections before it are parts 3, 4 and 5 and the three after it are parts 7, 8 and 9. Part 2 is the section just before part 3. |
| C — the fresh-clone test | **Ordering.** The address check comes first. Connect a socket to `127.0.0.1:8018`: a refused connection means nothing answers there. Anything else fails the test, with the message CP-50 gives, before any clone is made. **Scratch.** One deadline of 600 s, read from `time.monotonic()`, starts as the clone starts, which is the start of the first command. The scratch directory comes from `tempfile.mkdtemp()`, resolved, so on macOS `/var` reads as `/private/var` and the start line's location compares as a path. Do not use `tmp_path`: pytest keeps the directories of its last runs, so a clone there would outlive the test. **Clone.** `git -C <product root> rev-parse --show-toplevel` and `rev-parse HEAD`, both read at run time, then `git clone --quiet --no-checkout <toplevel> <scratch>/<name>` and `git -C <clone> checkout --quiet <commit>`. `<name>` is what `git clone` would make from the README's address: its last path segment, less a `.git` suffix. A local clone copies the object store, so a commit under test that no branch holds, as in a detached checkout, is still there. Never write a commit hash literally: `check_test_isolation.py` refuses a test that hands git a real commit. **The commands' environment.** Build it from nothing, never by filtering `os.environ`: `HOME` and `PATH` and no other variable. `HOME` is an empty directory in the scratch. `PATH` is, first, a `bin` directory in the scratch that holds one `python3` symlink to the resolved `getattr(sys, "_base_executable", sys.executable)`, then those of `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin` that are directories. Fail, with CP-52's message, when that interpreter is older than 3.11. **Run.** Run the README's remaining lines word for word, joined by newlines, as one `/bin/sh -c` script with `cwd` set to the scratch root, standard input from `subprocess.DEVNULL` and `start_new_session=True`. A reader thread puts standard output's lines on a queue, so the first line is awaited until the deadline rather than blocking. Then send `GET /` with `http.client`, again and again until the deadline, until it answers 200. **Stopping.** A `finally` sends SIGINT to the process group and waits a bounded time, then SIGKILL. It then checks that nothing answers at 8018, and removes the scratch directory with `shutil.rmtree`. The test process never calls `os.chdir`, so its own working directory is never inside what it removes. **Testable checks.** Write the checks as functions over values, so § 5's cases can feed them constructed input: the part-3 block, the address answering, the interpreter's version, the first line against the clone path, and the page body. The runner takes its deadline as a parameter: 600 s in the real test, a few seconds in the cases that exercise it with stand-in programs. **What the pointer test reads.** The module docstring names the SRS requirements the test checks (QC-11). Its docstrings and comments name no change-spec rule number and no token shaped like an identifier the records do not state, because `test_trace.py` fails on both. No class in it defines a method named like a contract's, `save` or `now` (`test_contract_fakes.py`). |

---

## 5. Test Additions

`E<n>` below is the n-th row of `change_spec.md` § Examples, counted from the top: E1 is the top-to-bottom reading and E28 the whole-suite run.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `tests/integration/test_start.py` | 2 — Integration (README reads, filed with the README tests) | none | **Modify** `test_the_readme_holds_only_what_exists_now` (CP-48). It keeps the three not-built sentences and the eight absent names. Over the whole README, the address set is exactly {`OWN_ADDRESS`, tracker17's address, `PUBLIC_ADDRESS`, part 8's uv address or addresses}. Tracker17's address, port `8017` and `products/tracker17` appear in part 9 only. `PUBLIC_ADDRESS` appears in the clone line only. Every other `127.0.0.1` port is 8018, and every other `products/<name>` is `products/tracker18`. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** cases for the address check, run on constructed README texts (E15): an extra `http://127.0.0.1:8019` anywhere fails; `8017` outside part 9 fails; `products/tracker17` outside part 9 fails; an address outside the set fails; `PUBLIC_ADDRESS` outside the clone line fails; and a text built to the rules gives no finding. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_readme_gives_the_setup_parts_in_order` (E1; CP-32, CP-33). The last eight level-two sections are parts 2 to 9, anchored as § 4 B says. The part-3 block's section comes just before part 4's, part 5 just before `Starting the tracker again`, then `Setting saved data aside`, then the `uv sync --locked` block's section, then the last section, which holds the tracker17 block. A case on a constructed text with a section appended after part 9 fails. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_opening_says_tracker18_is_tracker17s_tracker` (E2; CP-34). The text above the first level-two heading names tracker17, its name built from parts. That the opening says why tracker18 exists, and that no sentence says the new look exists, is prose: review at code integrity, against CONTENT RN-10. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_prerequisites_name_what_a_reader_needs` (E3, E4, E5, E6; CP-35 to CP-38). Part 2 holds `3.11`, `python3 --version`, `macOS`, `Linux`, `Windows`, `git` and `uv`. What to do with a lower version, the "checked on macOS only" sentence, and the network sentences are prose: review at code integrity. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_readme_asks_for_no_account_key_or_payment` (E10; CP-39). The lowercased README contains none of `sign up`, `sign-up`, `sign in`, `account`, `password`, `payment` and `api key`. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_start_print_part_quotes_the_line_tracker18_prints` (E8; CP-42). Part 4's one fenced block equals `READY_LINE` formatted with `main.ADDRESS`'s port and `EXAMPLE_LOCATION`. The sentences about the reader's own location and Ctrl-C are prose: review. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_saved_data_part_names_where_the_data_is` (E9; CP-43). Part 5 names `data/` and `products/tracker18`. The existing `test_data_is_ignored_by_version_control` proves that version control ignores the data, which is the fact behind the clean warning, and the warning's words are review. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_suite_part_gives_the_three_suite_commands` (E12; CP-45). Part 8's first fenced block is exactly `cd products/tracker18`, `uv sync --locked`, `uv run pytest tests/`, and part 8 names `git`. The uv install and Git-repository sentences are prose: review. |
| B | `tests/integration/test_start.py` | 2 — Integration | none | **New** `test_the_last_part_runs_tracker17_beside_tracker18` (E13; CP-46). Part 9's heading or first paragraph holds "optional", its first fenced block is exactly `cd products/tracker17` and `python3 main.py`, and it names `http://127.0.0.1:8017`. That both trackers run at once and keep their own data is QA's scenario, `the_readme_runs_tracker17_beside_tracker18.feature`. |
| B | `tests/integration/test_start.py` | — | — | **Unchanged, and covering:** E11, CP-44, through `test_the_readme_has_both_fixed_headings`, `test_every_line_the_start_section_quotes_is_a_line_tracker18_prints`, `test_the_start_section_opens_with_the_two_start_commands`, `test_set_aside_then_restart_preserves_the_earlier_work` and `test_the_announcement_quotes_a_heading_the_readme_has`, with QA's two kept scenarios. That the two sections' text is byte for byte the base's is review at code integrity, on the diff. E14, CP-47, through `test_the_readme_says_nothing_of_drivers_end_to_end_tests_themes_or_the_pause` and the modified test's absent names. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none — the real `git`, the suite's own interpreter, a real clone and the clone's real tracker | **New** `test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone` (E7, E18, E21, E24; CP-49 to CP-54, CP-57). First, the address check. Then: snapshot of the checkout's `data/` (absent, or its bytes); the clone; the remaining commands under § 4 C's environment; the first line equal to the start line, with its location inside the clone and ending in `products/tracker18/data`; the tracker still running; `GET /` answering 200 with `There are no projects yet.`, the `action="/projects"` create form and no `href="/projects/<n>"` link, all within the deadline. Then the stop, nothing answering at 8018, the scratch gone, and the checkout's `data/` as it was. It fetches nothing: the clone's source is a path on disk, and the tracker answers on loopback only (E18; CP-57; the network-off run of SRS AC-2). |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none | **New** cases for the part-3 check, on constructed README texts (E16; CP-49): a fourth command fails; a first command that is not `git clone PUBLIC_ADDRESS` fails; a last command that is not `python3 main.py` fails; a command joined with `&&` or `;` fails; a command naming `uv` fails (E5; CP-40); two blocks that begin `git clone` fail; and the real README gives no finding. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none — a listening socket the case holds on a port of its own | **New** case for the address check (E17; CP-50). With a socket held listening on a free loopback port, the check reports that something already answers, with CP-50's message. On a port nothing holds, it reports nothing. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none | **New** case for the interpreter check (E19; CP-52). Given version `(3, 9)` it fails, saying no Python 3.11 or later was found. Given `(3, 11)` it passes. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none | **New** case for the environment the commands get (E20; CP-52). Its keys are exactly `HOME` and `PATH`, so no `VIRTUAL_ENV` or `PYTHONPATH` reaches the commands. `HOME` is an empty directory. `PATH`'s first directory holds `python3` and nothing else, so no `uv`. Every later directory is one of `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none — a stand-in program the case writes into its own scratch | **New** case for a tracker that ends after its line (E22; CP-53). A runner given a stand-in that prints the start line and exits fails, naming that the tracker is not still running, and leaves nothing running and no scratch behind. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none — a stand-in program, a deadline of a few seconds | **New** case for the deadline (E23; CP-53, CP-54). A runner given a stand-in that prints nothing and sleeps fails at its deadline, naming the condition that did not hold. It stops the stand-in's process group, and removes its scratch, within the deadline plus the stop's bound. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none | **New** case for the page check (CP-53's rule-implied edge). A constructed 200 body that lists a project, or lacks the first-run sentence or the create form, fails, naming which. A non-200 status fails. |
| B, C | `tests/architecture/test_trace.py`, `tests/architecture/test_copy_stands_alone.py` | 6 — Architecture | none | **Unchanged, and covering** E25 (CP-55) and E26 (CP-56). Both walks read the new module and the changed one. |
| A, B, C | — | gate | — | E27 (CP-58): `ruff format --check .` and `ruff check .` from the product directory, at the pinned versions. E28 (CP-59): `uv run --locked pytest tests/` exits 0 with the fresh-clone test among the passes. Both are the run's own commands, not test rows. |

**No assertion is retired.** The modified address test still asserts each of its base clauses (CP-48 lists them), with `{OWN_ADDRESS}` widened to the four-member set and 8017 and `products/tracker17` confined to part 9. Every other existing test is unchanged.

**Rule-implied edges, by rule.** CP-49: covered by the part-3 cases. CP-50: covered by the address-check case. CP-52, a missing interpreter: the interpreter case. CP-53, a tracker that exits: the stand-in case. CP-53, a wrong first line: covered by the main test's first-line check, and by the stand-in case, whose line carries a location outside any clone. CP-53, the page: the page-check case. CP-54, cleanup on failure: the deadline and stand-in cases. CP-54, the checkout's `data/` untouched: covered by the main test's snapshot.

---

## Testing the change from outside the code

- The README's fresh-copy commands take a fresh copy to the tracker's first-run Projects page — reached through the browser way in (`docs/nfdr.md` § 9, `**Behave way in:** browser`): `the_readme_takes_a_fresh_copy_to_the_tracker.feature` clones the repository under test where the README's clone would put it, types the part-3 commands, opens `http://127.0.0.1:8018/` and sees the first-run Projects page.
- The README's last part runs tracker17 beside tracker18 — through the browser way in: `the_readme_runs_tracker17_beside_tracker18.feature` types part 9's first block in a second terminal at the top of the copy and sees tracker17 at `http://127.0.0.1:8017`, on saved data of its own.
- The two kept sections still work — through the browser way in: `the_readmes_kept_sections_still_work.feature`, two scenarios, passing at the base and kept passing.

These are QA's committed red. This design needs no change to them: § 3 A's structure is what their step definitions read. That structure is the one block beginning `git clone`, a three-word clone line, and part 9 as the last level-two section, whose first block is the tracker17 commands.

---

## Records this change makes false

- `docs/nfdr.md` § 9, the bullet *Layer 5 reads two things of the machine*. It names layer 5's reads as the owner-accepted exceptions to `testing_doctrine.md` § *A test reads nothing of the machine it runs on*. With layer 5's bullet the only one that names any read, § 9 reads as saying no other layer reads the machine. That goes false when this change lands: a layer-2 test then reads the machine's `git` and the commit the checkout is on, `/bin/sh` and the operating system's command directories, and the fixed address `127.0.0.1:8018` → § 9 should name the fresh-clone test beside layer 5. It should say what the test reads; that `git` and a Git repository are carried QC-47's stated prerequisite, under which the test fails and does not skip; and that the fixed address is checked before the test starts, which fails rather than skips when something already answers there.

---

## Architect Review Notes

- **(b) How the fresh-clone test squares with `testing_doctrine.md` § *A test reads nothing of the machine it runs on*:** the spec handed this to this stage (Out of Scope, its last bullet), and the design settles it rule by rule.
  - *The home folder:* the commands get an empty `HOME` of the test's own, and the test looks no home up.
  - *A commit of the history:* the test reads only the commit the checkout is on, at run time, never a literal. A shallow clone carries that commit. A copy with no Git repository fails the test, which is how carried QC-47 already treats the suite's missing prerequisite. CP-45 has part 8 say so.
  - *The system's tools:* the commands under test are the subject, so faking the process they start would prove nothing about the README. The test runs the suite's own interpreter, `/bin/sh` and `git`, as `test_set_aside_then_restart_preserves_the_earlier_work` and `test_data_is_ignored_by_version_control` already do at the base.
  - *The terminal:* standard input is `/dev/null` and the output is piped, so no terminal is attached.
  - *The network:* nothing is fetched, and the tracker answers on loopback only.
  - *The fixed address:* the request fixes 8018. The suite already binds it, in `test_single_tracker.py:414`. The test checks it first and fails rather than skips (CP-50).

  The departures that remain, `git`, `/bin/sh` and 8018, are listed under *Records this change makes false* for § 9 to record.
- **(b) Which `python3` the commands get:** a symlink, in a `bin` directory of the test's own, to the interpreter the suite runs on, rather than a `python3` searched for on the machine's `PATH`. CP-52 asks for a directory holding a Python 3.11 or later and no `uv`, and says nothing of where the interpreter comes from. Searching the machine's `PATH` or the home's toolchains would read the machine, which the doctrine forbids. A directory the test makes holds no `uv` by construction (CP-52, Example E20). The suite's interpreter is 3.11 or later wherever `requires-python` was honoured. The version check still fails a run made on an older one, which keeps E19's failure, through a case that hands the check `(3, 9)`. This is QA's choice in `readme_copy.py` as well, and it worked on the base for the two kept scenarios.
- **(b) "The operating system's own command directories" realized by construction:** `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin`, each kept only where it is a directory. Those four are where macOS and the Linux systems tracker18 supports install their own commands, and none of them lies under a home folder or belongs to a package manager such as Homebrew, under `/opt/homebrew` or `/usr/local`. The verified fresh-clone run used exactly these four. No platform check is needed, because the same four serve both systems.
- **(b) The environment built from nothing:** the commands' environment is `HOME` and `PATH` only, rather than the suite's environment with named variables removed, which is what QA's scenario helper does. CP-52 forbids every suite variable that names the checkout or the suite's environment. An allow-list realizes that by construction, and a deny-list holds only for the variables it happens to name. The verified run used `env -i` with the same two variables, and the tracker started.
- **(b) "Standard input is closed" read as `/dev/null`:** a command reading input gets end-of-file at once, so no command can wait on a person, which is what the rule says. The verified run used `/dev/null`. A descriptor left closed outright would make Python's `sys.stdin` `None` in the tracker, and test something no reader's terminal does.
- **(b) A scratch directory the test makes, not `tmp_path`:** CP-54 has the test remove its disposable directory. pytest keeps its last runs' `tmp_path` directories, so a clone there would outlive the test.
- **(b) The part order checked by structure, and the words of parts 2 and 9 pinned to facts:** CP-32's headings for parts 2 to 5, 8 and 9 are per-change copy, so no test may read them. The order is anchored on the fixed headings and on the fenced blocks the spec fixes. Part 2's test pins `python3 --version`, the command CP-35 asks for, which the spec leaves unnamed; this design names it. Part 9's test pins the word "optional", the request's own word ("marked optional"). Every other sentence is the Content Editor's, and its rule is review at code integrity.
- **(b) The address test made section-aware:** CP-48 allows `8017` and `products/tracker17` "inside part 9", and the clone address "in the clone command only". Part 9 is found as the last level-two section and the clone line as the one fenced block beginning `git clone`, the same anchors QA's step definitions use. The uv address is confined to part 8, which CP-48 implies ("any address part 8 names") and does not say.
- **(b) The public address defined once in the tests:** `PUBLIC_ADDRESS` lives in `test_start.py` beside `OWN_ADDRESS`, and the fresh-clone test imports it, so the two checks that name it cannot disagree. That import is the C-after-B edge in § 3.
- **(d) Sub-jobs below module granularity:** none of the three files is a module of `docs/nfdr.md` § 1.2. They sit in one unit, the root's frame, and the cut follows two edges: the A + B atomic landing and C's reading of A. Step 3's single-module case asks for the cut when separate files change for separate reasons with an ordering edge between them.
- **(b) The checks written as functions over values:** E15, E16, E17, E19, E22 and E23 each ask for the test to fail on an input the real machine and the real README do not give. Feeding constructed input to the same functions the real test calls proves each failure without breaking the README, the machine's Python or the address. The house already does this in `test_the_heading_reader_counts_a_heading_and_no_other_line`.
- **The test's failure messages are not published text:** they are read by whoever runs the suite, and the spec states what each says (CP-50, CP-52, CP-53). `Publishes text:` names the README only.
- **Delegated gates swept:** every `verified by:` in `docs/nfdr.md` that names a review at `development-design` was read: QC-23, QC-27, QC-39, QC-40, QC-73, QC-74, and the entries on `tracker18.css`, the font files and a saved field. Each binds a change to `web/surface/`, `web`'s page builders, `motion.js`, `tests/e2e/`'s harness, `.behave/`'s manifest or lock, a dependency, or a saved field. This change touches none of them, so none applies. No ADR names this stage.
- **Packet:** the new code is test code only. The Python packet's *A module is given its collaborators* binds non-test modules, and the test functions take every value they use, deadline and paths included, as a parameter. No interface or hint here requires code a line of either packet forbids, and no packet departure is handed on.
