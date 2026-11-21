# Change Text — the two browser images, the one command that builds them, the checks on their build definitions, and the driver fetch taken out

**Date:** 2026-11-20
**Category:** nfdr
**Behaviour:** changing

---

## Text

These are the words a developer reads in the terminal when they run the build command that builds
the Chrome image and the Firefox image the end-to-end tests run in. Each string is written out whole.
A part in braces is filled in when the string is printed, and the line under the string says what
fills it. The braces are not printed.

Three rules hold for every string below.

- **Where a message goes.** The line for an image that was built goes to standard output. Every other
  message from the build command goes to standard error, as CP-495 and CP-496 of the spec require.
  The words each build prints come out in that build's own output.
- **The name in front.** The design puts the command's own name in front of each message the build
  command sends to standard error. That name is the design's. Each string below is the whole of the
  message that follows it.
- **A path or an address.** A socket path, a folder path, a build definition's path and a web address
  are printed as the machine names them, with nothing added, and with no quotes around them.

### In the terminal: the line for each image the build command built

**The build of one image finished, and that image's name now names the new image**

> The image {image} is built and stored in the container runtime at {socket_path}.

`{image}` is the image's name and tag exactly as its build definition names it, such as
`tracker18-chrome:e2e`. `{socket_path}` is the socket the command reached the runtime at, such as
`/var/run/docker.sock`.

When the person sees it: one image is ready for the end-to-end tests, in the runtime at that socket.
They need do nothing for this image. One line is printed for each image built.

### In the terminal: the message when no container runtime answers at the socket, or `DOCKER_HOST` is in neither form

**`DOCKER_HOST` is not set, or is set to nothing, and no runtime answers at the default socket**

> No container runtime answered at /var/run/docker.sock, the socket used when DOCKER_HOST is empty or not set. Nothing was built, and no image was changed. Start your container runtime, or set DOCKER_HOST to the full path of its socket.

The string has no part to fill in.

When the person sees it: the command has ended without building. Their images are as they were. They
start the runtime, or point `DOCKER_HOST` at the socket their runtime offers, and run the command
again.

**`DOCKER_HOST` names a socket, with `unix://` in front or as a full path alone, and no runtime answers there**

> No container runtime answered at {socket_path}, the socket DOCKER_HOST names. Nothing was built, and no image was changed. Start the container runtime that offers that socket, or set DOCKER_HOST to the full path of your runtime's socket.

`{socket_path}` is the full path the command tried, read from `DOCKER_HOST` with any `unix://` in
front of it left out, such as `/tmp/x/podman.sock`.

When the person sees it: the command has ended without building, and their images are as they were.
They now know which socket was tried and that `DOCKER_HOST` chose it.

**`DOCKER_HOST` is set to something in neither form, such as `tcp://127.0.0.1:2375` or `unix://relative.sock`**

> DOCKER_HOST is set to '{docker_host}', which isn't a form the build command reads. Nothing was built, and no image was changed. Set DOCKER_HOST to the full path of your runtime's socket, with or without unix:// before it.

`{docker_host}` is the value of `DOCKER_HOST`, exactly as it is set, inside the straight single quotes
the string carries.

When the person sees it: the command has ended without trying any socket. They now know the value it
read and the two forms it accepts.

### In the terminal: the message when the build command finds no build definition, or a build definition carries no image name

**The build command finds no build definition at all**

> The build command found no build definition in the folders inside {images_folder}. Nothing was built, and no image was changed.

`{images_folder}` is the folder that holds the build command, as the machine names it.

When the person sees it: the command has ended before it built anything. The folder their copy of the
command sits in holds no build definition, and their images are as they were.

**A build definition carries no image name**

> The build definition at {definition_path} names no image, so it wasn't built. Give it one line that starts '# tracker18-image:' followed by the image's name and tag.

`{definition_path}` is that build definition's path, as the machine names it.

When the person sees it: every other build was still attempted. This definition was not built, and
they know the line to add to it.

**A build definition carries more than one image name line**

> The build definition at {definition_path} has more than one line that starts '# tracker18-image:', so it wasn't built. Keep one of those lines and remove the others.

`{definition_path}` is that build definition's path, as the machine names it.

When the person sees it: every other build was still attempted. This definition was not built, and
they know what to remove from it.

These two strings are printed once for each such build definition, among the last lines the build
command prints, after every build has been attempted.

### In the terminal: the message naming each image that was not built

**One image's build did not finish, and an image was already stored under its name**

> The image {image} wasn't built, and the image already stored under that name is kept.

`{image}` is the image's name and tag exactly as its build definition names it.

When the person sees it: this build did not replace the image they had. The end-to-end tests still
find the earlier image under that name.

**One image's build did not finish, and no image was stored under its name**

> The image {image} wasn't built, and no image is stored under that name.

