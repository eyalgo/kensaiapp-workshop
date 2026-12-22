# DESIGN open issues — ka-desk

> Companion to `DESIGN.md`. Answer inline in each **Answer** or **Confirm or override** slot,
> commit this file, then re-run `product-design`. The run preserves an answered companion
> whole in `docs/trail/design/` before folding it. When nothing remains unresolved, it removes
> this companion; its absence means the design language is done.

## 1. Open issues

### 1.1 Should the water strokes keep the reference's soft edge or the written no-fade rule?
- **Why it matters:** DESIGN § Elevation & Depth uses a hard-clipped water-stroke field. The
  approved reference uses a radial opacity mask, but UXD § 9 and the material's rule 3 say no
  colour fade. Both belong to the approved input, so choosing the intended edge needs your word.
- **What was searched:** the material README's six rules; `tokens.css` and `tokens.json`;
  `reference/project-view-waiting.html:30` and the matching water styles in the running/resting
  references, under `docs/proposals/2026-11-19_kensaiapp-management-app/material/`; UXD § 9.
  The mask softens opacity across the stroke field; no answer trail supplies an exception.
- **Answer:** Keep the reference, including the water strokes' soft edges. (owner's answer)

## 2. Choices to confirm

### 2.3 Let waiting reduce other motion, and move its flag while its question stays still
- **Drafted into DESIGN.md:** a leading waiting panel's top-edge flag rises 4px over 1.8s;
  while any item waits, the running hop becomes 8px and ambient travel one quarter of its
  normal amplitude. Periods stay as approved. Pause/reduced motion replaces these with
  static states.
- **Grounds:** UX-I7 makes waiting the most prominent moving item, including choices,
  documents and gone walks with no corresponding stone. The reference's normal running hop
  is 36px. This is a proposed change to its unqualified amplitudes, explicitly recorded in
  RN-6 and Traceability. The question and entered text stay still so attention does not cost
  reading. This is the aesthetic risk that needs your eye. Overriding moves flag geometry
  and conditional amplitudes together; it does not re-choose the approved palette, scene,
  period table, confirmed live-change mark or the requirement that waiting leads.
- **Confirm or override:** confirm — the other animations should quiet down, but not completely stop. (owner's answer)

## 3. Raised from downstream — an item from a seat that did not write the design language

None.
