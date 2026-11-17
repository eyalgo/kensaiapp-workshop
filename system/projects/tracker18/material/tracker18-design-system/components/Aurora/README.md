The ambient ground: three large blurred lights in `flare`, `ion` and `pulse` drifting behind the content, with a glass sheet over them.

**You provide:** the content of the glass sheet. Use Aurora for empty states, the sign-in screen, a hero, and behind a stage.

- Each light is a disc under `filter: blur(var(--blur-bloom))` at about 55 percent opacity. Each drifts on its own period, a different multiple of `dur-loop`, so the pattern never visibly repeats.
- Glass: `surface-1` at 68 percent with `backdrop-filter: blur(var(--blur-glass))`, a 1px `line` border, `radius-lg` and `lift-2`.
- Text on glass is `ink`, never `ink-muted`: the ground behind it changes, so it needs the stronger colour.
- Aurora sits behind everything (`z-index: -1` in an isolated container) and takes no pointer events.
- Do not put Aurora behind a dense list or a form. It is for sparse screens.
- Under reduced motion the lights hold still.
