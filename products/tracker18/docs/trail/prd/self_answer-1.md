# Self-answer report — PRD.md

## Header

- **Companion:** products/tracker18/docs/PRD_open_issues.md
- **Document:** products/tracker18/docs/PRD.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:** WCAG 2.2, Understanding Success Criterion 2.2.2 Pause, Stop, Hide
  (`https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html`), re-read 2026-11-17. The
  criterion covers moving content that starts automatically, lasts more than five seconds and sits
  beside other content. Motion that is the direct result of the user activating a link or button is
  outside it. Motion that starts from hover, focus or scrolling counts as starting automatically and
  is inside it. The page says nothing about whether a pause must be remembered across visits. § 2.4
  rests on this source.

## Items worked

### 2.1 — tracker18 follows tracker17's features and rules as they stand at tracker17's PRD version 9

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Pointing at tracker17's PRD instead of copying it keeps one copy of each rule, and the
  draft's reason holds. I checked the pin against its source: `products/tracker17/docs/PRD.md` reads
  Status Settled, Version 9, so the version named exists and is not moving. kensaiapp.md says
  tracker17 "stays here as a finished record". On the stale path, tracker17's PRD moving past
  version 9, the draft's own sentence already covers it: a later change reaches tracker18 only when
  tracker18's PRD says so, so version 9 keeps governing and is read from the repository's history. I
  was close to confirming with that history line added. Something would have tipped it: a sign that
  tracker17 was still changing, and I found none.

### 2.2 — tracker17's working code and tests are the preferred starting point

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** The draft's argument holds for the reason it gives. tracker18 keeps every rule, and
  tracker17's code already passes its tests. The claim that this is "the same call tracker17's PRD
  made about its own predecessor" is true: `products/tracker17/docs/PRD.md` § Dependencies says of
  tracker16-X that "its working code is the preferred starting point". "Preferred" is the right
  strength. It lets the CTO rewrite a part the new surface needs rewritten, and it does not bind the
  how. There is one consequence the draft does not follow. tracker17's code opens at
  `http://127.0.0.1:8017` (`products/tracker17/README.md`), so reused code brings that address with
  it. That consequence belongs to § 2.5, and I decided the two together.

### 2.3 — Both themes, following the machine's light or dark setting first, with a switch the tracker remembers

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The design system says "Day is a full second theme, not an inversion"
  (`system/projects/tracker18/material/tracker18-design-system/README.md` § Colour). A showcase that
  hid half of its own design system would undercut the "Shows the design" bar, so both themes are
  right. Following the machine's setting on first open is the least surprising start. The draft
  stops at first open, though, and the stale path is open: the machine's setting can change after
  that. The addition is that until the operator picks, the tracker keeps following the machine's
  setting, and once they pick, their pick holds over later machine changes. The draft's known risk
  stands: the lead accent fails contrast as text on the page in Day, and the PRD's Risks already say
  so. I was close to overriding to Night first. What would tip it: the owner wanting every first
  impression to be the theme the system was drawn in. Nothing on file says that.

### 2.4 — How the pause control behaves

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Both halves of the draft stand. The pause holds until the operator turns motion back on,
  restarts included. Short moves the operator causes still play. But the draft's reason does not hold
  in full. It says a move the operator causes "lasts well under" five seconds. Re-read at its
  source, WCAG 2.2.2 counts motion started by hover or focus as starting automatically, and the
  design system has one: the text field's beam "turns once per `dur-loop`" for as long as the field
  has focus (`components/Field/README.md`; `dur-loop` is 2400ms in `tokens.css`). A rule written as
  "moves that answer the operator's action still play" would leave that beam running while paused,
  which breaches `motion-can-pause` (`system/experience/visual_restrictions.md`). So the addition is
  that the pause covers any motion that keeps running for more than five seconds, whatever started
  it, and only moves that end within five seconds still play. The standard's page says nothing on
  remembering the pause across restarts. Remembering it is this product's choice, and it holds
  because a pause that forgets itself makes the operator ask again on every start.

