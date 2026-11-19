# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 10
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** four, all on 2026-11-19, later the same day as reports 13 and 14.
  - The Python package index's release history for `playwright`
    (`https://pypi.org/project/playwright/#history`, and `https://pypi.org/pypi/playwright/json`,
    whose `info.version` reads 1.65.2). The newest five releases are 1.65.2 (2026-11-14), 1.65.1
    (2026-11-11), 1.65.0 (2026-11-09), 1.64.1 (2026-10-22) and 1.64.0 (2026-10-13). No pre-release is
    newer than 1.65.2.
  - Playwright for Python's releases page (`https://github.com/microsoft/playwright-python/releases`).
    v1.65.2 is marked Latest and names Chromium 159.0.8154.6. Nothing newer is shown.
  - Chrome Releases' desktop index
    (`https://chromereleases.googleblog.com/search/label/Desktop%20Update`). The newest posts are still
    the Early Stable and Beta updates of 2026-11-18 and the Stable update of 2026-11-17. No later
    desktop post exists.
  - unreachable: the body of Chrome's Stable post of 2026-11-17
    (`https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01699533288.html`).
    The fetch returned the title and date only. Its version sentence and its Critical set rest on
    report 14's reading of the post bodies earlier today, and the index agrees that nothing has been
    posted since.

## Items worked

None this run. The companion's one item, 3.1, is the owner's call. It is under *Left for the owner*
below, with the answer this run would have given.

## Left for the owner

### 3.1 — The `.behave/` browser build is past two Critical Chrome sets, and no Playwright release fixes both: which QC-40 path does the owner take, by 2026-12-11?

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** left for the owner
- **Why:** The item is in the right document. Its answer is a Review Note under `nfdr.md` QC-40, which
  `product-architecture` writes when it folds the item. But the choice belongs to the owner, for the
  same reason reports 13 and 14 gave. Path (a) accepts a known Critical risk past the vendor's 30-day
  window, and the rule tracker18 carries from tracker17 says only the owner records that exception
  (tracker17 `nfdr.md` QC-40: "the owner records a dated exception with its reason in a Review Note
  here"). The tracking seed says the same thing in its route. Its next station, `owner-call`, is
  "walked by the owner" (`tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin`). There are
  two things this run cannot see. One is whether the owner wants a public showcase to carry an
  exception at all. The other is whether this Chromium is used on the owner's machine for anything
  besides the tracker's own pages.

  Nothing has moved since report 14. The pin is still `playwright==1.65.1` (`.behave/pyproject.toml`
  line 8), which installs Chromium 158.0.8127.18. The newest release is still 1.65.2, which installs
  159.0.8154.6. Chrome has posted nothing after 2026-11-18. The owner's precedent still stands as
  report 14 read it: tracker17's RN-33 (`products/tracker17/docs/nfdr.md:1235`) is the owner's dated
  exception to QC-40, from 2026-10-10 to 2026-11-07, for the build an older Playwright pin installed.

  The item does not widen the document. It asks which of the three paths QC-40 already names this
  product takes. It also does not split, as reports 13 and 14 found. Path (c) is what QC-40 already
  requires inside the window, so it is part of the owner's one call and not a question of its own.

  **One fact is new this run, and it is the reason this round adds nothing.** The owner now has this
  same call open in two places. tracker17's architecture companion item 2.1, opened by report 14 and
  left for the owner by its own answer round (commit `06a2aad`), drafts the same exception for the same
  build. Another owner's-seat round cannot close either item, because the call is the owner's, and
  every further round reaches this answer again. 22 days are left before the first window closes on
  2026-12-11.
- **The answer I would have given:** take (a) and keep (c) running beside it. Do not take (b). This is
  report 14's answer, unchanged.

  **(a) Record the dated exception.** The Review Note would say:
  - **What it covers.** Chromium 158.0.8127.18, the build `playwright==1.65.1` installs in `.behave/`,
    against the Critical sets in Chrome's Stable posts of 2026-11-11 and 2026-11-17. Nothing else. A
    Critical set Chrome publishes later against the same build gets its own 30 days and, if it runs past
    them, its own question to the owner.
  - **Why.** RN-33's reason holds here. No Playwright release lets the pin move. This Chromium is a test
    tool that runs headless on the owner's machine. It loads only the tracker's own pages at the
    tracker's local address, and QC-34's page policy keeps every resource those pages fetch at that
    address. A Critical Chromium bug needs hostile web content to reach it, and this browser is given
    none.
  - **How long it holds.** Until the pin moves to a build that carries both sets, and no later than
    2027-01-15. If the pin has not moved by then, the owner is asked again.

  **(c) Move the pin as soon as a release qualifies.** Every `development-design` review reads the
  `playwright` release list, and the exception ends on the day the pin moves. A build counts as
  carrying a Critical set when its version is at or above a Chrome Stable build that Chrome published on
  or after that set's post, on the same branch or a later one. This is inferred from how Chrome ships,
  not stated by Chrome, and the Review Note should say so. Chrome's posts list only the fixes new in each
  release, so under the reading the browser-build note uses, no release could ever qualify. By this
  test, a Playwright release qualifies when its Chromium is 159.0.8154.13 or higher. The 159.0.8154.6
  that 1.65.2 installs does not.

  **Not (b).** Replacing Playwright changes the Behave way in that `nfdr.md` § 9 records. Removing it
  takes away the only Behave evidence for the motion, the themes and the fonts. Either costs far more
  than the risk from a browser that loads only the tracker's own pages.

  **On the failure paths:**
  - **Absent.** A review that cannot reach the feeds has not read them. The exception still ends on its
    date and is not extended.
  - **Stale.** If a qualifying release lands before 2026-12-11, the pin moves and no exception is
    needed. The answer still holds then, because (c) runs either way.
  - **Concurrent.** A third Critical set is not covered. If the owner answers only one of the two
    companions, only that product's NFDR records an exception. The other product is then late under its
    own QC-40 from 2026-12-11. One answer can serve both items, but each slot has to be filled.
  - **Refused.** If the owner turns the exception down, (b) is the only path QC-40 leaves by
    2026-12-11. In practice that means removing `playwright` from `.behave/` and leaving the browser
    scenarios unrun until a release qualifies.

## Skipped

None this run. No slot was already filled, no item is addressed to another actor, and the invocation
listed no items.

## Companions opened

None this run. tracker17's architecture companion already carries this call as its item 2.1, opened by
report 14, and that item's slot is still at its placeholder, so nothing there needed changing.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
