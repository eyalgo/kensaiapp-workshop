# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 1
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:** `https://www.selenium.dev/documentation/selenium_manager/`, read 2026-11-17.
  It says Selenium Manager's cache defaults to `~/.cache/selenium` and is moved by `SE_CACHE_PATH`, by
  `cache-path` in `se-config.toml` or by `--cache-path`. It says `SE_OFFLINE=true` turns off network
  requests and downloads, and that the bindings pass the test process's environment to it. It does
  not say how offline mode treats a driver already in the cache, which ADR-0005 already names as a
  dependence. § 1.1's answer rests on the first fact.

## Items worked

### 2.1 — Carry tracker17's decision records and constraint set into tracker18 by reference

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The carry is right, and it is right for the reason the draft gives. tracker18's SRS, SDD
  and FDR each carry tracker17's documents by pinned reference, and the FDR's carry was confirmed on
  the same grounds (`products/tracker18/docs/trail/fdr/cycle-1.md` § 2.1). A constraint set that
  copied what the SDD carries would be the one document in the chain that did. The facts hold at
  their source. tracker17's index lists 16 records, 10 accepted and 6 superseded, so the draft's
  seven whole and three in part are exactly the accepted ten. tracker17's NFDR is Settled at version
  33 with 64 entries, so 55 carried entries follow from the nine restated. No commit has touched
  either since 2026-11-14.

  Two additions, each a case the draft does not reach.

  1. **Stale: the log's pin is a date.** ADR-0001 binds tracker17's records "as they stand ... on
     2026-11-17". The constraint set has a version to pin to; the log has none. A date leaves a
     reader to search the history, and a commit to tracker17's log later on 2026-11-17 would blur
     it. The last commit to touch `products/tracker17/docs/adr/` is `da7d9b4`, dated 2026-11-06.
     Naming it pins the log as exactly as version 33 pins the constraint set.
  2. **A carried check that is false in tracker18.** The carry rule reads a carried entry's check
     as tracker18's and its measured results as tracker17's. tracker17's QC-63 is carried and not
     restated, and its *verified by* says its layer-5 history tests prove "the build the pinned
     library installs, Chromium 158.0.8127.18 under `playwright==1.65.1`, and not the operator's
     current stable Chrome" (`products/tracker17/docs/nfdr.md`, line 157). tracker18's layer 5
     drives the four released browsers through Selenium (ADR-0005; § 9). Read under the carry rule,
     that sentence is a tracker18 check that is false. The fix I would take is one sentence in the
     carry rule: where a carried entry names the browser or the library its layer-5 check drives,
     that name is tracker17's measured result, and tracker18's layer 5 is § 9's. Restating QC-63
     would also work. The sentence is better because it covers any entry like QC-63 that a later
     reading finds, and I found only QC-63: the other Chromium and Playwright lines in tracker17's
     NFDR sit in QC-39, QC-40, § 9 or the Review Notes, and none of those carries.

  I was close to plain **confirmed**. The QC-63 sentence is what tipped it: a cold reader in a
  change's design step reads that check as binding.

