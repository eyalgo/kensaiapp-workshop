# Self-answer report — tracker18's decision log and constraint set

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` and `products/tracker18/docs/nfdr.md`, version 9
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** three, all on 2026-11-19.
  - The Python package index's release list for `playwright` (`https://pypi.org/pypi/playwright/json`).
    The newest release is 1.65.2, uploaded 2026-11-14. Nothing is newer than it.
  - Playwright for Python's releases page (`https://github.com/microsoft/playwright-python/releases`).
    v1.65.2 is marked Latest and names Chromium 159.0.8154.6. v1.65.1 and v1.65.0 both name Chromium
    158.0.8127.18. The page shows no pre-release above v1.65.2.
  - Chrome Releases' desktop posts (`https://chromereleases.googleblog.com/search/label/Desktop%20Update`).
    The newest desktop posts are the Stable update of 2026-11-17 and the Early Stable and Beta updates of
    2026-11-18. No later desktop post exists. The index shows titles only. This run did not reach the post
    bodies, so the version sentences and the Critical sets rest on the same-day quotations in
    `system/projects/tracker18/docs/2026-11-19_behave-browser-build.md`, which the index agrees with.

## Items worked

None this run. The companion's one item, 3.1, is the owner's call. It is under *Left for the owner*
below, with the answer this run would have given.

## Left for the owner

### 3.1 — The `.behave/` browser build is past two Critical Chrome sets, and no Playwright release fixes both: which QC-40 path does the owner take, by 2026-12-11?

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** left for the owner
- **Why:** The change lands in `nfdr.md`, as a Review Note under QC-40, so the document is the right
  one. But the decision is not this run's. Answer (a) accepts a known Critical security risk in a
  browser past its vendor's fix window, and the rule this product carries from tracker17 says that only
  the owner may record that exception (tracker17 `nfdr.md` QC-40: "the owner records a dated exception
  with its reason in a Review Note here"). With one operator the owner is also the one who watches the
  advisories (tracker17 RN-18). The ground this run cannot see is named. Whether the owner's machine
  uses this Chromium for anything besides the tracker's own pages is known only to them, and the
  reason for the exception depends on it.

  I looked at splitting the item, and it does not split. Option (c) is not a separate question with
  its own seat. "Keep reading the feeds and move the pin when a release qualifies" is already what
  QC-40 requires inside the 30 days. Nothing has to be decided for it, and the owner can only choose it
  together with what happens on 2026-12-11. So it belongs in the answer below, not in an item of its
  own.

  The item's facts hold at the source. `playwright==1.65.1` installs Chromium 158.0.8127.18.
  1.65.2 is still the newest release, and it installs 159.0.8154.6. No Chrome desktop post newer than
  2026-11-18 exists. The two windows close on 2026-12-11 and 2026-12-17, which is 30 days from each
  post.

  One part of the item's framing does not hold. Option (c), as the browser-build note reads the
  vendor, can never be met. That note treats a build as carrying a Critical set only when a Chrome
  post says so. Chrome's posts list only the fixes that are new in each release, so no later post will
  ever name a build as carrying the 2026-11-11 or 2026-11-17 set, and under that reading no Playwright
  release would ever qualify. The answer below gives a test that can be met. The fold needs it whatever
  the owner picks, because the exception needs a condition that ends it.
- **The answer I would have given:** take (a) and keep (c) running alongside it. Do not take (b).

  **(a) Record the dated exception.** The Review Note would say:
  - **What it covers.** Chromium 158.0.8127.18, the build `playwright==1.65.1` installs in `.behave/`,
    against the Critical set Chrome published on 2026-11-11 and the one it published on 2026-11-17.
    Nothing else. A Critical set Chrome publishes later against the same build gets its own 30 days and,
    if it runs past them, its own request to the owner.
  - **Why.** This Chromium is a test tool. It runs headless on the owner's machine. tracker18 is not
    published, and only the owner installs its test dependencies. It loads only the tracker's own pages
    at the tracker's local address, and QC-34's page policy keeps every resource those pages fetch at
    that address. A Critical Chromium bug needs hostile web content to reach it, and this browser is
    given none.
  - **How long it holds.** Until the pin moves to a build that carries both sets, and no later than
    2027-01-15. If the pin has not moved by then, the owner is asked again. The date allows one more
    Chrome major release to reach Stable and Playwright to roll to it.

  **(c) Move the pin as soon as a release qualifies.** Every `development-design` review reads the
  `playwright` release list. The exception ends on the day the pin moves. The test for "qualifies" is
  this: a Chromium build carries a Critical set when its version is at or above a Chrome Stable build
  that Chrome published on or after that set's post, on the same branch or a later one. The basis is
  Chrome's own Stable channel. On 2026-11-17 it moved users from 157.0.8103.78 to 158.0.8127.36, and
  that update would have taken away five Critical fixes if branch 158 did not carry them. This is an
  inference from how Chrome ships, not a sentence Chrome publishes, and the Review Note should say so.
  By this test 158.0.8127.36 carries both sets. The first branch-159 Stable build is 159.0.8154.13, from
  the 2026-11-18 Early Stable post, so a Playwright release whose Chromium is 159.0.8154.13 or higher
  qualifies. 1.65.2's 159.0.8154.6 does not.

  **Not (b).** Replacing Playwright changes the Behave way in that `nfdr.md` § 9 and RN-6 record, and
  that the shared Behave starter ships. Removing it takes away the only Behave evidence for the motion,
  the themes and the fonts, which show only in a running page. Either costs far more than the risk from
  a browser that loads only the tracker's own pages.

  **On the failure paths:**
  - **Absent.** A review that cannot reach the feeds has not read them. The exception still ends on
    its date and is not extended.
  - **Stale.** If a qualifying release lands before 2026-12-11, the pin moves and no exception is
    needed. This answer still holds then, because (c) runs either way.
  - **Concurrent.** A third Critical set is not covered, as stated above.
  - **Refused.** If the owner declines the exception, (b) is the only way left that QC-40 allows by
    2026-12-11. In practice that means removing `playwright` from `.behave/` and leaving the browser
    scenarios unrun until a release qualifies.

## Skipped

None this run. No slot was already filled, no item is addressed to another actor, and the invocation
listed no items.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
