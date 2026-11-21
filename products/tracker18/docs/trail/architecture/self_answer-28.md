# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 20
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository.

## Items worked

### 3.1 — QC-1 does not name `images/`, which the product root now holds

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The draft is right. QC-1 should say that the product root may also hold `images/`, with the
  two image build definitions and the bash command that builds them. That is setup tooling for the
  end-to-end suite, outside both units and no part of the tracker, the same way QC-1 already places
  `.behave/`. The draft was not complete, though, and three things are added to it.

  *Whose item this is.* The change lands in `nfdr.md`, the companion's own document. It commits nothing
  to a person or an outside party, and no ground I could not see bears on it. So it is the Principal
  Architect's to answer, in the owner's seat. It is not a widening waiting for an occurrence. QC-1 says
  "No other top-level code part exists", and that sentence is now false: `images/` is on disk, holding
  `build.sh`, `chrome/Dockerfile` and `firefox/Dockerfile`. So the item is a correction, and the folder
  is its occurrence.

  *Check 2, the draft.* The reason the draft gives holds. The folder is there by design: SDD § 4 RT-4,
  § 6 `first-board`'s artifact line, ADR-0008 and QC-87 all ask for the images and the one build
  command. The draft answers a narrower question than the item raises, in two ways. First, it leaves
  open whether the root listing test should name `images/`. Second, the item's body notes that the
  folder holds "a shell file, which no unit's language names", and the draft says nothing about it.
  Both are answered here, and both are this document's to answer, so the item does not split.

  *Addition 1, the trace.* Since the item was raised, the SDD has been settled at version 7. Its § 3
  units paragraph now places `images/` at the root, outside both units and with no unit row
  (`products/tracker18/docs/trail/sdd/cycle-6.md` § 5.1; SDD RN-30). SDD RN-30 says the two records
  "will agree once that item is folded". QC-1's restatement therefore traces to that paragraph as well
  as to ADR-0002. This is check 3: the answer agrees with the settled SDD, and it would contradict the
  SDD if it placed the folder any other way.

  *Addition 2, the root listing test.* The test does not name `images/`, and no new test is written.
  The reason has two parts, and I read both in the code. `test_the_top_level_parts_are_the_five_the_sdd_names`
  (`tests/architecture/test_shapes.py`) compares the parts the source walk finds with the six names.
  The walk (`tests/conftest.py`, `_SKIPPED_ROOT_FOLDERS`) skips only `tests`, `.behave` and `.venv` at
  the root. So a Python module placed under `images/` would show up as a part named `images`, and the
  test would fail. That already enforces the one boundary that matters: `images/` holds no Python. The
  build definitions are read by `tests/architecture/test_image_definitions.py`.
  `test_exactly_two_definitions_are_committed` fails unless the tree holds exactly two of them, and
  `test_a_tree_with_no_definition_fails_each_check` fails when it holds none. QC-1's *verified by*
  should say this. A test that named the folder would add no catch.

  *Addition 3, the shell file.* This is the consequence of an upstream move that the draft did not
  follow. The project card's `Languages:` line now reads `Python, JavaScript, Shell`
  (`system/projects/tracker18/project.md`, line 14). Under the language registry, the shell packet
  therefore governs `images/build.sh`. The packet names two gates, parse (`bash -n <path>`) and suite
  (`<CORE>/doctrine/engineering/languages/shell/quality_gates.md` § The two gates). § 9's *Outside the
  layers* bullet names only the Python packet's compile and suite gates. It gains one sentence: the
  shell packet's parse gate, `bash -n images/build.sh`, applies to the one shell file, the way the
  Python compile gate applies to the Python. Like that gate, it takes no § 10 row, and it is not added
  to the card's `Test command:`. That matches SDD RN-30, which added no shell parse to the card.

  *Check 4, the failure paths.*
  - **Empty or absent:** QC-1 says the root "may" hold `images/`, as it says of `.behave/`, so a copy
    without the folder still meets it.
  - **Stale:** the draft says "the two image build definitions". Two is right while ADR-0008 names two
    images, and a third image would be a change to ADR-0008 first. `test_exactly_two_definitions_are_committed`
    fails before QC-1 could go stale unnoticed.
  - **Not covered:** a file under `images/` that is neither Python nor a build definition, such as a
    stray script in another language, fails no test. That stays a review at `development-design` for a
    change under `images/`. This is the one case the answer leaves to review, and it is named here so
    no reader thinks a test covers it.

  *Nothing else moves.* No record moves. ADR-0008 names the build definitions without a path, so it
  stays true. QC-74 and QC-87 already say "the two image build definitions" and need no change. § 10
  gains no row.

  *What would have changed the verdict.* If the root listing test had skipped every folder but the six
  parts, `images/` could have held Python unseen. I would then have asked for the test to name the
  folder. It does not skip them, so I did not.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
