# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

The change `2026-11-20_browser-images` for tracker18, reviewed against its plan, its spec and its
design. Every path below is written from the product root, `products/tracker18/`, unless it names a
journey file.

## The verdict, in short

The change does what its intent says, after three fixes to the layer-6 checks on the image build
definitions. Two let a `curl -k` through, and one counted a name line the build command refuses. A
fourth gap was in the tests only: the rule that refuses a `FROM` built from a substitution had no
case that only it could fail. The suite, run on the card's command through the gate tool, passes:
3573 passed, 2 skipped, exit 0. The two image definitions and the build command were read against
the plan, the design and the Content Editor's text, and nothing in them was wrong. The records rule
out any test of them (CP-498), so no test was written for them.

## The deferrals

None. The newest closing marker, `4633a4bc` (`developer: 2026-11-20_browser-images — implementation
complete`), carries no `Deferred:` line and no `Failing:` line.

## What was reviewed

The diff of the branch against `main`, through the closing marker `4633a4bc` and the changelog
report `ff59a033` after it:

- `images/chrome/Dockerfile` and `images/firefox/Dockerfile` (plan tasks 1 and 2), read against the
  plan's hints and criteria, `change_design.md` § 4 and `change_text.md`.
- `images/build.sh` (task 3), read the same way. It is tracked at mode `100755`, and `bash -n
  images/build.sh` exits 0. Its no-definition path was tried in bash 3.2: an empty glob leaves the
  loop under `set -euo pipefail` with status 0, so the command reaches its own message.
- `tests/architecture/test_selenium_imports.py` (task 4).
- `tests/architecture/test_image_definitions.py` (task 5).
- The deletion of `tests/e2e/fetch_drivers.py` and `tests/architecture/test_driver_fetch.py` (task 6).
  `tests/e2e/` holds `.gitkeep` alone, and `grep -rl fetch_drivers . --include='*.py'`, with `.venv`
  left out, prints nothing.

## The intent it was checked against

- `tl_instruction.md`, tasks 1 to 6, with each task's `What to build`, hints, criteria and
  `Behaviours to verify`.
- `change_spec.md`, CP-487 to CP-508 and its Examples.
- `change_design.md` § 3 (*The image-name line*), § 4 (the hints for sub-jobs A and B), § 5 and its
  Architect Review Notes.
- `change_text.md`, for every string the build command and the two builds print.
- `docs/fdr.md` exists and was not read: the plan, the spec and the design settled every question
  this review met.

## Placement

The parts table is `docs/SDD.md` § 3: `domain`, `application`, `persistence`, `web`, `surface` and
`main`. No row covers `images/` or `tests/`.

- The two definitions' base, browser install, driver match and image name → **no owning part**.
  They are setup tooling for the suite, placed in `images/` by `change_design.md` § 2 and its
  Architect Review Notes, *Placement*.
- `images/build.sh`'s socket reading, runtime check, builds and verdict → **no owning part**, the
  same.
- The finder, the step reader and the three checks in `test_image_definitions.py` → **no owning
  part**. They are test-module helpers, as task 5 says.
- The import walk in `test_selenium_imports.py` → **no owning part**. It is a test-module helper, as
  task 4 says.

Nothing was moved, so no placement commit was made. The two record corrections the plan owes,
QC-1 and SDD § 3 not naming `images/`, are already carried in `tl_instruction.md` and are not this
review's.

## The language resolution