### 2.2 — The one script, `motion.js`, gets no Node check — the four browsers test it

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right, but only half its argument carries the weight it puts on it.

  **The seat.** The item names the CTO, because the SDD's test tooling is the CTO's. Confirming
  moves nothing in the SDD. The SDD names three layers run by pytest and pins pytest, ruff, mypy
  and `selenium` and nothing else (SDD § 4 TS-1, RT-4), so "no Node" is the SDD read as it stands.
  Only an override would move the SDD, so the confirmation is answerable here. I considered raising
  a companion item asking the SDD to say "no Node gate" in so many words. I did not, because the
  SDD's silence contradicts nothing, and this answer, once folded, is what ADR-0003's reconstructed
  half traces to.

  **`node --test`: the reason holds.** The packet's runtime is "Node.js, with no browser runtime in
  scope" (`<CORE>/doctrine/engineering/languages/javascript/toolchain.md` § Runtime). Its suite
  command is the house's own workflow glob, `node --test '.claude/workflows/tests/*.test.js'`
  (`quality_gates.md` § The two gates). A Node test of a browser script would need a fake page, which
  means a JavaScript dependency the SDD does not pin.

  **`node --check`: the reason holds through one path only.** The draft says each browser parses
  the script on every end-to-end run. True, but a parse error does not fail a run by being parsed. A
  `motion.js` that fails to parse never runs, and by ADR-0003's own design every page is whole
  without it. So most end-to-end tests still pass. What catches the error is a test that relies on
  one of the script's eight jobs. The only one that does so in every browser, Firefox included, is
  QC-84's test that a pointer press leaves the pressed slab the only element carrying the departing
  mark (job 8). That is the addition: § 9 and ADR-0003's consequences should name that test as the
  parse catch, so a change that drops or narrows it knows it is removing the catch.

  **Failure paths.** *Absent:* while § 1.1 stays open, the Chrome, Edge and Firefox legs are
  expected to fail under the gate tool before they start. Safari's driver ships with macOS and is
  not in Selenium's cache, so the Safari leg is the only one left that could catch a parse error
  there. Whether it runs under the gate's empty home has not been measured. *Refused:* the catch
  reports a missing departing mark, not a syntax error with a line number. That diagnosis is slower
  but correct, and I accept it as an uncovered case rather than a reason for Node. A pinned
  pure-Python JavaScript parser at layer 6 would give a parse check with no Node. It would be a new
  test dependency, an SDD § 4 RT-4 change for the CTO, and the only thing that would have tipped me
  toward override.

### 2.3 — Behave scenarios reach tracker18 through the browser, by way of the starter's Playwright Chromium

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The call and the pick both stand. The correction is to what § 9 says follows from them.

  **The call.** `behave` follows the owner's first criterion of 2026-11-10 (product-architecture
  prompt, § the Behave call): a product this repository owns, with code, that a person uses. The
  card's `Test command:` is not `none`, so nothing on the card overrides it.

  **The way in.** `browser` is right. The `server` way in reaches pages over HTTP with no browser, so
  it sees words and controls but no motion, pause, theme-following or font. That is most of what
  tracker18 adds, so most surface changes would end in a no-reach record. The draft is also right
  that a Chromium-only Behave pass breaks no requirement: SRS NFR-11 binds the end-to-end layer, and
  Behave is layer 7.

  **The correction.** § 9 says layer 7 "has no producer: no stage writes scenarios and no `Test
  command:` runs them, so a failing scenario fails no gate", and that QA is not a step in this
  product's chain. Both are false once the card reads `**Behave:** behave`, and this answer is what
  makes the card read that. The chain's Stage 1a runs QA on every change whose spec reads
  `**Behaviour:** changing`, and QA writes and commits the change's scenarios as its red. The close
  runs `uv run --locked behave` over every scenario under `.behave`, whatever the spec says. It
  stops the change before its seal on any status but `passed`, on a report naming no scenario
  (`close-red`), and on no report at all (`behave-unavailable`). All of this is in
  `<CORE>/doctrine/flow/development_flow.md`: the stage table's row 1a, the paragraph on when Stage
  1a runs, and the paragraph on the close. Confirming `behave` therefore puts a Chromium-driven gate
  on every tracker18 change's seal. The records should say so, not the opposite.

  **What else follows.** The starter's README says `uv.lock` does not carry the browser, and that
  `uv run --locked playwright install chromium` must run once on each machine. That is a fifth
  browser beside the four, and § 9 should name it with the other setup steps. B-4 and QC-40 already
  cover the build it installs. *Absent:* the close runs Behave through `<CORE>/tools/behave_run.py`
  in the real environment, not under the gate tool's empty home, and the gate's empty home carries
  Playwright's browser folder anyway (`<CORE>/tools/empty_home.py`, `PLAYWRIGHT_BROWSERS_PATH`).
  Either way the Chromium is found once installed, and a machine without it stops the close with
  `behave-unavailable`, which is the honest failure. A Behave pass still says nothing about the
  four-browser bar, which only layer 5 holds, as the draft says.

  **The card.** The project card's `**Behave:**` line still carries both forms. Until it reads
  `behave`, every launch that names tracker18 and is not a definition run stops at the start check
  (`<CORE>/doctrine/setup/kensaiapp_structure.md`, the pin's start checks). That line is
  `product-card`'s to write, so the card is owed a run below.

## Left for the owner

### 1.1 — Under the gate tool on your Mac, the end-to-end tests in Chrome, Edge and Firefox look set to fail before they start. How should that be resolved?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** left for the owner
- **Why:** None of the three ways out lands in these records. Two of them, (b) and (c), land in the
  CTO's SDD and SRS. The one I would take, (a), lands in the shared core: a line in
  `<CORE>/tools/empty_home.py` and a statement in `<CORE>/doctrine/engineering/testing_doctrine.md`.
  Doctrine is the owner's, and no role may override it (`<CORE>/roles/CROSS_ROLE.md` § 3). There is
  also a ground I cannot see. This instance's core is a copy of the public KensaiApp core, and only
  you know whether a change to it should be made upstream and pulled in, or held here. No companion
  template exists for a core file, so the change cannot be raised upstream through one. The slot
  stays open.
- **The answer I would have given:** **(a), in two parts, and neither (b) nor (c).**

  1. **The tool.** Add `"SE_CACHE_PATH": cache / "selenium"` to `toolchain_dirs` in
     `<CORE>/tools/empty_home.py`, beside `PLAYWRIGHT_BROWSERS_PATH`. `cache` there is already the
     caller's `XDG_CACHE_HOME` or `~/.cache`, which is where Selenium Manager keeps its drivers by
     default, and a caller's own `SE_CACHE_PATH` wins as every entry's does. Selenium Manager honours
     `SE_CACHE_PATH`, and the bindings pass the test process's environment to it (Selenium Manager's
     page, re-read 2026-11-17). The gate tool replaces only `HOME`, `USERPROFILE` and the `XDG_*`
     folders and passes every other variable through (`<CORE>/tools/gate_suite.py`, `mac_argv`), so
     the setting reaches the suite. It is the same one-line repair the file already makes for
     Playwright, for the same reason its own opening gives: without it, "an end-to-end suite errors
     on every case for a reason that has nothing to do with the test".
  2. **The rule.** Write the exception into `testing_doctrine.md` § *A test reads nothing of the
     machine it runs on*, for the end-to-end layer only. An end-to-end test may drive a browser
     installed on the machine where the product's requirements name the released browser, and that
     browser's driver cache is a toolchain folder, carried as Playwright's is. The section already
     records that "the system's own tools" is checked by neither place. The house already holds one
     end-to-end toolchain as a working exception without saying so, so the second one needs the
     sentence the first never got. Without it, the next product to drive a real browser meets the
     same question again.

  **Why not (b).** Keeping the drivers inside the copy was ruled out when the SDD's companion was
  answered (`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.1, addition 2: the cache is the
  machine's, so a second copy fetches nothing). Keeping them in a machine folder outside the home,
  or having the harness find the real home, only gets past the guard. The rule would be just as
  broken, and the commit-time check refuses a test that looks the home up. (b) also leaves the
  installed-browser half of the rule untouched.

  **Why not (c).** NFR-11's "the released browser itself" is the owner's own confirmed call
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6). Going back to a fetched engine build would
  undo the reason ADR-0005 exists, and it would still rest on a home-folder cache carried by
  exception, which is just Playwright's case.

  **Failure paths for (a).** *Empty:* on a fresh machine with nothing fetched, each leg fails and
  names the fetch command (ADR-0005). That is a setup failure, and it reads as one. *Stale:* a
  browser that updates itself can leave its cached driver behind, and under the gate the leg then
  fails for a reason that is not the change (SDD § 11 R-4). (a) does not cover this. The cure stays
  re-running the fetch, and the release line QC-82 prints is how a reader tells the cause.
  *Concurrent:* two gates reading the cache offline at once only read it. A fetch running during a
  gate could leave a half-written driver; I have not measured whether Selenium Manager writes it in
  one step. *Refused:* if you decline the core change, an interim works with no edit to core. Set
  `SE_CACHE_PATH` to the cache's absolute path in your own settings file, and the gate tool passes
  it through as above. It is undeclared, though, and lost by any launch that does not load that
  file, so I would not rest on it beyond the first change. Safari's leg is untouched by all of this,
  because its driver ships with macOS. Whether Safari's leg runs under an empty `HOME` has not been
  measured.

  **What the records owe once you decide.** With (a), ADR-0005's paragraph on the tension and the
  § 9 bullet that calls it unresolved become a statement that the gate carries the cache, folded by
  `product-architecture`, and the finding
  `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md` is closed by the
  core change. With (b) or (c), the change starts at the SDD or the SRS, and the records follow.

## Skipped

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
- **system/projects/tracker18/project.md** — `<CORE>/launchers/product-card/launcher.sh tracker18`

## Companions opened

None this run.
