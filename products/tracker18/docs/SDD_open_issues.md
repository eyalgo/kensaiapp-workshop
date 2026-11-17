# SDD open issues — tracker18

> Companion to `SDD.md`. The CTO wrote the SDD; this file holds what that run could not settle from
> its inputs (the PRD, the SRS, the UXD, and any context or constraints), and the calls that are the
> CPO's or the CDO's to make. An item whose call is the CPO's or the CDO's carries that seat's
> `Seat:`; an item whose call is the CTO's carries `cto` or no `Seat:` field.
>
> **Answer inline** — fill each **Answer** / **Confirm or override** / **Keep or re-cut** /
> **Your call** slot — **commit this file**, then re-run `product-sdd`. It folds your answers into
> the SDD and drops the resolved items. When nothing is left open, `product-sdd` **deletes this
> file**: no file = the SDD is done.
>
> Your answers are never thrown away. Each time `product-sdd` folds them in, it first copies this
> file whole to `docs/trail/sdd/` — so what you decided, and why, stays readable and citable for good.
>
> **An item may name the seat that answers it.** Any item in any section carries an optional
> `- **Seat:** <seat>` field beside its other fields. Its value is the name of the agent whose posture
> answers the item — `cto`, `cpo` or `cdo`. An item with no usable value, whether the field is absent,
> empty or still the `<seat>` placeholder, is answered in the seat of the skill that produced this file.
> The field names the *answering* seat. It is not the seat that raised the item (`Raised by:` /
> `Held by:`), and it is not the document an answer belongs to.
>
> **An item in §§ 1–3 names the seat that raised it.** An item the CPO raised is a product call and
> an item the CTO raised is a technical one, and the answer that settles one does not settle the
> other. **§ 4 names two seats and no raiser** — a
> disagreement is not something one seat asked, it is two positions held by different seats, and the
> answer that settles it picks between them.
>
> **§ 5 names a raiser from outside the SDD's lanes entirely.** §§ 1–4 are all the SDD's own three
> lane seats; § 5 is a seat that never held a lane in it, reading it long after it settled and
> finding something only the SDD can fix. Its `Raised by:` therefore takes a wider set than §§ 1–3's,
> which stay fixed to the three lane seats on purpose.

Every `SDD §` reference below is to `products/tracker18/docs/SDD.md`, version 1. `PRD`, `SRS`, `UXD`,
`DESIGN` and `CONTENT` are `products/tracker18/docs/PRD.md`, `SRS.md`, `UXD.md`, `DESIGN.md` and
`CONTENT.md`. "tracker17's SDD" is `products/tracker17/docs/SDD.md` at its version 23.

---

## 1. Open issues — questions with no answer yet

### 1.1 The project card's `Languages:` line is blank, and the SDD's units table names Python and JavaScript
- **Raised by:** CTO
- **Seat:** cto
- **Why it matters:** SDD § 3's units table names a language per unit, and the template requires each
  to be one of the project card's `Languages:` values. `system/projects/tracker18/project.md` has the
  line as `<blank>`. The SDD says the card is the file at fault and should read `Python, JavaScript`
  (SDD § 3, the units; RN-6). The SDD cannot edit the card. Until the card is set, the skeleton
  launcher that reads the units table cannot resolve the `web/surface` unit's language packet, and
  `first-board`'s artifact bar, which names the card's line, cannot be met. The question is whether
  the owner sets the card to `Python, JavaScript`, or wants the surface's unit to carry a different
  language value, which would move SDD § 3's units table.
