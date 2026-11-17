Counts drawn as 3D blocks on a plate. Each tower is as tall as its count, in its state's colour, and rises from the floor when the view opens.

**You provide:** up to six counts, each with its word and its state colour.

- A tower is a real cuboid: front in the state colour, side darker, top lighter. Build it from three faces under `transform-style: preserve-3d`.
- Towers rise with `ease-spring` over `dur-epic`, each `stagger` after the one before. The number is on screen from the first frame; it does not wait for the tower.
- The plate turns slowly so the depth reads without a pointer.
- Zero is a thin tile, never a missing tower.
- The number and the word sit under the plate, flat to the viewer, in `data-lg` and `label`. The 3D plate is decoration for them and is hidden from assistive technology.
- A tower may be a link to the filtered list. Then the whole column is the target, at least 44px wide.
- Under reduced motion the towers stand at full height and the plate is still.
