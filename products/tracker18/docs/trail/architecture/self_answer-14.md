# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 10
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** five, all on 2026-11-19. Report 13 reached only the Chrome index. This run also
  read the three post bodies.
  - The Python package index's release list for `playwright` (`https://pypi.org/pypi/playwright/json`).
    The newest release is still 1.65.2, uploaded 2026-11-14. Before it come 1.65.1 (2026-11-11) and
    1.65.0 (2026-11-09).
  - Playwright for Python's releases page (`https://github.com/microsoft/playwright-python/releases`).
    v1.65.2 is marked Latest and names Chromium 159.0.8154.6. v1.65.1 and v1.65.0 both name Chromium
    158.0.8127.18. The page shows nothing newer than v1.65.2.
  - Chrome's Stable post of 2026-11-11
    (`https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01744469280.html`):
    "The Stable channel has been updated to 157.0.8103.78/.79 for Windows and Mac and 157.0.8103.78 to
    Linux". It lists five Critical fixes: CVE-2026-126846, -126879, -126885, -126895 and -126911.
  - Chrome's Stable post of 2026-11-17
    (`https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01699533288.html`):
    "Chrome 158.0.8127.36 (Linux) 158.0.8127.36/.37 Windows/Mac contains a number of fixes and
    improvements". It lists six Critical fixes: CVE-2026-130963, -130975, -131008, -131031, -131054 and
    -131060. None of the 2026-11-11 set's five is named in it.
  - Chrome's Early Stable post of 2026-11-18
    (`https://chromereleases.googleblog.com/2026/11/early-stable-update-for-desktop_01707050408.html`):
    "The Stable channel has been updated to 159.0.8154.13/.14 for Windows , Mac as part of our early
    stable release to a small percentage of users". It lists no security fixes. The desktop index shows
    no post newer than 2026-11-18.

## Items worked

None this run. The companion's one item, 3.1, is the owner's call. It is under *Left for the owner*
below, with the answer this run would have given.

## Left for the owner

### 3.1 — The `.behave/` browser build is past two Critical Chrome sets, and no Playwright release fixes both: which QC-40 path does the owner take, by 2026-12-11?

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** left for the owner
- **Why:** This item lands in the right document: its answer is a Review Note under `nfdr.md` QC-40.
  But the choice is the owner's. Answer (a) accepts a known Critical risk past the vendor's fix window,
  and the rule this product carries says that only the owner records that exception (tracker17
  `nfdr.md` QC-40: "the owner records a dated exception with its reason in a Review Note here"). It is
  the same answer report 13 reached, and nothing at the sources has moved since.

  This run found one new fact that bears on it. The owner has made this call before, for the same
  browser rule. tracker17's RN-33 is the owner's dated exception for Chromium 153.0.8010.12, from
  2026-10-10 to 2026-11-07, and its reason was that "no newer Playwright exists on PyPI, so the pin
  cannot move, and the browser drives only tracker17's own local pages in tests". That precedent makes
  (a) the likely answer. It does not make it this run's. RN-33 itself says that ending or renewing an
  exception "is the owner's", and it names one build, not this one. Two things this run cannot see
  could change the answer. One is whether the owner wants a public showcase to carry an exception at
  all. The other is whether this Chromium is used for anything but the tracker's own pages on the
  owner's machine. Both are the owner's.

  The item does not widen the document. It asks which of the three paths QC-40 already names this
  product takes, so the "not until it occurs" rule does not apply. It does not split, either. Report 13
  showed that path (c) is not a separate question, because QC-40 already requires the pin to move once a
  release allows it. This run agrees.

  The item's facts hold at the sources. The pin is still `playwright==1.65.1`
  (`.behave/pyproject.toml` line 8), which installs 158.0.8127.18. The newest release, 1.65.2, installs
  159.0.8154.6. Chrome's 2026-11-11 and 2026-11-17 posts each list a Critical set, and the later post
  names none of the earlier set's fixes. The two windows close on 2026-12-11 and 2026-12-17. Report 13
  found one part of the framing that does not hold, and this run's reading of the post bodies confirms
  it. Chrome's posts list only the fixes that are new in each release, so no post will ever say a later
  build carries an earlier set. Read the way the browser-build note reads them, path (c) could never be
  met. The answer below gives a test that can be.

  **tracker17 is in the same place, and nothing tracks it.** Both of tracker17's sets pin
  `playwright==1.65.1` (`products/tracker17/pyproject.toml` line 17, `.behave/pyproject.toml` line 8),
  and its QC-40 says so. Its trace says no exception is in force, because RN-33's ended on 2026-11-07.
  Its route review of 2026-11-13 named a seed to move the pin by 2026-12-11. That seed was never cut,
  and the project was signed off on 2026-11-16. tracker18's answer binds nothing in tracker17, because
  the carry runs from tracker17 to tracker18 only. So this run opened tracker17's architecture companion,
  with one choice to confirm that drafts the same exception (*Companions opened* below). The owner can
  answer both items the same way, and each NFDR then records its own.
