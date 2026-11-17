# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 2
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - `https://www.selenium.dev/documentation/selenium_manager/`, read 2026-11-17. The page says the
    same things last round read there. The cache defaults to `~/.cache/selenium`, and
    `SE_CACHE_PATH`, `cache-path` in `se-config.toml` or `--cache-path` moves it. `SE_OFFLINE=true`
    turns off network requests and downloads. The bindings pass the test process's environment to
    Selenium Manager. `se-config.toml` sits in the cache's root, and a value in it is used before
    the same value from the environment. The page does not say whether the default follows
    `XDG_CACHE_HOME`.
  - Selenium Manager's source on SeleniumHQ/selenium `trunk`, read 2026-11-17, to settle what the
    page leaves out. In `rust/src/files.rs`, `default_cache_folder` joins `.cache/selenium` to the
    home folder alone, on every system, and reads no `XDG_CACHE_HOME`. In `rust/src/config.rs`,
    `BooleanKey::get_value` takes a key from `se-config.toml` when the file has it, and reads the
    `SE_` variable only when it does not. § 1.1's answer rests on both facts. The first corrects the
    tool line last round suggested.

## Items worked

None this run.

## Left for the owner

### 1.1 — Under the gate tool on your Mac, the end-to-end tests in Chrome, Edge and Firefox look set to fail before they start. How should that be resolved?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** left for the owner
- **Why:** Nothing has changed since last round that would move this call to me. The pinned core's
  `empty_home.py` is still version 1.1.0 and still carries no Selenium setting, and the testing
  rule's section reads as it did. None of the three ways out lands in these records. (b) lands in
  the CTO's SDD and (c) in the CTO's SRS. (a), the one I would take, lands in shared core, in a tool
  and in a doctrine statement. Doctrine is the owner's, and no role may override it
  (`<CORE>/roles/CROSS_ROLE.md` § 3). There is also a ground I can name and cannot see. This
  instance's core is a copy of the public KensaiApp, so only you know whether the change should be
  made upstream and pulled in, or held here. No companion template exists for a core file, so I
  cannot raise the change upstream through one. The item is one question, not two. The records'
  half (what ADR-0005 and § 9 say) follows whichever way out you pick and cannot be answered on its
  own, so it does not split. The slot stays open.

  The item's text still holds at its sources. `~/.cache/selenium` is the cache, the gate carries
  Playwright's folder across and not Selenium's, and the repository still tracks no CI, so a gate
  runs on your Mac (`nfdr.md` § 8; `.github/` holds three issue templates). One pointer in it will
  go stale. The item sends you to `self_answer-1.md` § 1.1 for the suggested answer, and that
  answer's tool line is wrong in one case (below). The item's wording is `product-architecture`'s
  to update when it folds, so I have not changed it.
- **The answer I would have given:** **(a), as last round said, with one correction to the tool
  line and two failure paths it missed.** Read this answer, not `self_answer-1.md` § 1.1's, if you
  take (a).

  1. **The tool, corrected.** Add `"SE_CACHE_PATH": home / ".cache" / "selenium"` to
     `toolchain_dirs` in `<CORE>/tools/empty_home.py`, beside `PLAYWRIGHT_BROWSERS_PATH`. Last round
     wrote `cache / "selenium"`, where `cache` is your `XDG_CACHE_HOME` when it is set. Selenium
     Manager never reads `XDG_CACHE_HOME`. It keeps its drivers under the home folder's `.cache`,
     on macOS too, not under `~/Library/Caches` (`rust/src/files.rs`, `default_cache_folder`). On a
     machine where `XDG_CACHE_HOME` points elsewhere, last round's line would aim the gate at a
     folder Selenium never wrote, and the three legs would still fail with "driver missing". The
     path is the same on every system, so it needs no per-system helper like Playwright's. Your own
     `SE_CACHE_PATH` still wins, as every entry's does. The gate tool replaces only `HOME`,
     `USERPROFILE` and the `XDG_*` folders and passes every other variable through
     (`<CORE>/tools/gate_suite.py`, `mac_argv`), and the bindings pass the test's environment to
     Selenium Manager, so the setting reaches it.
  2. **The rule, unchanged from last round.** Write the exception into `testing_doctrine.md`
     § *A test reads nothing of the machine it runs on*, for the end-to-end layer only: an
     end-to-end test may drive a browser installed on the machine where the product's requirements
     name the released browser, and that browser's driver cache is a toolchain folder, carried as
     Playwright's is. The house already lets one end-to-end toolchain through without saying so.
     The second needs the sentence the first never got, or the next product to drive a real
     browser meets the same question.

  **Why not (b) or (c)** stands as last round gave it. Keeping the drivers inside the copy was ruled
  out by your addition to the SDD (`products/tracker18/docs/trail/sdd/cycle-1.md` § 2.1). Hiding
  the cache somewhere outside the home only gets past the guard and leaves the rule broken, and
  the commit-time check refuses a test that looks the home up. NFR-11's released browser is your
  own confirmed call (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6).

  **Failure paths.** Last round's stand: *empty* (a fresh machine fails each leg and names the
  fetch command), *stale* (a browser that updated itself leaves its driver behind until the fetch
  runs again, SDD § 11 R-4), and Safari's leg under an empty home, still not measured. Two are new,
  and both come from the source.

  - **Stale, through the carried folder.** Carrying the cache carries everything in its root, and
    `se-config.toml` sits there. A value in that file beats the same value from the environment
    (`rust/src/config.rs`, `BooleanKey::get_value`). So an `offline = false` in your
    `~/.cache/selenium/se-config.toml` would beat the `SE_OFFLINE` the harness sets, and a run with
    the network on could fetch. QC-76's walk checks that the harness sets the variable, not that
    Selenium obeys it, and only the network-off run of AC-2 would catch the fetch. This holds today
    outside the gate as well, and (a) only extends it to the gate. I would not reopen the records
    for it now. When `product-architecture` folds your answer to § 1.1, ADR-0005's dependence line
    on the offline switch should name it.
  - **Refused, the interim.** If you decline the core change, the stopgap from last round still
    works: set `SE_CACHE_PATH` to the cache's absolute path in your own settings file, which every
    shell loads, and the gate passes it through. Use the home folder's `.cache/selenium`, for the
    reason in part 1. It is undeclared and lost by any launch that does not load that file, so I
    would not rely on it past the first change.

  **What the records owe once you decide.** With (a), ADR-0005's paragraph on the tension and
  § 9's bullet that calls it unresolved become a statement that the gate carries the cache. The
  finding `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md` closes with
  the core change. With (b) or (c), the change starts at the SDD or the SRS, and the records follow.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
