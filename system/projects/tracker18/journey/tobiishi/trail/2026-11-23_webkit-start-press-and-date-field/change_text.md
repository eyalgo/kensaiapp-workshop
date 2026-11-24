# Change Text — every leg checks its pointer press at the start, WebKit's emptied date field submits, and `test_tasks.py` names QC-36

**Date:** 2026-11-24
**Category:** nfdr
**Behaviour:** changing

This file holds the exact words the end-to-end run prints in the terminal for this change. Each string
is written once, verbatim, beside the state it is printed in. The Developer places each one as written
and chooses no word. A *launch* here is one start of a browser by the end-to-end run, which is the
spec's own meaning of the word.

---

## Text

### The release line for each browser that started

This line is printed in the end-to-end run's summary at the end of its output, one line for each
browser that started, in the order Chrome, Firefox, WebKit. It is printed whether that browser's tests
then passed or failed. A browser that didn't start gets no release line. Apart from the count at its
end, each line reads as it does today.

**Chrome or Firefox started on the run's first launch of it**

> {browser} release: {version}, 1 launch

**Chrome or Firefox started after more than one launch**

> {browser} release: {version}, {launches} launches

`{browser}` is `Chrome` or `Firefox`. `{version}` is the version the driver reported for the session,
unchanged, as today.

When the person sees it: the run drove this browser, and this is the release it drove and how many launches it took to start it. Nothing is asked of them.

**WebKit started on the run's first launch of it**

> WebKit release: {version} (playwright {release}), 1 launch

**WebKit started after more than one launch**

> WebKit release: {version} (playwright {release}), {launches} launches

`{version}` and `{release}` are as today: the version the WebKit build reported through the library,
and the installed `playwright` package's version, both unchanged. The count stands after the closing
bracket and never inside it.

When the person sees it: the run drove WebKit, and this is the build and the Playwright release it drove and how many launches it took to start it. Nothing is asked of them.

**The count, written the same way wherever this file shows it**

The count in every string in this file is one of these two forms, and no other:

> 1 launch

> {launches} launches

`{launches}` is the number of launches, a numeral of 2 or more, as the harness counted them. The first
form is used for exactly 1 and the second for every larger number. The words `launch` and `launches`
are lowercase. The release line carries nothing after the count: no full stop, and no other word.

### The line for a browser whose pointer press missed on every launch

This is the one message every test of that browser ends with, as an error raised before any of its
tests runs a step. It is printed in place of that browser's release line. It is printed as one line.

**The browser's first pointer press missed the button it was aimed at, on every launch up to the run's limit**

> {browser} didn't start, because on every launch its first pointer press missed the button it was aimed at. The run made {launches}, and the release it drove is {release}. Start the end-to-end run again the same way you started this one.

`{browser}` is `Chrome`, `Firefox` or `WebKit`. `{launches}` is the count in one of its two forms
above, for the number of launches the run made of that browser. `{release}` is the release the browser
reported on the last launch the run made of it. For Chrome and Firefox it is the version the driver
reported, unchanged. For WebKit it is `{version} (playwright {release of the library})`, the same text
WebKit's release line carries before its count. Examples of the whole line:

> WebKit didn't start, because on every launch its first pointer press missed the button it was aimed at. The run made 5 launches, and the release it drove is 27.2 (playwright 1.65.2). Start the end-to-end run again the same way you started this one.

> Chrome didn't start, because on every launch its first pointer press missed the button it was aimed at. The run made 5 launches, and the release it drove is 158.0.8127.36. Start the end-to-end run again the same way you started this one.

When the person sees it: none of that browser's tests ran, and the run named why, how many launches it made and which release it drove. What they can do is start a new end-to-end run, the way they started this one.

### The count added to a browser's failure line when a launch fails after an earlier launch's press missed

This line is added to a message the run already prints when a browser doesn't start. It is added only
when the launch that failed came after an earlier launch whose first pointer press missed. The message
it is added to keeps every one of its words, as today, including the message a library or a driver
reported, where the message carries one. This line starts on a new line after the whole of that
message, and is the last line of it.

**A launch ended in a failure the run already names, after an earlier launch's first pointer press missed**

> The run made {launches} of this browser, and on each launch before the last, its first pointer press missed.

`{launches}` is the count in its second form above, for the number of launches the run made of that
browser, the one that failed included. It is always 2 or more here. Example, after the message for a
start that ended in a library's error:

> WebKit didn't start. The message its start ended with is printed after this line.
> {reported message}
> The run made 2 launches of this browser, and on each launch before the last, its first pointer press missed.

When the person sees it: that browser's tests didn't run, and the message above this line says why the last launch failed and what to do about it. This line tells them the run had launched the browser more than once, and why.

A failure that comes before any launch, or on the first launch, gets no added line and no count. Its
message stays as it is today, word for word.

---

## Wording decisions

- **"missed the button it was aimed at", not "missed the page".** CONTENT § Message patterns, *A
  browser that did not start*, and CP-832 describe the cause as the press missing the page. What the
  run checks is narrower: whether the button itself received the press within its bound (CP-828). In
  the fault NFDR § 9 records, the press landed on the page's `html` element, which is part of the page.
  So "missed the page" would be false of the measured case. "Missed the button it was aimed at" is the
  smaller true thing, and it covers a press that landed elsewhere and one that never arrived.