- **Answer:** `Python, JavaScript`. The card's `Languages:` line takes that value, in that prose spelling, and SDD § 3's units table stands as written: the product root is a Python package, and `web/surface` is governed by the JavaScript packet, the one packet among the surface's three kinds of file. The card is `product-card`'s to write, and this round names it a run. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-1.md` § 1.1.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

### 2.1 The end-to-end layer drives the four released browsers through WebDriver, with Selenium's Python bindings, and the drivers are fetched once at setup
- **Raised by:** CTO
- **Seat:** cto
- **Drafted into the SDD:** § 4 RT-4 and TS-1, § 9 TO-3, § 11 R-4 to R-6, and the setup instructions'
  content in `first-board`'s artifact bar. The suite pins `selenium` in place of tracker17's
  `playwright`. One command at setup, `uv run python tests/e2e/fetch_drivers.py`, fetches the driver
  for each installed browser of Chrome, Edge and Firefox into the driver manager's cache. Safari's
  driver ships with macOS, and the instructions say to run `safaridriver --enable` once, which asks for
  the machine's administrator password. Every run works offline, so a missing driver fails the leg
  with the fetch command named, and the network-off run fetches nothing. Edge is named as a browser
  the owner installs on a Mac. The suite runs every end-to-end test once per browser, fails a leg for
  a browser that is not installed rather than skipping it, and prints one line per browser naming
  the release it drove.
- **Rationale:** SRS NFR-11 requires the end-to-end layer to drive "the released browser itself" in
  each of the four, and names each run's duty to record the release. tracker17's library drives its
  own builds of Firefox and of Safari's engine, not the branded releases
  (`products/tracker18/docs/trail/srs/self_answer-1.md` § 2.6). WebDriver is the one protocol all four
  released browsers speak through their own drivers, and Selenium's bundled driver manager finds the
  installed browser, fetches the matching driver, and has an offline mode
  (`https://www.selenium.dev/documentation/selenium_manager/`, read 2026-11-17). Safari's driver is
  installed with the operating system and enabled with `safaridriver --enable`
  (`https://www.selenium.dev/documentation/webdriver/browsers/safari/`, read 2026-11-17). This settles
  the SRS's first open question. The administrator prompt is the machine's, not an account, key or
  sign-up, so SRS C-2 holds; it is for the suite, not the tracker, so SRS C-7's three commands are
  untouched.
- **If overridden:** an override that keeps tracker17's library drives Chrome and Edge in their
  branded releases and Firefox and Safari in that library's own builds, which SRS NFR-11 does not
  allow; the SRS would have to move first. An override that names another WebDriver client changes
  § 4 RT-4's pin, `fetch_drivers.py` and the harness, and nothing above the end-to-end layer. An
  override that drops the fail-rather-than-skip rule for a missing browser rewrites § 4 TS-1 and
  weakens every slice's "both suites pass" to the browsers present.
- **Confirm or override:** confirm, with three additions. (1) Selenium Manager's offline mode is set by the `SE_OFFLINE` environment variable or its config file, not through a browser option, so the harness sets it for the test process itself (`https://www.selenium.dev/documentation/selenium_manager/`, read 2026-11-17). (2) The driver cache is the machine's, `~/.cache/selenium`, not the copy's: a second fresh copy on the same machine needs no fetch, a fresh machine does, and the setup instructions say so. (3) Selenium's Safari page confirms the driver ships with the operating system and is enabled with `safaridriver --enable`, and says nothing about an administrator password or a session limit; Apple's page could not be read on this run, so those two claims rest on the record, and running Safari's leg alone (§ 11 R-5) holds either way. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-1.md` § 2.1.

### 2.2 The travel is a cross-document view transition: Firefox shows a fade in its place today, and a second press mid-flight starts the next travel from the landing place
- **Raised by:** CTO
- **Seat:** cdo
- **Drafted into the SDD:** § 4 MO-4 and MO-5, § 9 TO-2, § 11 R-1 and R-2, and `slab-travel`'s
  behaviour bar. A moved slab flies to its new lane in Chrome, Edge and Safari, drawn by the browser
  between the page being left and the landing page, with no script in the path. In Firefox, which does
  not draw cross-document view transitions today, the slab appears in its new lane with a `dur-fast`
  fade, with the same words, counts and "Done."; when Firefox draws them, it draws the travel with no
  change to the product. A press on a travelling slab reaches the live landing page, acts on the
  saved status, and starts the next travel from the slab's landing place, not from where the slab was
  drawn mid-air.
- **Rationale:** the design system itself says a server-rendered app should draw the travel this way
  (`system/projects/tracker18/material/tracker18-design-system/components/LaneMove/README.md`). It
  keeps the pages whole and the browser stateless, which tracker17's shape requires and the UXD's
  UX-I8 and UX-I9 rest on. SRS NFR-16 lets a browser that cannot draw a motion show the change as
  reduced motion would, and UXD UX-I13 says the same. Chrome and Edge draw these transitions from
  release 126 and Safari from 18.2; Firefox does not, and draws same-document transitions only from
  release 144 (`https://developer.chrome.com/docs/web-platform/view-transitions/cross-document`, read
  2026-11-17). A snapshot the browser is animating cannot be continued from mid-air by a new page,
  so the second travel starts where the first landed. UXD UX-F4 says only that "the slab heads for
  the lane that second move leads to", which the draft meets; DESIGN § Motion says a travelling slab
  "turns from where it is toward the lane the new move leads to", which the draft does not meet
  literally. Both are things a person sees, so the call is the CDO's.
