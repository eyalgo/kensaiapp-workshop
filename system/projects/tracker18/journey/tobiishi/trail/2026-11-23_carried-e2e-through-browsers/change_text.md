# Change Text — tracker17's four end-to-end test files, carried into tracker18 and run in Chrome, Firefox and headless WebKit

**Date:** 2026-11-23
**Category:** nfdr
**Behaviour:** changing

This file holds the exact words the end-to-end run prints in the terminal when a carried test fails
for a reason the run itself found. Each string is written once, verbatim, beside the state it is
printed in. The Developer places each one as written and chooses no word. A part in braces is filled
in when the message is printed, and the line under the string says what fills it. The words the
harness prints today, for a browser that can't start, for the run's own tracker and in the release
lines, are not in this file and don't change.

**How a number of seconds is written.** Wherever a string below holds `{seconds}`, the number is the
bound the run waited for. A whole number is written with no decimal part, so a bound of 10.0 is
written `10` and a bound of 15 is written `15`. A bound that is not whole is written as the machine
prints it, such as `0.5`. Where the bound is exactly 1, the words `{seconds} seconds` are written
`1 second`.

**How a value the test gave is written.** A selector, a name, a label, a text, a value or a
description is written inside straight single quotes, exactly as the test gave it, whatever
characters it holds, spaces at its start or end included.

---

## Text

### The message when a test's own tracker ends or writes no first line in time

Each string below is the message a test fails with when a tracker it started didn't come up. The
test's own line in the run's report sits beside it, so the string says "this test".

**The tracker printed something, and never a whole first line**

> A tracker this test started didn't print a whole first line. What it printed instead is after this line.
> {output}

The first line is the two sentences above, printed as one line. `{output}` follows on the next line
or lines: everything the tracker printed, on its standard output and its error stream, exactly as it
printed it.

When the person sees it: the test didn't run its checks, because its tracker never said it was up. The tracker's own words say why.

**The tracker printed nothing**

> A tracker this test started didn't print a whole first line. It printed nothing.

When the person sees it: the test didn't run its checks, and the tracker left no words to say why.

### The message when no port could be found for a test's own tracker

**Every port the machine offered, within the run's tries, was 8018 or one the run had already used**

> The end-to-end run couldn't find a port for a tracker this test needed. Each port the machine offered was 8018 or one the run had already used. No tracker was started.

The string has no part to fill in.

When the person sees it: the test didn't run, and nothing was started for it. Running the test again asks the machine for ports again.

### The message when a test's own tracker does not stop after it is sent the signal Ctrl-C sends

**The tracker was still running when the bound after the signal passed, and the run killed it**

> A tracker this test started at {address} didn't stop when it was sent the signal Ctrl-C sends. It was still running {seconds} seconds later, so the end-to-end run killed it.

`{address}` is that tracker's address, such as `http://127.0.0.1:52114`, with no `/` at its end.
`{seconds}` is the bound the run waited after sending the signal.

When the person sees it: the tracker is no longer running, because the run killed it. The address tells them which tracker it was, where a test started two.

### The message when a test step finds no element, or more than one, where it needs exactly one

A step that reads or acts on one element fails when the page holds none of what it looks for, or
more than one. Each message names what the step looks for in the words of the next part, in place of
`{target}`.

**The page holds none of what the step looks for**

> This step needs exactly one {target}, and the page has none.

When the person sees it: the step found nothing to read or act on, and the test stopped there. `{target}` says exactly what the step looked for.

**The page holds more than one of what the step looks for**

> This step needs exactly one {target}, and the page has {count}.

`{count}` is how many the page holds, written as a numeral, such as `2`. It is always 2 or more.

When the person sees it: the step couldn't tell which one to read or act on, and the test stopped there.

#### The words that say what the step looked for

Each string below is the whole of `{target}` for one way a step looks for an element. The same words
fill `{target}` in the wait's messages, in the next block.

**A step looks for elements by a selector**

> element that the selector '{selector}' finds

`{selector}` is the selector the test gave, such as `main b` or `#name`.

**A step looks for a button by its name**

> visible button whose name contains '{name}' in any letter case

`{name}` is the name the test gave, such as `Create`.

**A step looks for a link by its name**

> visible link whose name contains '{name}' in any letter case

`{name}` is the name the test gave, such as `Projects`.

**A step looks for a field by its label**

> visible field whose label contains '{label}' in any letter case

`{label}` is the label the test gave, such as `Project name`.

**A step looks for an element inside another one**

> {target} inside any {scope}

`{target}` is the words above for the element looked for, and `{scope}` the words above for the
element it is looked for inside. Where the scope is itself inside another element, `{scope}` takes
this same form, so the words read outward, such as
`element that the selector 'li' finds inside any element that the selector 'ul.project-list' finds`.

