# Change Spec — a dated note on the Chromium build the `.behave/` pin installs

**Date:** 2026-11-19
**Category:** nfdr
**Behaviour:** preserving
**Request:**

> Measure which Chromium build the `.behave/` pin installs, and which Playwright release is the lowest to carry the recent Chrome Critical fixes, and write the answer down as one dated note. The `.behave/` manifest pins `playwright==1.65.1`, which installs Chromium 158.0.8127.18, behind two Chrome Stable updates with Critical fixes (2026-11-11 and 2026-11-17). NFDR QC-40 gives a Critical advisory 30 days, so the pin has to move, or the owner has to record a dated exception, by 2026-12-11. The next station moves the pin, and it takes its target from this note, so the note has to say it plainly.
>
> Add one file, `system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md`, where the date is the day the feed is read. Read cold, it carries:
>
> 1. The full Chromium version number that `playwright==1.65.1` installs, with the vendor-feed line it rests on (the URL and the quoted text).
> 2. The lowest Playwright release whose Chromium carries the 2026-11-11 and 2026-11-17 Critical fixes, with its Chromium build and the Chrome Stable release lines that show both sets of fixes are in that build. If no release carries both, the note says "no Playwright release carries both" instead, and names the newest release checked and its build.
> 3. The date the feed was read.
> 4. Where item 2 says none does, a request to the owner for the QC-40 dated exception, named as the owner's call. The note records what the feed says. It does not take the exception.
>
> Read the build and the fixes from the vendor's own release feed, never from memory. Anything that has to run to measure (for example installing a browser) runs in a disposable copy of the product, never in its main checkout.
>
> What must not be weakened: the pin, the lock file and the scenarios stay exactly as they are, and moving the pin is the next station's work. `products/tracker18/.behave/pyproject.toml` and `products/tracker18/.behave/uv.lock` are byte-identical to their state before the change. No product file changes, no browser is installed into the product's main checkout, and the four end-to-end browsers are not touched. The change adds that one note and nothing else to the repository.

**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## Change Summary

The change adds one dated working note to the project's records: what browser build the `.behave/`
pin installs today, and which Playwright release is the lowest to carry both recent Chrome Critical
fixes, read from the vendors' own feeds. Nothing in the product changes, so the product behaves
exactly as before.

---

## Invariants (characterization contract)

The behaviours that MUST remain true after this change — the existing contract, pinned. Not new rules.

- **The existing test suite passes unchanged** — run with the project card's `Test command:`. The
  suite *is* the characterization contract.
- **Public interface:** no file under the product's directory (`project.md` `Product path:`)
  changes, so every module, page, route and command the product offers is identical. In the
  branch's diff against its base, no path lies under the product's directory.
- **The pin and its lock are byte-identical.** `products/tracker18/.behave/pyproject.toml` and
  `products/tracker18/.behave/uv.lock` are byte-identical to their state at the base commit.
  `git diff --exit-code <base> -- products/tracker18/.behave/` returns 0 on the branch. The
  scenarios under `products/tracker18/.behave/features/` are part of that, and they stay as they
  are too. (Named by the request.)
