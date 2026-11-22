# Spec review: 2026-11-21_browser-harness

Read at d6975e15.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/fdr.md`, `docs/nfdr.md`, `docs/adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`, `docs/adr/0002-keep-tracker17s-core-and-pages-and-add-the-surface-as-a-sixth-part.md`, `docs/adr/0003-run-one-bounded-script-in-every-page.md`, `docs/adr/0004-draw-the-travel-as-a-cross-document-view-transition.md`, `docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`, `docs/adr/0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md`, `docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md`, `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`, `docs/adr/README.md`

**Spec digest:** 2f8c62a4dfbd49d7

**Findings:** 7

## Coverage map

### The request

- `change_request.md` L12: "the station's eight reached-when bars are this change's acceptance, and this request names them rather than restating them" → the header's **Request** line, `change_spec.md` L10: "It names the station `tracker18 · shukuba · 2026-11-21_browser-harness` and its eight reached-when bars as the change's acceptance."
- `change_request.md` L16: "One fixture that starts the tracker and yields a driven browser for each of Chrome, Firefox and Safari" → CP-716, `change_spec.md` L26-28: "runs every end-to-end test once in Chrome and once in Firefox on every machine, and once in Safari where the machine runs macOS"; CP-717, L32: "The tracker a run drives is started by `main`"; CP-731, L110: "A test under `tests/e2e/` gets its browser only from the harness's fixture"
- `change_request.md` L16: "Chrome and Firefox each run from the image `images/build.sh` already built, found by the name on its definition's one `# tracker18-image:` line … read from that line and not typed a second time" → CP-719, `change_spec.md` L40-44: "each start their browser from the image whose name is the value on the one `# tracker18-image:` line … read from that line when the run starts. Nothing under `tests/e2e/` writes either image name a second time"
- `change_request.md` L16: "on Podman the runtime lists the image with a `localhost/` prefix, and the harness must find it either way" → CP-719, `change_spec.md` L45-49: "The image is found under that name whatever form the runtime lists a locally built image's name in. … the bare name, the name under `localhost/` (Podman, as the request says) and the name under `docker.io/library/`"; Locked Answers Gap 1, L305-311 (finding 5)
- `change_request.md` L16: "Safari runs on a Mac through macOS's own `safaridriver`, at a driver path the harness names" → CP-721, `change_spec.md` L53-54: "The Safari leg drives Safari through macOS's own driver, started at a driver path the harness names, `/usr/bin/safaridriver`"
- `change_request.md` L16: "Every page is opened at `127.0.0.1` and the tracker's own port (NFDR QC-86)" → CP-718, `change_spec.md` L37-38: "Every page a leg opens is addressed at `http://127.0.0.1:<port>`, `<port>` being the port of the tracker CP-717 started"
- `change_request.md` L17: "The runtime is reached through one socket only: the one `DOCKER_HOST` names, else `/var/run/docker.sock`" → CP-723, `change_spec.md` L63-65: "Every request the harness makes of the container runtime goes to one socket path, read from `DOCKER_HOST` … `DOCKER_HOST` not set, or set to the empty string → `/var/run/docker.sock`"
- `change_request.md` L17: "An empty `DOCKER_HOST` reads as not set" → CP-723, `change_spec.md` L65: "`DOCKER_HOST` not set, or set to the empty string → `/var/run/docker.sock`"
- `change_request.md` L17: "its two forms read the way `images/build.sh` reads them, so the harness and the build command reach the same runtime" → CP-723, `change_spec.md` L66-70: "`unix://` followed by an absolute path → that path; an absolute path → that path; any other value … → no request is made"; CP-738, L150: "These are the verdicts `images/build.sh` gives the same values"
- `change_request.md` L18: "no runtime socket names `DOCKER_HOST`" → CP-725, `change_spec.md` L79-81: "the Chrome leg and the Firefox leg each fail, with a message that names `DOCKER_HOST` and the socket path tried" (finding 6)
- `change_request.md` L18: "an image not in the store names the build command" → CP-726, `change_spec.md` L82-83: "that leg fails, with a message that names the image and the build command `images/build.sh`"
- `change_request.md` L18: "Safari's driver not turned on names `safaridriver --enable`" → CP-727, `change_spec.md` L85-86: "the Safari leg fails with a message that names `safaridriver --enable`"
- `change_request.md` L18: "It never skips (QC-82), Safari off a Mac being the one exception" → CP-722, `change_spec.md` L57-58: "the Safari leg does not run, and that is the only leg a run may leave unrun"; CP-728, L91-92: "No leg is skipped, marked `xfail` or left unrun for any cause but CP-722's"
- `change_request.md` L19: "Each browser prints one release line, naming the release read from its driver" → CP-729, `change_spec.md` L96-99: "exactly one line for each browser it drove, of the form `<Browser> release: <version>` … `<version>` is the browser version the driver reported"
- `change_request.md` L20: "One smoke test per browser that opens the tracker's first page and checks that the page opens and the driver names a release" → CP-730, `change_spec.md` L105-107: "`tests/e2e/` holds one smoke test, run in each browser per CP-716. In each browser it opens `http://127.0.0.1:<port>/` and passes when the page's title is `Projects - tracker18` and the driver names a release" (finding 4). The part reads two ways, one test per browser or one test run in each browser; the spec carries the second.
- `change_request.md` L20: "so `pytest tests/e2e/ --collect-only` lists at least one test per browser" → CP-716, `change_spec.md` L29-31: "Each collected end-to-end test's id names the browser it runs in, so on this Mac … `--collect-only -q` lists at least one test for each of Chrome, Firefox and Safari"
- `change_request.md` L21: "each shown failing against a planted temporary copy and passing on the committed tree" → the walks' preamble, `change_spec.md` L119-121: "Each passes on the committed tree, and each failure it names is shown by a case that plants that form in a temporary copy of `tests/e2e/`". The part reads two ways: "each" spans the four walks only, or all six checks, the two harness tests included. The spec carries the first.
- `change_request.md` L21: "QC-86 (page host other than `127.0.0.1`; a host, listener or request check handed to `main` or `web`)" → CP-733, `change_spec.md` L123-124: "fails on a page address under `tests/e2e/` whose host is not `127.0.0.1`, and on a host, a listener or a request check handed to `main` or `web` from a test"
- `change_request.md` L21: "QC-88 (any other socket path; `DOCKER_CONTEXT`, `DOCKER_CONFIG`, `CONTAINER_HOST`; `.docker`, `config.json`, `containers.conf`; a start of `podman`)" → CP-734, `change_spec.md` L126-128: "fails on a socket path other than `DOCKER_HOST`'s value and `/var/run/docker.sock`; on `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`; on a runtime client's settings named by `.docker`, `config.json` or `containers.conf`; and on a start of `podman`"
- `change_request.md` L21: "QC-82 (a `skip`, `skipif` or `xfail` keyed to a browser, Safari off a Mac excepted)" → CP-735, `change_spec.md` L130-131: "fails on a `skip`, `skipif` or `xfail` marker or call keyed to a browser, and lets through one only where it is keyed to Safari's leg on a machine that does not run macOS"
- `change_request.md` L21: "QC-76 (the container-starting module naming no refusal to pull; any call that builds an image; the Safari driver given no driver path; an import of `fetch_drivers.py`)" → CP-736, `change_spec.md` L133-135: "fails when the module that starts a browser container names no refusal to pull; on any call under `tests/e2e/` that builds an image; when the module that creates the Safari driver hands it no driver path; and on an import of `tests/e2e/fetch_drivers.py`"
- `change_request.md` L21: "a `pytest` test of the harness's `DOCKER_HOST` reading" → CP-738, `change_spec.md` L147-148: "A `pytest` test of the harness's `DOCKER_HOST` reading fails unless every value CP-723 lists gives the socket path or the refusal CP-723 states for it"
- `change_request.md` L21: "a `pytester` test that fails when a run's summary lacks a release line for a browser it drove" → CP-739, `change_spec.md` L151-152: "A test of the harness, run under pytest's own `pytester`, fails when a run's output lacks the CP-729 line for a browser the run drove"
- `change_request.md` L22: "`Test command:` … again ends with `&& uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`, after the `pytest products/tracker18/tests/` it holds today" → CP-743, `change_spec.md` L174-177: "is the command it holds today with ` && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` added at its end, after `pytest products/tracker18/tests/`"
- `change_request.md` L22: "and the whole command exits 0" → CP-743, `change_spec.md` L177-179: "On this Mac, with both images built and Safari's driver turned on, the whole command exits 0"
- `change_request.md` L24: "the tracker's own code under `main.py`, `domain`, `application`, `persistence` and `web` stays untouched, and its listener and `Host` check stay as tight as they are (QC-86)" → CP-744, `change_spec.md` L183-185: "`main.py`, `domain/`, `application/`, `persistence/` and `web/` are not changed, and the tracker's listener stays on loopback only and its `Host` check refuses every other name"
- `change_request.md` L24: "No test builds, pulls or starts an image the harness did not find already built" → CP-720, `change_spec.md` L50-51: "A run never builds, pulls or fetches anything: it starts each browser container only from an image already in the runtime's store"
- `change_request.md` L24: "`images/` and its build command stay as they are (QC-76, QC-87)" → CP-744, `change_spec.md` L185-186: "`images/chrome/Dockerfile`, `images/firefox/Dockerfile` and `images/build.sh` are not changed"
- `change_request.md` L24: "The harness reaches the runtime through no client of the machine's and no path under the home" → CP-724, `change_spec.md` L71-72: "The harness reaches the runtime through no client program of the machine's and through nothing under the home"
- `change_request.md` L24: "and the gate tool's empty home stays as it is (QC-88)" → `## Out of Scope`, `change_spec.md` L292-293: "and the gate tool's empty home: none of them changes (CP-744)" (finding 2)
- `change_request.md` L24: "The smoke tests check no tracker behaviour and no speed (QC-48)" → CP-730, `change_spec.md` L107-108: "It checks no other tracker behaviour and no speed" (finding 4)
- `change_request.md` L24: "the harness names that step when it fails and never skips it; running it is the owner's" → CP-727, `change_spec.md` L86-87: "It is not skipped, and the run does not turn the driver on"
- `change_request.md` L26: "the carried end-to-end tests and their run in each browser (`carried-e2e-through-browsers`)" → `## Out of Scope`, `change_spec.md` L278-282: "The carried end-to-end tests … and their run in each browser … That is the station `carried-e2e-through-browsers`"
- `change_request.md` L26: "the page-requests test (`network-off-run`)" → `## Out of Scope`, `change_spec.md` L283-284: "The page-requests test of SRS AC-11, and the loopback-only network-off run a session can make — the station `network-off-run`"
- `change_request.md` L26: "the README's setup text (`setup-text`)" → `## Out of Scope`, `change_spec.md` L285: "The README's setup text — the station `setup-text`."
- `change_request.md` L30-32: "**Category:** nfdr **Behaviour:** changing" → the header, `change_spec.md` L4-5: "**Category:** nfdr **Behaviour:** changing"

