# Change Text — the end-to-end harness's third leg drives headless WebKit through Playwright, not Safari

**Date:** 2026-11-23
**Category:** nfdr
**Behaviour:** changing

This file holds the exact words the end-to-end run prints in the terminal for this change. Each string
is written once, verbatim, beside the state it is printed in. The Developer places each one as written
and chooses no word.

---

## Text

### The WebKit release line at the end of a run

This line is printed in the end-to-end run's summary at the end of its output, after the Chrome and
Firefox lines, which this change leaves as they are. The WebKit leg gets one line only when its browser
started, whether its tests then passed or failed. A WebKit leg whose browser didn't start gets no line.

**WebKit's browser started**

> WebKit release: {version} (playwright {release})

`{version}` is the version the launched WebKit build reported through the library, unchanged.
`{release}` is the version of the installed `playwright` package, as its distribution metadata reports
it, unchanged. Both are read when the run happens. The word `playwright` in the brackets is written in
lowercase, as shown.

When the person sees it: the run drove WebKit, and this is the build it drove and the Playwright release that ran it. Nothing is asked of them.

### The message when the WebKit leg can't start because its build isn't in Playwright's browser folder

Each string below is the one message every WebKit test fails with when the WebKit build this run needs
isn't in the folder Playwright looks in. The two strings differ only in what they say about how that
folder was chosen. Each is printed as one line.

**PLAYWRIGHT_BROWSERS_PATH holds a value, and the build isn't in the folder Playwright looked in**

> WebKit didn't start, because the WebKit build this run needs isn't in {folder}. Playwright looked there because PLAYWRIGHT_BROWSERS_PATH is set. Nothing was downloaded. Install the build once with uv run playwright install webkit, or on Linux with uv run playwright install --with-deps webkit. On Linux that form also installs the system libraries the build needs, and asks for administrator rights. Run it with the network on, from the shell you start the end-to-end run from, then start the end-to-end run again. To use a folder that already holds the build, set PLAYWRIGHT_BROWSERS_PATH to that folder instead.

`{folder}` is the folder the WebKit leg looked in, as Playwright resolved it for this run, written as
an absolute path.

When the person sees it: the WebKit tests didn't run, and nothing was fetched. They can install the build into the folder their setting names, or point the setting at a folder that holds it.

**PLAYWRIGHT_BROWSERS_PATH is empty or not set, and the build isn't in Playwright's default folder**

> WebKit didn't start, because the WebKit build this run needs isn't in {folder}. Playwright looked there because PLAYWRIGHT_BROWSERS_PATH is empty or not set, so it used its default folder for this machine. Nothing was downloaded. Install the build once with uv run playwright install webkit, or on Linux with uv run playwright install --with-deps webkit. On Linux that form also installs the system libraries the build needs, and asks for administrator rights. Run it with the network on, from the shell you start the end-to-end run from, then start the end-to-end run again. To have the run look in another folder, set PLAYWRIGHT_BROWSERS_PATH to that folder.

`{folder}` is the folder the WebKit leg looked in, as Playwright resolved it for this run, written as
an absolute path.

When the person sees it: the WebKit tests didn't run, and nothing was fetched. They can install the build into Playwright's default folder, or name another folder with the setting.

### The message when the WebKit leg's browser doesn't start for any other reason

This is the message Chrome and Firefox already print when their browser doesn't start for a reason no
other message names. Its words are unchanged. This change prints it for WebKit too.

**WebKit didn't start, for a reason the message about the missing build doesn't name**

> WebKit didn't start. The message its start ended with is printed after this line.
> {reported message}

The first line is the two sentences above, printed as one line. `{reported message}` follows on the
next line or lines: the message the library reported, exactly as it was reported.

When the person sees it: the WebKit tests failed and were not skipped. The reported message is what they act on, for example a Linux machine that lacks a system library the build needs.

For Chrome and Firefox the string stays as it is, with `Chrome` or `Firefox` in place of `WebKit`:

> {browser} didn't start. The message its start ended with is printed after this line.
> {reported message}

`{browser}` is now `Chrome`, `Firefox` or `WebKit`, and nothing else.

---

## Wording decisions

- **The missing-build message names WebKit, and does not begin "This browser didn't start".** The
  container messages begin "This browser" because each one serves Chrome and Firefox alike, and the
  test's own line names the browser. The missing-build message serves WebKit alone, so naming it is
  true and saves the reader a look at the test line. It then reads like the any-other-reason message,
  which also begins "WebKit didn't start".
- **"The WebKit build this run needs isn't in {folder}", not "no WebKit build is installed".** The run
  checks one thing: whether the executable Playwright names for this release is present. The folder
  may hold a WebKit build for another Playwright release, so "no build is installed" could be false.
  "The build this run needs isn't in {folder}" is the smaller true thing.
- **"Playwright looked there because PLAYWRIGHT_BROWSERS_PATH is set", not "the folder PLAYWRIGHT_BROWSERS_PATH names".**
  The design reads the folder off the path Playwright gives, and where that path has no `webkit-`
  folder in it, the folder named is the executable's own folder. That folder need not be the one the
  setting holds, so "names" could be false. "Looked there because it is set" is true in every case and
  still says the setting chose the folder (CP-766).
- **The default-folder form says Playwright "used its default folder for this machine", after the
  cause.** CP-766 asks the message to say the folder is Playwright's default. Writing it as what
  Playwright did, joined to why, keeps the sentence true in the same edge case as the decision above.
