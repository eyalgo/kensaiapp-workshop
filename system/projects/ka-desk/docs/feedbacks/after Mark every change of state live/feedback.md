# ka-desk app feedback

## Owner feedback

- “It doesn't look good.” (Owner’s app trial, December 14.)
- The owner initially saw no animation. After starting the walks, the owner saw the blue ball hopping (owner’s app trial and follow-up, December 14).
- The owner later saw the walk still running with no blue ball visible. The owner guessed that tests might be running at the time (owner’s app trial follow-up, December 14).
- The owner saw the entire screen refresh (owner’s app trial follow-up, December 14).
- The owner reported that a halted walk does not show up in the app (owner’s app trial follow-up, December 14).
- “there is motion of the blue faded lines.” (Owner, in a Cowork session, December 14.) The blue lines are the lines on the water.
- “I just added a new screenshot that shows mid-walk. the previous steps are gone. when the step switched, the refresh was weird.” (Owner, in a Cowork session, December 14.) [Mid-walk](<Screenshot 2026-12-14 at 10.24.17.png>)
- The clouds are still there despite the owner’s earlier request to remove them (owner’s app trial, December 14). The outlined cloud shapes are visible in both captures. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>) · [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)

## Screenshot review

- **The project status is hard to read at a glance.** The title and header say “State cannot be shown yet,” while the running panel says “Nothing is running” and the station panel shows a current station. It is unclear which reading is unavailable. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)
- **The station card overwhelms the view.** It displays a long “Reached when” block with literal Markdown, a numbered checklist, and test commands. The picked seed appears farther down as `seed.md`, and the progress summary sits below the long text. Put the human-readable station and seed names and progress summary first, with the full criteria available on demand. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>) · [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)
- **The scene and panels compete for space.** The road, horizontal ground lines, and heavy gate take up much of the center while the project text sits in a narrow, tilted panel. The tilt makes the wrapped prose harder to scan. In the lower capture, the app header and motion control are out of view. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>) · [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)
- **The unavailable messages dominate the left column.** Four separate explanations fill the waiting card, and the empty seed card adds another. Group unavailable readings so the content that is available is easier to find. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)
- **Motion during a walk and motion controls.** The owner saw the blue ball hop after starting the walks. The top capture shows a “Pause motion” control. Check whether Pause and macOS Reduce Motion stop the hopping and how the app shows a live state change. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)

## Claude's feedback

Written by Claude in a Cowork session on December 14, at the owner's request. It rests on the three
captures in this folder and on the product's code as it stood that day, under
`products/ka-desk/web/src/`. Claude did not run the app, so every remark on motion comes from the
code and from the owner's words above. The approved look is in
`docs/proposals/2026-11-19_kensaiapp-management-app/material/`. A fuller account of each animation
is in [animations.md](animations.md), beside this file.

### The scene is not yet the approved scene

- **A white road was added, and the approved look has none.** In the approved look the stepping
  stones are the path, and they lie on open water. The road is `.scene-path` in `style.css`. It also
  stops short of the horizon with a flat end, which reads as a ramp. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)
- **The sun, its rays and the finish line are missing.** They are the landmark of the approved look
  and its largest motion. Without them the horizon is an empty line, and nothing shows where the
  project is heading. `view/scene.ts` draws no such object. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)
- **The gate is not the approved gate.** The approved gate has a blue top beam, two yellow lanterns
  and a label with the station's name. The built gate is all black, its lanterns are white, and it
  carries no name. It also stands off the road's centre, so its right leg is inside the road. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)
- **The white pill on the road is a post, and it does not read as one.** A post stands for a station
  still ahead. The approved post is a thin dark post with a small white square on top. The built
  one, `.scene-post`, is a white pill with a round top. Nothing tells a viewer what it is. [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)
- **Every object stands on one ground line.** `style.css` puts stones, gates and posts on the same
  line and moves each one back in depth by its place in the list. The approved stones lie on the
  tilted water and follow a winding line, with the gate at the far end of them.
- **The lines on the water are three times as thick as approved.** `.scene-water-lines` draws a
  6 pixel line every 46 pixels. The approved look draws a 2 pixel line. The thick lines pull the eye
  to the water, away from the path. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)
- **No colour carries a meaning on this screen.** The approved look gives red, blue and yellow one
  job each. A station is open here, yet nothing is blue or yellow. The scene looks unfinished more
  than it looks calm.
- **The sea does not reach the bottom of the page.** The lower capture shows a strip of sky colour
  under the water, at the bottom edge and at the right edge. [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)

### The mid-walk capture

- **Only the running step has a stone.** The approved look shows every step of the change at once:
  the finished steps in blue, the running step in white, and the coming steps in dark. Here one dark
  stone stands alone, so the path shows no progress. The panel gives the reason in its own words:
  "Its place in the chain can't be shown yet". The app is not told the chain's steps. [Mid-walk](<Screenshot 2026-12-14 at 10.24.17.png>)
