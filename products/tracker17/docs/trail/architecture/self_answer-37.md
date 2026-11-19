# Self-answer report — tracker17's decision log and constraint set

## Header

- **Companion:** `products/tracker17/docs/architecture_open_issues.md`
- **Document:** `products/tracker17/docs/adr/` and `products/tracker17/docs/nfdr.md`, version 33
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-19
- **Sources re-read:** three, all on 2026-11-19. No answer this run rests on them. They were read to
  test whether the document is owed a change no item raised (see *Skipped*, below).
  - Playwright for Python's releases page (`https://github.com/microsoft/playwright-python/releases`).
    v1.65.2 (14 Nov) names Chromium 159.0.8154.6. v1.65.1 (11 Nov) and v1.65.0 (9 Nov) name
    Chromium 158.0.8127.18.
  - Chrome's Stable post of 2026-11-17
    (`https://chromereleases.googleblog.com/2026/11/stable-channel-update-for-desktop_01699533288.html`).
    It names 158.0.8127.36 and carries Critical fixes.
  - Chrome's Early Stable post of 2026-11-18
    (`https://chromereleases.googleblog.com/2026/11/early-stable-update-for-desktop_01707050408.html`).
    It names 159.0.8154.13.

## Items worked

None this run. The companion's one item, 2.1, already carries the owner's answer, so there was
nothing left for this run to decide.

## Left for the owner

None this run.

## Skipped

- **2.1 — tracker17's browser build is past two Critical Chrome sets, and QC-40's window for the
  first closes on 2026-12-11: record a dated exception, as RN-33 did** — the confirm-or-override
  slot is already filled by the owner: "confirm. The owner, 2026-11-19: 'record a dated
  exception.'" It was committed with tracker18's matching answer, and no fold has run since. It is
  left exactly as it stands, and `product-architecture` is owed the fold.

  **One thing this run weighed and did not raise.** The drafted test for "when a build carries a
  set" can be read two ways. Read loosely, it lets Chromium 159.0.8154.6, the build Playwright 1.65.2
  installs, carry both sets. That build sits on a later branch than 158.0.8127.36, the Stable build
  of 2026-11-17, and its number is higher. Read that way, the test contradicts the draft's own
  conclusion that only 159.0.8154.13 or higher qualifies. The previous report (`self_answer-36.md`)
  put a tighter wording to the owner, one that compares versions only within a build's own branch.
  The owner then wrote the drafted wording into both products' answers word for word. tracker18's
  item 3.1 quotes it and says it is "the ones tracker17's companion item 2.1 drafts … which the owner
  confirmed". So the wording is the owner's settled answer, not an open draft. Raising it again
  would be this run deciding differently from the owner, which the prompt's bar does not allow as a
  reason to reopen a document. The harm is also contained. The draft's own "today" sentence names
  159.0.8154.13 as the floor, and QC-40 checks any build a moved pin installs afresh, so a pin moved to
  1.65.2 would still be held to the advisories. What would have tipped this to a raised item is a
  sign that the owner never saw the correction, or a fold that writes the test in a way that drops
  the "today" floor. If the fold does that, it is a discrepancy for the next review to surface.

## Companions opened

None this run.

## Launchers owed

- **products/tracker17/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker17`