- **The answer I would have given:** take (a) and keep (c) running beside it. Do not take (b). This is
  report 13's answer, with the precedent added.

  **(a) Record the dated exception.** The Review Note would say:
  - **What it covers.** Chromium 158.0.8127.18, the build `playwright==1.65.1` installs in `.behave/`,
    against the Critical sets in Chrome's Stable posts of 2026-11-11 and 2026-11-17. Nothing else. A
    Critical set Chrome publishes later against the same build gets its own 30 days and, if it runs past
    them, its own question to the owner.
  - **Why.** The reason is RN-33's, and it holds here too. No Playwright release lets the pin move.
    This Chromium is a test tool that runs headless on the owner's machine. It loads only the tracker's
    own pages at the tracker's local address, and QC-34's page policy keeps every resource those pages
    fetch at that address. A Critical Chromium bug needs hostile web content to reach it, and this
    browser is given none.
  - **How long it holds.** Until the pin moves to a build that carries both sets, and no later than
    2027-01-15. If the pin has not moved by then, the owner is asked again. That date leaves room for
    one more Chrome major release to reach Stable and for Playwright to roll to it.

  **(c) Move the pin as soon as a release qualifies.** Every `development-design` review reads the
  `playwright` release list, and the exception ends on the day the pin moves. A build counts as
  carrying a Critical set when its version is at or above a Chrome Stable build that Chrome published
  on or after that set's post, on the same branch or a later one. This is inferred from how Chrome
  ships, not stated by Chrome, and the Review Note should say so. The inference rests on Chrome's
  Stable channel. On 2026-11-17 it moved users from 157.0.8103.78 to 158.0.8127.36, and that update
  would have taken away five Critical fixes if branch 158 did not carry them. By this test,
  158.0.8127.36 carries both sets. The first branch-159 Stable build is 159.0.8154.13, so a Playwright
  release qualifies when its Chromium is 159.0.8154.13 or higher. The 159.0.8154.6 that 1.65.2 installs
  does not.

  **Not (b).** Replacing Playwright changes the Behave way in that `nfdr.md` § 9 and RN-6 record, and
  that the shared Behave starter ships. Removing it takes away the only Behave evidence for the motion,
  the themes and the fonts, which show only in a running page. Either costs far more than the risk from
  a browser that loads only the tracker's own pages.

  **On the failure paths:**
  - **Absent.** A review that cannot reach the feeds has not read them. The exception still ends on its
    date and is not extended.
  - **Stale.** If a qualifying release lands before 2026-12-11, the pin moves and no exception is
    needed. The answer still holds then, because (c) runs either way.
  - **Concurrent.** A third Critical set is not covered, as stated above. tracker17's build is not
    covered either. Its own companion carries it, so neither NFDR's note stands in for the other's.
  - **Refused.** If the owner turns the exception down, (b) is the only path QC-40 leaves by
    2026-12-11. In practice that means removing `playwright` from `.behave/` and leaving the browser
    scenarios unrun until a release qualifies.

## Skipped

None this run. No slot was already filled, no item is addressed to another actor, and the invocation
listed no items.

## Companions opened

- **products/tracker17/docs/architecture_open_issues.md** — **opened** — companion to `adr/` and `nfdr.md` (tracker17), landed in commit `b6b7b14`

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
- **products/tracker17/docs/architecture_open_issues.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker17 architecture`
