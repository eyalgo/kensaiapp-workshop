# PRD open issues — tracker18

> Companion to `PRD.md`. The CPO authored the PRD non-interactively; this file holds
> what it could not settle from the inputs. **Answer inline** — fill each **Answer** /
> **Confirm-or-override** slot — **commit this file**, then re-run `product-prd`. It folds
> your answers into the PRD and drops the resolved items. When nothing is left unresolved,
> `product-prd` clears this file: no file = the PRD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies
> this file whole to `docs/trail/prd/` — so what you decided, and why, stays readable
> and citable for good.
>
> **§§ 1–3 are the CPO's own questions. § 4 is not.** It holds what a seat downstream of the PRD —
> one that never wrote a line of it — found missing while working from the documents the PRD
> grounds. Same file, same fold, different asker.

---

## 1. Open issues — product-defining questions with no answer yet

None. Your ten setup answers settled every product question, and they are folded into the PRD.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 tracker18 follows tracker17's features and rules as they stand at tracker17's PRD version 9
- **Drafted into the PRD:** § Core Features and § UX Notes point at tracker17's PRD
  (`products/tracker17/docs/PRD.md`) as it stands at version 9, and do not copy it. A later change to
  tracker17's PRD reaches tracker18 only when tracker18's PRD says so.
- **Rationale:** You said every feature and rule stays as tracker17 defines it. Copying tracker17's
  rules into this PRD would make two copies that can drift apart. Pointing at tracker17's PRD keeps
  one. Pinning the version matters because tracker17's PRD can still change, and tracker18 should not
  change with it unnoticed. tracker17 is finished, so the pin is unlikely to bite. The alternative is
  to follow tracker17's PRD as it changes.
- **Confirm or override:**

### 2.2 tracker17's working code and tests are the preferred starting point
- **Drafted into the PRD:** § Dependencies names tracker17's working code and tests as the preferred
  starting point for tracker18.
- **Rationale:** tracker18 keeps every tracker17 rule, and tracker17's code already passes its tests.
  Starting from it is the surest way to keep the behaviour the same while the surface changes. Your
  answers say what is kept, but not whether the code is reused or written again. This is the same
  call tracker17's PRD made about its own predecessor.
- **Confirm or override:**

### 2.3 Both themes, following the machine's light or dark setting first, with a switch the tracker remembers
- **Drafted into the PRD:** § Core Features, "Two themes": tracker18 offers Night and Day. On first
  open it follows the machine's light or dark setting. The operator can switch, and the choice is
  kept. § Success Metrics checks the limits in both themes, and § Data & Privacy lists the theme as a
  kept display choice.
- **Rationale:** The design system carries Day as a full second theme, not an inversion, so offering
  only Night would leave half of it unshown. No input says which theme opens first or whether the
  operator picks. Following the machine's setting is the least surprising start. The alternative is
  Night only, the theme the design system was drawn in.
- **Confirm or override:**

### 2.4 How the pause control behaves
- **Drafted into the PRD:** § Core Features, "A control that pauses motion": the pause stays in
  effect until the operator turns motion back on, including after the tracker restarts. Short moves
  that answer the operator's own action, such as a task travelling to its new status, still play
  while paused.
- **Rationale:** You decided there is a pause control. Its reach was not stated. The instance limit
  it meets, `motion-can-pause`, covers motion that starts on its own and runs past five seconds. A
  move the operator causes lasts well under that. A pause that forgets itself on restart would make
  the operator ask again every time. Someone who wants no motion at all has the machine's
  reduced-motion setting, which tracker18 honours fully. The alternative is a pause that stops every
  move, including those the operator causes.
- **Confirm or override:**

### 2.5 tracker18 keeps its own saved data, and can run beside tracker17
- **Drafted into the PRD:** § Data & Privacy: tracker18 never reads or changes tracker17's saved data.
  Both can run on one machine at the same time, so a reader can compare them side by side.
- **Rationale:** Your answer to what is painful today says the point is that "the two can be compared
  directly". Comparing is easiest with both open at once. Sharing one set of saved data would tie
  tracker18's rules to tracker17's storage, and a fault in one could damage the other's data. No input
  says either way.
- **Confirm or override:**

### 2.6 The supported browsers
- **Drafted into the PRD:** § UX Notes: tracker18 supports the current release of Chrome, Edge,
  Firefox and Safari on a desktop computer.
- **Rationale:** tracker17 says only "a desktop browser". Depth, 3D, glass and blur effects depend
  more on the browser than a plain page does. A reader then needs to know where the showcase is
  promised to work. These four are the major desktop browsers. The alternative is to keep tracker17's
  open wording and accept that the look may differ between browsers.
- **Confirm or override:**

### 2.7 When the bars are checked, and the network-off condition
- **Drafted into the PRD:** § Success Metrics: each of the four bars is checked before tracker18 is
  called done, and again on every later release. The Works bar also passes with the machine's network
  turned off.
- **Rationale:** A bar no date ever reads can never fail. tracker17's bars are checked at the same two
  moments, so tracker18 does the same. The network-off condition is what makes your answer on
  dependencies checkable. It proves the shipped fonts and every other part need no network.
- **Confirm or override:**

### 2.8 The full ambition, stated so the cut reads as deliberate
- **Drafted into the PRD:** § Goals: "The full ambition would be a tracker a team shares over a
  network, with the same showcase surface on every screen size. This version keeps tracker17's
  product exactly, on a desktop browser, and changes only the surface."
- **Rationale:** A PRD states the biggest version once so a reader can see what was given up. Your
  answers say what tracker18 is not, but not what the money-no-object version would be. This draft
  joins tracker17's own full ambition to the showcase surface.
- **Confirm or override:**

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

None.