- **If overridden:** an override that wants the travel drawn in Firefox today, or the second travel
  to continue from mid-air, needs a script that measures the pressed slab, carries its position across
  the page load in the browser's storage, and animates it on the landing page. SDD § 2's fourth row
  becomes the shape taken for the travel, § 4 MO-3 gains an eighth job and a store, tracker17's RT-7
  (carried) is restated to allow one piece of browser state, § 9 TO-2 inverts, and `slab-travel`'s
  bars and § 11 R-1 are rewritten. No seam and no order in § 7 changes. An override that accepts the
  draft but asks DESIGN § Motion's "from where it is" to be reworded is a `DESIGN` item, not this
  document's.
- **Confirm or override:** confirm, with two additions. (1) The browser facts hold at the source on 2026-11-17: Chrome and Edge draw cross-document view transitions from 126, Safari from 18.2, Firefox does not, and Firefox draws same-document transitions from 144. (2) The confirmation leaves `DESIGN.md` § Motion saying a travelling slab "turns from where it is", which no browser draws under this design; that sentence is the CDO's to re-cut, and this run opened `products/tracker18/docs/DESIGN_open_issues.md` § 2.1 to carry it. How the page being left names the departing slab is a separate technical matter, raised as § 2.4 below; it changes nothing a person sees in this item. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-1.md` § 2.2.

### 2.3 What a person can watch at the end of each slice, as drafted from the UXD, and how screens arrive in steps
- **Raised by:** CTO
- **Seat:** cdo
- **Drafted into the SDD:** the *Behaviour* lines of *Reached when* and the UXD entries of *Traces to*
  in all eight slices of § 6; § 4's experience conditions EX-2, EX-10 and EX-15 to EX-21; and § 6's
  preamble, "Screens arrive in steps". Each behaviour line was written from the UXD flow, screen and
  pattern it names, with DESIGN's components and CONTENT's words where the UXD defers to them. The
  draft holds that each slice's *Delivers* is something a person can watch, and none is an
  architecture box. Three things follow for what a person sees part-way through the build:
  - **No long motion plays until `long-motion-and-pause`.** Before it, the floor rests at
    `tilt-rest` and does not sway, the ambient lights hold still, a focused field shows a solid ion
    ring, an `in-progress` mark is a still arc, and an overdue slab's border is solid `alarm` with the
    word "Overdue". So no screen ever carries motion that runs past five seconds before the control
    that pauses it exists (`system/experience/visual_restrictions.md`, `motion-can-pause`).
  - **The theme follows the machine with no control and no caption until `two-themes`.** Both
    themes' token values exist from `first-board`, because the design system's `tokens.css` carries
    them, but no page offers a pick or says which theme it shows.
  - **A slab offers no move button until `slab-travel`**, and every other control or area arrives
    with its slice, as tracker17's SDD § 4 EX-12 (carried) states: until the slice that delivers a
    control or an area, no page shows it, links to it, or carries words that point to it. The setup
    instructions describe the tracker as it stands after each slice.
- **Rationale:** the UXD describes each screen finished and says nothing about a screen part-way
  through the build. The no-long-motion rule is this document's reading of the `motion-can-pause`
  limit: a screen with a swaying floor and no pause control would break it on the day it lands. The
  behaviour lines are the CDO's clauses by SDD § Who decides what, drafted here because the UXD, DESIGN
  and CONTENT together give every value they need.
