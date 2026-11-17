# Self-answer report — SDD

## Header

- **Companion:** products/tracker18/docs/SDD_open_issues.md
- **Document:** products/tracker18/docs/SDD.md, version 1
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - `https://www.selenium.dev/documentation/selenium_manager/` — Selenium Manager discovers, downloads and caches drivers for Chrome, Firefox and Edge; the cache is `~/.cache/selenium`; offline mode is `--offline`, `offline = true` in `se-config.toml`, or `SE_OFFLINE=true`, and cannot be set through browser options; Safari appears only in the configuration tables.
  - `https://www.selenium.dev/documentation/webdriver/browsers/safari/` — "the safaridriver is installed with the Operating System"; enabled with `safaridriver --enable`; the page says nothing about an administrator password or how many sessions Safari allows.
  - `https://developer.chrome.com/docs/web-platform/view-transitions/cross-document` — cross-document view transitions from Chrome 126 and Edge 126, Safari 18.2, Firefox not supported; `@view-transition { navigation: auto }` is the opt-in.
  - `https://caniuse.com/view-transitions` — same-document view transitions from Chrome 111, Edge 111, Safari 18.0, Firefox 144; the page is scoped to same-document transitions.
  - `https://www.bram.us/2025/01/29/view-transitions-page-interactivity/` — `::view-transition` captures clicks until it is given `pointer-events: none`, after which clicks fall through to the document; hit-testing skips the snapshots; the page covers same-document transitions only.
  - `https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button` § Clicking and focus — "Most browsers do give focus to a button being clicked, but Safari does not, by design."
  - unreachable: Apple's "Testing with WebDriver in Safari" (`https://developer.apple.com/documentation/webkit/testing-with-webdriver-in-safari`) returned no body; MDN's `@view-transition` compatibility table did not load. The administrator-password and one-session claims about Safari's driver rest on the record.

## Items worked

### 1.1 — The project card's `Languages:` line is blank, and the SDD's units table names Python and JavaScript

- **Bucket:** 1. Open issues — questions with no answer yet
- **Verdict:** answered
- **Why:** The card reads `Python, JavaScript`. The item is the CTO's and the edit lands in the project card, which is a file this run may not write and `product-card` does; so the answer is written here and the card is named a run under § Launchers owed. The grounds: SDD § 3's units table has two rows, a Python package at the product root and `web/surface` as a directory governed by the JavaScript packet, and both packets exist under `<CORE>/doctrine/engineering/languages/` (`python/`, `javascript/`; checked 2026-11-17). CSS and font files have no packet, so no third language is owed, as RN-6 says. The card's own comment asks for prose spelling, comma-separated, which is the form written. The alternative the item names, a different language value for the surface's unit, has nothing to stand on: the one file in `web/surface` a packet governs is `motion.js`. On the failure paths: with the card blank, the skeleton launcher cannot resolve the surface unit and `first-board`'s artifact bar names the card's line, so the blank is a real block, not a nicety; with the card set, nothing else in the SDD moves. Close call: none.

### 2.1 — The end-to-end layer drives the four released browsers through WebDriver, with Selenium's Python bindings, and the drivers are fetched once at setup

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Confirmed: the draft's reason holds at the source. SRS NFR-11 requires "the released browser itself" in all four, and the SRS trail (`products/tracker18/docs/trail/srs/self_answer-1.md` § 2.6) records that tracker17's library drives its own builds of Firefox and of Safari's engine. Selenium Manager, re-read today, finds the installed Chrome, Edge and Firefox, fetches the matching driver into `~/.cache/selenium`, and has an offline mode; Selenium's Safari page confirms the driver ships with macOS and is enabled with `safaridriver --enable`. Both SRS open questions this settles are still open in the SRS, which is correct: the SRS says the SDD settles them. The three additions are bounds the draft did not state. First, offline mode is set by `SE_OFFLINE` or the config file and not through a browser option, so the harness must set it for its own process — a run that forgets does fetch during a test. Second, the driver cache is per machine, not per copy, which matters for the finish line's fresh-copy bar: a second copy on the same machine needs no fetch, a fresh machine does. Third, two Safari claims — the administrator prompt at `--enable` and one session at a time — could not be read at Apple's page and rest on the record; the design is safe under either reading because § 11 R-5 already runs Safari's leg alone. Failure paths named: a missing browser fails its leg (R-6); a self-updated browser mismatching its cached driver fails with the fetch command named (R-4); Edge is not shipped for Linux on arm64, so on such a machine the Edge leg fails visibly rather than silently, which is the behaviour the bar wants. The administrator prompt does not break SRS C-2, which forbids an account, key or sign-up, and the fetch command is the suite's, so C-7's three commands stand. Close call: none; an override back to tracker17's library would need the SRS to move first.