- **The running stone is dark, and the approved one is white.** A dark stone is the approved sign of
  a step not yet reached. The blue rings that leave a running stone are also missing. [Mid-walk](<Screenshot 2026-12-14 at 10.24.17.png>)
- **The gate and the post change sides when a stone appears.** Before the walk, the gate stood left
  of the road and the post stood right. In the mid-walk capture the gate is on the right, the post
  is on the left, and both are farther away. `style.css` sets an object's side by whether its place
  among the scene's children is odd, and its depth by its place divided by the count. So one new
  object moves every other object at once. This is the most likely cause of the weird refresh the
  owner saw at a step switch, and it has not been confirmed by a run. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>) · [Mid-walk](<Screenshot 2026-12-14 at 10.24.17.png>)
- **A step switch removes one stone and draws another.** `view/scene.ts` keeps a drawn object by its
  key and removes it when the key is gone. If each step has its own key, the stone and its ball
  vanish and a new pair appears, with no movement between them. The approved idea is one ball that
  travels from stone to stone.
- **The stone is off the road.** Its right half is on the road and its left half is on the water. [Mid-walk](<Screenshot 2026-12-14 at 10.24.17.png>)
- **"Running now" reads as a log.** It names the step twice, marks three lines "New", and ends with
  "Something shown here before is no longer given". The approved panel says one thing: which step is
  running, and its place among the steps. [Mid-walk](<Screenshot 2026-12-14 at 10.24.17.png>)
- **The header and the panel disagree on age.** The header says "Updated · 33 min ago" while the
  panel marks lines "just now". [Mid-walk](<Screenshot 2026-12-14 at 10.24.17.png>)
- **The running step is `spec-fold`, which the approved screens do not have.** They show eleven
  steps, as the chain stood on November 19. The number of stones must come from the chain, never
  from that count.

### The panels

- **The right panel is too tall for its turn.** A panel turned toward the centre keeps level lines
  only while it is short. This one is taller than the window, so its top and bottom edges slant and
  its lines of text slant with them. The turn was drawn for panels of a few lines. A long panel
  should scroll inside a fixed height, or stand unturned. [Top of the view](<Screenshot 2026-12-14 at 09.30.28.png>)
- **The panel shows a path that starts at the owner's home folder.** It appears twice, for the
  station and for the seed. This instance is public, and a capture of this screen publishes that
  folder. The path should start at the instance's root. [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)
- **The path shows the journey's Japanese folder names.** The owner ruled on November 19 that the
  surface uses plain words. A path through `journey/shukuba/` puts the other names back on screen.
  A "Copy path" button with no path printed would keep the rule.
- **File names stand where names should.** The station is shown as a dated file name, and the seed
  is shown as `seed.md`. The approved screens show each one's title in plain words.
- **The page scrolls as a whole.** In the lower capture the header and the pause control have left
  the screen. The approved look keeps the header and the scene still, and a long panel scrolls
  inside itself. [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)
- **The trail band covers the near end of the path.** That is where the nearest stones and the ball
  belong, so the band hides the part of the scene that changes most. [Lower part of the view](<Screenshot 2026-12-14 at 09.30.40.png>)
- **"Can't be shown yet" reads as a fault.** The phrase appears nine times across the two captures.
  It describes the state of the build, which a user cannot act on. One short line, in one place,
  would say which readings are still to come.

### Motion

- **Four of the approved motions are built, and all four are quiet.** `motion/ambient.ts` runs the
  water lines, the cloud drift, the lantern swing and the blue ball's hop. The first three are slow
  and small, which fits the owner's first impression of no animation.
- **The motions that would be seen first are not built.** These are the turning rays, the sun's
  swell, the red pulse and ripples of a waiting step, and the bob of a seed. `view/scene.ts` draws
  none of the objects they belong to.
- **A change of state moves a line of text, and nothing in the scene.** `motion/rise.ts` lifts the
  changed line by 8 pixels over 240 milliseconds. That is easy to miss. The approved look says a
  change of state is shown as a movement, and it never said which movement. That gap is in the input
  Claude wrote, not in the build. `animations.md` proposes the missing movements.
- **The whole-screen refresh is most likely the entrance playing again.** `view/renderer.ts` calls
  `motion.enter` after it sets a new body, and the entrance fades every panel in from nothing. If a
  live update takes that route, the screen would blink as the owner describes. Claude has not
  confirmed this by running the app. A trace of `render` during one live update would settle it.
- **The clouds are still drawn.** `view/scene.ts` sets `CLOUD_COUNT = 2`. This matches the owner's
  remark above.