- **"its first pointer press", to name the start press for a reader.** The reader has never heard of a
  start press or a bare page, and neither name is theirs. The press is the first one the run makes in
  that browser, before any test runs a step (CP-827), so "first" is true. "Its" makes the browser the
  owner of the press, as CONTENT's formula does with "the browser's pointer press".
- **The step is "Start the end-to-end run again the same way you started this one", with no command
  written.** CP-832 asks for the step with "any command written as the reader types it", and the design
  asks for "its command written as the reader types it". The run cannot establish which command the
  reader typed. They may have started it from the instance root or from the product folder, for one
  file or with `-k`, `-v` or other options. A command written into the line could drop a browser or an
  option the reader chose, so it would be a guess. The words used name the step exactly and are true
  in every case. They also follow the harness's existing messages, which end "then start the end-to-end
  run again" and write no command for that step.
- **The line claims nothing about whether the next run will work.** NFDR § 9 measured the fault on
  some runs of the same build and not on others, so no run can promise the next one will start. The
  step is written as a step and not as a fix. The line says nothing about the fault coming and going,
  because this run did not establish that on the reader's machine.
- **"The run made {launches}", so the count is the whole count phrase.** CONTENT asks for the number as
  "a count in a plural form". "The run made 5 launches" reads whole with either form of the count, "1
  launch" included. Each other wording tried read badly with one of the two forms, such as "on each of 1
  launch".
- **"the release it drove is {release}", in the release line's own terms.** CP-832 asks for the version
  the browser reports and, for WebKit, the library and its release. The release line already prints
  exactly that value, with WebKit's bracket, so the failure line carries the same value under the same
  word, "release". "Drove" is the release line pattern's own verb (CONTENT, *The release line*).
- **The added count line says "this browser" and not the browser's name.** It follows a message that
  already names the browser, or that begins "This browser didn't start", which is how the harness's
  container messages begin. The design builds this failure from the earlier failure and the count
  alone, so a browser's name is not something the line could be sure to have.
- **The added count line says why there were several launches.** A reader who sees "2 launches" after
  a library's error would otherwise not know why the run launched the browser twice. The earlier
  launches can only have missed, because a launch that started would have ended the launching. So
  "on each launch before the last, its first pointer press missed" is true. The ban on saying why a
  launch was repeated is the release line's (CONTENT, *The release line*). It doesn't reach a failure
  line, and CONTENT's formula for a failure line asks for the cause the run established.
- **The added count line goes on its own line, after the whole message.** The design adds the count
  after the earlier message, kept whole (CP-833). That message can end with a library's or a driver's
  own text over several lines. A new line keeps the run's own sentence apart from that text, so the
  reader can tell which words are the run's.
- **Each sentence is kept to 20 words or fewer.** This is tracker17's carried rule, which tracker18
  takes. The missed-press line has three sentences, the most a carried message may have. The added
  count line is one sentence, so the message it is added to grows by one sentence only.
- **The release line ends at the count, with no full stop.** The line is a label, not a sentence, as
  it is today, and CONTENT's examples end it at the count.
- **Banned words checked.** Every string was searched, in every inflection, for the banned words of
  tracker18's CONTENT.md and of tracker17's, which tracker18 carries. None appears. "Press" is the
  carried verb for pressing, and "pointer press" names a press and doesn't tell the reader to point at
  anything. "Click" doesn't appear. "Again" appears only in the missed-press line, and the ban on it is
  the release line's alone. "Start" appears only as a verb, never as a control label. No string uses an
  exclamation mark, an em dash, a semicolon or an ellipsis. The release line's colon is the one the
  spec fixes. The release lines contain no word such as "retried", "again", "flaky" or "unreliable",
  as CP-831 requires. The product holds no check that reads its strings for vocabulary, so none was run.

---

## Findings for the Content Manager

- **"{browser} didn't start, because on every launch its first pointer press missed the button it was
  aimed at."** — CONTENT § Message patterns, *A browser that did not start*, names the cause as the press
  that "missed the page". The run checks only whether the button received the press, and in the fault
  NFDR § 9 records the press landed on the page. The standard's words claim more than the run
  establishes. Meanwhile the string says the press missed its button.
- **"Start the end-to-end run again the same way you started this one."** — CONTENT's formula asks
  for the step with "any command, setting or path written as the reader types it". It doesn't say what
  a line does when the step is a command the reader already typed and the run cannot know. Meanwhile
  the string names the step without a command, as the harness's existing messages do for the same step.
- **"the release it drove is 27.2 (playwright 1.65.2)", inside a failure line** — tracker17's carried
  grammar allows parentheses only in "(unassigned)". CONTENT's release line pattern gives WebKit's
  line its bracket, but no rule says whether that bracket stands inside a failure line that gives the
  same release. Meanwhile the failure line carries the release line's value, bracket included, because
  CP-832 requires the library and its release beside the version.
- **"launch" and "launches"** — the Terminology section has no row for the word. CONTENT's release
  line pattern and the spec use it for one start of a browser by the run. Meanwhile it is used for that
  one thing only.
- **"The run made {launches} of this browser, and on each launch before the last, its first pointer
  press missed."** — the carried rule allows at most three sentences in a message. A failure line that
  keeps its earlier words whole and gains this sentence can pass three, as several of the harness's
  existing messages already do. No rule says whether the limit reaches the end-to-end run's lines.
  Meanwhile the added line is one sentence, so it adds as little as the count allows.