- **One note, and nothing else.** Outside the change's own folder
  (`system/projects/tracker18/journey/tobiishi/2026-11-19_behave-browser-build-note/`, where the
  pipeline's own records live), the branch's diff against its base adds exactly one file. That
  file is `system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md`, and no file is
  changed or deleted. (Named by the request; the change folder's reading is Locked Answer Gap 1.)
- **The main checkout and the machine's browsers are left as they were.** Nothing is installed
  into, written to or left in the product's main checkout: no browser, no `.venv`, no cache. Any
  command run to measure, such as `uv run --locked playwright install chromium`, runs in a
  disposable copy of the product, made and removed as `<CORE>/roles/CROSS_ROLE.md` § *Every seat —
  a run leaves the product's main checkout as it found it* says. The four end-to-end browsers, and
  the drivers kept for them, are neither updated, removed nor fetched again. (Named by the request.)
- **QC-40's audits, on this change too.** `development-security` runs `uv audit --locked` from the
  product root and `uv audit --locked --project .behave` over the whole set each lock file fixes,
  and a reported advisory is answered before its report passes (NFDR § 2 QC-40, *verified by*;
  NFDR § 10, the QC-40 row). See Locked Answer Gap 2.
- **QC-40's review at `development-design`, on this change too.** The review at every
  `development-design` checks the pins and the browser build `.behave/` installs against published
  advisories. A Critical advisory more than 30 days old blocks the change until the pin moves or
  a dated exception is recorded, and the review also checks the package feed (NFDR § 2 QC-40,
  carrying tracker17's QC-40 and its two review moments). The review does not move the pin. The
  request leaves the move to the next station, and the request's window runs to 2026-12-11. See
  Locked Answer Gap 2.

---

## Structural Goal

The non-behavioural target of this change: one new note that a reader can act on without any
other context. The request names the note's path. The note's name and contents are this change's
deliverable, not a layout choice.

- **Where and what it is called.** One file sits directly in `system/projects/tracker18/docs/`
  (the project's working records, `<CORE>/doctrine/setup/kensaiapp_structure.md` § 2), named
  `<YYYY-MM-DD>_behave-browser-build.md`. The date is the day the feed was read. Before this
  change, no file in that folder ends in `_behave-browser-build.md`.
- **What it holds, read cold.** Every point below is plainly stated, so the next station can take
  its target from the note alone:
  1. The full Chromium version number that `playwright==1.65.1` installs (four dot-separated
     parts, such as `158.0.8127.18`), with the vendor-feed line it rests on: the URL and the
     quoted text.
  2. One of two outcomes:
     - the lowest Playwright release whose Chromium carries both the 2026-11-11 and the 2026-11-17
       Chrome Stable Critical fixes, with that release's Chromium build and the Chrome Stable
       release lines (URL and quoted text) showing both sets of fixes are in that build; or
     - the sentence "no Playwright release carries both", with the newest release checked and its
       Chromium build.
  3. The date the feed was read.
  4. Only where point 2 is "no Playwright release carries both": a request to the owner for the
     QC-40 dated exception, named as the owner's call. The note does not grant, take or record the
     exception.
- **Where its facts come from.** Each version number and each fix is read from the vendor's own
  release feed: Playwright's for what each release installs, and Chrome's for what each Stable
  release fixes. None is written from memory or from this spec. The figures in the request
  (Chromium 158.0.8127.18, the two Critical-fix dates) are the request's starting point. The note
  measures them and does not copy them. Where the feed disagrees, the note states what the feed
  says.
- **A record that names no machine.** The note names no home folder, no login name and no
  repository's `<owner>/<name>` address, as `<CORE>/doctrine/governance/records_name_no_machine.md`
  says. A vendor URL is not a machine's name and may be quoted.

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| The `.behave/` manifest pins `playwright==1.65.1` | read `products/tracker18/.behave/pyproject.toml` at the base `62cf923` | `dependencies` holds `"playwright==1.65.1"`, beside `behave==1.3.3` and `httpx==0.28.1` |
| The `.behave/` lock fixes Playwright at 1.65.1 | read `products/tracker18/.behave/uv.lock` at `62cf923` | `name = "playwright"`, `version = "1.65.1"`, at line 234–235 |
| No file in the project's working records ends in `_behave-browser-build.md` today | listed `system/projects/tracker18/docs/` in the change worktree at `62cf923` | no match; the folder holds `nemawashi-refine/`, `seeds-from-idea/` and `stations-blind-review/` only |
| The existing suite passes on the tree this change produces | made a disposable clone at `62cf923`, added a stand-in `system/projects/tracker18/docs/2026-11-19_behave-browser-build.md`, and ran the card's `Test command:` from the clone's root, on this machine, with the four installed browsers (the conditions the card fixes) | `3473 passed, 2 skipped in 448.74s`; the clone was then removed |
| QC-40's two audits report nothing at the base | in the same disposable clone, from the product root: `uv audit --locked`, then `uv audit --locked --project .behave`, uv 0.11.14, network on | both exit 0: "Found no known vulnerabilities and no adverse project statuses in 13 packages" (root) and "… in 16 packages" (`.behave/`). This change touches neither lock file, so the tree it produces gives the same reading until the advisory database moves |
| The `.behave/` files have fixed content at the base | `git hash-object` on both files at `62cf923` | `pyproject.toml` `793f3098e83b`, `uv.lock` `f80f2a88bf1e`. These are the objects the byte-identity Invariant compares against |
| QC-40's window for a Critical advisory is 30 days from its publication | read `products/tracker18/docs/nfdr.md` § 2 QC-40 and `products/tracker17/docs/nfdr.md` § 2 QC-40 | "is fixed within **30 days of the day the advisory is published**"; 2026-11-11 + 30 days is 2026-12-11, as the request says |

---

## Out of Scope

- Moving the `.behave/` Playwright pin, relocking `.behave/uv.lock`, or changing any scenario.
  That is the next station's work: `move-the-pin`, item 2 of the seed
  `2026-11-19_move-the-behave-browser-pin`.
- Taking, granting or recording the QC-40 dated exception. That is the owner's call. Where the note
  asks for it, the request goes to the owner, and the note records nothing on the owner's behalf.
- Any edit to a product document (`nfdr.md`, `SDD.md`, an ADR) or to tracker17's records, including
  their "Chromium 158.0.8127.18" lines, even if the note's reading differs from them.
- The four end-to-end browsers and their drivers: they are the operator's installs at the current
  release (NFDR § 2 QC-40), held by the seed `2026-11-17_run-the-suite-in-four-browsers-offline`.
- Advisories against any package other than the browser build `.behave/` installs. The audits above
  still run as QC-40 says, but the note measures the browser build alone.

---

## Locked Answers (the divergence record — self-review 2026-11-19)

- **Gap 1 — "nothing else to the repository" and the pipeline's own records:** the Invariant reads
  "the one note and nothing else" as applying outside this change's own folder under
  `journey/tobiishi/`. Inside that folder, the chain's stage records (this spec, the design, the
  plan, the reports) land as every change's do. *Reason:* the change cannot reach the seal without
  those records, and the station's reached-when says the same thing in its own terms ("`git status`
  shows only that note added in the station's change"). Read literally, the request would forbid the
  pipeline that delivers it. The reading keeps every product file and every other project file
  byte-identical, which is what the request protects.
- **Gap 2 — (e) QC-40's checks stated as Invariants:** the request names neither QC-40's two audits
  at `development-security` nor its review at `development-design`. Both are checks NFDR § 2 QC-40
  requires of every change, so this one included, and they are stated as Invariants citing QC-40.
  *Reason:* a check a record above the change requires folds in whether or not the request names it.
  Neither is a records defect. The records do not contradict each other here. A preserving spec hands
  nothing on, so no check depends on a handed-on behaviour. At the base, both audits pass, and by the
  request's dates the two Critical fixes are inside their 30-day window until 2026-12-11.
