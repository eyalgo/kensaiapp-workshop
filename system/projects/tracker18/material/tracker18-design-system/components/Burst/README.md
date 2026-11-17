The celebration when a task is done: the card pops, a burst of particles leaves the button, and one word appears.

**You provide:** the element that was completed and the point the burst starts from, usually the Done button.

- 24 to 40 small rectangles in `flare`, `pulse`, `ion` and `go`, thrown upward and pulled down by gravity. All gone within `dur-epic`.
- The card scales to 1.08 and settles on `ease-spring`. Its border turns `go`.
- The word is "Done." in the display face, in `go`. One word, with a full stop.
- Only for completion. Never for a save, an add or a move.
- One burst at a time. Finishing ten tasks in a row gives ten bursts, never a pile-up: a new burst replaces the last.
- Draw particles on one canvas over the scene with `pointer-events: none`. Do not create an element per particle.
- Under reduced motion there is no burst and no pop. The border turns `go` and the word appears.