- **Python** — `project.md` `Languages:`, chain step 1. `python/README.md` opened, and every concern
  file it routes read: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`,
  `errors_logging.md`, `environment.md`, and `testing_python.md` for Testing, outside the folder.
  `arch_defaults.md` and `testing_doctrine.md` read beside them.
  - `conventions.md` § Typing, "**A test function is not**" annotated → the two new modules
    annotated every test function. Diverged from the packet and repaired here: the 29 test functions
    carry no annotation, and the helpers keep theirs. The rest of the product's test files annotate
    their test functions, so the two modules now differ from the files around them. That is
    recorded under *Calls made*.
  - `conventions.md` § Surface style, lines within 100 columns, and § Typing, `from __future__ import
    annotations` first and builtin generics → followed.
  - `errors_logging.md` § The cut, a named exception → followed (`NoDefinition`, `NothingToWalk`).
  - `testing_python.md` § Layer 6, `tests/architecture/test_<property>.py` and "Enumerate from disk,
    never from a list" → followed. Both walks read the tree with `os.walk`.
  - `conventions.md` § Constructs, "A module is given its collaborators", and `arch_defaults.md`
    § Dependency Graph Rules → bore on nothing. The change writes no production Python, and a layer-6
    test reads the tree on purpose. It is not a unit test touching a real resource
    (`testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing real* binds
    layer 1).
- **JavaScript** — `project.md` `Languages:`, chain step 1. `javascript/README.md` opened, and its
  seven concern files read. None bore: the change touches no JavaScript file.
- **Shell** — not on the card. Resolved for `images/build.sh` from its extension, chain step 3, as
  `change_design.md` logs it. `shell/README.md` opened, and `toolchain.md`, `quality_gates.md`,
  `conventions.md`, `errors_logging.md`, `testing.md` and `environment.md` read. Layout routes to
  `kensaiapp_structure.md`, which was not opened in this run. The design's reading of it, that it
  places only the instance's own shell files, stands as the design records it.
  - `conventions.md` § The opening three lines, § Constructs and § Body comments → followed: the
    shebang, the header block with `# Version:`, `# WHY THIS EXISTS` and `# USAGE`, `set -euo
    pipefail`, `[ … ]` only, `name() { … }`, `local`, and `# --- … ---` banners.
  - `conventions.md` § Naming, "A program the code runs is a collaborator, and it is handed in
    through an override" → followed. `curl` is reached through `BUILD_CURL`. The override's name is
    recorded under *Calls made*.
  - `toolchain.md`, committed executable and the bash 3.2 ceiling → followed: mode `100755`, and no
    bash-4 construct.
  - `quality_gates.md`, the Parse gate → `bash -n images/build.sh` exits 0.
  - `errors_logging.md`, `die` and the guard form → followed.
  - `testing.md`, a shell file is tested by a Python suite that runs it → diverged, as the design
    logs. NFDR QC-87 and CP-498 rule out any test that runs the command, and a product record
    outranks the packet (`languages/README.md` § Precedence).

## The tests added or fixed

All in `tests/architecture/test_image_definitions.py`. Each was written from the intent named
beside it.

Red against the checks as committed, in commit `cc0cc597`:

- `test_a_planted_forbidden_flag_is_found[curl-k-after-an-ampersand-in-its-url]` —
  `RUN curl -fsSL "https://example.invalid/x?a=1&b=2" -k -o /x`. Design § 4 has a `curl` invocation
  run "to the next `&&`, `||`, `;` or `|`", and a lone `&` is none of them.
- `test_a_planted_forbidden_flag_is_found[curl-k-on-a-continued-line-of-a-heredoc-body]` — a
  heredoc body whose `curl -fsSL \` line continues onto `-k https://…`. A backslash continuation does
  not end an invocation. Plan task 5 asks for a form inside a heredoc body.
- `test_a_planted_bad_image_name_is_found[no-space-after-the-hash]` and
  `[two-spaces-after-the-hash]` — a definition whose only name line is `#tracker18-image: …` or
  `#  tracker18-image: …`. Design § 3 fixes the line as `# tracker18-image: <repository>:<tag>`,
  "with any spacing after the colon". `change_text.md` tells the operator to give the definition
  "one line that starts '# tracker18-image:'", and `images/build.sh` counts only lines that start
  so.

Green, added because the intent asks for them and no test proved them:

- `[curl-k-on-a-continuation-line]` — `-k` on the continued line of a plain `RUN`.
- `test_a_k_option_on_the_next_line_of_a_heredoc_body_is_no_curl_k` — the counterpart of the red
  heredoc case, so the fix cannot over-fire. Plan task 5's `test_a_k_option_on_another_command_is_no_curl_k`
  states the intent: `-k` on another command is no `curl -k`.