When the person sees any of these: they read the step's target as the test wrote it, and can find that element, or its absence, on the page.

### The message when a test waits past its bound, a new page that never finished loading included

Every wait has one message. Its `{expected}` is one of the strings after it, the one for what the
step waited for.

**A wait reached its bound**

> This step waited {seconds} seconds for {expected}. When the wait ended, that still wasn't true.

`{seconds}` is the wait's bound, such as `15`. `{expected}` is one of the strings below, whole.

When the person sees it: the test stopped at this step, and the run went on to the next test. The words say what the page didn't come to show.

#### What the step waited for

Each string below is the whole of `{expected}` for one kind of wait. `{target}` is filled with the
words that say what the step looked for, from the block before this one.

**A new page after the step pressed a control or a key, which never replaced the old one or never loaded completely**

> a new page to replace this one and load completely

**A page the test opened by its address, which never loaded completely**

> the page at {address} to load completely

`{address}` is the full address the browser was asked to open, such as
`http://127.0.0.1:52114/projects`, written whole and exactly as it was asked for.

**A page the test reloaded, which never loaded completely**

> this page to load completely again

**A step that reads or acts on one element, where the browser's own wait for that element reached the bound**

> exactly one {target} to be ready for this step

This string is placed only where the build gives the bound's failure for such a wait. Where it gives
none, this string is not placed.

**One element to have a given text**

> exactly one {target} to have the text '{text}'

`{text}` is the text the test expected.

**One element to have text that contains a given text**

> exactly one {target} to have text that contains '{text}'

`{text}` is the text the test expected to find.

**One element to have text that doesn't contain a given text**

> exactly one {target} to have text that doesn't contain '{text}'

`{text}` is the text the test expected to be gone.

**A number of elements, 1 or more, with no texts given**

> the page to hold {count}, counting each {target}

`{count}` is the number the test expected, written as a numeral, such as `3`.

**No element at all, from a count of 0 or an empty list of texts**

> the page to hold no {target}

**One element with one given text, from a list of one text**

> the page to hold 1, counting each {target}, with the text '{text}'

`{text}` is the one text in the test's list.

**Several elements with given texts, in order, from a list of 2 texts or more**

> the page to hold {count}, counting each {target}, with the texts {texts} in that order

`{count}` is how many texts the test's list holds, written as a numeral. `{texts}` is each of those
texts in straight single quotes, in the list's order, separated by a comma and a space, such as
`'Alpha', 'alpha', 'beta'`.

**One field to hold a given value that isn't empty**

> exactly one {target} to hold the value '{value}'

`{value}` is the value the test expected.

**One field to hold the empty value**

> exactly one {target} to hold no value

**One element to have the focus**

> exactly one {target} to be the focused element

**One element to be visible**

> exactly one {target} to be visible

**One element to have a given accessible description**

> exactly one {target} to have the accessible description '{text}'

`{text}` is the description the test expected.

When the person sees any of these, inside the wait's message: they read what the page didn't come to show, in the test's own values.

### The message when a test asks the browser to open an address that is not a running tracker the run started

**The address isn't at 127.0.0.1 and the port of a tracker the run has running**

> This test asked the browser to open {address}, which isn't the address of a running tracker the end-to-end run started. The browser opened nothing.

`{address}` is the address the test gave, written whole and exactly as it was given.

When the person sees it: the browser is where it was before the step. The test asked for an address the run doesn't let a browser reach, such as `localhost`, another host, or a tracker that has stopped.

### The start-command test's message when it cannot hold the tracker's address

**The test couldn't hold 127.0.0.1:8018 before running the start command**

> This test couldn't hold the address 127.0.0.1:8018, so it couldn't check the start command. The reason the machine gave is after this line. If something else is using that address, stop it, then start the end-to-end run again.
> {reason}

The first line is the three sentences above, printed as one line. The address is always
`127.0.0.1:8018`. `{reason}` follows on the next line: what the machine reported when the test asked
for the address, exactly as it was reported.

When the person sees it: the start command wasn't run, and the test made no check. A tracker they started themselves is one thing that can hold that address.

---

## Wording decisions

- **Carried from the dropped unit's text, re-checked against this design.** The dropped unit wrote
  words for the same places. Each string was kept only where this design's failure says the same
  thing, and each was read again against what this design's harness establishes. The changes from
  that text are the entries below that say so.
- **"A tracker this test started", not "the test's tracker".** A test can start two trackers over the
  same location, as the stop-and-start test does. "A tracker" stays true when it was the second one.
  It also keeps these messages apart from "The end-to-end run's own tracker", the words the harness
  already prints for the run's tracker, which this change leaves as they are.
