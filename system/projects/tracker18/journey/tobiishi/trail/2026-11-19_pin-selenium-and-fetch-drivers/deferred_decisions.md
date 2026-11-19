# Deferred Decisions — pin-selenium-and-fetch-drivers

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design, Step 7);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design Pre-flight, development-plan Step 2, development-implementation Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## The end-to-end harness — record gap, handed on by development-specs (2026-11-19)
**Record:** ADR-0005, *Offline* and *Every browser, every test*. NFDR QC-76, the walk's half that fails when the harness module that creates drivers does not set `SE_OFFLINE` before its first driver. NFDR QC-82, a missing browser fails its leg and every run prints one release line per browser. SDD § 6 S-1 *Artifact*, "the end-to-end harness sets `SE_OFFLINE` for its own process".
**Product today:** `tests/e2e/` holds only `.gitkeep` (`git ls-files tests/e2e` at `62a82ec3`). No module creates a driver, sets `SE_OFFLINE` or runs a leg. `pytest tests/e2e/` reports no tests ran and exits 5.
**Why not this change:** the request rules it out: "The harness, the release lines, the Test command edit, the README text and the later seeds' work stay out." This change adds `fetch_drivers.py` and the pin only. QC-76's import half, which binds `fetch_drivers.py`, is in the spec as CP-483.
**Owner:** none — for shukuba-refine
**Status:** open

## The README's test section — record gap, handed on by development-specs (2026-11-19)
**Record:** SDD § 4 RT-4 and § 6 S-1 *Artifact*: the setup instructions' test section gives `uv sync --locked`, `uv run python tests/e2e/fetch_drivers.py`, `uv run pytest tests/` and `uv run pytest tests/e2e/`. It also says the driver cache is the machine's, under `~/.cache/selenium`, so a second copy on the same machine fetches nothing and a fresh machine fetches once. It names `safaridriver --enable` on a Mac, the four browsers with Edge as one the owner installs, and the Linux systems with the rule, date and vendor pages they come from.
**Product today:** `README.md` names none of these. `tests/integration/test_start.py:410–419` (`ABSENT_FROM_THE_README`) lists `Chrome`, `Edge`, `Firefox`, `Safari` and `Selenium` among the words the README must not hold, and `test_the_readme_holds_only_what_exists_now` passes at `62a82ec3`.
**Why not this change:** the request rules it out: "the README text … stay out".
**Owner:** none — for shukuba-refine
**Status:** open
