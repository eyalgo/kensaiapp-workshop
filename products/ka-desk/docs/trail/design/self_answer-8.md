# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/design_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-10
- **Sources re-read:** None. The answer rests on the UXD, the design language and the product's own code, all in this repository.

## Items worked

### 3.1 — How the panel that holds focus enters, when a fade would hide the focus ring inside it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** answered
- **Why:** For the panel that holds focus when the entrance starts, the opacity change yields. The
  rise stays, and so does the focus rule. That panel enters at full opacity, with the same 22px
  rise, the same 0.8s timing and curve, and the same place in the 60ms stagger as every other
  panel. Every other panel keeps its rise with opacity. The focus ring moves with its control
  during that rise.

  *Seat.* The question is which of two statements in the design language gives way, and the edit
  lands in the design language's *Motion* section. The answer commits no person, money or outside
  party; it settles the document's own consistency under an accessibility bar the UXD has already
  committed to. So it is this seat's, answered in the owner's place. It is not a call the owner has
  reserved: the owner's motion decisions so far (`trail/design/cycle-3.md:L22-L34`) concern how much
  the scene moves while something waits, not how a panel's entrance treats focus.

  *It cites an occurrence, so it is answered on its merits.* The item asks the language to state a
  case it does not state now, and it cites a site in the product where that case is present:
  `products/ka-desk/web/src/motion/entrance.ts` lines 44–50, which the run read. So the "not until
  it occurs" rule for raised items does not apply.

  *The question, read again.* There is no draft to weigh. The item reports the product's reading
  without proposing it. It asks one question: which statement yields for that one panel. Three
  answers are possible. (a) Every panel fades, and the ring is hidden for up to 0.8s. (b) The
  focused panel takes no entrance at all and stands still while the others arrive. (c) The focused
  panel rises without fading.

  *Why not (a).* UXD UX-I19 says "Focus is placed before it starts", so whenever focus is inside a
  panel, it is there from the entrance's first frame. A panel starting at opacity 0 hides the
  focused control and its ring. UX-A5 requires that "Keyboard focus is always visible", which is
  WCAG 2.2 2.4.7. The design language's own Do's say to keep focus entirely visible. An ornamental
  fade does not outrank a committed accessibility bar.

  *Why (c) and not (b).* Both keep focus visible, so the choice comes down to which is the smaller
  departure from the language. (c) removes only the property that does the hiding and keeps the
  panel in the entrance's shared rhythm, so the panel layer still arrives as one, which is the
  entrance's stated duty ("Establishes the panel layer"). (b) would remove the entrance from the
  very panel the owner is meant to read first, usually the leading waiting item (UX-I14), with no
  requirement asking for it. A moving focus ring does not breach the focus rule or the UXD. UX-A13
  forbids an effect moving a control out of reach "once a transition ends", which allows movement
  while it runs. The *Focus* rule's "is immediate, does not animate" is about the ring itself: it
  has no fade or grow of its own when focus arrives or leaves. Riding with its control is not the
  ring animating. I was close to (b). What would tip it is a rendered test showing a 22px moving
  ring is hard to follow. The entrance lasts 0.8s, and any key, press or focus change ends it at
  once, so I judged that risk small.

  *Against the settled record.* The answer moves no settled requirement. The *Panel entrance* row
  keeps its values. The stagger, its 300ms cap, "only on opening a screen, never on a poll" and
  "First input finishes the entrance immediately" are unchanged. The layer order, which keeps the
  focus ring above every panel, is unchanged. The 5px focus treatment's "never clipped by a panel or
  list scroller" now has to hold during the rise as well as after it, and the answer says so. UX-I7
  (the leading waiting item moves more than anything else) is unaffected, since every panel already
  rises 22px on entrance and this answer adds no movement.

  *On the failure paths.*
  - *Empty or absent:* no panel holds focus (focus in the header, or nothing focused). Then every
    panel fades and rises as the table says. The header sits above the panels in the layer order,
    so a ring there is never covered.
  - *Concurrent:* focus moves while the entrance runs. A focus change is first input
    (`entrance.ts` line 17 lists `focusin`), so the entrance finishes at once and no panel is left
    half-transparent around the new focus. The same holds when a live reading removes the focused
    control and focus goes to what replaces it (UX-I11).
  - *Stale:* which panel holds focus is read once, when the entrance starts. Focus cannot change
    without ending the entrance, so that reading cannot go out of date while it matters.
  - *Delayed by the stagger:* if the focused panel is not first in order, it waits at its starting
    point, 22px low, at full opacity, so the ring stays visible while it waits.
  - *Refused:* pause or reduced motion runs no entrance at all (*Motion*, static paused state), so
    the case does not arise.

  Not covered: whether a 22px moving ring is comfortable to follow on a rendered screen. Nothing in
  the record measures it, and the paragraph above says what would change the answer.

  The fold writes the ruling into *Motion*, beside the *Panel entrance* row or in the paragraph
  under the table, and adds the reading of "does not animate" to *Focus*. No token changes.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
