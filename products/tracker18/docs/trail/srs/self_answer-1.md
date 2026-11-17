# Self-answer report — SRS.md

## Header

- **Companion:** products/tracker18/docs/SRS_open_issues.md
- **Document:** products/tracker18/docs/SRS.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - MDN, `prefers-color-scheme` (`https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-color-scheme`):
    the feature takes two values, `light` and `dark`. `light` covers a person who "has not expressed
    an active preference", and the page has no `no-preference` value. § 2.3 rests on this.
  - Playwright, Browsers (`https://playwright.dev/docs/browsers`): branded Chrome and Edge can be
    driven through the `chrome` and `msedge` channels. For Firefox and Safari it drives its own
    patched builds and "doesn't work with the branded version". § 2.6 rests on this.
  - Google Fonts metadata for Unbounded and Manrope
    (`https://raw.githubusercontent.com/google/fonts/main/ofl/unbounded/METADATA.pb`,
    `.../ofl/manrope/METADATA.pb`): Unbounded covers Latin, Latin Extended, Cyrillic and Vietnamese,
    and Manrope also covers Greek. Neither covers emoji or scripts such as Chinese, Arabic or Hebrew.
    § 2.4 rests on this.
  - MDN, Firefox 147 release notes, through a web search (`https://developer.mozilla.org/en-US/Firefox/Releases/147`):
    Firefox 147, January 2026, added view transition types for same-document transitions only. No
    Firefox release seen ships cross-document view transitions, which are on the Interop 2026 list.
    § 2.7 uses this as a fact about the case, and does not rest on it.
  - unreachable: Apple's page on testing with WebDriver in Safari
    (`https://developer.apple.com/documentation/webkit/testing-with-webdriver-in-safari`) returned
    only its title. § 2.6 is answered on the record and on Playwright's page. That Apple's
    `safaridriver` drives the released Safari is general knowledge, not a fact read at the source.

## Items worked

### 2.1 — tracker18 carries tracker17's SRS at version 8 by reference, under the same IDs

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Carrying by reference is right, and for the reason the draft gives. PRD § Core Features
  points at tracker17's PRD instead of copying it, and PRD § Goals says every rule "behaves as
  tracker17 defines it". tracker17's SRS, Settled at version 8 with no companion, is where tracker17
  defines its SRS-level rules: the 200-character limit (FR-40), the sort orders (FR-36), the
  reversed-range refusal (FR-34) and the 1-second bar (NFR-1). Route (b), carrying only what
  tracker17's PRD states, would let those rules drift, and that is the risk PRD § Risks names. I
  checked the ID counts against tracker17's SRS: FR-1 to FR-41, NFR-1 to NFR-14, DR-1 to DR-6, C-1
  to C-8 and AC-1 to AC-21. So FR-42, NFR-15, DR-7, C-9 and AC-22 are the next free numbers, as the
  draft says. The stale case holds too: tracker17's SRS is pinned at version 8, and C-5 says a later
  change reaches tracker18 only when this SRS says so.

  The addition is a hole in § 3.1's own rule. It says a cross-reference inside a carried requirement
  "names the item of the same ID or section in this document". That works for requirement IDs and
  for the two in-document section references the carried text holds, § 3 and § 5.3. But the carried
  requirements also hold about 27 trail references, such as `trail/srs/cycle-1.md` § 2.7, and
  review-note pointers, such as "why, RN-19" and "why, RN-24". Under the rule as written, "why, RN-19"
  on a carried requirement points at tracker18's RN-19, which is about the theme. And
  `trail/srs/cycle-1.md` points at tracker18's own first SRS trail cycle, which the fold of this very
  file writes. RN-24 to RN-26 point at nothing. So the rule must stop at requirement, data,
  constraint and acceptance IDs and section numbers. A review note or a trail path inside a carried
  requirement names tracker17's own, under `products/tracker17/docs/`. No carried requirement names
  a `products/tracker17/` path itself, so "reading tracker17 as tracker18" needs no second fix.

  I was not close to overriding. What would tip it to route (a) is the owner wanting tracker18's SRS
  readable with tracker17's closed.

