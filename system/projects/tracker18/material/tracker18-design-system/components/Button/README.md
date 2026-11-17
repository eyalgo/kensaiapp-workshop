Buttons in three kinds: primary (`flare`), secondary (`surface-2` with a `line` border) and danger (`alarm`). Each leans toward the pointer, glows on hover and focus, and ripples from where it was pressed.

**You provide:** a label that says what happens ("Add task", "Start", "Delete project") and the kind.

- One primary button per view. It is the only `flare` fill on the screen.
- Magnet: the button shifts up to a few pixels toward the pointer. It returns on `ease-spring`.
- Hover and focus: `glow-flare`, `glow-ion` or `glow-alarm` over `dur-fast`. The primary also runs one sheen sweep per hover.
- Press: scale to 0.96 in `dur-instant`. Release springs back.
- Ripple: starts at the pointer, in the label's colour, gone in `dur-slow`.
- Height 52px, never under 44px. Text on `flare` is `on-flare`; on `alarm`, `on-accent`.
- Under reduced motion: glow and colour changes stay. Magnet, sheen and ripple are off.
