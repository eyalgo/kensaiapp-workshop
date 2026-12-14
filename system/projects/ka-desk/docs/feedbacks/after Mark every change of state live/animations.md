# The animations of ka-desk's project view: what each one is, and what was built

Written by Claude in a Cowork session on December 14, 2026, at the owner's request. Claude drew the
approved look on November 19, and wrote the material that described it.

This file describes every animation of the project view in plain words: what moves, where it is,
what it stands for, how it moves and when. A reader can use it to check the app against the approved
look, and to see which animations the earlier input never described.

The approved look is in `docs/proposals/2026-11-19_kensaiapp-management-app/material/`. Its three
reference screens are in the `reference/` folder there. The build described here is the code under
`products/ka-desk/web/src/` as it stood on December 14, 2026. Claude read that code and did not run
the app.

## Why the earlier input was not enough

The material's `README.md` has a motion table with one line for each animation. Each line says what
moves and for how long. Three things are missing from it, and each one led to a wrong reading.

1. **It does not say where a thing is, or whether it lies flat or stands up.** The whole scene
   depends on that difference.
2. **It describes only motions that repeat.** It says a change of state is shown as a movement. It
   never says which movement. The three reference screens are three still states, and no screen
   shows a state changing into another.
3. **The reference screens carry one leftover style.** Their stylesheet still has a rule named
   `.rays` for a dashed ring around the sun. No element uses it. Claude removed the ring on
   November 19 and left the rule behind. `products/ka-desk/docs/DESIGN.md` lists "dashed sun ring
   90s linear turn" in its motion table because of it. The ring is not part of the approved look.

## How the scene is laid out in depth

An animation can only be read once the scene is.

- **The horizon** is a level line 30% of the way down the window. The sky is above it and the water
  below it.
- **The water is one flat plane, tilted 64 degrees away from the viewer.** Its near edge is at the
  bottom of the window and its far edge is at the horizon. The viewer's eye is level with the
  horizon, so a thing drawn farther up the plane is smaller.
- **Some things lie flat on that plane.** These are the stones, the ripples, the lines on the water
  and the finish bar. A round stone lying flat is seen as a wide, low oval.
- **Other things stand upright on that plane.** These are the gate, the posts, the seeds, the two
  balls and every label. Each stands on the spot where it touches the water.
- **There is no road.** The stones are the path. They follow a winding line from near to far.
- **The path, read from near to far:** changes already merged, as blue stones at the bottom edge.
  Then the steps of the change in flight, one stone for each step. Then the gate of the open
  station. Then one post for each station still ahead on the seed. Then the finish bar at the
  horizon, with the sun behind it.
- **The seeds stand beside the path**, to its left, at different depths.

## Animations that always run

These run whatever the project's state is. They are the background.

| What | Where | How it moves | Length |
|---|---|---|---|
| The sun's rays | Flat orange wedges that fan out from the sun's centre and fill the sky | The whole fan turns around the sun's centre, clockwise, at a steady speed, without stopping | 140 seconds a turn |
| The sun | A yellow disc centred on the horizon. Its lower half is behind the water | Grows by 3.5% from its centre and shrinks back, slowing at each end | 6 seconds |
| The lines on the water | Thin blue lines across the water plane, 2 pixels thick, one every 46 pixels | All lines slide toward the viewer by one gap, then the loop repeats without a visible jump | 9 seconds |
| A lantern | Two yellow lanterns hang under the gate's blue top beam | Each swings 5 degrees left and 5 degrees right around its top edge. The two are out of step | 3.4 seconds |
| A seed | A blue ring with a white centre, standing beside the path | Rises 9 pixels and settles back. Each seed starts at a different moment | 4.4 seconds |

The reference screens also show clouds that drift sideways. The owner has asked for the clouds to be
removed, as `feedback.md` beside this file records. They are no longer part of the look.

The rays are the largest motion on the screen. They are slow enough to stay in the background, and
they are the first thing a viewer notices as alive.

## Animations that mark a state

Each of these runs only while its state holds. It is how the scene points at something.

### A step waits on the owner

This is the loudest thing on the screen, by the owner's rule that motion points at what waits.

- **The stone** of the waiting step is red with a dark ring. It lies flat. It grows by 8% and
  shrinks back every 1.8 seconds, like a heartbeat.
- **Three red rings** leave that stone, one every 1.2 seconds. Each starts at the stone's size, grows
  to 5.5 times that size over 3.6 seconds, and fades to nothing as it grows. The rings lie flat on
  the water, so they are seen as widening ovals.
- **A red ball** stands in the air above the stone. It rises 16 pixels and sinks back every
  2.2 seconds, slowly, as if floating.
- **A red label** stands beside the stone and names the step. It does not move.

### A step is running

- **The stone** of the running step is white with a dark ring. It lies flat and does not move.
- **Three blue rings** leave it in the same way as the red ones.
- **A blue ball** stands above the stone. It hops 36 pixels up and back every 1.1 seconds. The hop
  is quick, twice as fast as the red ball's float, so the two are never mistaken.
- **A blue label** stands beside the stone and names the step. It does not move.

