# Code integrity report — 2026-12-24_show-the-picked-seed-by-its-name

Integrity: pass

Lane check: small

## What was reviewed

The branch's product diff against `main`, under `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/`:

- `stands.rs`: `seed_line` fills `words::PICKED_SEED` with `seed_name(path)`, the new private function that replaces `file_name`. Two new private constants come with it, `FOLDER_SEED_FILE` and `MARKDOWN_ENDING`.
- `tests/stands.rs`: the test helper `seed_line_for` and the seed-name cases. The case that was at line 63 is renamed, and the two expectations of "Picked seed: seed-a.md" now read "Picked seed: seed-a".

## The intent it was checked against

The change is on the small lane (`**Lane:** small`), so its `change_request.md` **Request** is the intent. No `tl_instruction.md`, `change_design.md` or `change_spec.md` exists, and none is owed. The request was read with the documents it names: `products/ka-desk/docs/UXD.md` UX-F3 (lines 194–203), UX-S5 (line 416) and UX-I5, and `products/ka-desk/docs/CONTENT.md` lines 126 and 268. The product has no `docs/fdr.md` entry this change reaches, and a missing one would not stop the review.

The parts of the intent each test proves:

- Rule step 1, the last part that is not empty: `a_trailing_slash_is_skipped_when_a_seed_is_named`.
- Rule step 2, a seed held as a folder is named by the folder: `a_seed_held_as_a_folder_is_named_by_the_folder`. The name is the folder's "as given": `a_seed_folder_whose_name_ends_in_md_keeps_its_whole_name` (added). Only "exactly `seed.md`": `only_a_file_named_exactly_seed_md_is_named_by_its_folder` (added). No folder before `seed.md`: `a_seed_md_with_no_folder_before_it_keeps_its_whole_name` (see **Calls made**).
- Rule step 3, the `.md` ending dropped: `a_seed_is_named_from_its_path_with_the_md_ending_dropped`, and `with_the_reading_offered_the_stands_part_reads_as_before` at its changed line.
- Rule step 4, the name kept as given: `a_seed_name_that_is_not_a_markdown_ending_is_kept_as_given` (`/p/notes.txt` and `/p/.md`).
- Every other character kept, with no change to case, spaces, punctuation or language: `a_seed_name_keeps_its_case_spaces_and_language_as_given`.
- The line's path stays the full path: the folder case and the `.md` case both assert `seed.path`. The "Copy path" target is held by the unchanged `each_path_the_part_shows_carries_its_copy_target`.
- A picked seed with no path keeps `words::SEED_NO_NAME`: the unchanged `a_picked_seed_with_a_null_path_says_its_name_cannot_be_shown_and_lists_its_stations`.
- The words in `words.rs`, the public-item list, the scene and the `change_marks` tests are untouched. The diff alters none of those files.

## The deferrals

None. The newest closing marker, `developer: 2026-12-24_show-the-picked-seed-by-its-name — implementation complete` (`3f10ed7f`), carries no `Deferred:` line. On a small change the four checks are not run, and with no `Deferred:` line nothing reaches the lane check from the marker.

## The tests added or fixed

- **Added: `a_seed_folder_whose_name_ends_in_md_keeps_its_whole_name`** (`tests/stands.rs`). Step 2 of the request's rule says the name is the folder's name "as given", and step 3 applies only "otherwise". So a seed held in a folder whose own name ends in `.md` keeps that ending: `/p/notes.md/seed.md` reads "Picked seed: notes.md". No case covered this. The developer's case-and-language test uses the folder `Mi Semilla ñ.MD`, whose upper-case ending step 3 would not remove anyway, so it could not catch step 3 run on a folder name.
- **Added: `only_a_file_named_exactly_seed_md_is_named_by_its_folder`** (`tests/stands.rs`). Step 2 says "exactly `seed.md`", and the request says the name keeps its case. `/p/one/Seed.md` reads "Picked seed: Seed" and `/p/one/my-seed.md` reads "Picked seed: my-seed": neither is named by its folder, `one`. No case covered this.
- **Left as they are: the developer's six seed-name cases and the two changed expectations.** Each matches the request's cases word for word, with the one call recorded below.

**Each new test goes red when the code is wrong.** A temporary edit made `seed_name` compare `seed.md` without regard to case, and drop a `.md` ending from the folder's name. The stands tests were run again, and both added tests failed (23 passed, 2 failed). The edit was then undone, and `git status` showed `stands.rs` as the developer left it. The developer's own marker records its five cases failing before the fix was built.

## The finding

