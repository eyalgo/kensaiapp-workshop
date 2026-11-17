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
- **Confirm or override:** confirm. tracker17's PRD is Settled at version 9, so the pin names a
  version that exists and is not moving. If tracker17's PRD ever goes past version 9, version 9 still
  governs tracker18 until this PRD says otherwise, as the drafted sentence already says. Reasoning:
  `products/tracker18/docs/trail/prd/self_answer-1.md` § 2.1.

### 2.2 tracker17's working code and tests are the preferred starting point
- **Drafted into the PRD:** § Dependencies names tracker17's working code and tests as the preferred
  starting point for tracker18.
- **Rationale:** tracker18 keeps every tracker17 rule, and tracker17's code already passes its tests.
  Starting from it is the surest way to keep the behaviour the same while the surface changes. Your
  answers say what is kept, but not whether the code is reused or written again. This is the same
  call tracker17's PRD made about its own predecessor.
- **Confirm or override:** confirm. The draft's reason holds: tracker17's PRD § Dependencies makes
  the same call about tracker16-X. "Preferred" leaves room to rewrite a part where the new surface
  needs it. Starting from tracker17's code also brings tracker17's address with it, which § 2.5's
  answer deals with. Reasoning: `products/tracker18/docs/trail/prd/self_answer-1.md` § 2.2.

### 2.3 Both themes, following the machine's light or dark setting first, with a switch the tracker remembers
- **Drafted into the PRD:** § Core Features, "Two themes": tracker18 offers Night and Day. On first
  open it follows the machine's light or dark setting. The operator can switch, and the choice is
  kept. § Success Metrics checks the limits in both themes, and § Data & Privacy lists the theme as a
  kept display choice.
- **Rationale:** The design system carries Day as a full second theme, not an inversion, so offering
  only Night would leave half of it unshown. No input says which theme opens first or whether the
  operator picks. Following the machine's setting is the least surprising start. The alternative is
  Night only, the theme the design system was drawn in.
- **Confirm or override:** confirm, with one addition. Until the operator picks a theme, the tracker
  keeps following the machine's light or dark setting, including when that setting changes. Once the
  operator picks, their pick holds, even if the machine's setting changes later. Reasoning:
  `products/tracker18/docs/trail/prd/self_answer-1.md` § 2.3.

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
- **Confirm or override:** confirm, with one addition. The pause covers any motion that keeps running
  for more than five seconds, whatever started it. That includes motion that starts when the operator
  points at or moves focus to something, such as the beam that keeps turning round a text field while
  it has focus. Only moves that end within five seconds still play while paused. Reasoning:
  `products/tracker18/docs/trail/prd/self_answer-1.md` § 2.4.

### 2.5 tracker18 keeps its own saved data, and can run beside tracker17
- **Drafted into the PRD:** § Data & Privacy: tracker18 never reads or changes tracker17's saved data.
  Both can run on one machine at the same time, so a reader can compare them side by side.
- **Rationale:** Your answer to what is painful today says the point is that "the two can be compared
  directly". Comparing is easiest with both open at once. Sharing one set of saved data would tie
  tracker18's rules to tracker17's storage, and a fault in one could damage the other's data. No input
  says either way.
- **Confirm or override:** confirm, with one addition. tracker18 opens at a browser address of its
  own, never tracker17's, so starting one never stops the other from starting. tracker17 opens at
  `http://127.0.0.1:8017`, and a tracker18 started from tracker17's code (§ 2.2) would try to use the
  same address unless this PRD says it must not. Reasoning:
  `products/tracker18/docs/trail/prd/self_answer-1.md` § 2.5.

### 2.6 The supported browsers
- **Drafted into the PRD:** § UX Notes: tracker18 supports the current release of Chrome, Edge,
  Firefox and Safari on a desktop computer.
- **Rationale:** tracker17 says only "a desktop browser". Depth, 3D, glass and blur effects depend
  more on the browser than a plain page does. A reader then needs to know where the showcase is
  promised to work. These four are the major desktop browsers. The alternative is to keep tracker17's
  open wording and accept that the look may differ between browsers.
