# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 3
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-18
- **Sources re-read:** uv's own audit command, at uv 0.11.14 on the owner's Mac. `uv audit --help`
  lists `--locked`, `--project`, `--ignore <ID>`, `--ignore-until-fixed <ID>` and
  `--service-format`, whose one value and default is `osv`. Running it prints "warning: `uv audit` is
  experimental and may change without warning". Run read-only from the product root, `uv audit
  --locked` exited 0 with "Found no known vulnerabilities and no adverse project statuses in 13
  packages". `uv audit --locked --project .behave` exited 0 with the same line for 16 packages.
  Neither run wrote a file: `git status --short --ignored` over the product printed nothing after
  them. The shared tool `security_bookkeeping.py normalise --from uv-audit` read both outputs and
  returned `[]`, exit 0.

## Items worked

### 3.1 — The NFDR names no dependency audit, so QC-40's advisory window has no command that checks it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** The NFDR should name an audit, and the audit should be `uv audit`, run by the security
  step on every change, not by the suite.

  *Whose it is.* The edit lands in `nfdr.md` § 2 QC-40 and § 10, the document answered here. It
  gives an obligation that already exists a command to check it, which is the Principal Architect's
  job (every constraint gets an enforcement surface). It adds no requirement: the obligation is
  `quality_defaults.md` § Dependencies, which tracker17 realized in its own NFDR without an SRS round
  (tracker17's NFDR RN-10, RN-18), and tracker18 restates it. The command installs nothing, because
  uv is already the suite's named prerequisite (`nfdr.md` § 2, B-4). So tracker17's reason for
  naming no audit, that installing one is a toolchain decision the NFDR does not make (tracker17's
  RN-10), does not apply. The audit sends the package names and versions in the two lock files to
  the OSV advisory service. The security step's `osv-scanner` already does that on every run, by the
  owner's ruling of 2026-11-06, so this exposes nothing new. I could name no ground I cannot see, so
  the item is not the owner's.

  *An occurrence is cited.* The item cites a measured failure: the carry's security report of
  2026-11-18 says "The dependency audit did not run: the NFDR names no dependency audit." So the item
  is not answered "not until it occurs".

  *The item's supporting text is partly wrong, and the gap is narrower than it says.* The item says
  the security review "ran `osv-scanner` in its place on that run only". It did not. The security
  skill runs `osv-scanner` on every run, "beside the NFDR's audit and never in place of it"
  (`development-security` SKILL.md, the scanners bullet, the owner's ruling of 2026-11-06). The
  carry's security report used the same wrong words, and that report is a sealed record, so it stays
  as written. So advisories against both lock files are already read at every change. Naming an
  audit still matters for three reasons:
  1. The floor asks for a machine check, and `dependency-repair` runs only the audit the NFDR names,
     never `osv-scanner` (`senior_engineer_repair_dependencies.md` § *The audit command is the
     product's, not yours*). With none named, that skill has nothing to run.
  2. Every security report on tracker18 carries a standing "the dependency audit did not run" line
     for the PM. That line says nothing about any change, and it hides a real failure to run.
  3. The floor itself, `quality_defaults.md` § Dependencies, says a known critical advisory is
     "verified by a machine check — the language packet's audit command, run as a gate". The Python
     packet names none (`quality_gates.md` § What is not installed). Its § What a product installs
     says a product's own decision outranks the packet, so the product names one.

  *Why `uv audit` and not `osv-scanner`, the item's example.* I treated the example as a lean and
  did not take it. `uv audit` reads `uv.lock` with the resolver that `uv sync --locked` installs
  from, so it audits exactly the set the suite runs on, the `dev` group included. It needs no tool
  that B-4 does not already name, while `osv-scanner` is a separate install named by nothing in the
  product. The shared bookkeeping tool reads its output by default (`normalise --from uv-audit`, its
  default value). And `osv-scanner` already runs on every security run, so naming it as the audit
  would make the NFDR's audit and the skill's own scanner the same command run twice. To be plain:
  both read the OSV database, so `uv audit` adds no second advisory source. What it adds is an audit
  the NFDR names, which the two skills then run.

  *Why not "held by review alone".* A command exists and runs clean today on both lock files (see
  Sources re-read). Leaving QC-40 to review keeps the three costs above, for nothing.

  *Where it is gated, and why not the suite.* The row is gated at `development-security`, which runs
  the NFDR's audit on every change by its own design. It is not in the suite, for three reasons. The
  audit needs the network, and the suite runs network-off for SRS AC-2, while QC-76 says no test
  fetches. Its result changes when the advisory database changes and the code has not, so a suite
  gate would fail a change for something it did not do (the Rust packet's `quality_gates.md`
  § *Dependency advisories*, the house's one precedent, gates `cargo audit` at release for this
  reason). And the suite is the card's `Test command:`, which this document does not write.

  *What the fold changes, and what it leaves alone.* QC-40's *verified by* names the two commands
  and the security step, before the review moments. Its text says an audit now exists, in place of
  the carried "no audit command exists for this product". QC-40 is restated, so its text governs the
  carried sentence. § 10 gains the QC-40 row, and QC-40 comes off the closing line "… are review
  gates and have no row". The 30-day window, the rule for choosing a version, the dated-exception
  path, both review moments and "No command can measure a window" all stay as they are: the audit
  reads advisories, not how long they have been open. No record moves. ADR-0005's dependence on uv
  is not widened, because uv is already B-4's prerequisite.

  *Settled things checked against.* B-4 names uv as a prerequisite that no lock file names, and that
  stays true. The audit's `--locked` asserts the lock file will not change, which agrees with QC-39's
  `uv lock --check`. § 10's preamble says a command that runs a test dependency is typed through `uv
  run`. `uv audit` runs no test dependency, so it is typed bare. § 10 already has gates other than
  the suite (`development-design`, `development-implementation`), so `development-security` is a new
  value of a kind it already holds.

  *The failure paths:*
  - **Empty.** With `.behave/` absent, only the first command runs, as QC-39's own rows say "where
    present".
  - **Absent.** A uv too old to have `audit`, or no network, means the command cannot run. The
    security skill then reports "did not run" and why, for the PM, and does not stop. That is the
    same outcome as today, but with a reason instead of "names none".
  - **Stale.** `uv audit` says it is experimental and may change without warning. If its output
    format changes, `normalise` refuses it, and the run is reported as one that did not run. Naming
    a uv version is not this answer's to do: B-4 pins none.
  - **Not covered: between changes.** An advisory published while no change runs is read at the
    next change's security step, and not before. tracker17's QC-40 recorded its package feed as
    down on 2026-10-29. Because the audit is not in the suite, `main` never turns red on its own
    from an advisory, so `dependency-repair` is never started by one. QC-40's own sentence that a
    stretch with no review leaves the packages unwatched still holds.
  - **Refused.** For an advisory the product does not reach, the security skill writes an exception
    to its default record, `checks/deps/advisory_exceptions.toml`, because the NFDR has no *Advisory
    exception record* line. `uv audit` takes exceptions as `--ignore <ID>` on its command line and
    reads no file. So the first exception will be reported as one the audit does not read ("wire the
    audit to honor the exception record"). The fold may name the record and how the command reads
    it, or leave that until the first exception exists. No advisory is open today, so nothing waits
    on it.
  - **Not covered: browsers.** The audit does not reach the Chromium build that `.behave/`'s
    Playwright installs, or the four end-to-end browsers. QC-40's vendor-release comparison at
    review stays their only check.

  *What would have changed the verdict.* If the audit needed a new install, or sent anything beyond
  public package names and versions, the choice of tool would have gone to the owner. Neither is the
  case.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
