# Change Design — a dated note on the Chromium build the `.behave/` pin installs

**Date:** 2026-11-19
**Category:** nfdr
**Behaviour:** preserving
**Publishes text:** no
<!-- A preserving change adds no words to the product. The note is a project working record read by the next station, not text the product puts in front of a person. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## 1. Change Summary

The change adds one dated working note,
`system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md`, to the project's records
(`<CORE>/doctrine/setup/kensaiapp_structure.md` § 2). The note says which Chromium build
`playwright==1.65.1` installs, and which Playwright release is the lowest whose Chromium carries
both the 2026-11-11 and the 2026-11-17 Chrome Stable Critical fixes. Each figure comes from the
vendor's own release feed. No module moves and no symbol changes. No file under the product's
directory changes, so its behaviour and its whole import surface stay as they are.

---

## 2. Blast Radius

No transitive blast radius — public surfaces are unchanged, so no importing module is affected.

| Module | Status | What changes (file location only) |
|---|---|---|
| `domain/` | Unchanged | — |
| `application/` | Unchanged | — |
| `persistence/` | Unchanged | — |
| `web/` | Unchanged | — |
| `web/surface/` | Unchanged | — |
| `main.py`, `errors.py` | Unchanged | — |
| `tests/` | Unchanged | — |
| `.behave/` (manifest, lock, scenarios) | Unchanged | — byte-identical to the base `62cf923` (spec Invariant) |
| `system/projects/tracker18/docs/` (outside the product) | One file added | `<YYYY-MM-DD>_behave-browser-build.md`, the date being the day the feed is read |

The parts table (`docs/SDD.md` § 3) places nothing here. The note is a project record outside the
product root, it is not code, and it holds no logic any part owns.

---

## 3. Layout Plan

No module relocates. The layout this change fixes is one file's place and its contents, and the spec
already names both (Structural Goal). This design adds only the order of the sections, so the next
station finds its target first.

### `system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md`

- **Name:** the date is the day the vendor feeds are read, in `YYYY-MM-DD` form. It is the same
  date as point 3 inside the note. Before the change, no file in the folder ends in
  `_behave-browser-build.md`.
- **Sections, in this order:**

  | Section | Holds | Spec point |
  |---|---|---|
  | The answer | One or two sentences: the target release for the next station, with its Chromium build. Or "no Playwright release carries both", with the newest release checked and its build | 2 |
  | What the pin installs today | The full four-part Chromium version `playwright==1.65.1` installs, with the vendor-feed URL and the quoted line | 1 |
  | The lowest release that carries both fixes | The release, its four-part Chromium build, the Playwright feed line (URL and quote) for that build, and the Chrome Stable release lines (URL and quote) that show both the 2026-11-11 and the 2026-11-17 Critical sets are in that build. Or the "none" outcome, with the newest release checked and its build | 2 |
  | The owner's call | Only where the answer is "none": a request to the owner for the QC-40 dated exception, named as the owner's call, with the date it is due (2026-12-11, 30 days from the 2026-11-11 advisories). The note does not grant, take or record the exception. Where a release carries both, the section is left out | 4 |
  | Read on | The date the feeds were read, and each feed's URL | 3 |

- **What the note names nowhere:** a home folder, a login name, a repository's `<owner>/<name>`
  address (`<CORE>/doctrine/governance/records_name_no_machine.md`). A vendor URL may be quoted.

Sub-jobs are independent. There is **no build sequence**: the change is one file.

---

## 4. Code Strategy

| Module | Hint |
|---|---|
| the note | **Which build a release installs.** Playwright's own feed answers this: the release notes of the Python package, which list its browser versions, and the `browsers.json` shipped inside that release's wheel, which gives the build number. Reading the wheel from PyPI needs no browser installed. Where a browser is installed to confirm the build (`chrome --version` on the installed binary), the install runs in a disposable copy made with `mktemp -d` (`<CORE>/roles/CROSS_ROLE.md` § *Every seat*), with Playwright's browser folder pointed at the scratch through `PLAYWRIGHT_BROWSERS_PATH`. That way, the machine's shared Playwright cache and the four end-to-end browsers stay as they were. **Whether a build carries a fix.** A higher version number is not evidence on its own: a 158 build cut before 2026-11-11 need not carry a fix that landed on the 157 line that day. A build carries a Critical set when a Chrome release line names that build, or an earlier build on the same branch, as the release that fixes the set. The 2026-11-17 Stable Channel Update for Desktop names 158.0.8127.36 for its six Critical fixes. Read the Chrome posts that follow it for a line showing the 2026-11-11 set on the 158 branch. The ChromeOS post of 2026-11-18 lists both sets at browser 158.0.8127.65, for example. Where no line shows a build carries a set, the note says the vendor does not say, and treats the build as not carrying that set. |

---

## 5. Test Continuity

No new-behaviour tests — this change introduces none. The existing suite is the characterization
contract and passes unchanged. The spec measured it on the tree this change produces:
`3473 passed, 2 skipped`.

| Affected public surface | Existing coverage | Characterization test to add? |
|---|---|---|
| none — no file under the product's directory changes | the whole suite, through the card's `Test command:` | No |

