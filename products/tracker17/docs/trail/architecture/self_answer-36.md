# Self-answer report — tracker17's decision log and constraint set

## Header

- **Companion:** `products/tracker17/docs/architecture_open_issues.md`
- **Document:** `products/tracker17/docs/adr/` and `products/tracker17/docs/nfdr.md`, version 33
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** five, all on 2026-11-19.
  - The Python package index's release list for `playwright` (`https://pypi.org/pypi/playwright/json`).
    The newest release is 1.65.2, uploaded 2026-11-14. Before it come 1.65.1 (2026-11-11) and 1.65.0
    (2026-11-09).
  - Playwright for Python's releases page (`https://github.com/microsoft/playwright-python/releases`).
    v1.65.2 is marked Latest and names Chromium 159.0.8154.6. v1.65.1 and v1.65.0 both name Chromium
    158.0.8127.18.
  - Chrome's Stable post of 2026-11-11
    (`https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01744469280.html`).
    It names 157.0.8103.78 and lists five Critical fixes: CVE-2026-126846, -126879, -126885, -126895
    and -126911.
  - Chrome's Stable post of 2026-11-17
    (`https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01699533288.html`).
    It names 158.0.8127.36 and lists six Critical fixes: CVE-2026-130963, -130975, -131008, -131031,
    -131054 and -131060. None of the earlier post's five is named in it.
  - Chrome's Early Stable post of 2026-11-18
    (`https://chromereleases.googleblog.com/2026/11/early-stable-update-for-desktop_01707050408.html`).
    It names 159.0.8154.13 and lists no Critical fix. The desktop label shows no newer Stable or Early
    Stable post.

## Items worked

None this run. The companion's one item, 2.1, is the owner's call. It is under *Left for the owner*
below, with the answer this run would have given.

## Left for the owner

### 2.1 — tracker17's browser build is past two Critical Chrome sets, and QC-40's window for the first closes on 2026-12-11: record a dated exception, as RN-33 did

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** The item lands in the right document: its answer is a Review Note under `nfdr.md` QC-40.
  But confirming it grants a dated exception, and QC-40 gives that to the owner alone: "the owner
  records a dated exception with its reason in a Review Note here". The item says so itself:
  "Confirming this item is that grant." An exception accepts a known Critical risk past the vendor's
  window, in a repository that is public, and the owner carries that risk. Two grounds this run cannot
  see could change the answer. One is whether the owner wants a public, finished example to carry an
  exception at all. The other is whether this Chromium is used for anything but the tracker's own
  pages on the owner's machine. RN-33 is a precedent, and it makes the draft the likely answer. It
  does not make the call this run's, because RN-33 says ending or renewing an exception "is the
  owner's", and it named one build, not this one.

  **The draft's facts hold at their sources.** Both sets still pin `playwright==1.65.1`
  (`pyproject.toml` line 17, `.behave/pyproject.toml` line 8), and `tests/e2e/test_moves.py` line 515
  reads `PINNED_BROWSER = "158.0.8127.18"`. QC-40 says the same and names no exception in force (RN-72).
  Every outside fact matches the five sources above. The windows close on 2026-12-11 and 2026-12-17.
  QC-34 is as the draft cites it: every page may load only from the tracker's own address and runs no
  script.

  **One part of the draft does not hold as written: the test for "when a build carries a set".** It
  says a build carries a set "when its version is at or above a Chrome Stable build that Chrome
  published on or after that set's post, on the same branch or a later one". Read literally, that lets
  159.0.8154.6, the build 1.65.2 installs, carry both sets. Its version is above 158.0.8127.36, a
  Stable build Chrome published on 2026-11-17, and it sits on a later branch. That contradicts the
  draft's own conclusion that only 159.0.8154.13 or higher qualifies. The conclusion is the right one.
  A build on a newer branch from before that branch reached Stable may have been cut before a fix was
  merged, so a version number compared across branches says nothing. The test has to compare within
  the build's own branch. As the draft also left out, a later build on branch 158 can qualify too.

  The item does not split. It asks one question, whether to record this exception, and its other path
  (QC-40's replace-or-remove) is the override slot of the same call. One note for the fold: the item's
  rationale names tracker17's route review and an uncut seed. Those are journey artifacts, and the NFDR
  names none (`setting_up_a_project.md` § *The definition set never names the journey*), so the Review
  Note should not carry them.

  tracker18's companion, item 3.1, asks the same call for tracker18, still open. Its report
  (`products/tracker18/docs/trail/architecture/self_answer-14.md`) carries the same loose test wording
  in its suggested answer, but not in the companion item itself, so no tracker18 document is owed a
  change. If the owner answers both items the same way, the tighter test below is the one to give
  each.
- **The answer I would have given:** confirm, with one correction to the test. In the slot:
  `confirm`, with the Review Note's "when a build carries a set" sentence reading as below.

  - **What it covers.** Chromium 158.0.8127.18, the build `playwright==1.65.1` installs in both sets,
    against the Critical sets in Chrome's Stable posts of 2026-11-11 and 2026-11-17. Nothing else. A
    later Critical set against the same build gets its own 30 days.
  - **Why.** RN-33's reason still holds in its present form. No Playwright release on the index lets
    the pin move to a build carrying both sets. The browser runs headless and drives only tracker17's
    own local pages in tests, and QC-34 keeps every resource those pages load at the tracker's address.
    A Critical Chromium bug needs hostile web content to reach it, and this browser is given none.
  - **How long it holds.** Until the pin moves to a build that carries both sets, and no later than
    2027-01-15. After that date, QC-40 blocks every review again, as it did when RN-33 ended.
  - **When a build carries a set (corrected).** A build carries a set when Chrome has published a
    Stable build on that same branch on or after the set's post, and the build's version is at or above
    it. A build on a branch with no such Stable build carries nothing yet, however high its number.
    This is inferred from how Chrome ships, not stated by Chrome, and the note should say so. Today a
    Playwright release qualifies when its Chromium is 158.0.8127.36 or higher on branch 158, or
    159.0.8154.13 or higher on branch 159. The 159.0.8154.6 that 1.65.2 installs does not.

  **On the failure paths:**
  - **Empty.** tracker17 is signed off and has no open station, so no `development-design` review is
    scheduled. That review is what QC-40 relies on to notice a qualifying release. Until work is opened
    on tracker17, nothing reads the release list, and the end date is the only backstop. The owner
    should know that on 2027-01-15 the block binds nothing in practice unless a change is opened: the
    product is then simply late under its own rule.
  - **Absent.** A review that cannot reach the vendors' pages has not read them. The exception still
    ends on its date and is not extended.
  - **Stale.** If a qualifying release lands before 2026-12-11, moving the pin still needs a change
    opened on a finished product. The exception covers the gap until that change lands, and ends on
    the day the pin moves.
  - **Concurrent.** A third Critical set is not covered. tracker18's build is not covered either: its
    own NFDR records its own note.
  - **Refused.** If the owner overrides, QC-40 leaves only replacing or removing the browser-driving
    library by 2026-12-11. For tracker17 that removes layer 5 and its Behave scenarios, or changes the
    library SDD § 4 RT-4 names. Either is a far larger change to a finished product than the risk from
    a browser that loads only the tracker's own pages.

  What would have tipped this to a confirm written into the slot is an owner ruling that a renewal on
  RN-33's reason is the run's to record. None exists, and RN-33 says the opposite.

## Skipped

None this run. No slot was already filled, no item is addressed to another actor, and the invocation
listed no items.

## Companions opened

None this run.

## Launchers owed

- **products/tracker17/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker17`
