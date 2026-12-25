# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** WCAG 2.2 *Understanding Success Criterion 1.4.11: Non-text Contrast*
  (`https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html`), re-read on 2026-12-25. It
  says the criterion "does not require that controls have a visual boundary indicating the hit
  area". A boundary is needed only "when there is no other visual way to identify the presence of
  the control". What must reach 3:1 is the visual information "necessary for a user to identify that
  a control is present" and "necessary to indicate state".

## Items worked

### 3.1 — In a narrow window the scene's own ink lines pass behind header plates, and the design language says a plate's ink outline clears 3:1 there

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** answered
- **Why:** The item offers two readings and leans toward neither, so there was no draft to weigh. I
  answered it from scratch. **The answer is the second reading, made exact.** A plate's boundary is
  carried by whichever edge of its outline clears 3:1 at that spot. Against the sky, the rays and the
  sun, the outer edge carries it. Where one of the scene's ink lines crosses behind the plate, the
  inner edge carries it. No halo is added.

  *Whose it is.* The edit lands in `DESIGN.md` alone, it commits nothing to a person or an outside
  party, and the item itself names the choice as the design language's. So it is this document's
  call, made in the owner's seat. It is not one of the owner's reserved calls. The owner's last word
  on the header (RN-15) was to remove its ground, and nothing in this answer adds one back.

  *Not "not until it occurs".* The item partly corrects a false sentence: RN-2 says every plate's ink
  outline clears 3:1 "over the scene at each moment", which is not true where an ink line crosses.
  It also cites a real occurrence: the product's stylesheet places the ring, the sun and the horizon
  where they reach the header in a 320 by 700 window. I checked that geometry
  (`products/ka-desk/web/src/style.css`). The scene is fixed to the window and its horizon sits 30%
  down. No narrow-width rule resizes the 470px ring or the 350px sun. At about 30px down, the ring's
  line sits near 9px and 311px across, so it crosses plates at the window's sides. The sun's outline
  reaches about 35px from the top, so it can cross plates in the middle.

  *Is the framing sound?* Mostly, with one gap. The item treats the crossing as ink meeting ink along
  the boundary. In fact the plate's ground is opaque, so the line is hidden behind the plate, and it
  touches the outline only where it crosses it: a short contact on each side. The one long contact is
  the horizon lying exactly along a plate's top or bottom edge. That can happen under a header that
  wraps tall, because the horizon is horizontal. In both cases the outline's inner edge still meets
  the plate's own ground. I measured those grounds with the same calculation RN-2 uses: ink on paper
  17.30 to 1, on white 17.96 to 1, and on the waiting fill 3.61 to 1. So the plate's edge is still
  visible on every plate except one. The item also left the focus ring out, and the focus ring has the
  same gap. RN-2 says that both the ring and every plate's outline clear 3:1 over the scene. *Focus*
  measures the ring only against "the sky and rays". At a crossing, the ring's 2px paper separator
  keeps ink against paper at 17.30 to 1, so the ring stays visible. The same rule covers the ring, it
  belongs to the same document, and the same seat owns it. So I answered it in the same slot rather
  than splitting the item.

  *The one ground below the bar.* The "Walk running" chip is filled with progress blue, and ink on
  progress is 2.30 to 1. Where an ink line crosses its outline, neither edge reaches 3:1 at that
  spot. The chip takes no action, and its white word on blue, at 7.81 to 1, says what it is. WCAG
  1.4.11 asks for 3:1 only on what identifies a control or its state, and the boundary of a control
  that has a visible label is not that (the source above, re-read today). The design language's
  stricter rule, that an interactive rectangle's outline carries its boundary (*Shapes*), covers
  controls, not this chip. So the answer holds, and I name this case rather than leave it hidden.
  This also checks against the UXD. UX-A2 asks controls, focus indicators and step-state shapes to
  hold 3:1 under 1.4.11, and this answer keeps every control's and the focus ring's boundary at 3:1 at
  every spot.

  *Why not a halo.* A halo is a pale rim around each plate, which is a new look. The reference does
  not draw one, and it would edge back toward the ground the owner had removed (RN-15). Paper on sky
  is 1.22 to 1 (RN-2), so a halo would not help the plate's edge against the sky. It would add a
  treatment to every plate to cover a crossing a few pixels long. I also considered keeping the
  scene's ink lines out of the header's band in a narrow window. That would not help a header that
  wraps tall at 200% text in a wide window, where the horizon can still pass behind a plate. So that
  reading does not cover every case, and this one does.

  *Failure paths.* **Empty:** a screen with no scene has only the sky behind the header, so the outer
  edge carries the boundary as written. **Stale and moving:** the dashed ring turns, the sun swells by
  3.5% and the pointer turns the scene by up to 7 degrees. Crossings come and go, and the rule holds at
  each moment because it is stated per spot rather than per still. **Paused or reduced motion:** the
  scene is in its resting pose, and the rule is the same. **Concurrent:** a focused header control
  whose plate sits on a crossing keeps both its plate's inner edge and its ring's paper separator.
  **Wide window:** the rule is not limited to a narrow window, because a tall-wrapping header can meet
  the horizon at any width.

  *What the fold changes.* RN-2's sentence that the focus ring and every plate's ink outline clear 3:1
  over the scene at each moment. The *Header* sentence that the outline, not the ground, carries the
  boundary against the sky (lines 522–525). The *Focus* sentence measuring the ring against the sky
  and rays (lines 464–465). Each should name the sky, the rays and the sun as what the outer edge is
  measured against, and add the crossing rule, including the progress chip's exception. No token
  changes.

  *What would have tipped me the other way.* A rendered check showing that a plate's edge cannot be
  made out at a crossing, for example where the horizon lies along a filled chip's edge. That would
  argue for the halo, and it would reopen this answer.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