`{image}` is the image's name and tag exactly as its build definition names it.

When the person sees it: there is still no image under that name, so the end-to-end tests can't use
it yet.

Either string is printed when that build ends. The last error text the build reported follows it on a
line of its own, exactly as the container runtime reported it, where the runtime reported one. That
text is the runtime's, and it is not written here.

**After every build has been attempted, one line for each image that was not built**

> The image {image} wasn't built.

`{image}` is the image's name and tag exactly as its build definition names it.

When the person sees it: the command has ended with a non-zero exit status. These lines, with the
two strings for a build definition that names no image, are the last lines the command prints, so the
person can read what was not built without scrolling back through the builds.

### In each build's own output: the words a build prints when it cannot pair its browser with a matching driver

These are printed by the build itself, in either build definition, just before that build ends. Each
is the one line the build prints for its reason.

**Either build: it is building for an architecture other than amd64 or arm64**

> This build can't finish, because it builds only for amd64 and arm64, and it is building for {architecture}.

`{architecture}` is the architecture name the package manager inside the build reports, such as
`armhf`.

**The Chrome build: chromedriver of the installed Chrome's version can't be fetched**

> This build can't finish, because it couldn't fetch chromedriver {chrome_version} from {driver_url}. The installed Chrome is {chrome_version}, and the build adds only a chromedriver of the same version.

`{chrome_version}` is the installed Chrome's four-part version, such as `158.0.8127.50`, the same
value in both places. `{driver_url}` is the full web address the build tried to fetch it from.

**The Chrome build: the chromedriver it added reports a version other than Chrome's**

> This build can't finish, because chromedriver reports version {driver_version} and the installed Chrome is {chrome_version}. The build adds only a chromedriver of the same version as Chrome.

`{driver_version}` is the version chromedriver reports for itself. Where no version can be read from
what it reports, it is that report, whole. `{chrome_version}` is the installed Chrome's four-part
version.

**The Firefox build: Mozilla's geckodriver support table can't be read**

> This build can't finish, because it couldn't read Mozilla's geckodriver support table at {support_url}.

`{support_url}` is the full web address of the support table. This string is for a table that could
not be fetched, and for a fetched page in which the build found no row of the table.

**The Firefox build: the support table lists no geckodriver release that supports the installed Firefox**

> This build can't finish, because Mozilla's geckodriver support table at {support_url} lists no geckodriver release that supports Firefox {firefox_version}.

`{support_url}` is the full web address of the support table. `{firefox_version}` is the installed
Firefox package's version, exactly as the package manager reports it, such as `160.0.1~build1`.

**The Firefox build: the geckodriver it chose can't be fetched**

> This build can't finish, because it couldn't fetch geckodriver {geckodriver_version} from {driver_url}. Mozilla's support table names that release as the newest one that supports Firefox {firefox_version}.

`{geckodriver_version}` is the chosen release's version number as the support table writes it, such as
`0.37.1`. `{driver_url}` is the full web address the build tried to fetch it from. `{firefox_version}`
is the installed Firefox package's version, exactly as the package manager reports it.

**The Firefox build: the geckodriver it added reports a version other than the one it chose**

> This build can't finish, because the geckodriver it added reports version {reported_version}, and the release chosen for Firefox {firefox_version} is {geckodriver_version}.

`{reported_version}` is the version geckodriver reports for itself. Where no version can be read from
what it reports, it is that report, whole. `{firefox_version}` and `{geckodriver_version}` are as in
the string before this one.

When the person sees any of these: the build named in that output did not finish, and the build
command's own message names that image next. They know which browser could not be paired with its
driver, the versions the build found, and where it looked.

---

## Wording decisions

- **The speaker is the build command or the build, never "the tracker".** The carried voice has the
  tracker speak as "the tracker". This command is not the tracker, so a string that said "The tracker
  couldn't…" would name the wrong thing. The build command speaks of itself only where it has to
  ("The build command found no build definition…"), and a build speaks as "This build".
- **"can't finish" in place of "failed" or "stopped".** The carried banned list rules out "failed".
  "Stop" is the setup instructions' word for ending the tracker, so a build that "stopped" would share
  a word with a different thing. "can't finish" says what is true at the moment the build prints it.
- **No cause is claimed for a build that did not finish.** The build command reads each build's
  outcome from the image ID under the image's name, not from what the build printed (design §4). So
  its message says only that the image wasn't built and what is stored under the name now. The
  runtime's own error text, printed verbatim after it, carries whatever cause the runtime reported.
- **"couldn't fetch" in place of "isn't published".** The request's case is a chromedriver Chrome for
  Testing has not published yet. A failed fetch can also be a network failure, and the build can't
  tell the two apart. So the string says the fetch didn't work and names the address, which is the
  smaller true thing. The same holds for geckodriver and for the support table.
