# Spec review: 2026-11-20_browser-images

Read at fe11e03f.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/fdr.md`, `docs/nfdr.md`, `docs/adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`, `docs/adr/0002-keep-tracker17s-core-and-pages-and-add-the-surface-as-a-sixth-part.md`, `docs/adr/0003-run-one-bounded-script-in-every-page.md`, `docs/adr/0004-draw-the-travel-as-a-cross-document-view-transition.md`, `docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`, `docs/adr/0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md`, `docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md`, `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`, `docs/adr/README.md`

**Spec digest:** 93f25fb299c73a3f

**Findings:** 8

## Coverage map

### The request

- `change_request.md` L3: "Give the product the two browser images the end-to-end suite will run in, the one command that builds both, and the check that keeps their builds honest, and take out the driver fetch" → carried piece by piece by the rows for items 1 to 4 below.
- `change_request.md` L5: "A build definition for the Chrome image and one for the Firefox image, committed under `products/tracker18/`" → CP-487, `change_spec.md` L39: "The product holds exactly two image build definitions, committed in the repository under the product root. One builds the Chrome image and one builds the Firefox image."
- `change_request.md` L5: "Each starts `FROM` a base image named by an exact tag written in the file" → CP-488, `change_spec.md` L40: "Every `FROM` line in a build definition names its base image by an exact tag written literally on that line". The spec carries a stricter reading than the request's words; see finding 5.
- `change_request.md` L5: "installs the vendor's current Linux release of the browser from the vendor's signed package repository" → CP-489, `change_spec.md` L41: "Each build installs its browser from the vendor's signed Linux package repository, Google's for Chrome and Mozilla's for Firefox, with the package's signature verified. The browser in the built image is that vendor's current Linux release on the day of the build"
- `change_request.md` L5: "adds the matching driver: Chrome for Testing's chromedriver for Chrome, the geckodriver release that supports the installed Firefox for Firefox" → CP-490, `change_spec.md` L42: "For Chrome, that is Chrome for Testing's chromedriver whose version is the installed Chrome's version, all four parts the same. For Firefox, it is the newest geckodriver release whose published support covers the installed Firefox version."
- `change_request.md` L5: "A build that cannot pair the browser with a matching driver fails and leaves the previous image in place" → CP-491, `change_spec.md` L43: "A build that cannot finish fails, and the image it would have replaced stays as it was … That covers … no matching driver under CP-490"
- `change_request.md` L5: "Which base image, Selenium's own at a dated tag or a plain Linux image, is `development-design`'s to choose." → not carried (finding 1).
- `change_request.md` L6: "One build command that builds both images, run with the network on." → CP-493, `change_spec.md` L48: "One command, typed from the product root, builds both images … Run with the network on and a runtime answering at the socket CP-494 names, it exits 0."
- `change_request.md` L6: "It reaches the container runtime through the socket `DOCKER_HOST` names, or else `/var/run/docker.sock`" → CP-494, `change_spec.md` L49: "The command reaches the container runtime only at the socket `DOCKER_HOST` names, or at `/var/run/docker.sock` when `DOCKER_HOST` is not set"
- `change_request.md` L7: "A layer-6 test under `products/tracker18/tests/architecture/` that reads each build definition and fails on a step holding `--allow-unauthenticated`, `[trusted=yes]`, `--nogpgcheck`, `--no-check-certificate`, `--insecure` or `curl -k`" → CP-500, `change_spec.md` L58: "A layer-6 test under `tests/architecture/` finds every build definition by reading the tree from disk, and fails on any step that holds one of six forms", with the six read at L59–L61.
- `change_request.md` L7: "and fails when it finds no build definition" → CP-500, `change_spec.md` L58: "It also fails when it finds no build definition."
- `change_request.md` L8: "`products/tracker18/tests/e2e/fetch_drivers.py` and `products/tracker18/tests/architecture/test_driver_fetch.py` are deleted" → CP-504, `change_spec.md` L70: "`tests/e2e/fetch_drivers.py` and `tests/architecture/test_driver_fetch.py` no longer exist"
- `change_request.md` L8: "`selenium` stays pinned in the `dev` group and locked." → CP-505, `change_spec.md` L71: "`selenium` stays declared as `selenium==4.53.0` in `pyproject.toml`'s `dev` group and locked by `uv.lock` at that version."
- `change_request.md` L10: "the build command exits 0 with the network on, and `curl --unix-socket /var/run/docker.sock http://d/images/json` then lists both images" → CP-493, `change_spec.md` L48: "After that, a listing of that runtime's images (`GET /images/json` over the socket) shows both names CP-492 fixes, each with a creation time later than the moment the command started." The "exits 0" half is stated without the request's limit; see finding 4.
- `change_request.md` L10: "The layer-6 test is run against a temporary copy of a definition that carries each kind of forbidden step and against a tree holding no definition: both runs fail" → CP-502, `change_spec.md` L65: "For CP-500, one planted definition per form in its three bullets fails … For both tests, a tree with no build definition fails". The request reads two ways: one copy carrying every kind at once, or one copy per kind; and the copy as a copy of a committed definition, or as any definition. The spec carries one planted definition per kind, and does not say a planted definition is a copy of a committed one.
- `change_request.md` L10: "and the committed tree passes" → CP-500, `change_spec.md` L58: "The committed tree passes it, and the card's `Test command:` runs it"
- `change_request.md` L10: "`ls products/tracker18/tests/e2e` lists no driver fetch" → CP-504, `change_spec.md` L70: "`tests/e2e/` holds no driver fetch, and it may be absent, since it holds nothing else today." The request reads two ways: the folder is listed and shows no fetch, or the folder may be gone, so that `ls` lists nothing at all. The spec carries the second, with its reason at L165.
- `change_request.md` L10: "`grep -rl fetch_drivers products/tracker18 --include='*.py'` prints nothing" → CP-504, `change_spec.md` L70: "`grep -rl fetch_drivers . --include='*.py'`, typed from the product root, prints nothing."
- `change_request.md` L10: "`uv lock --check` exits 0 from `products/tracker18`" → CP-505, `change_spec.md` L71: "`uv lock --check`, typed from the product root, exits 0"
- `change_request.md` L10: "the project card's Test command exits 0" → CP-506, `change_spec.md` L72: "After the change, the project card's `Test command:`, run from the instance root as the card states it, exits 0."
- `change_request.md` L12: "the build is run by the one build command and by no test, so no test builds, pulls or starts an image" → CP-498, `change_spec.md` L53: "The build is run by the one command and by no test … No file under `tests/` or `.behave/` builds, pulls or starts an image, or runs the build command."
- `change_request.md` L12: "Nothing here starts a browser" → Out of Scope, `change_spec.md` L138: "Nothing here starts a browser, adds a browser fixture, or writes a release line"
- `change_request.md` L12: "adds a browser fixture" → Out of Scope, `change_spec.md` L138, the same words.
- `change_request.md` L12: "or writes a release line" → Out of Scope, `change_spec.md` L138, the same words, and L141: "The build's own report of which browser and driver release it installed."
- `change_request.md` L12: "The README's setup text stays as it is." → Out of Scope, `change_spec.md` L137: "The README's setup text stays as it is, by the request's words"
- `change_request.md` L12: "The tracker's own code under `main.py`, `domain`, `application`, `persistence` and `web` is not touched." → CP-506, `change_spec.md` L72: "No file under `main.py`, `domain/`, `application/`, `persistence/` or `web/` changes."
- `change_request.md` L12: "The fixture that drives the images and Safari" belongs to later stations → Out of Scope, `change_spec.md` L138: "**The end-to-end harness.** … the seed's `browser-harness` station carries it."
- `change_request.md` L12: "the card's end-to-end line" → Out of Scope, `change_spec.md` L139: "The project card's end-to-end line, and running `pytest tests/e2e/` at any gate."
- `change_request.md` L12: "the README text" → Out of Scope, `change_spec.md` L137: "**The setup instructions.**"
- `change_request.md` L12: "the run of the carried end-to-end tests" → Out of Scope, `change_spec.md` L140: "Running the carried end-to-end tests through the browsers."
- `change_request.md` L14: "the removal of the fetch they replace kept in the same merge" → CP-504, `change_spec.md` L70, and Change Summary, `change_spec.md` L29: "Removing the driver fetch is the same responsibility's other half"
- `change_request.md` L14: "It turns no red case green, because none is red when it opens." → Change Summary, `change_spec.md` L29: "it leaves no known red: nothing it adds stays failing for a later change."