### Nothing is running and nothing waits

No stone pulses and no ball is drawn. The always-running animations go on.

## Animations for a change of state

**The approved look never drew these, and the earlier input never described them.** Everything in
this section is Claude's proposal of December 14, 2026. The owner has not ruled on any of it.

One rule comes first, and it is the owner's requirement in other words. **A live update changes
the things already on the screen. It never builds the screen again, and it never plays the opening
of the panels again.**

| The change | Proposed movement | Length |
|---|---|---|
| A step finishes and the next one starts | The blue ball makes one long hop from its stone to the next. The stone it leaves turns blue as the ball lifts off. The stone it lands on turns white, and its rings start | 0.6 seconds |
| A running step stops with a question | The ball stops hopping and turns red. The stone turns red and sends its first ring at once. The ball then floats | 0.4 seconds |
| The owner answers, and the step runs again | The ball and the stone turn blue and white again. The red rings in flight finish and no new one starts. The ball hops | 0.4 seconds |
| A change is merged | The ball hops off the last stone toward the gate. All stones of that change are now blue. They slide toward the viewer and settle at the bottom edge | 0.8 seconds |
| A new change opens | Its stones rise out of the water one after another, the nearest first | 0.3 seconds each, 60 milliseconds apart |
| The open station is reached | The gate's lanterns swing wide once, to 15 degrees. The gate then slides toward the viewer and out of view. The nearest post grows into the new gate | 1.2 seconds |
| A seed is picked | Its ring travels from beside the path to the path's near end and shrinks into the first stone | 0.8 seconds |
| A new seed appears | Its ring rises out of the water and begins to bob | 0.4 seconds |
| A line of text in a panel changes | The changed line rises 8 pixels into place. The build already does this | 0.24 seconds |

**A thing keeps its place.** Adding or removing one stone, post or seed never moves another one.
Each thing's place comes from what it is: a step's place in its change, a station's place on its
seed. The number of stones comes from the chain's own list of steps, which was eleven on
November 19 and has grown since.

Two limits apply to every row. A change that arrives while motion is paused is shown at once in its
final state, with no movement. And a movement in the scene never moves or hides the words in a
panel.

## Animations of the frame around the scene

- **The panels open once.** When a project view first appears, each panel rises 22 pixels and fades
  in over 0.8 seconds, one shortly after another. This happens when the view opens, and never
  again while the same project stays open.
- **The scene turns toward the pointer.** As the pointer moves, the whole scene tilts up to
  7 degrees toward it and follows with a short delay of 0.3 seconds. The panels do not tilt with it.
- **Each column of panels is turned 5 degrees toward the centre.** This is a fixed pose, not a
  motion. It suits a short panel. A panel taller than the window slants at its top and bottom.

## Stopping all motion

One control, "Pause motion", stops every animation in this file. The operating system's
reduced-motion setting does the same. A stopped scene shows every thing at rest, in its place, with
its colour. No state is told by motion alone, so a stopped scene still says everything.

## What was built, and how it differs

The source for each row is the file named in it, read on December 14, 2026.

| Animation | In the build | Difference from the approved look |
|---|---|---|
| The sun's rays, the sun's swell | Not built. `view/scene.ts` draws no sun | Missing |
| The lines on the water | Built in `motion/ambient.ts`, 9 seconds | The lines are 6 pixels thick, by `.scene-water-lines` in `style.css`. The approved lines are 2 pixels |
| A lantern's swing | Built, 5 degrees, 3.4 seconds | The lanterns are white. The approved lanterns are yellow |
| A seed's bob | Not built. No seed is drawn | Missing |
| The waiting stone, its rings and the red ball | Not built | Missing |
| The running stone and the blue ball's hop | Built, 36 pixels, 1.1 seconds | The stone is dark, and the approved running stone is white. No rings. No other step has a stone |
| A step finishes and the next one starts | The old stone and its ball are removed and a new pair is drawn, by `view/scene.ts` | No movement between the two. The gate and the post also change sides and depth |
| A change of state | A changed line of text rises, in `motion/rise.ts` | Nothing in the scene moves |
| The panels' opening | Built in `motion/entrance.ts` | It may play again on a live update. `feedback.md` gives the reason to suspect it |
| The scene's turn toward the pointer | Built in `motion/turn.ts`, 7 degrees, 0.3 seconds | None found |
| The clouds' drift | Built | The owner asked for the clouds to be removed |
| Pause and reduced motion | Built in `motion/state.ts` | None found |

Three things in the build are not animations, and they change how every animation reads.

- **A white road** is drawn under the path. The approved look has none.
- **Stones, gates and posts stand on one ground line** and are pushed back in depth by their place
  in a list. The approved stones follow a winding line, with the gate at the far end of them.
- **An object's side and depth depend on how many objects there are.** `style.css` sets the side by
  whether the object's place is odd, and the depth by its place divided by the count. So adding or
  removing one object moves all the others. In the approved look a thing keeps its place until its
  own state changes.
- **A post is a white pill.** The approved post is a thin dark post with a small white square on
  top.