- **Whether an image was already stored decides between two strings.** The spec's CP-491 says a
  failed build leaves the name as it was, which is either the earlier image or nothing. The command
  reads which before each build (design §4), so the message says which one is true. One string for
  both would claim an image the person may not have.
- **The not-built lines come last, and they repeat the image name.** The builds print long output.
  The design names each image not built at the end. So the short end lines let the person read what
  was not built without scrolling back. The message printed when a build ends stays too, because the
  runtime's error text has to sit next to the name it belongs to.
- **Each socket case is its own whole string.** CP-495 asks the message to name `DOCKER_HOST` and the
  socket path tried. That reads three ways: `DOCKER_HOST` not set, a socket `DOCKER_HOST` names, and
  a value in neither form. Each case is written out whole, so no code joins a cause to a stem.
- **An empty `DOCKER_HOST` is named in the default socket's string.** The design reads an empty
  `DOCKER_HOST` as not set (Architect Review Notes, *Empty `DOCKER_HOST`*). "When DOCKER_HOST isn't
  set" would then be false for a person who set it to nothing, so the string says "empty or not set".
- **"full path" in place of "absolute path".** FDR R-204 says the person sets `DOCKER_HOST` to "that
  socket's full path", so the strings use the records' own words for the same thing.
- **The value of `DOCKER_HOST` is quoted, and paths are not.** The carried rule quotes a value the
  person typed, and prints a path or an address as the machine names it. A value in neither form
  is not a path, so it is quoted, which also shows its edges when it holds a space. A socket path read
  from `DOCKER_HOST` is a path, so it is not quoted.
- **The image-name line is quoted exactly, and its value is described in words.** The person has to
  type that line, so the string gives it exactly. A slot such as `<name>:<tag>` inside the string
  would be an unfilled template slot, which the carried voice rules out, so the string says "followed
  by the image's name and tag".
- **One string covers both kinds of unreadable support table.** A table the build could not fetch and
  a page in which it found no row both leave the build unable to read which release supports which
  Firefox. "couldn't read" is true of both. A string that said the page was unreachable would be false
  for the second kind.
- **The line for a built image names the socket.** CP-494 makes the socket decide which runtime's
  store the image lands in. The machine these checks ran on has a client pointing at a different
  runtime (spec, Verified Claims). So the line says where the image is, because that is the fact a
  person with two runtimes needs. On Podman the image is listed with `localhost/` in front of its name
  (design, *Listing*). The string keeps the committed name, because that is the name the person and
  the tests use.
- **No line is written for a build starting, and no line for the versions a build installed.** The
  design's `Publishes text:` line names neither place. The spec's Out of Scope puts the build's own
  report of the browser and driver it installed outside this change. How much of each build's output
  is shown as it runs is left to the Developer by the design, and that output is the runtime's, not
  these words.
- **`amd64` and `arm64` are written as the architectures' own names.** They are the names the package
  manager and the records use (spec, CP-489), so they are not abbreviations the carried rule bans.

---

## Findings for the Content Manager

- **Every string here** — `products/tracker18/docs/CONTENT.md` § Scope does not say whether the build
  command's words are governed. It governs the pages, the terminal the tracker was started from and the
  setup instructions. It does not govern the output of a script a developer runs to check or measure the
  tracker. The build command is neither: it is a setup command the setup instructions will name (FDR
  R-202), and it does not start the tracker. tracker17's RN-25 decides by who says the words, and by
  that test the tracker does not say these. **Meanwhile:** every string was written to the carried
  voice, grammar, banned words and terminal-message rules as far as they fit a speaker that is not the
  tracker.
- **Every string here** — `CONTENT.md` § Terminology has no row for the end-to-end suite's setup
  vocabulary: image, container runtime, socket, build definition and build command. **Meanwhile:**
  each term is the one the product's records already use with the person (FDR R-138, R-202 and R-204,
  SDD § 4 RT-4, spec CP-487), one term per concept.
- **"The image {image} is built and stored…", and the two strings that quote '# tracker18-image:'** —
  the carried rule on banned punctuation allows a colon only in a page title, a time, an address or a
  path. It does not say whether an image name such as `tracker18-chrome:e2e` or a line the person must
  type into a file may carry one. **Meanwhile:** the image name is printed as the runtime and the
  records write it, and the line to type is quoted exactly, as the carried rule treats a value the
  person typed.
- **Every message the build command sends to standard error** — the standard does not say whether a
  command's own name, followed by a colon, may stand in front of its message. The shell form the design
  binds puts it there. **Meanwhile:** the strings are written as the whole message after that name, and
  the name stays the design's.
- **Every string with a path in it** — the carried path rule writes a byte that is not text as `\x`
  and two hex digits, in "every string the tracker writes". It does not say whether that reaches a
  command that is not the tracker. **Meanwhile:** the strings say a path is printed as the machine
  names it, and ask for no escaping.
