# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** None outside this repository. The answer rests on shared core as pinned for
  this run. I read it at the source and did not take it from the records: `<CORE>/tools/empty_home.py`
  `__version__` 1.2.0, whose `toolchain_dirs` sets `SE_CACHE_PATH` to the home folder's
  `.cache/selenium`, and whose opening docstring names Selenium Manager. `<CORE>/tools/gate_suite.py`
  2.0.1, which imports `empty_home` and builds the suite's home from `empty_home.changes`.
  `<CORE>/doctrine/engineering/testing_doctrine.md` version 2.12.0, § *A test reads nothing of the
  machine it runs on*, the paragraph "One exception, for the end-to-end layer — the owner's call,
  2026-11-17". The product-side facts come from `products/tracker18/tests/e2e/`, which holds only
  `fetch_drivers.py`, and from the project card's `Test command:`, which runs
  `pytest products/tracker18/tests/` alone.

## Items worked

### 3.1 — Both records still say the gate tool carries no Selenium driver cache, and it now does

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** I answered it. Correct the constraint set in place, and leave the decision record exactly
  as it stands.

  **The item's facts hold.** In the pinned core, `empty_home.py` is version 1.2.0, and its
  `toolchain_dirs` sets `SE_CACHE_PATH` to `home / ".cache" / "selenium"`. `gate_suite.py` builds the
  suite's environment from `empty_home.changes`, which passes those directories through, so the gate
  now carries the driver cache across. `testing_doctrine.md` 2.12.0 states the end-to-end exception
  as the owner's call of 2026-11-17. It allows driving a browser installed on the machine where the
  requirements name the released browser, and it calls the driver folder toolchain. ADR-0005 line 90
  ("As read on 2026-11-17 neither has landed") and NFDR § 9 lines 479–482 and 505–508 ("Until the
  tool's lands, the gate … fails the Chrome, Edge and Firefox legs") describe a state that has since
  ended.

  **Seat (check 1).** The item belongs to these records. The edit lands in `nfdr.md`. It commits
  nothing to a person or an outside party, and the owner already made the call it reports on, option
  (a) in `trail/architecture/cycle-2.md` § 1.1. It corrects a fact that is now false, so it does not
  widen the document, and § *A widening item waits until it occurs* does not apply.

  **Where the correction goes (checks 2 and 3).** The item names both records. The decision log is
  append-only, though. `product-architecture`'s SKILL.md § *The files and the loop* says an Accepted
  record "is never rewritten", and that the only line that ever changes is its Status line, on
  supersession. ADR-0005 is Accepted. A superseding record would also be wrong, because nothing was
  reversed. The decision, the alternatives and the dependence all stand, and a new record that
  repeats ADR-0005 with one paragraph changed fails the significance test. The ADR's sentence is
  also dated ("As read on 2026-11-17", "version 1.1.0"), so it stays true as history. Its Dependence
  bullet on the gate tool's empty home now reads as a dependence that is met. It still says what a
  core change that drops the entry would un-make, which is the stale case below. The current state
  goes where the lifecycle allows it, the NFDR, which is revised in place under provenance. The PM's
  own concern is what a delivery-tier design reads, and that design checks against the NFDR. I
  narrowed the PM's "both records" to the one record that may change, and that is the main thing
  this answer adds to the item.

  **What the fold writes.**
  1. In the § 9 layer-5 bullet, replace "Both are changes to shared core. Until the tool's lands …
     not the change's" with the dated reading: both halves are in the pinned core as read on
     2026-11-19, at the versions above. Then say what a missing-driver failure under the gate means
     now. Either the drivers were never fetched on that machine, or a browser updated past its cached
     driver (SDD § 11 R-4). Both come from the operator's installs, as a missing browser failing its
     leg does (QC-82), and neither is the change's or the gate tool's. Keep the finding's citation as
     the record of the gap. Add one sentence saying that ADR-0005's Consequences read the core as it
     stood on 2026-11-17 and that this bullet is the current reading. That points a cold reader of
     the ADR at the NFDR.
  2. In the § 9 `motion.js` bullet, replace the last sentence. Every leg can now catch a parse error
     under the gate. Whether any leg runs green under the gate's empty home, Safari's included, has
     not been measured, because `tests/e2e/` holds no test yet and the card's `Test command:` does not
     run it (§ 10's preamble). The old sentence's "whether Safari's leg runs under the gate's empty
     home has not been measured" stays true and widens to all four legs.
  3. The Review Notes that record the not-landed state, RN-8, RN-11 and RN-12, stay as history, as
     earlier folds kept RN-15 to RN-18 and RN-21 (RN-22, RN-23). A new Review Note records this fold.
     § 10 gains no row.

  **What the records do not take.** The item's measurement that this Mac has Chrome and Safari but
  no Edge or Firefox is a fact about one machine on one day. QC-82 already holds the rule that covers
  it, so the records gain no sentence about it. The item's `Tracked by:` line names a journey seed.
  The fold cites it nowhere, because the definition set never names the journey
  (`setting_up_a_project.md` § *The definition set never names the journey*).

  **Failure paths (check 4).**
  - *Stale:* the core moves again. A later pin that drops the entry un-makes the gate legs, and
    ADR-0005's Dependence bullet already says so. Dating the new § 9 sentence to 2026-11-19 and the
    versions read keeps it from becoming the next undated stale claim.
  - *Absent:* a driver is not in the cache. With `SE_OFFLINE` set, the leg fails and names the fetch
    command (ADR-0005, Offline). The rewritten bullet says this failure is the machine's setup.
  - *Explicit setting:* `toolchain_dirs` keeps a caller's own `SE_CACHE_PATH`. `fetch_drivers.py`
    runs in the same environment and fetches into the same place, so the two stay in step.
  - *A config file overriding the switch:* the cache's `se-config.toml` outranking `SE_OFFLINE` now
    reaches the gate too, because the cache comes along. ADR-0005 already names that case, and only
    the network-off run of AC-2 catches it. Nothing changes.
  - *Concurrent:* two gate runs read the same cache offline. This answer adds no new interaction.

  **What was close.** I nearly also reworded § 9's "Layer 5 reads two things of the machine", because
  the landed rule calls the driver folder toolchain, "not something the test reads". I left it,
  because the owner's own answer already called the cache "a toolchain folder", so the two framings
  agree. Rewording settled text that this item does not reach is the re-authoring a fold must not do.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