### The records

- `docs/SDD.md` L559-561: "drive each of the three released browsers through WebDriver against a tracker started by `main` on a location and a port of the test's own" → CP-717, `change_spec.md` L32-34: "started by `main` … on `127.0.0.1`, on a port of the run's own, and with its saved data in a folder of the run's own temporary space"
- `docs/SDD.md` L562-564: "A leg whose browser cannot start fails and does not skip … each fails its leg, naming the step that is missing" → CP-725 to CP-728, `change_spec.md` L79-92
- `docs/SDD.md` L564-566: "The run prints one line per browser naming the release it drove, read from the driver's reported browser version" → CP-729, `change_spec.md` L96-99
- `docs/SDD.md` L579-580: "A leg that finds no socket there, is refused by it, or gets no answer fails and does not skip, naming `DOCKER_HOST` and the instructions' step for making a socket" → CP-725 for `DOCKER_HOST`, `change_spec.md` L79-81; the step is parked in `deferred_decisions.md` L8-14, `change_spec.md` L286-291 (finding 3)
- `docs/SDD.md` L571-575: "Every request it makes of the runtime goes to the Docker-compatible socket `DOCKER_HOST` names … It reads no runtime client's settings, no `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`, and starts no `podman` client" → CP-723 and CP-724, `change_spec.md` L63-75
- `docs/SDD.md` L1376: "the harness runs Safari's leg alone and in order" → CP-721, `change_spec.md` L55-56: "The Safari leg runs alone and in order: at no moment does a run hold two Safari sessions"
- `docs/SDD.md` L877: "`tests/e2e/` holds no driver fetch" → CP-736, `change_spec.md` L135-136: "on an import of `tests/e2e/fetch_drivers.py` from any test"
- `docs/nfdr.md` L258-259 (QC-74): "No test above the harness names a Selenium type, an image or the container runtime outside the harness's own fixtures" → CP-731, `change_spec.md` L110-112
- `docs/nfdr.md` L360-365 (QC-76): "the harness starts each browser container only from an image already in the container runtime, and refuses to pull one … The Safari leg starts macOS's own `safaridriver` at a path the harness names" → CP-720, CP-721, CP-726, `change_spec.md` L50-55, L82-84
- `docs/nfdr.md` L369-370 (QC-76): "and the network-off run of SRS AC-2, in which a test that fetched, built or pulled would fail" → CP-745, `change_spec.md` L187-190 (finding 7)
- `docs/nfdr.md` L372-376 (QC-86) → CP-717, CP-718, CP-733, CP-744, `change_spec.md` L32-39, L123-125, L183-185
- `docs/nfdr.md` L382-388 (QC-87): "The build is run by the one setup command FDR R-202 names, and by no test" → CP-720 and CP-744, `change_spec.md` L50, L185-186
- `docs/nfdr.md` L399-407 (QC-88) → CP-723, CP-724, CP-725, `change_spec.md` L63-81 (finding 6); its isolation check → CP-741, L166-167: "passes the commit-time isolation check NFDR QC-88 names, `<CORE>/tools/check_test_isolation.py`"; its `pytester` test, L413-415 → CP-740, `change_spec.md` L153-155
- `docs/nfdr.md` L549-555 (QC-82) → CP-722, CP-725 to CP-729, CP-735, CP-739, `change_spec.md` L57-59, L79-101, L130-132, L151-152
- `docs/nfdr.md` L491-496 (QC-48): "No test the suite runs asserts a speed … A bound on how long a test waits for something to happen … is not a speed bar" → CP-730, `change_spec.md` L107-109; its walk, L500-504 → CP-741, `change_spec.md` L163-164
- `docs/nfdr.md` L512-523 (QC-80): "It lands in the change that writes this test" → `## Out of Scope`, `change_spec.md` L278-282: "with the card's exclusion of that test, which QC-80 puts on the change that writes it"
- `docs/nfdr.md` L612-614 (§ 9): "layer 6 is written as plain pytest under `tests/architecture/` with the change that first builds what it checks, and every walk fails when the directory or file it reads holds nothing" → the walks' preamble, `change_spec.md` L118-119, and CP-737, L137-139
- `docs/nfdr.md` L621-622 (§ 9): "Layers 1 to 4 and 6 need no browser, no container runtime and no administrator rights" → the harness tests' preamble, `change_spec.md` L143-145
- `docs/nfdr.md` L858 and L864 (§ 10, QC-82 and QC-88): "`pytest tests/` · layer 6 and the harness test" → CP-738 to CP-740, `change_spec.md` L143-155
- `docs/nfdr.md` L210 (QC-72) and `docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md` L15-17 → CP-741, `change_spec.md` L160-161: "no `sys.path` change, no module loaded from a file path, no `tracker17` path segment"
- `docs/SDD.md` L589-591 (TS-4) and `docs/nfdr.md` § 10 L790 (QC-11) → CP-741, `change_spec.md` L163-166
- `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md` L69-71: "A run never builds or pulls … a leg whose image is not built fails, naming the build command" → CP-720 and CP-726, `change_spec.md` L50-52, L82-84
- `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md` L63-65: "Selenium's driver manager is not used for it or for anything else" → not carried for the Chrome and Firefox legs (finding 1)
- `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md` L84-85: "A leg that finds no socket, is refused, or gets no answer fails, naming `DOCKER_HOST` and that step" → CP-725 for `DOCKER_HOST`; the step is parked in `deferred_decisions.md` (finding 3)
- `docs/fdr.md` L122 (R-204): "The instructions also say that an end-to-end run that reaches no socket fails, naming `DOCKER_HOST` and this step" → parked in `deferred_decisions.md` L8-14
- `docs/fdr.md` L340 (PD-12) and `docs/SRS.md` L332-333 (NFR-11): "Each end-to-end run names the release of each browser it drove" → CP-729, `change_spec.md` L96-101
- `docs/SRS.md` L464-467 (AC-2): "The same suite then passes again with the machine's network turned off" → CP-745, `change_spec.md` L187-190 (finding 7)
- `docs/CONTENT.md` L334-336: "Link text, error identification, field labels, page titles … are as tracker17's. A page title ends \" - tracker18\"" → read against CP-730 (finding 4)