- **If overridden:** an override that changes one slice's bar rewrites that slice's *Behaviour* lines.
  An override that wants the long motions to land with their components, each stilled until the
  control arrives or not, moves the six rows of DESIGN § Motion's long-motion table across
  `first-board`, `slab-travel` and `comments-and-name`, and `long-motion-and-pause` shrinks to the
  control alone, which is also § 3.2 below. An override that wants the theme control from the first
  slice merges `two-themes` into `first-board`.
- **Confirm or override:** confirm. The behaviour lines restate UXD entries, the three interim rules keep every screen inside `motion-can-pause` and `reduced-motion-honoured` on the day it lands, and the still forms shown before `long-motion-and-pause` are the ones DESIGN § Motion's table gives the pause control, so nothing is designed twice. Decided together with §§ 3.2 and 3.3 below, which keep the slices these rules assume. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-1.md` § 2.3.

### 2.4 The page being left names the departing slab by the move button's focus, and Safari does not focus a button on a click
- **Raised by:** CTO
- **Seat:** cto
- **Drafted into the SDD:** nothing new. § 4 MO-4 keys the travel on "the slab whose move button
  has focus on the page being left", and the theme cross-fade on "a theme segment has focus on the
  page being left". This item asks for that mechanism to change.
- **Rationale:** a cross-document view transition pairs an element on the page being left with one
  on the landing page through a shared transition name, so the page being left must know, before it
  unloads, which slab is leaving. MO-4 reads that from focus. "Most browsers do give focus to a
  button being clicked, but Safari does not, by design"
  (`https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button`, § Clicking and
  focus, read 2026-11-17). So in Safari a pointer press on a move button leaves no slab named, the
  browser finds no pair, and the travel is not drawn; a keyboard press still works. Safari is one of
  the three browsers § 4 MO-5 says draw the travel, and `slab-travel`'s behaviour bar requires it
  there. The theme cross-fade fails the same way. The lean: mark the slab at the press rather than
  at focus. `motion.js` takes an eighth job, setting one attribute on the pressed slab or theme
  segment as its form submits, which `tracker18.css` reads into the transition name; with the
  script absent the travel is not drawn and the move still saves, which is the no-script mode MO-3
  already promises nothing of the surface in. A CSS-only form, `:active` on the slab's button, does
  not hold through the navigation and pairs nothing. This changes § 4 MO-3 (eight jobs, not seven),
  MO-4's two focus sentences, § 9 TO-1's count, `slab-travel`'s and `two-themes`'s *Artifact*
  lines, and § 11 R-5's list of Safari differences. Nothing a person sees moves: the travel is still
  drawn in Chrome, Edge and Safari, and Firefox still fades.
- **If overridden:** an override that keeps the focus rule accepts no travel and no theme
  cross-fade in Safari after a pointer press, and § 6 S-2's and S-4's behaviour bars must then say
  so. An override that moves the mark to the server, `web` writing the pressed slab's name onto the
  page being left, cannot work: that page was built before the press.
- **Confirm or override:** 

> **No producing run wrote this item.** A `companion-self-answer` run raised it on 2026-11-17, in
> the owner's seat, while answering this file's § 2.2. `product-sdd` has no record of writing it. It
> exists because reading § 4 MO-4 whole against the four-browser bar found a mechanism that fails in
> one of the three browsers it is meant for. The reasoning is in
> `products/tracker18/docs/trail/sdd/self_answer-1.md` § Raised on this document.


## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

