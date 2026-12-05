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
- **Answer:** <the owner fills this in>

## 2. Choices to confirm

### 2.1 Keep the poster columns wide and reflow before text has to shrink
- **Drafted into DESIGN.md:** Layout keeps the observed 320–372px columns, adds a 960px
  single-column breakpoint with 16px narrow margins, a five-row maximum compact seed list
  lowered by available space, and a 560px maximum setup panel. None is a fixed text height.
- **Grounds:** UX-F7, UX-I18 and UX-A11; the approved reference's columns and five-row list.
  The breakpoint, narrow margin and setup width are CDO choices, with their reason in RN-3.
  Overriding moves those fit values and compact-list budgeting; the approved type stays intact.
- **Confirm or override:** confirm (stand-in answer, not the owner's)

### 2.2 Use the same hard-edged controls for answers, find fields, setup and layers
- **Drafted into DESIGN.md:** {components.field}, the three-to-eight-line answer field, and
  shared focus/press/layer treatments. Focus is a 2px paper separator and a 3px ink ring.
  A pressed main button travels 2px into its shadow. Every action has a 44px minimum target.
- **Grounds:** approved panel/button geometry; UX-S3a, UX-I4, UX-A2, UX-A5 and UX-A10.
  These additions give the fields and screens the references do not draw a complete treatment
  without adding a palette. RN-4 carries the reason. Overriding moves field sizes, focus,
  pressed feedback and layer styling together, not their UXD behaviour.
- **Confirm or override:** confirm (stand-in answer, not the owner's)

### 2.3 Let waiting reduce other motion, and move its flag while its question stays still
- **Drafted into DESIGN.md:** a leading waiting panel's top-edge flag rises 4px over 1.8s;
  while any item waits, the running hop becomes 8px and ambient travel one quarter of its
  normal amplitude. Periods stay as approved. Live changed marks rise 8px over 240ms and
  retain their state word. Pause/reduced motion replaces all of these with static states.
- **Grounds:** UX-I7 makes waiting the most prominent moving item, including choices,
  documents and gone walks with no corresponding stone. The reference's normal running hop
  is 36px. This is a proposed change to its unqualified amplitudes, explicitly recorded in
  RN-6 and Traceability. The question and entered text stay still so attention does not cost
  reading. This is the aesthetic risk that needs your eye. Overriding moves flag geometry,
  conditional amplitudes and live-change motion together; it does not re-choose the approved
  palette, scene, period table or the requirement that waiting leads.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.4 Keep live changed marks brief and retain their state word

> Raised by this companion-self-answer run from item 2.3; no producing run wrote this item.
> This is the answered live-state-change half, independent of the waiting-attention treatment.
> Item 2.3 is left asking only about its waiting flag and conditional motion amplitudes.
> The reasoning is in `products/ka-desk/docs/trail/design/self_answer-1.md`.

- **Drafted into DESIGN.md:** Live changed marks rise 8px over 240ms and retain their state
  word. They finish even when later readings arrive. Counting clocks do not move.
  Pause and reduced motion replace the effect with the persistent word immediately.
- **Grounds:** UX-I8 requires a movement and a lasting word for a state change, with words
  alone under pause or reduced motion (`products/ka-desk/docs/UXD.md:L388-L388`).
  DESIGN applies that independently of its waiting-amplitude proposal
  (`products/ka-desk/docs/DESIGN.md:L500-L506`, `products/ka-desk/docs/DESIGN.md:L515-L521`).
  The stand-in confirms this half because the mark finishes promptly while reading text stays
  still; this does not approve any departure in the waiting-attention treatment.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the design language

None.
