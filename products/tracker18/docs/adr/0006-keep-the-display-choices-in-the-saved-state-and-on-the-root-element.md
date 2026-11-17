# ADR-0006: Keep the display choices as two fields of the one saved state, carried onto each page's root element, and let an unpicked theme follow the machine in CSS

**Status:** Accepted
**Date:** 2026-11-17

## Context

tracker18 adds two display choices: a theme pick, none until the operator picks and then Night or
Day, and a motion setting, playing until the operator pauses (SRS DR-7). They belong to the tracker,
not to a browser, so every browser on the machine shows the same choices, and deleting the saved data
removes everything the tracker holds, the choices included (PRD § Data & Privacy; SRS RN-4). A page
must open with the saved choices already in effect: no other theme before the pick is drawn, and no
long motion while paused (SRS FR-63). Until a theme is picked, an open page follows the machine's
light or dark setting, which only the browser can read and which changes without a request (SRS
FR-58, § 5.1).

## Decision

The two choices are two fields of the one tracker state, held as values `domain/display.py` defines,
and saved in the one file with the rest of the state. Setting one is a `post` form, saved whole like
every action (tracker17's ADR-0014 and ADR-0004, carried). A saved value outside DR-7's makes the whole
saved data unreadable (SRS DR-8).

`web` writes the choices onto each page's root element: `data-theme="night"` or `"day"` only when a
theme is picked, and `data-motion="paused"` only when motion is paused. The stylesheet, linked in the
page's head, keys both themes on `data-theme` and stills every long motion under `data-motion`, so a
page is drawn with the saved choices from its first frame and no script is in that path. With no
`data-theme`, one rule takes Day's tokens under `prefers-color-scheme: light` and Night's otherwise,
so an unpicked theme follows the machine without a reload. Where the machine's setting changes a
control's words, `web` writes both forms and a media query shows one. The page for unreadable saved
data carries neither attribute, so it follows the machine's settings (SDD § 4 DC-1 to DC-4).

## Alternatives ruled out

- **Keep each choice in the browser's own storage.** It needs no change to the saved data and no
  server round trip. It lost because a choice kept per browser survives deleting the saved data and
  can differ between browsers, which DR-7 and the PRD's deletion rule forbid, and because a page can
  read browser storage only through a script, before first paint, which no page can do without a
  flash of the wrong theme (SDD § 9 TO-4; SRS RN-4).
- **Have `web` choose the theme for an unpicked page.** It would keep the theme rule in Python. It
  lost because the tracker cannot know the machine's light or dark setting: the browser reads it,
  and it changes without a request (SDD RN-9; SRS FR-58).
- **Have the script apply the choices after load.** It lost for the same flash, and because a page
  must be whole without its script (ADR-0003).

## Consequences

Easier: DR-7 and the deletion rule hold by construction, the last save wins when two browsers change
the same choice (SRS FR-64), and a page opens in the right theme with no script.

Harder: a display choice is a saved action, so a failed save leaves it unchanged and shows the
failure, as any action does, and a choice reaches another browser's open page only when it is loaded
again (SRS FR-64). The saved file gains two fields, and DR-6's break rule gains a kind (DR-8). The
setting-dependent words are written twice into every page.

Undoing it costs a script that reads browser storage before first paint, which no page can do
without a flash, and a rewrite of DR-7 upstream (SDD § 9 TO-4).

**Dependence:** the browsers' `prefers-color-scheme` and `prefers-reduced-motion` media features,
and their report of a machine with no light or dark setting as light (SRS FR-58, RN-5). Every
supported browser carries both features today.

## Traces to

- `products/tracker18/docs/SDD.md` § 3, *What the system holds*; § 4 DC-1, DC-2, DC-3, DC-4; § 9
  TO-4.
- `products/tracker18/docs/SDD.md` SDD Review Notes RN-9, RN-10.
- `products/tracker18/docs/SRS.md` § 6 DR-7, DR-8; § 3.11 FR-63, FR-64; § 3.9 FR-58; SRS Review Notes
  RN-4, RN-5; `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2.
- `products/tracker18/docs/fdr.md` PD-21.

## Binds

QC-46, QC-81, QC-85.