- **Confirm or override:** confirm, with two additions. First, "the current release" means the
  release that is current on the day a bar is checked. Second, the bars check what the list promises:
  the automated end-to-end tests and the limit checks pass in each of the four browsers. The owner's
  own pass/fail calls may be made in any one of them. Safari runs only on a Mac, so Safari is
  supported where the machine is a Mac. Reasoning: `products/tracker18/docs/trail/prd/self_answer-1.md`
  § 2.6.

### 2.7 When the bars are checked, and the network-off condition
- **Drafted into the PRD:** § Success Metrics: each of the four bars is checked before tracker18 is
  called done, and again on every later release. The Works bar also passes with the machine's network
  turned off.
- **Rationale:** A bar no date ever reads can never fail. tracker17's bars are checked at the same two
  moments, so tracker18 does the same. The network-off condition is what makes your answer on
  dependencies checkable. It proves the shipped fonts and every other part need no network.
- **Confirm or override:** confirm, with one addition. Both checks stand. But a Works run with the
  network off does not prove the fonts ship: a missing font falls back to another one, and no Works
  check fails. So the network-off run also checks that every screen shows the design system's own
  three type families, and that the tracker loads nothing from outside the machine. Reasoning:
  `products/tracker18/docs/trail/prd/self_answer-1.md` § 2.7.

### 2.8 The full ambition, stated so the cut reads as deliberate
- **Drafted into the PRD:** § Goals: "The full ambition would be a tracker a team shares over a
  network, with the same showcase surface on every screen size. This version keeps tracker17's
  product exactly, on a desktop browser, and changes only the surface."
- **Rationale:** A PRD states the biggest version once so a reader can see what was given up. Your
  answers say what tracker18 is not, but not what the money-no-object version would be. This draft
  joins tracker17's own full ambition to the showcase surface.
- **Confirm or override:** confirm. The sentence takes tracker17's own full ambition, a tracker a team
  shares over a network, and adds the showcase surface on every screen size. It agrees with this PRD's
  Out of Scope and its UX Notes: a desktop browser only, and no phone layout. Reasoning:
  `products/tracker18/docs/trail/prd/self_answer-1.md` § 2.8.

### 2.9 Three places where the PRD and the design system's components do not match

> Raised by a `companion-self-answer` run on 2026-11-17, not written by a `product-prd` run. That run
> read the PRD whole while answering §§ 2.1–2.8, checked it against the design system's own component
> notes, and found the three points below. Its reasoning is in
> `products/tracker18/docs/trail/prd/self_answer-1.md` § Raised on this document.

- **Proposed for the PRD:** three corrections.
  1. § Core Features, "A control that pauses motion", names "the pulse on critical tasks". The
     design system puts the breathing border on **overdue** tasks, not critical ones. That line
     should say "the breathing border on overdue tasks".
  2. The same list leaves out one long-running motion: the beam that keeps turning round a text field
     while it has focus. It belongs on the list of motion the control pauses (§ 2.4's answer).
  3. The design system's task card offers "Reopen" on done and cancelled tasks. tracker17's workflow
     makes `done` and `cancelled` final and offers no move from them. The PRD should say that where the
     design system shows a move or a feature tracker17 does not have, tracker17's rules hold and the
     surface leaves it out.
- **Rationale:** Points 1 and 2 are facts in the PRD that the design source contradicts:
  `system/projects/tracker18/material/tracker18-design-system/components/TaskSlab/README.md` says
  "An overdue slab takes an `alarm` border that breathes on `dur-loop`", and `components/Field/README.md`
  says the focused border "turns once per `dur-loop`", which is 2.4 seconds, over and over. Point 3 is a
  real clash between the design source and tracker17's rules (`products/tracker17/docs/PRD.md`
  § Core Features, "Status workflow", and § UX Notes, "The status workflow is visible"). The PRD
  already says tracker17's rules govern. But the only disagreement with the design system it names
  is the one with the instance's limits, the missing pause control. A design reader who copies the
  task card would offer a move the product refuses. The alternative is to leave point 3 to the Risks line about an offered move
  the workflow does not allow.
- **Confirm or override:**

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

None.