## Not carried

### 1. Selenium's driver manager is kept out of the Safari leg only

`docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md` L63-65: "Its leg runs where the machine is a Mac. Selenium's driver manager is not used for it or for anything else (SDD § 4 RT-4; SDD RN-4)."
`change_spec.md` L53-54: "started at a driver path the harness names, `/usr/bin/safaridriver`, so Selenium's driver manager does not run"

The record keeps Selenium's driver manager out of every leg. The spec keeps it out of the Safari leg only, and CP-736's walk, L134-135, checks only that the Safari driver gets a driver path. CP-720, L50, says a run never fetches anything, which is narrower than the record: the driver manager can run without fetching. No rule says the Chrome and Firefox legs do not use the driver manager.

## Contradicted

### 2. The empty-home guardrail points at a rule that does not name it

`change_spec.md` L292-293: "The tracker's own code, its listener and its `Host` check, the image definitions and `images/build.sh`, and the gate tool's empty home: none of them changes (CP-744)."
`change_spec.md` L183-186: "`main.py`, `domain/`, `application/`, `persistence/` and `web/` are not changed … `images/chrome/Dockerfile`, `images/firefox/Dockerfile` and `images/build.sh` are not changed"
`change_request.md` L24: "and the gate tool's empty home stays as it is (QC-88)"