**No bug in the code.** `seed_name` follows the request's four steps:

1. It takes the last part that is not empty, falling back to the path as given, as `file_name` did.
2. A last part exactly equal to `seed.md` with a non-empty part before it gives that part, unchanged.
3. Otherwise it drops a final `.md` only when something is left.
4. Otherwise it returns the part as given.

It reads only the path string and opens no file. The line keeps `path.clone()` as its path, and a seed with no path still reads `words::SEED_NO_NAME`. No logic was moved, and no file was split.

## Calls made

1. **What a bare `seed.md` with no folder before it reads.**
   - **The question.** Step 2 of the request's rule does not apply to a bare `seed.md`, because no part comes before it. Step 3 then applies, since `seed.md` ends in `.md` and is longer than `.md`. Read alone, the rule gives "Picked seed: seed". The request's own list of cases says "`seed.md` with no folder before it reads 'Picked seed: seed.md'".
   - **The readings weighed.** The four steps read alone, giving "seed", or the listed case, giving "seed.md".
   - **The call: the listed case, "seed.md".** The developer built it and recorded the conflict in its review notes. The request offers the listed cases as "the cases that show it done", and the case states the exact words for this input. The rule is general and silent on this corner. Following the case keeps both parts of the request true for every input but this one, and it is the smaller reading: a file named `seed.md` is the folder's seed file, so nothing else could name it. The server gives absolute paths, so a seed path that is only `seed.md` is not expected in use.
   - **Whose it is.** The PM's: the request is the PM's document, written at `tobiishi-open`.
   - **If ruled the other way.** One line of `seed_name` changes, so that step 3 applies when no folder comes before `seed.md`. The two assertions of `a_seed_md_with_no_folder_before_it_keeps_its_whole_name` would then expect "Picked seed: seed". Nothing else moves.

## Placement

The product's parts table is `products/ka-desk/docs/SDD.md` § 3. The one piece of new logic is the seed-name rule in `seed_name`. It builds the words of a renderable view record from a validated reading, which the `project-view` row owns ("Validated readings, freshness, header priority, waiting order and renderable view records"). It does none of what that row must not own: it classifies no journey and reads no file. `project_screen/stands.rs` is `project-view`'s code, in `crates/ka-desk-core`, beside `seed_line`, its one caller. **Already in place**, and no placement commit was made.

## Split

**None.** No touched file is over its budget. `stands.rs` is 157 counted lines against the Rust production file budget of 400, and `seed_name`, its new function, is 11 lines against the function budget of 50. `tests/stands.rs` is 333 counted lines with the two added tests, against the Rust test file budget of 800.

## The language resolution

- **Language:** Rust, from `project.md` `Languages: Rust, TypeScript`, step 1 of the resolution chain. The change writes Rust only, so the TypeScript packet bears on nothing it touched.
- **Packet read:** `languages/rust/README.md` and the seven concern files it routes: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md` and `environment.md`. `arch_defaults.md` and `testing_doctrine.md` were read beside them.
- **How the code meets that bar:**
  - `conventions.md` § *Casing*: `seed_name` and `seed_line_for` are `snake_case`, and the two constants are `SCREAMING_SNAKE_CASE`.
  - `conventions.md` § *The constructs this house prefers*: "A magic value is a `const` at module scope". `seed.md` and `.md` are the constants `FOLDER_SEED_FILE` and `MARKDOWN_ENDING`.
  - `conventions.md` § *File and function budget*: within budget, as **Split** says.
  - `testing.md` § *Layers 1–5*: the cases are layer-1 tests in the existing child file `project_screen/tests/stands.rs`.
  - `testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing real*: `seed_name` is a pure function over a string, and the tests build their journey in memory. No real resource is touched, and no collaborator is built or needed.
  - `arch_defaults.md` § *Dependency Graph Rules*: the change adds no import.
  - `errors_logging.md`: `seed_name` cannot fail and has no `unwrap` that could panic. `unwrap_or` falls back to the path as given.
  - `toolchain.md`, `layout.md` and `environment.md` bear on nothing the change wrote: no manifest, no new file and no gate environment.
- **Commands run** from `products/ka-desk`:
  - `cargo test -p ka-desk-core --lib project_screen::tests::stands`: 25 passed, 0 failed.
  - `cargo fmt --all --check`: clean, once `cargo fmt` had wrapped one added line.
  - `cargo clippy -p ka-desk-core --all-targets -- -D warnings`: clean.
  - The whole `Test command:`, with the web tests and the Behave scenarios, is the close's to run, once.
