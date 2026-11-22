# Change Text — the end-to-end browser harness, its checks, and the card's end-to-end run

**Date:** 2026-11-21
**Category:** nfdr
**Behaviour:** changing

This file holds the exact words the end-to-end run prints in the terminal, for this change. Each
string is written once, verbatim, beside the state it is printed in. The Developer places each one as
written and chooses no word.

---

## Text

### The release line each browser prints

These lines are printed in the end-to-end run's summary at the end of its output. A browser gets one
line only when its session started, whether its tests then passed or failed. A browser that didn't start
gets no line.

**Chrome's session started**

> Chrome release: {version}

`{version}` is the browser version the driver reported for the session, unchanged.

When the person sees it: the run drove Chrome, and this is the release it drove. Nothing is asked of them.

**Firefox's session started**

> Firefox release: {version}

`{version}` is the browser version the driver reported for the session, unchanged.

When the person sees it: the run drove Firefox, and this is the release it drove. Nothing is asked of them.

**Safari's session started**

> Safari release: {version}

`{version}` is the browser version the driver reported for the session, unchanged.

When the person sees it: the run drove Safari, and this is the release it drove. Nothing is asked of them.

### The message when Chrome or Firefox can't start

Each string below is the one message a Chrome or Firefox test fails with when its browser can't be
started. The same string serves both browsers. The browser is named by the test's own line in the
run's report, which the string sits beside, so the string says "This browser".

**The setting that names the runtime's socket holds a value in neither form**

> This browser didn't start, because DOCKER_HOST is set to '{value}', which isn't a form the end-to-end run reads. Set DOCKER_HOST to the full path of your container runtime's socket, with or without unix:// before it.

`{value}` is the value DOCKER_HOST holds, written whole and exactly as it is set.

When the person sees it: no request was made of any runtime. They can fix the setting and start the run again.

**No container runtime answers at the socket, and DOCKER_HOST is empty or not set**

> This browser didn't start, because no container runtime answered at {socket}. That is the socket the run uses when DOCKER_HOST is empty or not set. Start your container runtime, or set DOCKER_HOST to the full path of its socket.

`{socket}` is the socket path the run tried, written as the machine names it.

When the person sees it: the run tried the default socket and nothing answered. They can start their runtime, or point the run at its socket.

This string covers every way the socket gave no answer: nothing listening at the path, a refused
connection, a connection that sent no reply within 30 seconds, and any other failure to connect.

**No container runtime answers at the socket, and DOCKER_HOST holds a path**

> This browser didn't start, because no container runtime answered at {socket}, the socket DOCKER_HOST names. Start the container runtime that offers that socket, or set DOCKER_HOST to the full path of your runtime's socket.

`{socket}` is the socket path the run read from DOCKER_HOST, written as the machine names it, without `unix://`.

When the person sees it: the run tried the socket their setting names and nothing answered. They can start that runtime, or correct the setting.

This string covers the same ways of giving no answer as the one before it.

**The browser's image is not built**

> This browser didn't start, because no image named {image} is stored in the container runtime. Nothing was built or pulled. Build it with images/build.sh, then start the end-to-end run again.

`{image}` is the image name read from the browser's build definition, such as `tracker18-chrome:e2e`.

When the person sees it: the runtime answered and holds no image under that name. They build the images once, then run again.

**The image's build definition names no image**

> This browser didn't start, because its build definition at {definition} names no image. Give it one line that starts '# tracker18-image:' followed by the image's name and tag.

`{definition}` is the path of the browser's build definition, as the run read it.

When the person sees it: the run couldn't tell which image to start. They add the one line to the definition.

**The image's build definition names more than one image**

> This browser didn't start, because its build definition at {definition} has more than one line that starts '# tracker18-image:'. Keep one of those lines and remove the others.

`{definition}` is the path of the browser's build definition, as the run read it.

When the person sees it: the run couldn't tell which of the named images to start. They keep one line.

### The message when Safari's driver can't start a session

**Safari's driver didn't start a session, for any reason**

> Safari didn't start. The message its start ended with is printed after this line. If Safari's driver isn't turned on, turn it on with safaridriver --enable, then start the end-to-end run again.
> {reported message}

The first line is the sentences above, printed as one line. `{reported message}` follows on the next line or
lines: the message Safari's driver reported, exactly as it was reported.

When the person sees it: the Safari test failed and was not skipped. A driver that is turned off is one cause they can fix, and the reported message shows whether something else kept Safari from starting.

### The message when a browser can't start for any other reason

**Chrome or Firefox didn't start, for a reason no string above names**

> {browser} didn't start. The message its start ended with is printed after this line.
> {reported message}

`{browser}` is `Chrome` or `Firefox`. `{reported message}` follows on the next line or lines, exactly as it was
reported. Where the run itself found the reason rather than a driver or the runtime, `{reported message}` is one
of the two strings below.

When the person sees it: that browser's test failed and was not skipped. The reported message is what they act on.

**The reason line, when the browser's driver doesn't report itself ready in time**

> The driver in the container didn't say it was ready within {seconds} seconds.

`{seconds}` is the run's bound on that wait, as a whole number.

When the person sees it: the container started, and its driver never said it was ready for a session.

**The reason line, when the container runtime answers a request with a status outside success**

> The container runtime answered a request with status {status}.
> {runtime message}

`{status}` is the status number the runtime answered with. `{runtime message}` follows on the next
line, exactly as the runtime gave it. Where the runtime gave none, the second line is left out.

When the person sees it: the runtime turned down or couldn't do what the run asked, and its own words say why.

### The message when the run's own tracker doesn't start

**The run's tracker printed something, and never the line that says it's running**

> The end-to-end run's own tracker didn't print the line that says it's running. What it printed instead is after this line.
> {output}