### The records

- `docs/adr/0008-…` L50–L51: "One command, run with the network on, builds both." → CP-493, `change_spec.md` L48: "One command, typed from the product root, builds both images"
- `docs/adr/0008-…` L51–L52: "Each build starts from a base image named by an exact tag committed in the repository" → CP-487 and CP-488, `change_spec.md` L39–L40.
- `docs/adr/0008-…` L52–L55: "It installs the vendor's current Linux release of the browser from the vendor's signed package repository, with the driver of the same release" → CP-489 and CP-490, `change_spec.md` L41–L42.
- `docs/adr/0008-…` L55–L56: "A build that cannot verify a package's signature, or cannot pair the browser with a matching driver, fails and leaves the previous image in place." → CP-491, `change_spec.md` L43: "That covers a package signature that cannot be verified, no matching driver under CP-490"
- `docs/adr/0008-…` L56–L57: "Which base, Selenium's own image at a dated tag or a plain Linux image, is `development-design`'s to choose." → not carried (finding 1).
- `docs/adr/0008-…` L66: "Edge is dropped from the suite and from the supported browsers" → CP-487, `change_spec.md` L39: "No definition builds an Edge image"
- `docs/adr/0008-…` L86–L87: "wherever a container runtime runs Linux images for amd64 or arm64" → CP-489, `change_spec.md` L41: "Each definition builds for the architecture of the runtime that builds it, amd64 or arm64 Linux"
- `docs/adr/0008-…` L172–L173: "The build definitions for the two images are committed in the repository, and their base tags move by a change." → CP-487 and CP-488, `change_spec.md` L39–L40.
- `docs/adr/0008-…` L179–L181: "If a vendor's repository or the base registry is unreachable during a build, the build fails, the previous image stays" → CP-491, `change_spec.md` L43: "and a vendor repository or the base image's registry that cannot be reached"
- `docs/adr/0008-…` L47–L48: "`selenium` stays pinned in `pyproject.toml`'s `dev` group and locked in `uv.lock`." → CP-505, `change_spec.md` L71.
- `docs/SDD.md` L345–L346: "The build command reaches the runtime the same way the run does, so the two images land in the store of the runtime that answers at that socket." → CP-494, `change_spec.md` L49.
- `docs/SDD.md` L329–L331: "The driver fetch, `tests/e2e/fetch_drivers.py`, the driver cache under the home folder, the driver manager's offline switch and the vendors' Linux install pages leave the design." → CP-504, `change_spec.md` L70.
- `docs/SDD.md` L855–L857: "The build definition for each of the two browser images is committed in the repository, its base image named by an exact tag (§ 4 RT-4); where it lives is the change design's. `tests/e2e/` holds no driver fetch." → CP-487, CP-488, CP-499 and CP-504, `change_spec.md` L54: "Where the build definitions and the command sit is `development-design`'s to decide, within this rule and CP-498."
- `docs/SDD.md` L761: "Every suite command is typed from the product root through `uv run`" → CP-493, `change_spec.md` L48: "typed from the product root". The spec reads the build command as typed from the product root, and does not read it as a command that must go through `uv run`; the SDD's sentence reads either way for a command that runs no test dependency.
- `docs/nfdr.md` L57–L63: "No other top-level code part exists." → CP-499, `change_spec.md` L54: "The change adds no top-level code part beyond the set NFDR QC-1 names"
- `docs/nfdr.md` L302–L303: "Each of the two image build definitions names its base image by an exact tag, committed in the repository and moved only by a change." → CP-488, `change_spec.md` L40.
- `docs/nfdr.md` L308–L311: "a test that reads each image build definition and fails on a base named with no tag, or by `latest` or another tag its publisher moves with every build (`stable`, `beta`, `dev`, `nightly`), and fails when it finds no build definition" → CP-501, `change_spec.md` L64.
- `docs/nfdr.md` L312–L314: "the `development-design` review of a change to a build definition reads the publisher's own statement of the tag" → CP-503, `change_spec.md` L66: "Second, the base publisher's own statement that each committed tag names one build, for amd64 and for arm64"
- `docs/nfdr.md` L342–L343: "and the base image publisher's advisories for the tag each build definition names" → CP-503, `change_spec.md` L66: "Third, that publisher's advisories for each committed tag (NFDR QC-40)."
- `docs/nfdr.md` L245–L249: "replacing Selenium, a browser's image or its build definition, the base an image is built from, or the way the harness starts a browser from the container runtime touches the end-to-end harness under `tests/e2e/` and the two image build definitions only" → not carried (finding 3).
- `docs/nfdr.md` L350: "No test fetches anything." → CP-498, `change_spec.md` L53, and CP-500, `change_spec.md` L58: "finds every build definition by reading the tree from disk"
- `docs/nfdr.md` L372–L378: "Each build installs its browser from the vendor's signed Linux package repository, with the package's signature verified … The build is run by the one setup command FDR R-202 names, and by no test." → CP-489, CP-490, CP-491 and CP-498, `change_spec.md` L41–L43 and L53.
- `docs/nfdr.md` L379–L382: "a test that reads each image build definition and fails on a step that turns a signature or certificate check off (`--allow-unauthenticated`, `[trusted=yes]`, `--nogpgcheck`, `--no-check-certificate`, `--insecure`, or `curl -k`), and fails when it finds no build definition" → CP-500, `change_spec.md` L58–L63.
- `docs/nfdr.md` L382–L384: "a review at `development-design` of any change to a build definition or the build command, which reads that a mismatched driver or a failed signature fails the build and keeps the previous image" → CP-503, `change_spec.md` L66: "First, that a mismatched driver or a failed signature fails the build and keeps the previous image"
- `docs/nfdr.md` L563–L565: "layer 6 is written as plain pytest under `tests/architecture/` with the change that first builds what it checks, and every walk fails when the directory or file it reads holds nothing" → CP-500 and CP-501, `change_spec.md` L58 and L64: "It also fails when it finds no build definition."
- `docs/nfdr.md` L809: "| QC-87 | the image build keeps every signature check | `pytest tests/` · layer 6 | the tree | suite |" → CP-500, `change_spec.md` L58: "the card's `Test command:` runs it"
- `docs/nfdr.md` L267: "The base image is a declared dependency, so QC-39 fixes its tag." → CP-488, `change_spec.md` L40.
- `docs/SRS.md` L389–L393: "a fresh copy may fetch its declared dependencies from public sources that need no account, key or sign-up … A setup step, run with the network on, fetches the current Chrome and Firefox releases and their drivers from the vendors' public sources, which need no account, key or sign-up (C-2)." → not carried (finding 2).
- `docs/fdr.md` L107–L110: "They name the one thing the suite needs beyond what setting up the tracker needs. That is a container runtime" → CP-497, `change_spec.md` L52: "The command needs nothing on the machine beyond uv, the test environment `uv sync --locked` makes, the system's own tools, and the container runtime FDR R-138 names."
- `docs/fdr.md` L116–L117: "sets `DOCKER_HOST` to that socket's full path, in the shell that runs both the command R-202 names and the end-to-end run" → CP-494, `change_spec.md` L49: "`DOCKER_HOST` is read in two forms: `unix://` followed by an absolute path, and an absolute path alone."
- `docs/fdr.md` L93–L96 (R-11), L143–L150 (R-202, R-203), L114–L124 (R-204, the instructions' step), and `docs/SDD.md` L839–L846, the README lines → Out of Scope, `change_spec.md` L137, parked in `deferred_decisions.md` L9–L14.
- `docs/SDD.md` L536–L563 (TS-1) and `docs/nfdr.md` L350–L361 (QC-76's harness clauses), L362–L371 (QC-86), L389–L408 (QC-88) and L500–L506 (QC-82) → Out of Scope, `change_spec.md` L138, parked in `deferred_decisions.md` L16–L21.
- `docs/adr/0005-…` is superseded by ADR-0008 (`docs/adr/0008-…` L3) and places no requirement on this change. `docs/PRD.md`, `docs/UXD.md`, `docs/DESIGN.md`, ADR-0001 to ADR-0004, ADR-0006, ADR-0007 and `docs/adr/README.md` place none either. `docs/CONTENT.md` L25–L28 governs the tracker's terminal text and the setup instructions, and was read as placing none on the build command, whose instructions this change leaves as they are.

## Not carried

### 1. The base-image choice left to the design

`change_request.md` L5: "Which base image, Selenium's own at a dated tag or a plain Linux image, is `development-design`'s to choose."
`docs/adr/0008-…` L56–L57: "Which base, Selenium's own image at a dated tag or a plain Linux image, is `development-design`'s to choose."
`change_spec.md` L54: "Where the build definitions and the command sit is `development-design`'s to decide, within this rule and CP-498."

The spec quotes this sentence in its copy of the request (L10) and in no rule, Invariant or Out of Scope line. It hands the design where the files sit (L54) and the image names (L162), but nowhere says the base image is the design's to pick. A reader of the rules alone cannot tell whether the base is fixed, open, or left to the design.

### 2. No account, key or sign-up for what the build fetches

`docs/SRS.md` L389–L393: "a fresh copy may fetch its declared dependencies from public sources that need no account, key or sign-up … A setup step, run with the network on, fetches the current Chrome and Firefox releases and their drivers from the vendors' public sources, which need no account, key or sign-up (C-2)."
`change_spec.md` L41: "Each build installs its browser from the vendor's signed Linux package repository, Google's for Chrome and Mozilla's for Firefox, with the package's signature verified."

The build this change adds is the setup step SRS § 5.3 describes. It pulls a base image, which the NFDR makes a declared dependency (`docs/nfdr.md` L267), and it fetches each browser and its driver. The SRS requires every one of those sources to need no account, key or sign-up. No rule of the spec says so, and the spec does not park it in `deferred_decisions.md`. A build that pulls its base from a registry needing a login, or a driver from a source needing a key, meets every rule the spec states.

### 3. QC-74's bound on what replacing an image touches

`docs/nfdr.md` L245–L249: "The browser driver is replaceable: replacing Selenium, a browser's image or its build definition, the base an image is built from, or the way the harness starts a browser from the container runtime touches the end-to-end harness under `tests/e2e/` and the two image build definitions only."
`change_spec.md` L44: "Each image is stored in the runtime under a name and tag that are committed in the repository."

QC-74 bounds what a swap of a browser's image, its build definition or its base may touch: the harness and the two definitions, and nothing else. This change adds the build command, which CP-498 keeps out of `tests/e2e/` (L53), so the command is neither of the two things QC-74 lets a swap touch. The spec does not carry QC-74 for the command or the definitions it adds: QC-74 appears only in Verified Claims (L123), as a check with no test to lose. CP-492 commits the image names "in the repository" without saying where, so a design that writes the names or the definitions' paths into the command meets every rule of the spec and breaks QC-74's bound the first time an image is replaced.

## Contradicted

### 4. The command's exit 0 against a build that fails with the network on

`change_spec.md` L48: "Run with the network on and a runtime answering at the socket CP-494 names, it exits 0."
`change_spec.md` L51: "If either build fails, the command exits non-zero, and standard error names each image that was not built."
`change_spec.md` L86: "| Chrome 158.0.8127.50 installed, and Chrome for Testing has no chromedriver 158.0.8127.50 yet | The build fails (CP-491) | CP-490 |"

CP-493 makes exit 0 follow from two conditions only, the network on and a runtime answering at the socket. CP-490, CP-491 and CP-496 make the command exit non-zero under those same two conditions whenever a vendor has no matching driver yet, or a package signature fails to verify, as the example at L86 shows. The two statements cannot both hold for that case. The request's "the build command exits 0 with the network on" (`change_request.md` L10) is how the change is shown on the day it is checked, not a rule for every day, and CP-493 states it as a rule without the condition the other rules add.

### 5. Gap 5's reason against the request's "written in the file"

`change_spec.md` L157: "It refuses a reference built from a build argument, because then the file does not hold the tag."
`change_request.md` L5: "Each starts `FROM` a base image named by an exact tag written in the file"

The request asks for a tag written in the file, and CP-488 (L40) narrows that to a tag written on the `FROM` line itself. The Locked Answer gives the narrowing's reason as "then the file does not hold the tag". That is not so for a build argument declared in the same file with its default, such as an `ARG` line holding the image and its exact tag, read by the `FROM` line below it: the file holds the tag, and the request's words are met. The reason recorded fails for that form, which is the commonest way a `FROM` line reads a build argument. The spec gives no other reason for refusing it.

## Not checkable

### 6. "tracker18's own" image names

`change_spec.md` L44: "The two names differ from each other, and each is tracker18's own, so neither is a publisher's image name such as `selenium/standalone-chrome`."
`change_request.md` L10: "`curl --unix-socket /var/run/docker.sock http://d/images/json` then lists both images"

"Each is tracker18's own" rests on a word with no measure. The spec gives one name a name must not be, and no property a test could read off a name to decide that it is tracker18's own and no publisher's. Any name might also be some publisher's on some registry, so "neither is a publisher's image name" cannot be shown met by a test or a command. The clause "the two names differ" is checkable; this one is not.

### 7. "no answer" at the socket

`change_spec.md` L50: "If no runtime answers at that socket, the command exits non-zero, builds nothing and replaces no image. That covers nothing at the path, a refused connection, no answer, and a `DOCKER_HOST` in neither of CP-494's forms."
`change_request.md` L6: "It reaches the container runtime through the socket `DOCKER_HOST` names, or else `/var/run/docker.sock`"

"No answer" names no time. A socket that accepts a connection and never replies cannot be told apart from a slow runtime until some wait has passed, and the spec states none. So no test can show this case met or broken: a command that waits for ever never exits non-zero, and a test cannot say when its wait has failed. The other three cases the sentence lists are checkable.

### 8. "A runtime client that comes with the runtime's own install"

`change_spec.md` L52: "A runtime client that comes with the runtime's own install counts as part of that runtime. One installed apart from it does not."
`docs/fdr.md` L107–L108: "They name the one thing the suite needs beyond what setting up the tracker needs. That is a container runtime"

Whether a client on a machine came with the runtime's install or was installed apart from it is a fact about how the machine was set up, which no test or command can read from the machine as it stands. The same client binary can arrive either way. So the clause names no state a reader could observe, and a design that calls one client could not be shown to meet CP-497 or to break it. The clause's reason (L163) names three runtimes that ship a client and gives no way to tell, on a given machine, which kind a client is.