### 2.2 — The display choices are kept in the tracker's saved data, the same in every browser

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds for its stated reason. PRD § Data & Privacy lists the display choices
  among what tracker18 holds, then says the operator "removes all of it by deleting the tracker's
  saved data". Choices kept inside each browser would survive that, and the PRD line would become
  false. The PRD self-answer's line, "a browser keeps saved settings per address"
  (`products/tracker18/docs/trail/prd/self_answer-1.md` § 2.5), was a reason for tracker18's own
  address. It did not choose where the choices live, so the draft contradicts no settled decision.
  DR-8's refused path is consistent with carried DR-6, under which a broken value in the saved data
  makes the whole of it unreadable and the tracker never loads part of it. A broken theme value is
  treated the same way.

  The addition covers two cases the draft does not reach. First, a page load. FR-52 says the pause
  holds across page loads, and the choices now live with the tracker, not in the page. So a page has
  to open with them already in effect. Otherwise a paused operator sees motion start, or the wrong
  theme flash, on every load. Second, two browsers open at once. Carried NFR-3 says pages show the
  data as it stood when they loaded and do not update themselves. So a choice made in Chrome reaches
  a Firefox page that is already open only when that page loads again, and the choice saved last is
  the one kept. Saying so keeps a tester from reading that as a defect.

  I was not close to overriding. What would tip it is the owner wanting each browser to keep a
  different look, and then the PRD's deletion line would have to change first.

### 2.3 — With no light or dark preference the tracker shows Night, and a pick has no way back

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** overridden
- **Why:** The first part is overridden, because it rests on a fact that is false at the source.
  The item says "A browser can also report no preference". Re-read on MDN, `prefers-color-scheme`
  has two values, `light` and `dark`, and `light` covers a person who "has not expressed an active
  preference". So no browser reports a third state to the page. FR-58's "or states no preference"
  case never occurs, and a machine with no setting shows Day. Showing Night there is not possible
  while following the machine's setting, which PRD § Core Features requires until the operator
  picks. FR-58 drops the clause, and RN-5 drops the claim. AC-31 already tests only dark → Night
  and light → Day, so it does not move.

  The second part is confirmed. PRD § Core Features says the pick "holds … and the tracker keeps
  it", and it names two themes and no third option. A "follow the machine" option would be a new
  control the PRD does not ask for. On the refused path, the only way back is to set the saved data
  aside, and that also leaves the tracker empty until the data is restored. That is a real cost, but
  a small one. The operator can pick the theme that matches the machine, and loses only the
  automatic switch when the machine's setting later changes. I was close to overriding this part.
  What would tip it is the owner wanting the machine-following behaviour to be recoverable, and that
  would add a control to the PRD's "Two themes" line, which is the CPO's.

### 2.4 — "Every screen shows the three type families" means no text falls back, not all three on each screen

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The reading is right, and it follows the reason the check exists. The PRD's own fold
  says the network-off run must catch that "a missing font falls back to another one, and no Works
  check fails" (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.7). "No text falls back" proves
  that. "All three on every screen" would make the PRD decide what a failure page shows. tracker17's
  failure page has "no links and no controls" and one message (`products/tracker17/README.md`), so
  it would need data text added only to pass a check.

  The addition is the case the draft does not reach: characters the fonts do not have. Per Google
  Fonts' metadata, Unbounded covers Latin, Latin Extended, Cyrillic and Vietnamese, and Manrope also
  Greek. Neither has emoji or scripts such as Chinese, Arabic or Hebrew. Carried FR-40 limits a
  title's length, not its characters, so the operator can type an emoji into a task title. The
  browser then draws that one character in a font of the machine's own, and FR-62 as written fails
  on the operator's own data. The same is true of text the browser draws outside the page, such as
  its own date picker. So "no text falls back" covers every character the three families contain,
  and AC-23 checks the tracker's own text and test data written in characters the families carry.
  Without this, FR-62 is a requirement the tracker cannot meet.

### 2.5 — A limit check no machine can decide is the owner's inspection, in any one browser

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right for one kind of check and wrong for the other, and its own reason
  shows which is which. Whether a label describes its control, or whether alternative text says what
  an image shows, gives the same result in every browser. Making it once loses nothing.

  But the decision this PRD line comes from said the limit checks pass in each of the four browsers.
  In the PRD's fold, "the automated end-to-end tests and the limit checks pass in each of the four
  browsers. The owner's own pass/fail calls may be made in any one of them"
  (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.6). The reason given there is that "glass,
  blur and 3D depend on the browser" (`products/tracker18/docs/trail/prd/self_answer-1.md` § 2.6).
  The PRD's final wording, "wherever a bar runs an automated check", says nothing about a check made
  by hand, so the draft does not contradict the PRD. It does drop the case that decision was written
  for.

  Some manual checks depend on how the browser draws the page. Is zoomed content hidden or crowded?
  That is PRD § Risks, "3D and zoom pull against each other". Does focus stay visible and unhidden
  beside a tilted or deep element? Does text over glass or glow keep its contrast? Each can pass in
  Chrome and fail in Safari. Making them in one browser leaves the other three unchecked, and a
  support promise no check reads cannot fail. So those checks are made in each of the four browsers,
  and only checks whose result cannot differ between browsers are made in any one. The extra cost
  falls only on the checks that depend on drawing, not on every manual check. AC-32 and § 8's second
  rule name the split.

  I was close to a plain confirm. What would tip it is the owner judging the extra manual passes not
  worth their time. That is a cost they carry, but the PRD's own fold already accepted it.