### 2.2 — The travel is a cross-document view transition: Firefox shows a fade in its place today, and a second press mid-flight starts the next travel from the landing place

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Confirmed. Check 1: the item is seated with the CDO, but the change lands in the SDD and binds nobody outside it, and the owner has already settled the policy that governs the visible consequence — SRS NFR-16 and UXD UX-I13, both owner-confirmed, let a browser that cannot draw a motion show the change as reduced motion would, and the owner's design judgment may be made in any one browser (SRS trail § 2.7). No unseeable ground is named, so it is answered here. Check 2: the argument holds. The design system's own `LaneMove/README.md` prescribes a cross-document view transition for a server-rendered app; the pages stay whole and stateless (UXD UX-I8, UX-I9, tracker17's RT-7); and a second press is a new navigation that captures the live landing page, so the next travel can only start where the slab landed. Check 3 at the source: Chrome and Edge from 126, Safari 18.2, Firefox not supported, and Firefox same-document from 144 — exactly what MO-5 states. Check 3 against the record found the contradiction that is the first addition: `DESIGN.md` § Motion says a travelling slab "turns from where it is", which the confirmed design never draws, and the design system's README asks for both that and the mechanism that rules it out. Two settled documents disagreeing is owed a cycle, and the document that has to change is DESIGN, so this run opened `products/tracker18/docs/DESIGN_open_issues.md` with item 2.1 for the CDO (commit `3b5ec728a88c21c767dbfc1c3e8fc9986a5f1f48`). The second addition is the one check 4 found and is CTO ground, so it is raised on this companion as § 2.4 rather than folded into this item: MO-4 identifies the departing slab by the move button's focus, and Safari does not focus a button on click (MDN, read today), so in Safari the travel would not draw after a pointer press. That is a flaw in how the travel is realised, not in what this item asks the CDO to accept — fixed as § 2.4 proposes, the person sees exactly what this item describes. Other failure paths: a refused move does not travel (S-2's bar); under reduced motion every browser takes the fade (MO-2, MO-4); the `pointer-events: none` evidence is same-document only, which § 11 R-1 already names and `slab-travel`'s second-press test settles. Close call: whether to leave this for the owner as a taste call on the signature move. It is not: the policy that a browser may fall back is theirs and already given, and the mid-air redirect is a consequence of a mechanism the design system itself prescribes.