- **"didn't print a whole first line", not "didn't print the ready line".** A test's tracker may
  rightly print the line for saved data that can't be read, as the unreadable-data test's does, and
  the design reads any first line, whatever it says. The design's condition is a whole first line
  within the bound, so "whole" is the true thing. The shape follows the run's own tracker's message,
  "didn't print the line that says it's running", written for the same two cases: the tracker ended,
  or printed nothing whole in time.
- **A second string for a tracker that printed nothing.** "What it printed instead is after this
  line" followed by nothing would point at nothing. The run's own tracker's message makes the same
  split.
- **The no-port message is now its own place, and is always placed.** The dropped unit's design named
  no failure when the run ran out of ports, so its string was conditional. This design names one, and
  the design's line names it as a place, so the string moved to a block of its own and the condition
  was dropped. It says only what the run established: what the machine offered, and that nothing was
  started. It says "port" because the run picks a port and not an address. tracker17's terminology
  rejects "port" only as the name for what the browser opens.
- **The stop message names the signal by what it is to the reader, "the signal Ctrl-C sends".** The
  spec's words are "sending it SIGINT, as Ctrl-C does". The carried grammar allows no abbreviation in
  a string, and Ctrl-C is the key the reader already uses to stop a tracker. "Killed" is tracker17's
  term for a tracker ended by force rather than with Ctrl-C, and here the run established it: it sent
  the kill, and the tracker is no longer running. That term's note limits what the tracker's own
  lines say about how an earlier tracker ended, and this line is the run's, about an end the run
  itself caused. The address is in the message so the reader knows which tracker it was.
- **"This step needs exactly one", for both the missing and the doubled element.** One element is what
  the step needs, and both failures are measured against it. Zero is "none" and two or more is a
  numeral, as tracker17's grammar writes a count. These are two whole strings, one for each case.
- **What a step looks for is named as the lookup works, and no wider.** In this design both browsers'
  lookups by role and by label keep only the elements the browser displays, so those words say
  "visible". A lookup by selector keeps hidden elements too, so its words don't say "visible". A name
  or label match ignores case and is a "contains" match, so the words say "contains" and "in any
  letter case". Take a page with buttons named "create" and "Create project". Without those words the
  step would say the page has 2 buttons whose name contains "Create", which only one of them does.
  Only button and link have words, because the design looks up no other role.
- **"inside any", not "inside the".** The design looks for the element inside each match of its scope,
  so the scope may match more than once. "The" would claim one.
- **The wait's message claims only what was true when the wait ended.** "When the wait ended, that
  still wasn't true" holds for a condition the run checked again and again, and for a page load the
  browser bounded itself. "It never happened" would claim more than the run saw, because a condition
  checked at intervals can't be seen between checks.
- **Every one-element wait says "exactly one".** The design counts a missing element and a doubled
  element as "not yet" while it waits. So the condition that didn't come true is exactly one element
  with that text, and the words say so.
- **One string for a new page after a pressed control and after a key.** This design tells the next
  page from the old one by a mark the old page carries, and waits until the mark is gone and the new
  page has loaded completely. That is the same wait after both steps, and "a new page to replace this
  one and load completely" is true when either half didn't happen. It is the place's "a new page that
  never finished loading". Its heading says "pressed a control", because tracker17's grammar bans the
  verb "click".
- **Words for a page that never loaded completely after it was opened or reloaded.** The design bounds
  page loads at the same bound and gives the same failure for them, so the wait's message needs an
  `{expected}` for both. The bound now also covers the smoke test's page, so the same string serves
  it.
- **A new `{expected}` for a wait inside a step, which nobody had written.** In this design the WebKit
  browser's own waits are held to the same bound, and the browser's timeout is given as the bound's
  failure. A step that acts on one element, such as a press on a control that is there but not yet
  ready to take it, waits inside the browser and can reach the bound. None of the other strings is
  true of that wait. "exactly one {target} to be ready for this step" claims only that the step waited
  on that element and it didn't come ready, and it names no reason the run didn't establish. The design
  doesn't say every such wait gives this failure, so the string is placed only where the build gives it.
- **Separate strings for a count of 1, a count of 0, a list of one text and an empty value.** "The page
  to hold 0, counting each…", "with the texts 'Alpha' in that order" and "the value ''" each read
  wrongly. Each case has a whole string of its own, so no runtime changes a word to fit a number.
- **The start-command message is tracker17's fragment written out whole, and says "This test".**
  tracker17's test failed with "the test cannot hold {address}: {error}", a lowercase fragment with a
  colon. The carried grammar contracts "cannot" and allows a colon only inside an address, a path, a
  time or a page title. The message says what the failure means for the test, puts the machine's reason
  on the line after it, as the harness's other messages do with reported text, and gives one action.
  The action is conditional, because the test can't establish what holds the address. Its words,
  "something else is using that address" and "stop it", are the tracker's own for the same state, from
  its refusal line. The dropped unit's text began "The test", and this one begins "This test", as every
  other message here says it.