- `test_the_finder_skips_the_folders_it_is_told_to_skip` now also plants under `.mypy_cache`,
  `.ruff_cache` and `.pytest_cache`, which design § 4 names among the folders the finder skips.
- `test_a_planted_refused_from_line_is_found[moving-tag-with-a-digest]` — `FROM
  debian:latest@sha256:…`. Design § 4 drops the digest and then reads the tag.
- `[argument-in-the-tag]` and `[argument-before-a-written-tag]` — `FROM debian:${TAG}` and `FROM
  ${REGISTRY}/debian:13.7`. CP-488 refuses a reference that "comes from a build argument or another
  substitution". The three substitution cases the plan lists are also refused as having no tag, so
  deleting the substitution rule left the suite green. These two can be refused only by that rule.
- `test_a_planted_refused_from_line_is_found` now asserts the line number, not only the file. Plan
  task 5 says each finding names "the definition and the line".
- `test_a_planted_good_image_name_passes` is parametrised over one space, no space and spaces around
  the name after the colon. Design § 3 allows "any spacing after the colon".
- `[indented-name-line]` — an indented `  # tracker18-image: …` is no name line. The build command
  agrees. This case was already green.

## The finding

**Three bugs, found and fixed, all in the checks `test_image_definitions.py` holds:**

1. `CURL_INVOCATION` ended an invocation at any `&`, so a `-k` after a URL holding `&` passed. It now
   ends at `&&` and never at a lone `&`.
2. The `curl` scan ended an invocation at every newline, a backslash continuation inside a heredoc
   body included. Continued lines are now joined before the scan. A newline that is not a
   continuation still ends one, which *Calls made* records.
3. `IMAGE_NAME_LINE` accepted any spacing between `#` and `tracker18-image:`, so a definition could
   pass the check and then be refused by the build command as naming no image. It now matches the
   marker `# tracker18-image:` exactly, as the build command does, with any spacing after the colon.

**A test that could not fail, found and covered.** The tests were run against fourteen broken copies
of the checks, one rule removed or weakened in each. Thirteen were caught. Removing the `$`
substitution rule was not caught, for the reason given above, and the two cases added for it fail
against that copy. The run used a throwaway copy, not the branch.

**One packet departure, repaired:** the test-function annotations (*The language resolution*,
Python).

**Read, and found right:** the two definitions and the build command, against the plan's criteria,
design § 4 and `change_text.md`. Every message the command and the builds print is the Content
Editor's string, verbatim, with its braces filled. The `DOCKER_HOST` forms are read as CP-494 and
CP-495 state them. The developer's choice to compare all seven forbidden substrings regardless of
case, where the plan says plain substrings for four, is stricter than the plan, and the developer
logged it. It is accepted.

**Noted for the Architect, not changed:** apt may read other spellings of "yes" in a source's
`trusted` option, such as `trusted=true`. This run did not check apt's parser. If apt does read
them, those spellings turn the signature check off and pass the check. CP-500 calls its forms a
floor and leaves the rest of QC-87's domain to the design review (CP-503), so adding forms is the
design's call and not this review's.

## Calls made

1. **Where a `curl` invocation ends.**
   - **The question:** design § 4 lists `&&`, `||`, `;` and `|` as the ends of an invocation. The
     code also ended one at a lone `&` and at every newline.
   - **The readings weighed:** the design's list exactly, with no end at a newline; the code's,
     with `&` and every newline as ends; or the design's list plus a newline that is not a backslash
     continuation.
   - **The call:** the third. A lone `&` sits inside quoted URLs, so ending there let `-k` through.
     A heredoc line is a command of its own, so a `-k` on the next line belongs to another command,
     which is the intent of the plan's own case `test_a_k_option_on_another_command_is_no_curl_k`.
   - **Whose document:** the Architect's, `change_design.md` § 4, row B.
   - **If ruled the other way:** with no end at a newline, `test_a_k_option_on_the_next_line_of_a_heredoc_body_is_no_curl_k`
     flips to a finding. With a lone `&` as an end, the ampersand case flips to a pass.