### 3.1 `first-board` carries projects, tasks, the assignee list and the unreadable-data page in one slice
- **Raised by:** CTO
- **Seat:** cpo
- **The cut as drafted:** SDD § 6 S-1, `first-board`, delivers the setup instructions, the start at
  tracker18's own address, projects, tasks with every field, the People page's assignee list, the task
  page's edit form, the board of slabs on the stage, the not-found page, the unreadable-data page and
  the second-tracker refusal, in one slice, on the new surface, in the shipped fonts, driven in four
  browsers. tracker17 cut the same ground as three slices: `first-project`, `tasks-in-a-project` and
  `protect-saved-data` (tracker17's SDD § 6).
- **The alternative cut:** tracker17's three. A first slice of Projects alone on the new surface,
  then tasks and the board, then the unreadable-data page and the second tracker last.
- **What changes if it moves:** the first slice no longer proves the shape. A Projects page is a glass
  sheet over still lights with a form; it has no stage, no slabs and no lanes, so the surface layer's
  3D stage, the one-second bar at 1,000 slabs and the pointer motion are first exercised one slice
  later. § 7 gains two `depends_on` edges, and `slab-travel` moves to third. The code the three
  slices carry is the same finished code either way.
- **Why it is yours to call:** the four tests in SDD § 5 pass both cuts. What differs is appetite: the
  draft puts more carried code and more of the owner's first bar into the first slice to put the
  surface's riskiest screen first; the alternative lands something visible sooner and smaller. The
  code is finished, so the draft's breadth costs little to build, but the owner may want a smaller
  first thing to look at.
- **Keep or re-cut:** keep. The first slice is where the surface is most likely to be wrong, and the finish line's Simple-to-set-up bar is met whole before anything is built on it; the carried code makes the breadth cheap. A smaller first slice would show a page with no stage, which proves none of that. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-1.md` § 3.1.

### 3.2 The six long motions land with the pause control, in one slice
- **Raised by:** CTO
- **Seat:** cpo
- **The cut as drafted:** SDD § 6 S-3, `long-motion-and-pause`, delivers the floor's sway, the ambient
  lights' drift, the overdue breath, the focused field's beam, the turning arc on the task page and the
  pause control that stills them, with the saved motion setting, in one slice. The tower plate's turn
  alone lands later, with `summary-towers`. Before S-3, every long motion is drawn in its still form.
- **The alternative cut:** each long motion lands with its component: the floor's sway and the lights
  in `first-board`, the breath and the beam there too, the arc in `slab-travel`; and the pause control
  is its own slice, first, with nothing yet to still, or last, with every motion stilled until it
  lands.
- **What changes if it moves:** the pause control first is a control with nothing to pause, which SDD
  § 5 step 2 strikes as infrastructure ahead of its subject. The pause control last means screens ship
  with long motion stilled for several slices, or with long motion playing and no way to pause it,
  which the `motion-can-pause` limit forbids. Under the draft, S-3 is the one slice where the surface
  comes alive, and the owner sees the whole motion grammar land at once. § 7's edge from
  `summary-towers` to `long-motion-and-pause` stays either way.
- **Why it is yours to call:** both cuts pass the four tests if the still forms are accepted in the
  interim. The difference is whether the owner wants the surface to come alive in one step, with the
  control, or motion by motion, with the control catching up. The draft takes one step because it keeps
  every screen within the instance's limit on the day it lands.
- **Keep or re-cut:** keep. The alternative either ships long motion with no pause control, which `motion-can-pause` forbids, or a control with nothing to pause, which § 5 step 2 strikes. The stilled interim forms are accepted under § 2.3, decided together with this. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-1.md` § 3.2.

### 3.3 The two themes are their own slice, not part of a single display-controls slice
- **Raised by:** CTO
- **Seat:** cpo
- **The cut as drafted:** SDD § 6 S-4, `two-themes`, delivers the theme control, the saved theme pick
  and the Day theme as a pick, after `long-motion-and-pause` delivers the pause control and the saved
  motion setting. The two controls sit together on every page (UXD UX-S11), and each slice delivers
  one of them.
- **The alternative cut:** one slice, `display-controls`, delivering both controls and both saved
  choices at once, with the long motions landing elsewhere (§ 3.2's alternative) or in the same slice.
- **What changes if it moves:** one slice instead of two, with one bar covering SRS AC-25, AC-31 and
  AC-35 together. The DR-7 saved path is built once either way. The owner sees the controls' row
  complete in one step instead of a pause control standing alone for one slice. § 7 loses the
  `validates` edge from `two-themes` to `long-motion-and-pause` and the "could sit anywhere" freedom
  the draft gives `two-themes`.
- **Why it is yours to call:** both cuts pass the four tests. The draft keeps the slices small enough
  that a theme-only bar and a motion-only bar are each checkable alone, and lets `two-themes` move in
  the order if the owner wants Day checked earlier or later. The alternative lands the controls' row
  whole, which may read better to a person watching the build.
- **Keep or re-cut:** keep. Two bars each checkable alone, `two-themes` free to move in the order, and the § 7 edge that shows the saved path carries two fields. Decided together with § 2.3, whose interim theme rule assumes this slice. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-1.md` § 3.3.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