- **"start the end-to-end run again", as the harness's existing messages say it.** The same action
  keeps the same words wherever it appears.
- **No colon, semicolon, em dash, exclamation mark or ellipsis in the fixed words.** The carried
  grammar bans them in the tracker's own words. The colon in `127.0.0.1:8018` is inside an address,
  which the grammar allows. The release lines' colon, which a test reads, is not touched.
- **Banned words checked.** Every string was searched, in every inflection, for each banned word and
  rejected name of tracker18's CONTENT.md at version 3 and of tracker17's CONTENT.md at version 22,
  which tracker18 carries: `slab`, `lane`, `stage`, `tower`, `plate`, `floor`, `glass`, `sheen`,
  `beam`, `burst`, `ambient`, `hover`, `tap`, `swipe`, `drag`, `point at`, the praise and cheer words,
  `animation`, `effects`, `dark mode`, `light mode`, `Reopen`, `Start`, `Finish`, `Complete`,
  `error`, `failed`, `failure`, `invalid`, `illegal`, `incorrect`, `wrong`, `bad`, `oops`, `sorry`,
  `unfortunately`, `please`, `successfully`, `simple`, `just`, `easy`, `quick`, `null`, `undefined`,
  `NaN`, `token`, `payload`, `exception`, `traceback`, `endpoint`, `corrupt`, `damaged`, `broken`,
  `lost`, `deleted`, `gone`, `safe`, `secure`, `Cancel`, `OK`, `Yes`, `No`, `Submit`, `Confirm`,
  `Loading`, `click`, `above`, `below`, `left`, `right`, `here`, `we`, `our`, `I`, `let's`, and the
  rejected terms `list`, `task list`, `mode`, `stop` for motion, and `freeze`. None is in the fixed
  words of a string. "No", "Start" and "Finish" are banned as control labels, and these strings use
  "no" and "start" only inside sentences. "Stop" is rejected only as the word for pausing motion, and
  here it is the setup instructions' word for ending a program. A page that hadn't loaded is written
  "load completely", not "finish loading", which keeps it clear of the ban on loading text. The one
  `list` in this file is the test's list of expected texts, in the notes under the strings, and is not
  in a string. tracker18 holds no check that reads strings for banned words, so none was run. Its
  tests that read a vocabulary check closed lists of values on its pages, not words in the end-to-end
  run's lines. The text a failure carries after its line, `{output}` and `{reason}`, is the tracker's
  or the machine's own and prints as it was reported, as the carried terminal-message pattern says.

---

## Findings for the Content Manager

- **Every string in this file** — no standard governs what the end-to-end run prints. tracker18's
  CONTENT.md, now at version 3, answered this question in RN-17 for the two lines the harness already
  prints: § Scope stays as it stands, and a proposal that the UXD name a state for those lines is open
  on the UXD's own companion. The lines this change adds are of the same kind, the run's own words to
  the person who runs it, and nothing yet governs them either. If the UXD adopts that state, the clause
  RN-17 plans would need to say whether it covers a failed test's lines as well as a browser that
  can't start and the release lines. Meanwhile each string was written to tracker17's carried grammar
  and terminal-message pattern, and to the words the harness already prints.
- **Sentence length where a part in braces is long** — tracker17's grammar caps a sentence at 20 words
  and doesn't say whether a filled-in part counts. A wait's message can pass 20 words once `{target}`
  and `{expected}` are filled. Meanwhile the fixed words of every sentence stay at 20 or under, and the
  filled-in parts were left whole, because shortening them would hide what the step looked for.
- **"element", "selector", "visible", "focused element", "accessible description", "port", "signal",
  "step" and "ready"** — the Terminology section has no row for any of them. They are the words a
  developer reading a failed test uses, and the spec and the design use them for the same things. Each
  is used for one thing only. Meanwhile they were used as the spec and the design write them.
- **A string built from parts** — the carried localization rule writes every string whole. The wait's
  message fills `{expected}`, which itself fills `{target}`, and a scoped target nests its own scope.
  The nesting has no fixed depth, so no set of whole strings can cover it. tracker18 ships in English
  only, and the standard doesn't govern these lines. Meanwhile every part is written whole on its own,
  each slot is described, and no word is chosen at runtime to fit a number.
- **"killed" in a line that isn't the tracker's** — tracker17's term for a tracker ended by force says
  only the setup instructions say it, and that no string the tracker prints says how an earlier tracker
  ended. It doesn't say whether a line the end-to-end run prints, about a kill the run itself made, may
  use it. Meanwhile the stop message uses "killed", the one term the standard has for that end.
