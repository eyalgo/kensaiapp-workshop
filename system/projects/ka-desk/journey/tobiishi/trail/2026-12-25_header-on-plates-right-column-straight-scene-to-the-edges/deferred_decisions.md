# Deferred Decisions — 2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges

What this change held back, for `shukuba-refine` to place after the unit lands.

---

## CP-641, the outline bar against the scene's own ink lines in a narrow window — reading set aside by development-design (2026-12-25)
**Spec lines:** CP-641's "each plate's outline and each control's outline, against every colour the scene shows behind it there", for the scene's thin ink lines (the ring's 3px dashed outline, the sun's 2px outline and, under a tall wrapped header, the horizon's 3px line) where they pass behind a header plate in a narrow window.
**Conflict:** The scene's place in the window is DESIGN's and stays as it is (CP-649). At 320 by 700 the horizon is 210px down, and the ring, 470px wide and centred on the horizon's middle, runs through the header's first row of plates at about 58 to 100 CSS pixels across (`web/src/style.css`, `.scene-ring` and `.scene-horizon`). Where one of those ink lines meets a plate's ink outline, the two meet at about 1 to 1. No reading of CP-641 meets 3 to 1 there short of a new look, such as a separating halo around every plate, which is the design language's to choose and not the design step's.
**Reading taken:** The 3 to 1 edge bar is met against every ground the scene shows behind the header, which are the sky, the rays over the sky, the sun's finish fill and the water, at rest and at every turn. Where one of the scene's ink lines crosses behind a plate, the plate's boundary is still carried by the paper inside its outline, ink on paper at 17.30 to 1 (DESIGN RN-2). At 1440 by 900, the case CP-641's scenario checks (`.behave/features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:160`), the ring's arc stays at x ≥ about 575 through the header's row at every corner turn, and the view's plates end near x ≈ 450 with the pause control at the right end. So the checked case meets the bar with no exception, and the request's "UX-A2's contrast holds at every moment" is delivered there in full.
**Owner:** none — for shukuba-refine
**Status:** open