- **An empty PLAYWRIGHT_BROWSERS_PATH and an unset one share a string, "empty or not set".** The
  composition root reads an empty value as not set (spec gap 9), and Playwright uses its default folder
  for both. This follows the harness's existing DOCKER_HOST message, which says "empty or not set" for
  the same reason.
- **Both setup commands are named on every machine, and neither form branches on the system.** CP-766
  and spec gap 2 fix this. "or on Linux with" says which form is whose, so a Mac reader is not sent to
  the Linux form.
- **One sentence says the Linux form installs system libraries and asks for administrator rights.**
  FDR R-205 says the Linux form uses the system's package manager and asks for administrator rights.
  A reader who copies the command from this message, with no instructions open, would otherwise meet a
  password prompt the message never warned of. The sentence states what the command does and claims
  nothing about this machine.
- **"Nothing was downloaded." is added.** The reader may expect the run to fetch what it lacks. The run
  never fetches a build (CP-768), so the sentence states a fact the harness keeps by construction. It
  matches the missing-image message's "Nothing was built or pulled."
- **"Run it with the network on, from the shell you start the end-to-end run from" is added.** FDR
  R-140 has the step run with the network on, and R-207 has it run from the same shell as the
  end-to-end run. The shell matters to this message's own advice, because the install puts the build
  where PLAYWRIGHT_BROWSERS_PATH points in the shell it runs in. An install from another shell can put
  the build where this run doesn't look, and the run then prints this message again.
- **Each form ends with the setting's other use.** The set form says to point the setting at a folder
  that already holds the build. The default form says the setting chooses another folder, which CP-766
  asks for. Each is the second action the reader has, as the DOCKER_HOST messages give two.
- **The commands are written inside the sentences, with no colon and no position word.** tracker17's
  grammar, which tracker18 carries, allows a colon only in a page title, a time, an address or a path,
  and its banned words bar "below". The existing messages already write `images/build.sh` and
  `safaridriver --enable` inside a sentence. Each command here is followed by a comma or a full stop,
  never by another word, so the command is the whole run of text between "with" and that mark.
- **The commands are the spec's, unchanged.** `uv run playwright install webkit` and
  `uv run playwright install --with-deps webkit` are fixed by CP-766, and a test reads the first one
  (CP-777). Like `images/build.sh` in the existing messages, they are written as a reader in the
  product's folder types them.
- **The any-other-reason message keeps its words.** The design reuses the existing Chrome and Firefox
  message for WebKit (Architect Review Notes). "The message its start ended with" is true of
  Playwright's error as it is of a driver's. Its example in "When the person sees it", a Linux machine
  missing a system library, is ADR-0009's own case and is not part of the string.
- **The release line keeps the spec's shape, with "playwright" in lowercase.** CP-771 fixes
  `WebKit release: <version> (playwright <release>)` and a test reads it (CP-779). `playwright` there
  is the package's own name, as the reader would type it, so it is not capitalised as a product name.
- **Safari's two strings leave with Safari's code.** The Safari release line and the Safari message,
  which named `safaridriver --enable`, have no counterpart after this change (CP-764). No string here
  replaces them one for one.
- **Banned words checked.** Every string was searched, in every inflection, for the banned words of
  tracker18's CONTENT.md and of tracker17's, which tracker18 carries. That covers banned punctuation:
  no exclamation mark, em dash, semicolon or ellipsis appears, and the only colon is the release
  line's, which the spec fixes. None of the banned words appears. "Start" appears only as a verb,
  never as a control label, which is the only use the banned list bars. "Rights", in "administrator
  rights", is not the banned "right": that row bars a word that locates a control by position, and
  "administrator rights" is FDR R-205's own term for what the Linux form asks for. The search's other
  hits were inside "playwright" and "there". The product holds no check
  that reads its strings for vocabulary, so none was run. The reported message a failure carries is
  the library's text and is exempt, as the carried terminal-message pattern says.

---

## Findings for the Content Manager

- **Every string in this file** — no standard governs what the end-to-end run prints. tracker18's
  CONTENT.md § Scope says it "governs no output of a script a developer runs to check or measure the
  tracker", and the writing bar, § 1.5 rule 1, holds a document's own sentences and never what a
  product shows. The browser-harness change of 2026-11-21 raised this same finding, and CONTENT.md is
  still at version 2, which does not answer it. Meanwhile each string was written to the carried
  terminal-message pattern and grammar of tracker17's CONTENT.md, and to the words the harness's
  existing messages already print.
- **"WebKit release: {version} (playwright {release})"** — tracker17's grammar allows a colon only in
  a page title, a time, an address or a path, and has no rule for a package name written in lowercase
  inside a line. If the standard comes to govern the end-to-end run's lines, it needs to say whether
  the release line's colon and the lowercase package name stand. Meanwhile the line keeps the shape the
  spec fixes (CP-771), because a test reads it.
- **"build", "browser folder", "Playwright", "system libraries" and "administrator rights"** — the
  Terminology section has no row for any of them. They are the words the spec, ADR-0009 and FDR R-205
  already use, and each is used for one thing only. Meanwhile they were used as those records use them.
- **A command written inside a sentence** — the standard has no rule for how a terminal message gives a
  command the reader has to type, and the carried colon rule rules out introducing it with a colon.
  Meanwhile each command sits inside its sentence, followed by a comma or a full stop, as the existing
  messages write `images/build.sh` and `safaridriver --enable`.
