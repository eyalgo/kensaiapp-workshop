# The Chromium build the `.behave/` pin installs — read 2026-11-19

## The answer

No Playwright release carries both. The newest release checked is `playwright` 1.65.2, which installs Chromium 159.0.8154.6, and no Chrome Stable release line shows that build, or an earlier build on its branch, carries either Critical set. The owner's call for the QC-40 dated exception is in the section below, due 2026-12-11.

## What the pin installs today

`playwright==1.65.1` installs Chromium **158.0.8127.18**.

- Playwright's release notes for v1.65.1, published 2026-11-11, URL `https://github.com/microsoft/playwright-python/releases/tag/v1.65.1`, say under "Browser Versions": "Chromium 158.0.8127.18".
- The `browsers.json` inside the `playwright-1.65.1` wheel on the Python package index agrees: the `chromium` entry reads `"revision": "1254"` and `"browserVersion": "158.0.8127.18"`. The same entry reads the same in the 1.65.0 wheel.

## The lowest release that carries both fixes

No release carries both, and the vendor feeds say why.

- The 2026-11-11 Critical set (five Critical fixes, among them CVE-2026-126885 and CVE-2026-126911) was published for branch 157. The Chrome Stable post of 2026-11-11, `https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01744469280.html`, says: "The Stable channel has been updated to 157.0.8103.78/.79 for Windows and Mac and 157.0.8103.78 to Linux".
- The 2026-11-17 Critical set (six Critical fixes, among them CVE-2026-130963 and CVE-2026-131031) was published for branch 158. The Chrome Stable post of 2026-11-17, `https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01699533288.html`, says: "Chrome 158.0.8127.36 (Linux) 158.0.8127.36/.37 Windows/Mac contains a number of fixes and improvements".
- That 2026-11-17 post lists none of the five CVEs of the 2026-11-11 set, and no other Chrome release line names a branch 158 build as fixing them. The vendor does not say that branch 158 carries the 2026-11-11 set, so it is read as not carrying it.
- The newest release checked, `playwright` 1.65.2, published 2026-11-14, installs Chromium **159.0.8154.6**. Playwright's release notes for v1.65.2, `https://github.com/microsoft/playwright-python/releases/tag/v1.65.2`, say: "browser(chromium): roll to r1255, v159.0.8154.6" and, under "Browser Versions", "Chromium 159.0.8154.6". The `browsers.json` in its wheel reads `"revision": "1255"` and `"browserVersion": "159.0.8154.6"`.
- Chrome's posts name no Stable release on branch 159 that fixes either set. The only branch 159 lines read are the 2026-11-18 Early Stable post, which says "The Stable channel has been updated to 159.0.8154.13/.14 for Windows , Mac as part of our early stable release to a small percentage of users" and lists no security fixes, and the 2026-11-18 Beta post, "The Beta channel has been updated to 159.0.8154.13". The vendor does not say that 159.0.8154.6 carries either set, so it is read as carrying neither.
- The pin's own build, 158.0.8127.18, comes before the 2026-11-17 post's 158.0.8127.36 on the same branch, so it carries neither set either.

The only release newer than the pin on the package index is 1.65.2. The release before the pin, 1.65.0, installs the same build as the pin, 158.0.8127.18.

## The owner's call

QC-40 gives a Critical advisory 30 days, and the 2026-11-11 advisories reach that limit on **2026-12-11**. No Playwright release lets the pin move to a build the vendor says carries both sets, so the next station cannot meet QC-40 by moving the pin alone. The owner is asked to decide whether to record the QC-40 dated exception, as the owner's call. This note does not grant the exception, does not take it, and records none.

## Read on

Read on 2026-11-19. Feeds read:

- `https://pypi.org/pypi/playwright/json` — the release list, and each release's wheel, whose `browsers.json` gives the Chromium revision and build. Reading a wheel installs no browser.
- `https://github.com/microsoft/playwright-python/releases/tag/v1.65.1` — Playwright's release notes for 1.65.1.
- `https://github.com/microsoft/playwright-python/releases/tag/v1.65.2` — Playwright's release notes for 1.65.2.
- `https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01744469280.html` — Chrome Stable, 2026-11-11.
- `https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01699533288.html` — Chrome Stable, 2026-11-17.
- `https://chromereleases.googleblog.com/2026/11/early-stable-update-for-desktop_01707050408.html` — Chrome Early Stable, 2026-11-18.
- `https://chromereleases.googleblog.com/2026/11/chrome-beta-for-desktop-update_01411055938.html` — Chrome Beta, 2026-11-18.
