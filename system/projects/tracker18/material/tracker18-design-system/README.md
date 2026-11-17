# tracker18

The design system of tracker18, a task tracker that feels alive. It is motion-first. Work is a scene with depth: tasks are slabs on a stage, a change of state is a move you can watch, and finishing something is worth a small celebration.

tracker18 grows out of tracker17 and carries none of tracker17's visual rules.

**What is in it:** tokens for colour (two themes), type, spacing, radius, shadow and glow, and five motion families: duration, easing, depth, angle and lens. Nine reference components with live previews. No packaged component bundle: each preview is plain HTML, CSS and a few lines of script, written to be copied.

## The idea in four rules

1. **Depth is meaning.** The closer a thing is to you, the more it wants your attention now. Urgent work floats higher. Finished work sinks.
2. **Every change of state is a move.** Nothing swaps in place. A task that changes lane travels there. A count that changes rolls to its new value.
3. **The pointer is a light.** Surfaces answer where you are: a stage turns toward you, a slab tips, a sheen follows the cursor.
4. **Loud at the moments, calm in between.** Entrances, moves and completions are big. Reading and typing are still. Ambient motion stays behind content and never crosses text.

## Voice

Short, active, a little playful. Buttons say what happens: "Start", "Done", "Add task". Statuses are plain words: todo, in progress, done, cancelled. Celebrate with one word, not a sentence: "Done." Errors say what went wrong and what to do next. No exclamation marks outside a celebration.

## Colour

Night is the first theme and the one tracker18 was drawn in. Day is a full second theme, not an inversion.

| Role | Token | Use |
|---|---|---|
| Ground | `void` | The page. The deepest layer. |
| Slabs | `surface-1`, `surface-2`, `surface-3` | Rest, lifted, edge and underside. |
| Text | `ink`, `ink-muted` | On void and every surface. |
| Lead | `flare` with `on-flare` | The primary action. One per view. |
| Accents | `ion`, `pulse` with `on-accent` | Selection and light; highlight and celebration. |
| State | `go`, `wait`, `alarm` with `on-accent` | Done, in progress, overdue. Always beside the word. |
| Lines | `line` | Control borders and dividers. |

Rules:

- A state colour never stands alone. The word is always there.
- `flare`, `ion` and `pulse` are for action, light and delight. They never mean a state.
- Text on an accent uses its `on-` token. Never `ink` on an accent.
- In Night, accents glow (`glow-flare`, `glow-ion`, `glow-alarm`). In Day the same tokens become a coloured drop shadow, because light on light does not glow.

### Gradients

Tokens hold single colours. Gradients are recipes built from them:

- **Heat:** `linear-gradient(135deg, var(--flare), var(--pulse))`. Hero fills, the primary button's sheen, a celebration.
- **Current:** `linear-gradient(135deg, var(--ion), var(--pulse))`. Selection, the focus beam, in-flight trails.
- **Beam:** `conic-gradient(from <angle>, transparent, var(--ion), var(--flare), transparent)`. A rotating border on the focused field.

Gradients go on shapes and edges. Body text is never set in a gradient. A display heading may be, with `ink` as the fallback colour.

## Type

Three families, all from Google Fonts. Load them in the page; no font file ships.

- **Display, Unbounded.** Wide and heavy. Titles and one hero line. `display-xl`, `display-lg`, `display-md`.
- **Body, Manrope.** Everything you read. `title`, `body`, `small`.
- **Data, JetBrains Mono.** Counts, dates, ids and uppercase labels. `data-lg`, `data`, `label`. Use `font-variant-numeric: tabular-nums` so rolling numbers do not jitter.

## Space and shape

Spacing runs 4, 8, 12, 16, 24, 32, 48, 64 (`space-1` to `space-16`). The floor grid of a stage is drawn at `space-12`.

Corners are generous: `radius-sm` for controls, `radius-md` for slabs, `radius-lg` for stages and glass, `radius-pill` for chips and orbs.

## Depth

Depth is `translateZ`, on a parent with `transform-style: preserve-3d` under a `perspective` from the lens family.

| Token | Distance | What sits there |
|---|---|---|
| `z-sunk` | −12px | Done and cancelled work |
| `z-0` | 0 | The floor: grid and lanes |
| `z-1` | 16px | A slab at rest |
| `z-2` | 40px | High and critical priority at rest |
| `z-3` | 96px | Hovered or focused: lifted to be read |
| `z-4` | 220px | In flight, or entering the scene |