The `## Out of Scope` line says CP-744 holds the gate tool's empty home unchanged. CP-744 does not name the empty home. So the request's guardrail rests on a pointer to a rule that does not carry it, and no rule, example or check states that the empty home stays as it is.

### 3. The spec's own rule on Out of Scope lines contradicts its Out of Scope line on the socket step

`change_spec.md` L360-361: "*Reason:* an `## Out of Scope` line may not exclude a check a record requires."
`change_spec.md` L286-291: "**Naming the instructions' step for making a socket in CP-725's message.** FDR R-204, its last sentence, and SDD § 4 TS-1 have the failing legs name that step as well as `DOCKER_HOST` … Parked in `deferred_decisions.md` as a record gap."
`docs/SDD.md` L579-580: "A leg that finds no socket there, is refused by it, or gets no answer fails and does not skip, naming `DOCKER_HOST` and the instructions' step for making a socket."

Gap 16 states a rule, that an `## Out of Scope` line may not exclude a check a record requires, and uses it to bring CP-745 into the change. The `## Out of Scope` line at L286-291 excludes something SDD § 4 TS-1 and ADR-0008 L84-85 require of the failing legs, with no condition. NFDR QC-88, L406, conditions it on the instructions carrying the step, and the other two records do not. The parking in `deferred_decisions.md` is not what is wrong here. What is wrong is that the spec states a rule its own `## Out of Scope` section breaks, so a reader cannot tell which of the two governs.

