# ADR-0004: Draw the travel and the theme change as cross-document view transitions, with the reduced-motion form where a browser draws none

**Status:** Accepted
**Date:** 2026-11-17

## Context

The travel of a slab to its new lane is the move the product is named for (DESIGN § Overview), and
every move is drawn between two whole pages, because a page appears whole and does not update itself
(UXD UX-I8, UX-I9). The browser keeps no state between requests (tracker17's SDD § 4 RT-7, carried).
A press during a travel must reach the live page (SRS FR-55; UXD UX-F4, UX-I11). The design system
itself says "In a server-rendered app, do this with a cross-document view transition"
(`components/LaneMove/README.md`, quoted in SDD RN-8). Four browsers must pass every check, and a
browser that cannot draw a motion may show the change as reduced motion would (SRS NFR-16).

## Decision

The travel is a cross-document view transition. Both pages opt in with
`@view-transition { navigation: auto }`. The root carries no transition name, so a navigation does
not cross-fade the whole page. The slab marked as departing on the page being left (ADR-0003, the
eighth job) and the slab the landing page marks as last moved share one transition name, so the
browser draws one as travelling to the other's place. Each lane's count carries its own name and
rolls as the slab lands. `::view-transition` takes `pointer-events: none`, so a press during the
travel reaches the live landing page, which already shows the new status and the moves it allows.
The press acts on the saved state, and the next travel starts from the lane the slab landed in, not
from mid-air. The script also skips the running transition at that press.

The theme change is the one navigation that names the root: when the theme segment was marked as
departing and the landing page marks the theme as changed, the whole page cross-fades over
`dur-base`.

A browser that draws no cross-document view transition shows the reduced-motion form. The landing
page marks the slab the last action moved, and the stylesheet fades it in over `dur-fast` from its
first frame. The theme changes with no cross-fade. Firefox is that browser today. Under reduced
motion every navigation is a root cross-fade of at most `dur-fast`, and nothing else moves.

## Alternatives ruled out

- **Script-driven travel**: a script measures the pressed slab, keeps its position in the browser's
  storage across the page load, and animates it on the next page. It would win if every browser had
  to draw the travel the same way today, or if a second press had to turn the slab round in mid-air.
  It lost because the slab's position would be state the browser holds between requests, which
  tracker17's RT-7 forbids, and the script would become the thing that draws the signature move. A
  browser that cannot draw a view transition today draws one tomorrow with no change here (SDD § 2,
  row 4; § 9 TO-2).
- **Partial-page updates**, a fragment swapped in place so the slab can be animated within one
  document. It lost because the UXD rules out pages that change in place, and back, forward and
  reload must work on every page (SDD § 2, row 5).

## Consequences

Easier: the travel is drawn with no state in the browser and no script in its path. A browser that
cannot draw it falls back by ignoring one at-rule, and the fallback is the reduced-motion form the
UXD already designs (UXD UX-I13). Firefox gains the travel with no change here when it draws
cross-document transitions (SDD § 11 R-2).

Harder: Firefox shows no travel and no theme cross-fade today. A second press never redirects a
travelling slab; it starts the next travel from the landing lane, which DESIGN § Motion states as its
own rule at version 4 (its RN-24) and the FDR as OOS-25. Whether a press reaches the live page
during a cross-document travel is not yet shown in any browser: the evidence is from same-document
transitions (SDD § 11 R-1; § Open Questions). The script's skip is the response if it does not.

Undoing it costs the script-driven travel above, with the browser state tracker17's RT-7 forbids and
a second place that knows where a slab is (SDD § 9 TO-2).

**Dependence:** three browser facts this product does not control, each with where it is held.

- **Which browsers draw cross-document view transitions.** Chrome and Edge from release 126, Safari
  from 18.2, and not Firefox, which draws same-document ones from 144
  (`https://developer.chrome.com/docs/web-platform/view-transitions/cross-document`, read
  2026-11-17, as SDD § 4 MO-5 cites it). The day Firefox ships them, its leg joins the three that
  check the travel, and a difference in how it draws is a DESIGN item (SDD § 11 R-2).
- **Whether `pointer-events: none` on `::view-transition` lets a press through during a
  cross-document travel.** Shown so far for same-document transitions only
  (`https://www.bram.us/2025/01/29/view-transitions-page-interactivity/`, read 2026-11-17, as SDD
  § 11 R-1 cites it). `slab-travel`'s second-press test settles it in Chrome, Edge and Safari.
- **That a browser ignoring `@view-transition` draws the landing page as it stands**, which is what
  makes the fallback free. That is CSS's rule for an at-rule a browser does not know.

## Traces to

- `products/tracker18/docs/SDD.md` § 2, the shape table's rows 1, 4 and 5; § 4 MO-2, MO-4, MO-5,
  DC-3; § 9 TO-2; § 11 R-1, R-2; § Open Questions, the first item.
- `products/tracker18/docs/SDD.md` SDD Review Notes RN-8, RN-19.
- `products/tracker18/docs/trail/sdd/cycle-1.md` § 2.2 — the owner's confirmation of no travel in
  Firefox today and of the second press starting from the landing lane.
- `products/tracker18/docs/fdr.md` R-166, R-171, OOS-25; SRS NFR-16, FR-55.

## Binds

QC-83, QC-84.