2. **What counts as the image-name line.**
   - **The question:** whether `#tracker18-image:` or `#  tracker18-image:` counts as "a comment line
     of the form `# tracker18-image: <repository>:<tag>`".
   - **The readings weighed:** any spacing around the `#`, as the check read it; or the marker
     exactly, with spacing free only after the colon.
   - **The call:** the second. The design frees the spacing after the colon only, `change_text.md`
     says the line "starts '# tracker18-image:'", and `images/build.sh` counts only such lines. Read
     the first way, the check would pass a definition the build command refuses.
   - **Whose document:** the Architect's, `change_design.md` § 3, *The image-name line*. The Content
     Editor's text agrees.
   - **If ruled the other way:** both the check and `images/build.sh` would have to accept the looser
     form, and the two red image-name cases would pass.
3. **The packet over the files around it, for test-function annotations.**
   - **The question:** the developer kept annotations on test functions, as tracker18's other test
     files do, against `python/conventions.md`'s "A test function is not".
   - **The readings weighed:** the packet's bullet as a rule; or as a count of the house corpus,
     which a product's own habit may override.
   - **The call:** the packet. `languages/README.md` § Precedence has a packet outrank "the
     surrounding code's own habits", and no product record (NFDR, ADR or `pyproject.toml`) asks for
     annotated tests.
   - **Whose document:** the owner's, as the author of the Python packet.
   - **If ruled the other way:** the annotations go back on the 29 test functions, with the
     `Callable` import. Nothing else changes.
4. **The name of the build command's `curl` override.**
   - **The question:** `shell/conventions.md` § Naming spells an override
     `${LAUNCH_<X>_<THING>:-<default>}`, with `<X>` "the launcher's own short name". `images/build.sh`
     uses `BUILD_CURL`.
   - **The call:** left as written. The spelling rule is stated for the instance's launchers, and
     `images/build.sh` is a product's command, not a launcher. The rule the packet states for every
     shell file, a collaborator handed in through an override, is met.
   - **Whose document:** the owner's, as the author of the Shell packet.
   - **If ruled the other way:** the variable and its mention in the header's `# WHY IT SPEAKS THE
     ENGINE API WITH curl` block are renamed.

## Test evidence

Every full run of the card's `Test command:` went through `<CORE>/tools/gate_suite.py` with
`--gate code-integrity`. The product's CI was read as none, by the inventory `development-plan`
recorded, run again in this review with the same empty result. The tool printed one environment for
each run.

- An earlier run of the test command exited 1 and printed `Environment: owners-mac — no CI`. That
  was the red run, with 12 failed, 3561 passed and 2 skipped. Four failures were the red cases above.
  The other eight were timing tests in `tests/integration/test_fresh_clone.py` and
  `tests/integration/test_timed_run.py`, which this change does not touch. They failed while the
  machine's load average stood between 70 and 116.
- An earlier run of the test command exited 1 and printed `Environment: owners-mac — no CI`. That
  was the run after the fix, with 1 failed, 3572 passed and 2 skipped. The failure was
  `test_timed_run_reports_name_save_and_landing_at_exact_volume`, whose harness returns 1 when an
  action takes "at or over" its time limit (`tests/timed_run.py:385-392`). The load average stood
  between 44 and 72. Run alone afterwards, `tests/integration/test_timed_run.py` passed in full: 371
  passed.
- An earlier run of the test command exited 0 and printed `Environment: owners-mac — no CI`. That
  was 3573 passed and 2 skipped, made before the test-function annotations were removed.

The verdict rests on the last run, made on the code this commit carries: exit 0, 3573 passed and 2
skipped. In the same run `ruff format --check` reported "231 files already formatted", `ruff check`
reported "All checks passed!", and `mypy` reported "Success: no issues found in 28 source files".
That run's one `Environment:` line heads this report.

Narrow runs, outside the card's command: `pytest tests/architecture/test_image_definitions.py
tests/architecture/test_selenium_imports.py` gave 4 failed and 70 passed before the fix, then 87
passed after it.