### 2.3 — What a person can watch at the end of each slice, as drafted from the UXD, and how screens arrive in steps

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** confirmed
- **Why:** The behaviour lines of every slice were read against the UXD entries they cite, and each restates its entry; where the UXD defers to DESIGN or CONTENT the line takes those values (the pause control's three labels, the burst, the still forms). The three interim rules are the real decision. The no-long-motion rule before `long-motion-and-pause` follows from `motion-can-pause` as written in `system/experience/visual_restrictions.md`: a screen with a swaying floor and no pause control breaks it on the day it lands, and the still forms it uses are the same still forms DESIGN § Motion's table gives the paused state, so the interim is not a second design. The theme-follows-the-machine rule before `two-themes` is DC-1's own CSS behaviour with the control withheld, and it keeps every screen honest about which theme it shows because no caption claims a pick. The no-control-until-its-slice rule is tracker17's EX-12, carried. Check 3: these rules assume §§ 3.2 and 3.3 keep their slices, which they do below, and the three were decided together. Check 4: the pointer-driven floor turn and the entrance both play from `first-board`, and both are moves, not long motions — the entrance capped at 1.5 seconds with a skip, the turn stopping with the pointer — so neither needs the pause control; with the saved data unreadable, UX-S9's page has no controls in any slice, which the rule already covers; under reduced motion before `two-themes` the suite runs in the machine's theme only, which § 6's preamble states. Close call: whether the overdue breath's still form, a solid alarm border with "Overdue", should land its breath with `first-board`; it should not, for the same `motion-can-pause` reason, and 3.2 says why.

### 3.1 — `first-board` carries projects, tasks, the assignee list and the unreadable-data page in one slice

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** confirmed
- **Why:** Keep. Check 1: the item is seated with the CPO and framed as appetite, but the edit lands in SDD § 6, binds no person or outside party, and no reserved taste is named — a general chance of the owner preferring something smaller is true of every cut and decides nothing. Check 2: the draft's reason is step 5's own, the first slice is the smallest reversible one that proves the shape, and the shape's unproven parts are all on a board: the 3D stage, the slabs, the fonts served from the tracker, the pointer motion, and the four-browser suite. A Projects page proves none of them. The alternative also delays the finish line's Simple-to-set-up bar, which the draft meets whole in slice one, before anything depends on a setup that might fail it. The carried code is finished, so the breadth costs the slice little; what it adds is the unreadable-data page and the second-tracker refusal, both of which are tracker17's code reached through tracker18's address. Check 4: if the 1,000-slab bar fails (R-3) or a browser's driver cannot be reached, the slice stalls at its first bar rather than three slices in, which is the cheap failure a first slice exists for; the SDD names the cost as one page's surface and no rule. Close call: none.

### 3.2 — The six long motions land with the pause control, in one slice

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** confirmed
- **Why:** Keep. Both cuts pass the four tests only if the interim still forms are accepted, and § 2.3 accepts them, so the two were decided together. Under the alternative, each long motion landing with its component means either long motion playing with no pause control, which `motion-can-pause` forbids outright, or the control first with nothing to pause, which § 5 step 2 strikes as infrastructure ahead of its subject; the control last means several slices of stilled screens, which is the draft's interim anyway but longer. The draft lands the whole motion grammar and its control in one checkable bar, which is what AC-25 and AC-26 check. Check 4: the tower plate's turn lands later with `summary-towers`, so `long-motion-and-pause`'s bar does not include it and § 7's `depends_on` edge keeps the plate behind the control, as the SDD states. Close call: none.

### 3.3 — The two themes are their own slice, not part of a single display-controls slice

- **Bucket:** 3. Cut calls to confirm — where the slicing could reasonably have gone another way
- **Verdict:** confirmed
- **Why:** Keep. Both cuts pass the four tests, and the draft is preferred for three reasons that hold on reading: each bar is checkable alone (AC-25 and AC-26 against AC-31), `two-themes` is free to move in the order and the SDD says so, and § 7's `validates` edge from `two-themes` to `long-motion-and-pause` is real evidence — the second saved field shows DR-7's path carries more than one. The cost the alternative names, a pause control standing alone on the controls' row for one slice, is exactly the arrive-in-steps rule § 2.3 confirms. Check 4: before `two-themes`, the suite runs in the machine's theme only, and `two-themes` then checks every earlier screen in both themes, which its bar states. Close call: none.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.4 — The page being left names the departing slab by the move button's focus, and Safari does not focus a button on a click

- **What the document is owed:** § 4 MO-4 marks the departing slab, and the theme segment, at the press rather than by focus; MO-3 gains the one job that sets that mark, and the counts, artifact lines and R-5 follow.
- **Why it is worth a cycle:** the prompt's first ground, a fact in the document that is false: MO-4 says the travel is drawn in Chrome, Edge and Safari, and `slab-travel`'s behaviour bar requires it, but the mechanism it states reads the departing slab from the pressed button's focus, and "Safari does not, by design" focus a button on click (MDN, `button` § Clicking and focus, read 2026-11-17). After a pointer press in Safari no element on the page being left carries the transition name, so no pair forms and no travel is drawn; the theme cross-fade fails the same way. A keyboard press still works, which is why the hole hides. The lean, a mark set at the press by the one script, keeps every visible promise of § 2.2 intact and changes nothing above the surface. The item carries its own provenance blockquote and its slot is left for the next round.

## Companions opened

- **products/tracker18/docs/DESIGN_open_issues.md** — **opened** — companion to `DESIGN.md`, landed in commit `3b5ec728a88c21c767dbfc1c3e8fc9986a5f1f48`

## Launchers owed

- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd tracker18`
- **products/tracker18/docs/DESIGN.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 DESIGN`
- **system/projects/tracker18/project.md** — `<CORE>/launchers/product-card/launcher.sh tracker18`