### 4. The smoke test's title check rests on a reason a record contradicts

`change_spec.md` L318-320: "*Reason:* that title tells the tracker's first page apart from the 403 another host name gets and from a browser's own error page, which a page that merely loaded would not. It is the page's name, not a rule of the tracker, so the smoke test still checks no tracker behaviour."
`change_spec.md` L106-107: "passes when the page's title is `Projects - tracker18` and the driver names a release"
`docs/CONTENT.md` L334-336: "**Link text, error identification, field labels, page titles, the page language and the reading bar** are as tracker17's. A page title ends \" - tracker18\""
`change_request.md` L20: "checks that the page opens and the driver names a release"; L24: "The smoke tests check no tracker behaviour and no speed (QC-48)."

Gap 3's reason says the page title is not a rule of the tracker. CONTENT states page titles as a rule of the product's words, so the title the smoke test asserts is something the tracker is defined to say. CP-730 then checks a product string, which the request's guardrail rules out, and the reason Gap 3 gives for why it does not fails against the record. The first half of the reason, telling the page apart from a 403, does not answer this, because the request asks the smoke test to check that the page opens, not which page it is.

## Not checkable

### 5. CP-719's lookup must span a set of name forms no test can list

`change_spec.md` L45-49: "The image is found under that name whatever form the runtime lists a locally built image's name in. The domain the lookup must span is every form a runtime that answers the Docker Engine API lists such a name under; the bare name, the name under `localhost/` … and the name under `docker.io/library/` … are three members of it, and the members are not fixed here."
`change_request.md` L16: "on Podman the runtime lists the image with a `localhost/` prefix, and the harness must find it either way"