No test additions — the existing suite is the characterization contract. The spec's Invariants that
no test pins are checked by a command, not a test, and each has its check:

| Invariant | Check |
|---|---|
| The pin and the lock are byte-identical | `git diff --exit-code 62cf923 -- products/tracker18/.behave/` exits 0 on the branch |
| One note, and nothing else, outside the change folder | `git diff --name-status 62cf923 -- . ':!system/projects/tracker18/journey/tobiishi/2026-11-19_behave-browser-build-note/'` lists one `A` line, the note |
| No product file changes | `git diff --exit-code 62cf923 -- products/tracker18/` exits 0 |
| The main checkout is left as it was | the run's `git status --porcelain` on the product's main checkout reads the same before and after the measurement |
| QC-40's audits | `development-security` runs both `uv audit --locked` commands, as the spec says |

---

## Records this change makes false

None — read `docs/adr/` (ADR-0001 to ADR-0007), `docs/nfdr.md` (§ 1.2, § 2 QC-39 and QC-40, § 9,
§ 10), `docs/fdr.md`, and `docs/SDD.md` § 3. Nothing in them goes false. The change moves no pin,
and adds nothing to the product. Where the note's reading differs from a record's "Chromium
158.0.8127.18" line, the note shows that the record was already wrong. It does not make the record
false. The spec leaves such a record unedited (Out of Scope), and the route's refine takes it up.

---

## Architect Review Notes

- **The note's section order (d):** §3 orders the note's sections so the answer comes first. The
  spec fixes what the note holds and leaves its order open. *Reason:* the next station takes its
  target from the note alone, so the target has to be the first thing it reads.
- **What counts as "carries the fix" (b):** §4 fixes the reading. A build carries a Critical set
  only when a Chrome release line shows it, not when its version number is higher. *Reason:* the
  spec asks for "the Chrome Stable release lines that show both sets of fixes are in that build".
  A number comparison would meet that by coincidence, not by evidence. Where the vendor does not
  say, the build is read as not carrying the set. This is the reading QC-40's every-review moment
  took on 2026-11-13 and 2026-11-18.
- **Delegated gates swept:** every `verified by:` in `docs/nfdr.md` that names a review at
  `development-design` was read: the `tracker18.css`, font, `motion.js`, `web/surface/`,
  `tests/e2e/` harness and saved-field entries, QC-39's lock check, and QC-40. No ADR names this
  stage. The change touches none of the files those entries bind. QC-39's
  `uv lock --check --project .behave` is not triggered, because `.behave/`'s manifest and lock do
  not change. QC-40's every-review moment binds every review, and its readings follow.
- **QC-40 review, every-review moment, packages: no advisory.** An OSV batch query
  (`api.osv.dev/v1/querybatch`) on 2026-11-19 returned no advisory for any of the 27 distinct
  packages pinned across `uv.lock` and `.behave/uv.lock`. No dependency is added or moved.
- **QC-40 review, every-review moment, browser build: not blocking, owed by 2026-12-11.**
  `playwright==1.65.1` installs Chromium 158.0.8127.18, as the spec and the NFDR state. This run did
  not install it to read it again, because that measurement is this change's own deliverable.
  Chrome's Stable updates feed, read on 2026-11-19, holds two Stable Channel Updates for Desktop
  with Critical fixes. The update of 2026-11-11 (157.0.8103.78) lists CVE-2026-126885,
  CVE-2026-126895, CVE-2026-126879, CVE-2026-126846 and CVE-2026-126911. The update of 2026-11-17
  (158.0.8127.36) lists CVE-2026-130963, CVE-2026-131031, CVE-2026-131060, CVE-2026-131008,
  CVE-2026-131054 and CVE-2026-130975. Nothing newer for desktop has a Critical fix. The vendor
  does not say whether 158.0.8127.18 carries either set, so this review reads it as affected. The
  oldest advisory is 8 days old. That is inside the 30-day window, so the change is not blocked.
  The pin has to move, or the owner has to record a dated exception, by 2026-12-11 for the first
  set and by 2026-12-17 for the second. This change does not move the pin, and the next station
  does.
- **QC-40 review, the four browsers: nothing to read.** `tests/e2e/` holds only `.gitkeep`. There
  is no end-to-end run whose release line (QC-82) could be checked against each vendor's current
  release.
- **QC-40 review, package feed: not a reading, the moment is still owed.** The checking account is
  signed in to GitHub. It got 404 from the repository at the instance's public address, and from
  that repository's Dependabot alerts endpoint. The account's repository list does not hold that
  repository. By tracker17's QC-40, a call that answers neither "a list" nor "disabled" is not a
  reading, and the moment is not met. So this review records the moment as still owed and raises
  no discrepancy. The NFDR's last reading, "down" on 2026-10-29, stands as the last one made.
- **Packet:** both packets' routers and their concern files govern Python and JavaScript code. This
  change writes neither, so no interface, placement or hint here meets a packet line.
- **No ask of QA's step.** Nothing in this design needs a scenario or a step definition to change.
  The spec's Invariant keeps `.behave/features/` byte-identical.