`{output}` is everything the tracker printed, exactly as it printed it, on the lines after the first.

When the person sees it: no browser test can run, because there is no tracker to open. The tracker's own words say why it didn't come up.

**The run's tracker printed nothing**

> The end-to-end run's own tracker didn't print the line that says it's running. It printed nothing.

When the person sees it: no browser test can run, and the tracker left no words to say why.

---

## Wording decisions

- **Each Chrome and Firefox message begins "This browser didn't start".** The design's failures for
  the socket, the image and the build definition carry no browser name. The run's report prints each
  message beside the test it failed, and that test's name carries its browser. "Chrome and Firefox
  can't start" was rejected, because when Chrome's test fails, Firefox has not been tried yet. A
  string must not claim what the run hasn't done yet.
- **One string for every way the socket gives no answer, split only by what DOCKER_HOST holds.**
  Nothing listening, a refusal, no reply within 30 seconds and any other failure to connect all leave
  the reader with the same thing to do. "No container runtime answered" is true of all four, and it
  claims no cause. The two strings differ where the action differs: start your runtime, or start the
  one your setting names. That is the same split `images/build.sh` makes.
- **An empty DOCKER_HOST and an unset one share a string.** Both send the run to the default socket,
  so "empty or not set" is true of both. A string for "not set" alone would be false when the
  setting is empty.
- **The words for the socket match `images/build.sh`.** The build command already prints "isn't a form
  the build command reads", "No container runtime answered at" and "the full path of your runtime's
  socket, with or without unix:// before it" for the same conditions. A reader who sees both commands
  fail on one setting reads one phrasing for one cause.
- **The two forms DOCKER_HOST may take are named as the action.** CP-723 asks the message to name both
  forms. "The full path of your container runtime's socket, with or without unix:// before it" names
  the absolute path and the `unix://` form in the sentence that tells the reader what to do.
- **"Nothing was built or pulled." is added to the missing-image message.** The reader may expect the
  run to fetch what it lacks. The run never builds or pulls (CP-720, CP-726), so the sentence states a
  fact the harness keeps by construction and tells the reader nothing in their runtime changed.
- **The build definition messages reuse `images/build.sh`'s action sentences.** "Give it one line that
  starts '# tracker18-image:' followed by the image's name and tag" and "Keep one of those lines and
  remove the others" are the build command's own words for the same two states.
- **Safari's message says "If Safari's driver isn't turned on", not "Safari's driver isn't turned on".**
  The design has every Safari start failure name `safaridriver --enable`, and it never reads Apple's
  message, so the run can't establish that the driver is off. The conditional is the smaller true
  thing. The reported message is printed after it, so a different cause is still visible.
- **A failure that carries reported text prints that text after the line, exactly as reported.** This
  follows the carried terminal-message pattern (tracker17's CONTENT.md, § Message patterns, Error,
  terminal messages). The underlying text is for the developer and is not rewritten. "Is printed after
  this line" was chosen over "on the next line", because a driver's message often runs to several lines.
- **Two states nobody wrote a message for now have one.** The design raises the any-other-reason failure
  when the driver doesn't report itself ready in time, and when the runtime answers outside success
  with a status. Neither has a reported message from a driver, so each got a reason line of its own.
- **The run's tracker message says it "didn't print the line that says it's running", not "didn't
  start".** The design raises the same failure when the tracker ends and when it prints no ready line
  within the run's bound. The tracker might still be coming up in the second case. The line it didn't
  print is true in both cases. The tracker's own ready line begins "The tracker is running.", so the
  reader can match the two.
- **The run's tracker message has a second state, for a tracker that printed nothing.** "What it
  printed instead is after this line" followed by nothing would point at nothing.
- **The release lines are the spec's shape, written as three whole strings.** CP-729 fixes
  `<Browser> release: <version>`, and a test reads it, so the shape is part of the change's meaning and
  stays. Each browser's line is written out, so no browser name is joined to a stem.
- **One term per thing.** "The end-to-end run" is the run throughout, and "start the end-to-end run
  again" follows the tracker's own "start the tracker again". "Container runtime", "socket", "build
  definition" and "image" are the words `images/build.sh` already prints. `images/build.sh` is written
  from the product root, as the spec and the README write it.
- **Banned words checked.** Every string was searched for the banned words of tracker18's CONTENT.md
  and of tracker17's CONTENT.md, which tracker18 carries, in every inflection. None appears. The
  product holds no check that reads its strings for vocabulary, so none was run. The
  reported text a failure carries is exempt, as the carried terminal-message pattern says.

---

## Findings for the Content Manager

- **Every string in this file** — no standard governs what the end-to-end run prints. tracker18's
  CONTENT.md § Scope says it "governs no output of a script a developer runs to check or measure the
  tracker". The writing bar, § 1.5 rule 1, holds a document's own sentences and never what a product
  shows. The design says this change publishes text a person reads in the terminal, and no rule says
  which voice, grammar or terms that text is held to. Meanwhile each string was written to the carried
  terminal-message pattern and grammar of tracker17's CONTENT.md, and to the wording `images/build.sh`
  already prints for the same conditions.
- **The release lines, "Chrome release: {version}" and the two like it** — tracker17's grammar, which
  tracker18 carries, allows a colon only in a page title, a time, an address or a path. If the standard
  comes to govern the end-to-end run's lines, it needs to say whether the release line's colon stands.
  Meanwhile the line keeps the shape the spec fixes (CP-729), because a test reads it.
- **"container runtime", "socket", "build definition", "image", "driver" and "the end-to-end run"** —
  the Terminology section has no row for any of them. They are the words `images/build.sh` and the
  spec already use, and each is used for one thing only. Meanwhile they were used as the build command
  prints them.