- **A slab has thickness.** Its underside is `surface-3`, drawn as stacked 1px shadows. Thickness is priority: 2px low, 4px medium, 7px high, 10px critical.
- **The stage rests at `tilt-rest`** and turns up to `tilt-reach` toward the pointer.
- **A lifted slab turns flat to the viewer**, so what you are reading is never at an angle.
- **Text never rests beyond `tilt-rest`.** `tilt-drama` is for entrances and celebrations.
- **Shadows follow depth:** `lift-1` at rest, `lift-2` lifted, `lift-3` in flight.

## Motion

### The grammar

| Move | When | Duration | Easing | Properties |
|---|---|---|---|---|
| Press | Pointer down on a control | `dur-instant` | `ease-snap` | scale to 0.96 |
| Hover, focus | Pointer or keyboard arrives | `dur-fast` | `ease-spring` | lift, glow, sheen |
| Morph | A control changes state | `dur-base` | `ease-snap` | shape, colour |
| Travel | A slab changes lane | `dur-slow` | `ease-glide` | position, with a rise to `z-4` at mid-flight |
| Enter | A page or a group appears | `dur-epic`, siblings `stagger` apart | `ease-spring` | from `z-4` and `tilt-drama`, opacity |
| Exit | Something leaves | half its entrance | `ease-exit` | opacity, a small drop |
| Ambient | Always, behind content | `dur-loop` or longer | linear or ease-in-out | background only |
| Celebrate | A task is done | `dur-epic` | `ease-spring` | a burst, then stillness |

### Rules

1. **Reduced motion is a full design, not an off switch.** Under `prefers-reduced-motion: reduce`: no travel, no entrance, no ambient loop, no burst, no pointer tilt. State changes become an instant swap with a `dur-fast` opacity fade. Depth stays, as a static scene.
2. **Animate `transform` and `opacity`.** Add `filter` and `box-shadow` only on small elements. Never animate layout on a stage.
3. **Motion never blocks input.** Everything is interruptible. A second click during a move works.
4. **One loop per view in the foreground.** The overdue pulse is the standing one. Ambient loops live behind content.
5. **Arrive slower than you leave.** An exit takes about half its entrance.
6. **Nothing moves under text you are reading.** Pointer tilt stops on a slab that has focus inside it.

### Effects

- **Glass:** `surface-1` at 60 to 70 percent opacity with `backdrop-filter: blur(var(--blur-glass))` and a 1px `line` border. For sheets over an ambient ground. Keep text contrast against the darkest and lightest thing behind it.
- **Bloom:** large discs of `flare`, `ion` and `pulse` under `filter: blur(var(--blur-bloom))`, drifting on `dur-loop` multiples. Background only.
- **Sheen:** a `radial-gradient` highlight positioned at the pointer, on slabs and primary buttons.
- **Trail:** during travel, a fading streak in the Current gradient behind the slab.
- **Burst:** 24 to 40 particles in `flare`, `pulse`, `ion` and `go` from the point of completion, gone within `dur-epic`.

## Iconography

No icon set ships. Draw icons as inline SVG strokes: 1.75px, round caps and joins, on a 20px grid, coloured by `currentColor`. Status indicators are components, not icons: see StatusChip.

## Accessibility

- Text is at least 4.5:1 on its surface in both themes. `line` is 3:1 against void and surface-1.
- Every state is a word. Colour, depth and motion only reinforce it.
- Every interactive thing has a visible focus state: a 2px `ion` ring at 2px offset, with `glow-ion` where the surface allows.
- Targets are at least 44px.
- Everything a pointer can do, a keyboard can do. Lift on hover is also lift on focus.

## The components

| Component | What it shows |
|---|---|
| Stage | The tilted 3D scene with a grid floor that turns toward the pointer |
| TaskSlab | A task as a slab: thickness by priority, lift, tip and sheen |
| LaneMove | A slab travelling between lanes when its status changes |
| Button | Primary, secondary and danger, with magnet, sheen and ripple |
| StatusChip | The four statuses as morphing indicators with their words |
| Field | A text field with a rotating focus beam |
| Tower | Counts as 3D blocks that rise |
| Burst | The completion celebration |
| Aurora | The ambient ground with a glass sheet over it |

## Using it

1. Load the three font families from Google Fonts.
2. Load this system's `tokens.css`. Every token is a CSS custom property: `var(--flare)`, `var(--dur-slow)`, `var(--z-3)`, `var(--font-display)`.
3. Set `data-theme="night"` or `data-theme="day"` on the root element.
4. Copy a component's preview as the starting point. Each is self-contained and reads only tokens.
