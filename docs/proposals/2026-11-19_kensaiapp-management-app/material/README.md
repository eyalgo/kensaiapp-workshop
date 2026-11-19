# The look of the KensaiApp management app: rules, tokens and three reference screens

This folder holds the look the owner approved for the KensaiApp management app on 2026-11-19. A
writer of the product's documents can read the rules here. A developer can copy the tokens and open
the three reference screens in a browser. The requirements the look serves are in `../brief.md`.

It is a first design, drawn in one session. It is not a finished design system: it has one theme,
one screen and no packaged components.

## What is in this folder

| File | What it is |
|---|---|
| `tokens.css` | The colours, type, shapes and motion values as CSS custom properties. |
| `tokens.json` | The same values as data, each with a line on its use. |
| `reference/project-view-waiting.html` | The project view when a step waits on the owner. |
| `reference/project-view-running.html` | The project view while a walk runs and nothing waits. |
| `reference/project-view-resting.html` | The project view when no seed is picked. |

Each reference screen is one HTML file with its own styles. It needs no build step. It loads two
font families from Google Fonts, and it shows fallback fonts without a network.

The reference screens are pictures of the look, not code to ship. They hold no logic, and their
buttons do nothing.

## The idea in six rules

1. **The journey is a place.** A project is a path of stepping stones across water. The open
   station is a gate on the path. The finish line is on the horizon, under the sun.
2. **One colour has one job.** Red marks what waits on the owner. Blue marks what is done, what is
   running and what can be picked next. Yellow marks the finish line. Orange is for the sun's rays
   and nothing else.
3. **Flat, like a printed poster.** A shape has one colour, a dark outline and a hard shadow. The
   look uses no soft glow, no blur and no colour fade.
4. **Everything moves, and one control stops it.** Clouds drift, the rays turn, the water laps and
   the gate's lanterns sway. A "Pause motion" control stops all of it. The operating system's
   reduced-motion setting stops it too.
5. **Motion points at what waits on the owner.** The stone that needs the owner pulses and sends
   out red ripples. Nothing else on the screen moves as much.
6. **Depth carries order.** What is near the owner is next. What is far is later. Panels of words
   stand at the sides and turn slightly toward the centre.

## What each thing on the screen stands for

| On the screen | What it stands for |
|---|---|
| A stone on the path | One step of the change in flight. |
| A blue stone | A step that is done, or a change already merged. |
| A red stone with ripples and a hovering red ball | The step that waits on the owner. |
| A white stone with a hopping blue ball | The step that is running. |
| The gate with two lanterns | The open station. |
| A post with a white square, past the gate | A station still ahead on the same seed. |
| A blue ring that bobs beside the path | A seed nobody has picked yet. |
| The yellow bar and its label on the horizon | The finish line. |

## Colour

| Token | Value | Use |
|---|---|---|
| `ink` | `#15171A` | Text, outlines, hard shadows, and stones not yet reached. |
| `paper` | `#FBFBF6` | Panels, buttons and labels. |
| `sky` | `#DCE5FB` | The sky. |
| `water` | `#BFE3D0` | The water below the horizon. |
| `water-shade` | `#7FB39D` | The shadow a stone casts on the water. |
| `muted` | `#4D5258` | Secondary text and small labels. |
| `line-soft` | `#9AA0A6` | The outline of a step not yet reached, in a list. |
| `waiting` | `#D2330F` | What waits on the owner. |
| `waiting-text` | `#B32A0C` | Small red text on paper. |
| `progress` | `#1F3FD1` | Done, running, and seeds that can be picked. |
| `finish` | `#FFC83D` | The sun, the finish line and its panel. |
| `rays` | `rgba(236, 118, 34, 0.74)` | The sun's rays. |

Rules:

- A colour never carries a meaning alone. The word is always beside it.
- White text goes on `waiting` and on `progress`. Ink text goes on `finish` and on `paper`.
- Text keeps a contrast of at least 4.5 to 1 against what is behind it.

## Type

- **Headings and labels in the scene:** Space Grotesk, weights 500 and 700.
- **Everything else:** Inter, weights 400, 500 and 600.
- **Names of files, steps and changes:** the system's monospace font.

A small label above a panel's heading is 11 pixels, upper case, with wide letter spacing.

## Shape

- A panel has a 12 pixel corner, a 1.5 pixel ink outline and a hard ink shadow 5 pixels down and
  right.
- A button has a 9 pixel corner and a 1.5 pixel ink outline. It is at least 44 pixels tall.
- The main button of a panel is filled, with a hard ink shadow 3 pixels down and right.
- A label in the scene has an 8 pixel corner and a hard ink shadow.
- A step in a list is a pill.

## Depth

- The scene has one vanishing line, 30% down the screen. That line is the horizon.
- The water is a plane tilted 64 degrees away from the owner. Stones lie flat on it. Labels, the
  gate, the posts and the seeds stand upright on it.
- The whole scene turns up to 7 degrees toward the pointer.
- The two columns of panels turn 5 degrees toward the centre.

## Motion

| What moves | How | Length |
|---|---|---|
| The rays | Turn around the sun, without stopping | 140 seconds a turn |
| The sun | Swells by 3.5% and back | 6 seconds |
| A cloud | Drifts sideways and back | 38 to 60 seconds |
| The water | Lines move toward the owner | 9 seconds |
| The stone that waits | Grows by 8% and back, with three ripples | 1.8 seconds, ripples 3.6 |
| The ball over the step that waits | Rises and falls | 2.2 seconds |
| The ball on the step that runs | Hops | 1.1 seconds |
| A seed | Bobs | 4.4 seconds |
| A lantern | Sways 5 degrees each way | 3.4 seconds |
| A panel, when the screen opens | Rises 22 pixels and fades in, one after another | 0.8 seconds |

## What in the reference screens is real and what is a sample

The session read this instance's tracker18 journey on 2026-11-19. The seed, its five stations, the
open station, the change's name, the five seeds not yet picked, the finish line and the trail
counts are as they stood on disk that day.

Three things are samples, drawn to show a state. Each is tagged "sample state" on its screen.

- The question in the "Waiting on you" panel.
- The step a change is on, in the waiting screen and in the running screen.
- The resting screen as a whole. tracker18 had a seed picked that day.

The line under "Reached when" is a shortened form of the seed's own text, not the station file's.
