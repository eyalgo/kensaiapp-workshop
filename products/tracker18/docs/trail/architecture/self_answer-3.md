# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 2
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:** Selenium Manager's source on SeleniumHQ/selenium `trunk`, `rust/src/files.rs`,
  read 2026-11-17. `default_cache_folder` still joins `.cache/selenium` to the home folder and reads
  no `XDG_CACHE_HOME`. The corrected tool line in § 1.1's answer rests on that. The other source
  facts the answer uses (`SE_CACHE_PATH` moves the cache, the bindings pass the test's environment
  through, `se-config.toml` outranks the `SE_` variables) were read at their source earlier today by
  `self_answer-2.md`. I did not read them again, because nothing they rest on has moved since.

## Items worked

None this run.

## Left for the owner

### 1.1 — Under the gate tool on your Mac, the end-to-end tests in Chrome, Edge and Firefox look set to fail before they start. How should that be resolved?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** left for the owner
- **Why:** This is the third answer round on this item, and nothing it depends on has moved. The
  pinned core's `empty_home.py` is still version 1.1.0. Its `toolchain_dirs` still carries
  Playwright's browser folder and no Selenium setting, and the instance's own copy of core matches
  it. The testing rule's section reads as it did. Your own settings file sets no `SE_` variable, so
  the stopgap below has not been put in place either.

  None of the three ways out lands in these records. (b) lands in the CTO's SDD and (c) in the CTO's
  SRS. (a), the one I would take, lands in shared core: a tool and a doctrine statement. Doctrine is
  yours, and no role may override it (`<CORE>/roles/CROSS_ROLE.md` § 3). There is also a ground I can
  name and cannot see. This instance's core is a copy of the public KensaiApp, so only you know
  whether the change should be made there and pulled in, or held here. No companion template exists
  for a core file, so I cannot raise the change through one. A finding already holds the tool's side
  (`docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md`).

  The item is one question, not two. What ADR-0005 and § 9 should say follows from whichever way
  out you pick, so it cannot be answered on its own and it does not split.

  **One thing this round adds: these rounds cannot close the item.** Each answer round leaves it
  for you, and each `product-architecture` run after it has no answer to fold. The records stay at
  version 2 with this item open until you fill the slot. That costs the chain nothing, because an
  open item blocks no later step. But a fourth round would only repeat this one. The call is
  waiting on you.

  **The item's text is out of date in one place.** It sends you to `self_answer-1.md` § 1.1 for the
  answer last round would have given. `self_answer-2.md` § 1.1 corrected that answer's tool line,
  and this report carries the corrected one. Updating that pointer is `product-architecture`'s job
  when it next folds, so I have left the item as it is.
- **The answer I would have given:** **(a), as `self_answer-2.md` gave it, unchanged.** Read this
  one, not `self_answer-1.md`'s.

  1. **The tool.** Add `"SE_CACHE_PATH": home / ".cache" / "selenium"` to `toolchain_dirs` in
     `<CORE>/tools/empty_home.py`, beside `PLAYWRIGHT_BROWSERS_PATH`. The path is the home folder's
     `.cache`, not `XDG_CACHE_HOME`, because Selenium Manager never reads `XDG_CACHE_HOME`
     (re-read above). A caller's own `SE_CACHE_PATH` still wins, as every entry's does. The gate tool
     sets the empty home's variables and passes every other one through (`<CORE>/tools/gate_suite.py`
     version 2.0.1, `mac_argv`), so the setting reaches the suite.
  2. **The rule.** Write the exception into `<CORE>/doctrine/engineering/testing_doctrine.md`
     § *A test reads nothing of the machine it runs on*, for the end-to-end layer only. An end-to-end
     test may drive a browser installed on the machine where the product's requirements name the
     released browser, and that browser's driver cache is a toolchain folder, carried across as
     Playwright's is. The house already lets Playwright through without saying so. Unless the
     section says it, the next product to drive a real browser meets this same question.

  **Why not (b) or (c).** Keeping the drivers inside the copy was ruled out by your addition to the
  SDD (`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.1). Moving the cache somewhere outside the
  home only gets past the guard and leaves the rule broken. NFR-11's released browser is your own
  confirmed call (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6).

  **Failure paths**, as last round gave them:
  - *Empty:* on a fresh machine each leg fails and names the fetch command. That reads as the setup
    failure it is.
  - *Stale:* a browser that updates itself leaves its cached driver behind until the fetch runs
    again (SDD § 11 R-4). Separately, an `offline = false` in the cache's `se-config.toml` would beat
    the harness's `SE_OFFLINE`, and carrying the cache carries that file too. When the records fold
    your answer, ADR-0005's line on the offline switch should name this.
  - *Concurrent:* two gates only read the cache. A fetch running during a gate could leave a
    half-written driver. Not measured.
  - *Refused:* if you decline the core change, a stopgap needs no edit to core. Set `SE_CACHE_PATH`
    to the absolute path of your home folder's `.cache/selenium` in your settings file, which every
    shell loads, and the gate passes it through. It is not declared anywhere, so a launch that does
    not load that file loses it. I would not rely on it beyond the first change.
  - Safari's leg is untouched by all of this, because its driver ships with macOS. Whether it runs
    under an empty home has not been measured.

  **What the records owe once you decide.** With (a), the paragraph on the tension in ADR-0005 and
  the § 9 bullet that calls it unresolved become a statement that the gate carries the cache, and the
  core change closes the finding. With (b) or (c), the change starts in the SDD or the SRS, and the
  records follow.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