### 2.5 — tracker18 keeps its own saved data, and can run beside tracker17

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Keeping the data apart and running the two side by side is what the owner's "so the two
  can be compared directly" asks for (`products/tracker18/docs/trail/prd/cycle-1.md` § 1.3). On the
  concurrent path, the draft promises something the decided starting point would break. tracker17
  opens at `http://127.0.0.1:8017` (`products/tracker17/README.md`). A tracker18 built from
  tracker17's code (§ 2.2) would try to use the same address, and the second one started would fail.
  So the addition is that tracker18 opens at a browser address of its own, never tracker17's. A
  separate address also keeps the display choices from §§ 2.3 and 2.4 apart, since a browser keeps
  saved settings per address. Decided together with § 2.2. The PRD states the address only as "its
  own". The actual address is the CTO's to choose.

### 2.6 — The supported browsers

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft's reason holds. Glass, blur and 3D depend on the browser, so the place the
  showcase is promised to work has to be named. Two cases are not covered. First, the stale case:
  "the current release" moves, so it is read on the day a bar is checked, which § 2.7's "on every
  later release" makes a real date. Second, a support list no check reads can never fail. That is
  § 2.7's own argument, and it applies here too. So the automated end-to-end tests and the limit
  checks pass in each of the four browsers, and the owner's own pass/fail calls may be made in any
  one of them. One fact the list leaves unsaid: Safari runs only on a Mac, so Safari is supported
  where the machine is a Mac. I was close to a plain confirm. What would tip it: the owner wanting
  the list to be a statement of intent and not a promise the bars check.

### 2.7 — When the bars are checked, and the network-off condition

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The timing is right, and it matches its source. tracker17's PRD § Success Metrics checks
  every bar "before the product is called done, and again on every later release". The network-off
  condition is right too, but its reason does not hold. The draft says the network-off Works run
  "proves the shipped fonts … need no network". It does not. If a font were missing, the browser
  would fall back to another font, and every Works check would still pass. So the addition is that
  the network-off run also checks two things: every screen shows the design system's own three type
  families, and the tracker loads nothing from outside the machine. Decided with § 2.6. The
  network-off run passes in each of the four browsers like the rest of the automated suite.

### 2.8 — The full ambition, stated so the cut reads as deliberate

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** The sentence takes tracker17's own full ambition, "a tracker that a team shares over a
  network" (`products/tracker17/docs/PRD.md` § Goals), and adds the showcase surface on every screen
  size, which is the one way tracker18 could grow that tracker17 could not. It agrees with tracker18's
  Out of Scope (no network use) and UX Notes (a desktop browser, no phone layout), and it names the
  cut's reason as the comparison the owner asked for. Nothing in it commits anyone to building the
  ambition.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.9 — Three places where the PRD and the design system's components do not match

- **What the document is owed:** "the pulse on critical tasks" becomes the breathing border on
  overdue tasks. The focused text field's turning beam joins the list of motion the pause covers. And
  the PRD says that where the design system shows a move or feature tracker17 lacks, such as
  "Reopen" on a finished task, tracker17's rules hold.
- **Why it is worth a cycle:** The first two meet the ground *a fact in it is now false* in
  `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` § The items are not the whole of what a
  document is owed. `components/TaskSlab/README.md` puts the breathing border on "an overdue slab",
  and `components/Field/README.md` has the focused border turn "once per `dur-loop`". The first error
  came in through the setup answer (`products/tracker18/docs/trail/prd/cycle-1.md` § 1.10), which the
  PRD copied. The third meets *it contradicts a document it must agree with*. `TaskSlab/README.md`
  says closed slabs "offer 'Reopen'". tracker17's PRD makes `done` and `cancelled` final, and a final
  status "offers none". The PRD names no disagreement between the design system and tracker17's
  rules, so the design reader downstream has nothing that tells them to drop it.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/PRD.md** — `<CORE>/launchers/skill/launcher.sh product-prd tracker18`
