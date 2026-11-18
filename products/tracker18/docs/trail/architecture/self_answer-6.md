# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 4
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  test file, the NFDR, the SDD, the SRS, the earlier trail rounds and the pinned core's
  `testing_doctrine.md` were all read where they are.

## Items worked

### 3.1 — § 9 names layer 5 as the only test that reads the machine, and the fresh-clone test reads it too

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** § 9 should get the bullet the PM asks for, with three corrections and with one thing it
  must not say.

  *Whose it is.* The edit lands in `nfdr.md` § 9, the document answered here. Saying what a product's
  tests read of the machine is part of the test-strategy realization, which this seat owns. The
  bullet commits nothing to anyone. So the item is mine to answer. Its "If a document has to be
  written" field is a drafted line, so I weighed it as a draft rather than answering from scratch.

  *An occurrence is cited.* The item names the test, `tests/integration/test_fresh_clone.py`, and it
  is in the tree. It is also a correction more than a widening: § 9 tells the reader what reads the
  machine, and the list is now incomplete. So the item is not answered "not until it occurs".

  *What the draft gets right, measured against the test file.* The test clones the repository at the
  commit the checkout is on (`_clone`: `git clone --no-checkout`, then `git checkout` of
  `rev-parse HEAD`). It runs the README's commands as one `/bin/sh -c` script, with standard input at
  end of file, in a session of its own. It uses the fixed address from `main.ADDRESS`, `8018`, and
  checks it first (`address_finding`, before anything is made). A finding there ends the run, and the
  test asserts `run.findings == []`, so it fails rather than skips. Without `git` or a Git repository,
  `_git_output` raises and the test errors, which is a failure and not a skip. That is the same
  prerequisite as QC-47, which carries from tracker17 with the owner's "fails rather than skips"
  (tracker17's NFDR QC-47 and RN-28).

  *What the draft gets wrong, so the bullet should say it differently.*
  1. The draft says `PATH` holds "`python3`'s directory". It does not. `commands_environment` makes a
     `bin` folder in the scratch directory holding one link named `python3`, then adds whichever of
     `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin` exist. That is deliberate: `python3`'s own folder
     could hold uv, and the test checks that the README's commands need no uv. `HOME` is an empty
     folder the test makes. The bullet should state the environment as it is built.
  2. The draft does not say what is cloned. It is the commit, not the working tree. Run before a
     commit, the test checks the last commit's README and code, not the edit in hand. That is the
     *stale* case of check 4. It matters to the delivery tier, whose red-then-green runs the suite
     before each commit, so the bullet should name it.
  3. The draft puts the test "beside layer 5", where § 9 says "The owner accepted both as the
     end-to-end layer's exception". The fresh-clone test reads two things
     `testing_doctrine.md` § *A test reads nothing of the machine it runs on* forbids: "a commit of
     the repository's history", and "the system's own tools", whose remedy, "the test fakes every
     process the code starts", it does not take. The owner's acceptance was asked and given for the
     end-to-end layer only (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1, answer
     "A"). If the new bullet sat under that sentence, it would claim an acceptance nobody gave. So the
     bullet names these two reads as what the rule forbids, and says that whether they are accepted
     is open. That is item 2.1, raised under `## Raised on this document` below.

  *The failure paths.* Empty: a README with no clone block, or two, fails `part_three_findings`, and
  the test says so. Absent: no `git`, no repository, or a copy unpacked from `git archive` makes the
  test error, as QC-47's does. I did not measure a shallow clone. It carries the commit the checkout
  is on, so the test should still run there, but I am not claiming that. Stale: the committed-commit
  point above. Concurrent: the address check fails the test when anything answers at
  `127.0.0.1:8018`. That includes the operator's own tracker18 left running, and a second suite run
  at once, for example two change worktrees gated together. The bullet should say so, because a cold
  reader would otherwise read that failure as the README broken. Refused: nothing here is refused by
  a person.

  *What the bullet does not need.* No § 10 row: the test checks SRS FR-4 and C-7, behaviour, and
  verifies no QC. No record moves. I looked for an upstream line that decided the test, and there is
  none. SDD § 6 `first-board` verifies the setup instructions by its *Artifact* line and the owner's
  run-through, so the test is a delivery-tier choice, and § 9 only records what it reads.

  I was close to *answered*. The item is in § 3, which carries no draft by its template. What tipped
  it is that the item does carry a drafted line, and the answer keeps most of it. If the owner
  overrides item 2.1 and the test leaves the suite, this bullet narrows to whatever stays in it, and
  that is the fold's to write once 2.1 is answered.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.1 — The fresh-clone test reads two things the house testing rule forbids, and no one has accepted them as an exception

- **What the document is owed:** § 9 has to say whether the fresh-clone test's two forbidden reads,
  a commit of the repository's history and the system's own tools, are the owner's accepted
  exception, as layer 5's are. If they are not, the test changes and § 9 names what remains.
- **Why it is worth a cycle:** it meets the prompt's third ground, *It contradicts a document it must
  agree with*. § 9 says of itself that where it and `testing_doctrine.md` disagree, "this table is
  the copy and is wrong". The product now holds a test that breaks that doctrine's
  § *A test reads nothing of the machine it runs on*, and the doctrine names no exception for it.
  Neither place that checks the rule catches it. The commit-time check reads only a literal commit
  ID handed to git, and this test reads the commit the checkout is on when it runs, so the check
  passes it. Nothing checks the system's own tools at all (the doctrine's own table). So
  nothing but this item will bring it to a person. The call is the owner's because doctrine is the
  owner's (`<CORE>/roles/CROSS_ROLE.md` § 3, "role-level override of doctrine is not permitted"),
  and layer 5's exception was put to the owner for the same reason
  (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). The item carries this run's lean,
  so it sits in *choices to confirm*, with its slot left for the next round. The lean is to accept
  the two reads for this one test, failing rather than skipping, as the owner did for QC-47's `git`.
  The reason is that the doctrine's remedies cannot check what the test exists to check: the README's
  commands, typed by a stranger in a fresh clone. The override the item spells out is to move the
  test to an owner-run check beside `tests/timed_run.py`, or delete it.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