The three named forms can each be checked. The rule's domain, every form any Docker Engine API runtime lists a name under, with the members "not fixed here", is a set no test or command can produce. So that clause can never be shown met or broken. The request asks for two forms, the bare name and the one under `localhost/`.

### 6. "Gives no answer" has no bound

`change_spec.md` L79-81: "When nothing listens at the socket path CP-723 read, or the socket refuses the connection, or it gives no answer, the Chrome leg and the Firefox leg each fail, with a message that names `DOCKER_HOST` and the socket path tried."
`docs/nfdr.md` L404-406: "A leg that finds no socket there, is refused by it, or gets no answer fails and does not skip, naming `DOCKER_HOST`"

The third case states no time after which a socket that accepted the connection counts as having given no answer. A harness that waits forever never fails. So for that case the rule's outcome, the leg failing with the message, can never be observed, and no test can show the clause broken. CP-740, L153-155, tests only the first case, a path where nothing listens.

### 7. CP-745's network-off run leaves its result nowhere

`change_spec.md` L187-190: "With both images built, `pytest products/tracker18/tests/e2e/` exits 0 with the machine's network turned off … That run is the owner's: SRS AC-2 asks for it with the machine's network off, and a run of the pipeline cannot turn the network off without cutting its own connection."
`docs/nfdr.md` L369-370: "and the network-off run of SRS AC-2, in which a test that fetched, built or pulled would fail"

The rule gives the run to the owner and names no step at which it is made, no place its result is written down and no condition before the seal. A later session reading the change cannot tell whether the run was made or what it returned. The example row, L245, says only that it "Exits 0". As written, nothing a later reader can read shows the rule met or broken.