### 2.6 — The end-to-end tests drive the released browsers, not engine builds

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft's reason holds at the source. Playwright's own page says it drives branded
  Chrome and Edge through channels, but for Firefox and Safari it drives patched builds of its own.
  It "doesn't work with the branded version" of either. A check passing in those builds is not a
  check passing "at the release of each that is current on the day the bar is checked" (PRD
  § Success Metrics). On the absent path, the released browsers can be driven by a WebDriver tool:
  Apple ships `safaridriver` for Safari, and Firefox has its own driver. Apple's page could not be
  read on this run, so that half rests on the record and on general knowledge. How to drive them is
  the SDD's, as the SRS's Open Questions already say.

  The addition covers the stale path. A browser left on the machine at an older release still runs
  the suite, and the result then looks like a pass at the current release. So the end-to-end run
  names the release of each browser it drove, and whoever reads the result can check it.

  One case is named and not covered. On a machine that is not a Mac, the Safari leg does not run, so
  the four-browser bar can be passed in full only on a Mac. NFR-11 and FR-44 already say this.

### 2.7 — A browser that cannot draw a motion may show that change as reduced motion would

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** The draft follows PRD § Success Metrics exactly. An automated check passes in each of the
  four browsers, and the owner's design judgement may be made in any one. So a motion one browser
  cannot draw breaks no bar, as long as every function and check holds there. The fallback it names,
  FR-54's reduced-motion fade, is a state the surface must already support, so it adds no new
  behaviour. The case is real, not hypothetical. The design system's travel move uses
  cross-document view transitions (`components/LaneMove/README.md`). As of Firefox 147, January 2026,
  Firefox had shipped same-document view transitions only, and I found no later release that ships
  the cross-document kind. On the failure paths the fallback stays bound by FR-47, every state is
  also a word, and by FR-55, input during motion, so it cannot hide a state or block a control.
  Overriding would push the design to the techniques the weakest browser supports, and the PRD's
  rule for owner calls says the showcase need not be judged there.

### 2.8 — No smoothness bar, such as a frame rate

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** PRD § Risks says stutter "would undercut the 'Shows the design' bar", and that bar is the
  owner's own pass/fail call (PRD § Success Metrics; AC-33). Nothing in the PRD or its inputs gives a
  number, so any frame rate written here would be a guess presented as a requirement. Stutter on
  slower machines that outside readers might use is also outside done: the finish line places any
  trial by an outside reader outside done (SRS § 2). The owner's judgement on their own machine is
  the bar the PRD sets. What would tip it is the owner naming a number, and the item's override text
  already says where it goes.

### 2.9 — "Never take longer" means no more inputs than tracker17, and a result readable while motion runs

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Both parts are right. "Longer" in PRD § UX Notes can mean more steps or more time, and
  each part catches one. The time part matters because FR-50 lets a move run up to five seconds
  while paused, and NFR-1 asks for a result within one second. So the new status word has to be
  readable while the task is still travelling, which is what FR-56 says.

  The addition is a case the draft leaves open. "Inputs" does not say whose inputs. tracker18 puts
  two new controls on every screen, the pause control (FR-48) and the theme control (FR-59), and
  both work from the keyboard. If they sit before the content in the keyboard order, every keyboard
  path to the three actions gains Tab presses. The pointer count stays the same and the keyboard
  count grows. Carried NFR-12 makes the keyboard a full path, so it is counted too. The inputs are
  counted from the page open, once by pointer and once by keyboard alone. tracker18 takes no more
  than tracker17 on either path, so neither new control adds an input to any of the three actions.
  Where the controls go is the design's to decide. This says only what that placement must not
  cost.

## Left for the owner

None this run.

## Skipped

None this run.

Every slot was empty, with no angle-bracket stub. This companion leaves its open slots that way, as
the PRD's companion did (`products/tracker18/docs/trail/prd/self_answer-2.md` § Skipped). So I treated
an empty slot as still open.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs tracker18`
