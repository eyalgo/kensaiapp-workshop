A text field whose border becomes a beam of light that orbits it while it has focus.

**You provide:** a label, the input, and a placeholder that asks the question ("What needs doing?").

- At rest: a 2px `line` border on `surface-1`, the label in `ink-muted`.
- On focus: the border becomes the Beam gradient (`ion` into `flare`) and turns once per `dur-loop`. The field takes `glow-ion` and the label turns `ion`.
- The text inside never moves. Only the border does.
- Height 52px. The label is always visible above the field; it is never replaced by the placeholder.
- An error swaps the beam for a solid `alarm` border and puts the message under the field in `alarm`, with the word, not colour alone.
- Under reduced motion the focused border is a solid `ion` ring. No orbit.
