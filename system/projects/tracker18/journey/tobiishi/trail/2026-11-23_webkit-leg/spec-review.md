# Spec review: 2026-11-23_webkit-leg

Read at 75a1b9fe.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/fdr.md`, `docs/nfdr.md`, `docs/adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`, `docs/adr/0002-keep-tracker17s-core-and-pages-and-add-the-surface-as-a-sixth-part.md`, `docs/adr/0003-run-one-bounded-script-in-every-page.md`, `docs/adr/0004-draw-the-travel-as-a-cross-document-view-transition.md`, `docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`, `docs/adr/0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md`, `docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md`, `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`, `docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md`, `docs/adr/README.md`

**Spec digest:** a9fe2c128f49126b

**Findings:** 8

## Coverage map

### The request

- `change_request.md` L12: "Replace the end-to-end harness's Safari leg with a headless WebKit leg driven through Playwright's Python bindings" → CP-755 and CP-764, `change_spec.md` L33: "The WebKit leg launches the WebKit build the pinned `playwright` release bundles, as a process on the machine, with no window, on every run and every machine"; L48: "`SAFARI_DRIVER`, Selenium's `Safari` constructor and Safari `Service` constructor, `Drivers.safari`, the `SAFARI` leg, `drive_safari`'s Safari start, `legs_for` and `SafariDidNotStart` leave `tests/e2e/`"
- `change_request.md` L16: "`pyproject.toml`'s `dev` group gains `playwright==1.65.2` … beside `selenium==4.53.0`" → CP-748, `change_spec.md` L23: "`pyproject.toml`'s `dev` group holds exactly five entries, `mypy==2.4.0`, `playwright==1.65.2`, `pytest==9.1.1`, `ruff==0.16.10` and `selenium==4.53.0`"
- `change_request.md` L16: "`uv.lock` is regenerated so that `uv lock --check`, run in `products/tracker18`, exits 0" → CP-749, `change_spec.md` L24: "`uv.lock` fixes `playwright` at `1.65.2`, and `uv lock --check`, run in the product directory, exits 0"
- `change_request.md` L16: "the `dev` group names exactly mypy, playwright, pytest, ruff and selenium, each pinned with `==`" → CP-750, `change_spec.md` L25: "fails when the group's sorted names are anything other than `mypy`, `playwright`, `pytest`, `ruff`, `selenium` … It still fails on an entry not pinned with `==`"
- `change_request.md` L16: "its docstring stops calling a Playwright pin a failure" → CP-750, `change_spec.md` L25: "Its name and docstring stop saying that a Playwright pin fails it"
- `change_request.md` L16: "`.behave/`'s own `playwright==1.65.1` pin stays as it is" → CP-751, `change_spec.md` L26: "`.behave/pyproject.toml`'s `playwright==1.65.1` and `.behave/uv.lock` are left as they are, byte for byte"
- `change_request.md` L17: "One new module under `tests/e2e/` is the only module of the harness that imports `playwright`, as `drivers.py` is the only one that imports `selenium`" → CP-753, `change_spec.md` L31: "Exactly one module under `tests/e2e/` imports `playwright` … `drivers.py` stays the only module under `tests/e2e/` that imports `selenium`"
- `change_request.md` L17: "It launches the WebKit build the pinned release bundles, as a process on the machine, with `headless=True` always" → CP-755, `change_spec.md` L33: "Its launch asks Playwright for a headless browser explicitly, with `headless=True`, and leaves it to no default and no setting"
- `change_request.md` L17: "opens the tracker at `127.0.0.1` and the run's tracker port (QC-86)" → CP-756, `change_spec.md` L34: "opens every page at `http://127.0.0.1:<the run's tracker port><path>`"
- `change_request.md` L17: "It starts no container, reads no socket and needs no way across" → CP-755, `change_spec.md` L33: "It starts no container, makes no request of the container runtime's socket, and opens no way across"
- `change_request.md` L17: "It exposes to the legs the same things `Session` exposes now — open an address, report the page through the existing `PROBE`, its release, close" → CP-754, `change_spec.md` L32: "It opens an address. It reports the page, as the same three facts the served-page verdict in `tests/e2e/pages.py` reads … It gives the browser's release. It closes." The open, the release and the close are carried; "through the existing `PROBE`" is not carried (finding 1).
- `change_request.md` L17: "no Playwright type crosses into `legs.py`, `conftest.py` or a test" → CP-754, `change_spec.md` L32: "No Playwright type, and no value whose type comes from Playwright, reaches `legs.py`, `conftest.py` or any test module"
- `change_request.md` L17: "a module under `tests/e2e/` may import it and no other module in the product, `tests/` or `.behave/`'s test code may, with a planted case showing it fails" → CP-758, `change_spec.md` L36: "An import of `playwright` … is a finding in any module under the product directory, outside `tests/e2e/` and outside `.behave/` … Planted cases show it failing on an `import playwright` under `domain/` and on a `from playwright.sync_api import …` under `tests/unit/`". The spec departs on `.behave/` and records why at Locked Answers gap 1 (L204). The reason holds: the request keeps `.behave/`'s own Playwright pin (`change_request.md` L16) and asks the walks to pass on the tree (L27), and NFDR QC-1 places `.behave/` outside both units (`nfdr.md` L62-64).
- `change_request.md` L18: "`legs.py` replaces `SAFARI` with a `WEBKIT` leg named `WebKit`, whose test id is `webkit`, and the list of legs is Chrome, Firefox and WebKit with no condition on the machine" → CP-759, `change_spec.md` L40: "Chrome, test id `chrome`; Firefox, test id `firefox`; WebKit, the leg named `WebKit`, test id `webkit`. Nothing about the machine decides which legs are collected."
- `change_request.md` L18: "`legs_for(on_mac)` and `conftest.py`'s read of `sys.platform` go" → CP-764 and CP-759, `change_spec.md` L48: "`legs_for` … leave `tests/e2e/`"; L40: "No module under `tests/e2e/` reads the operating system"
- `change_request.md` L18: "`drive_safari` becomes the WebKit leg's start" → CP-764 with CP-755, `change_spec.md` L48: "`drive_safari`'s Safari start … leave `tests/e2e/`". The part reads two ways: the function itself is rewritten as the WebKit start, or the third leg's start takes the place the Safari start held. The spec carries the second, stating the Safari start's removal and the WebKit launch (L33) and naming no function.
- `change_request.md` L18: "the composition root builds the WebKit adapter with Playwright's own entry point, as it builds `Drivers` with Selenium's now" → CP-760, `change_spec.md` L41: "`tests/e2e/conftest.py`, builds the WebKit adapter, handing it Playwright's own entry point, which it takes from the adapter"
- `change_request.md` L18: "The Chrome and Firefox legs, `containers.py`, `runtime.py`, `way_across.py`, `images/` and `images/build.sh` are left as they are" → CP-761, `change_spec.md` L42: "`git diff --quiet main -- tests/e2e/containers.py tests/e2e/runtime.py tests/e2e/way_across.py images` exits 0 at the seal"
- `change_request.md` L18: "the shared seam (`DrivenBrowser`, `_driving`, the `browser` fixture) changes only as far as a third leg with no container needs it" → CP-761, `change_spec.md` L42: "The shared seam (`DrivenBrowser`, `_driving` and the `browser` fixture) changes only as far as a third leg with no container needs it" (finding 5)
- `change_request.md` L19: "`SAFARI_DRIVER`, Selenium's `Safari` and Safari `Service` constructors, `Drivers.safari` and `SafariDidNotStart` in `failures.py` are removed" → CP-764, `change_spec.md` L48 (as quoted above)
- `change_request.md` L19: "`grep -rn safaridriver products/tracker18/tests/e2e` prints nothing" → CP-764, `change_spec.md` L48: "`grep -rn safaridriver tests/e2e` prints nothing"
- `change_request.md` L20: "the WebKit leg fails in the `browser` fixture's setup, as the other legs do, with a new failure in `failures.py`" → CP-766 and CP-763, `change_spec.md` L53: "the WebKit leg fails as CP-763 says, with a new failure in `tests/e2e/failures.py` that derives from `LegDidNotStart`"; L44: "A leg that cannot start fails in the `browser` fixture's setup"
- `change_request.md` L20: "whose message names the setup command `uv run playwright install webkit`" → CP-766, `change_spec.md` L54: "`uv run playwright install webkit`, and for Linux `uv run playwright install --with-deps webkit`". The spec adds the Linux form and records why at Locked Answers gap 2 (L205). The reason holds: FDR R-208 has the failure name "R-140's step" (`fdr.md` L170), and R-140 gives that step on Linux "in the form R-205 names" (`fdr.md` L132).
- `change_request.md` L20: "the folder the leg looked in" → CP-766, `change_spec.md` L55: "Playwright's browser folder as Playwright resolved it for this run, written as an absolute path". The request lists the default folders as `~/Library/Caches/ms-playwright` and `~/.cache/ms-playwright`; the spec has the harness name none of them and records why at Locked Answers gap 7 (L210). The reason holds against NFDR QC-88: "No file under `tests/e2e/` names a path under the home" (`nfdr.md` L414-415).
- `change_request.md` L20: "the setting that chose it: `PLAYWRIGHT_BROWSERS_PATH` when it is set, else Playwright's default folder for the machine" → CP-766, `change_spec.md` L56: "When `PLAYWRIGHT_BROWSERS_PATH` holds a value that is not empty, the message says that `PLAYWRIGHT_BROWSERS_PATH` chose the folder. When it is not set, or is set to an empty string, the message says the folder is Playwright's default"
- `change_request.md` L20: "It never skips." → CP-766, `change_spec.md` L58: "The leg never skips for a missing build"
- `change_request.md` L20: "No test runs Playwright's install (QC-76)." → CP-768, `change_spec.md` L60: "No test runs Playwright's install, and no end-to-end run fetches, downloads or installs a WebKit build"
- `change_request.md` L21: "`releases.py`'s leg order becomes Chrome, Firefox, WebKit" → CP-769, `change_spec.md` L64: "prints the release lines in the order Chrome, Firefox, WebKit"
- `change_request.md` L21: "The WebKit line reads `WebKit release: <version> (playwright <release>)`, where `<version>` is what the launched build reports as `browser.version` … and `<release>` is the installed `playwright` package's version as its distribution metadata reports it" → CP-771, `change_spec.md` L66: "The WebKit line reads `WebKit release: <version> (playwright <release>)`. `<version>` is what the launched build reports as its version through the library (Playwright's `browser.version`), unchanged. `<release>` is the installed `playwright` package's version as its distribution metadata reports it"
- `change_request.md` L21: "The Chrome and Firefox lines keep the shape `<Browser> release: <version>`" → CP-770, `change_spec.md` L65: "The Chrome and Firefox lines keep the shape `<Browser> release: <version>`"
- `change_request.md` L22: "the QC-76 walk drops its Safari clauses (a `Safari` session with no driver path, and the planted cases and harness copies that test them)" → CP-773, `change_spec.md` L71: "drops its Safari clauses. Its "starts Safari with no driver path" finding … and the planted cases and harness copies that test them all leave the file"
- `change_request.md` L22: "and gains one: it fails on any call in `tests/e2e/` that runs Playwright's install, shown by a planted case" → CP-774, `change_spec.md` L79: "The same walk gains one finding: any call in a module under `tests/e2e/` that runs Playwright's install … Planted cases show it failing on the argument-list form and on the one-string form" (finding 6)
- `change_request.md` L22: "while it keeps failing when the module that starts a browser container names no refusal to pull, on any call that builds an image, and on an import of `tests/e2e/fetch_drivers.py`" → CP-773, `change_spec.md` L72-75: "a module that starts a browser container and names no refusal to pull (no `ImageNotBuilt`); an image build path or a pull path; a process call naming `images/build.sh`; an import of `tests/e2e/fetch_drivers.py` from any test"
- `change_request.md` L22: "the committed tree passes" → CP-773 and CP-774, `change_spec.md` L78: "The committed tree passes."; L79: "The committed tree passes."
- `change_request.md` L22: "the QC-82 walk drops its one exception, a Safari skip off macOS, and its planted cases for it" → CP-775, `change_spec.md` L80: "has no exception … The planted cases that exist only to bound the exception go, or become failing cases"
- `change_request.md` L22: "so it fails on any `skip`, `skipif` or `xfail` marker or call keyed to a browser or a leg, with no exception" → CP-775, `change_spec.md` L80: "It fails on every `skip`, `skipif`, `xfail` or `importorskip` marker or call in a module under `tests/e2e/`" (finding 2)
- `change_request.md` L22: "a planted Safari-off-macOS skip among the failing cases" → CP-775, `change_spec.md` L80: "a planted `skipif` whose condition is a Safari leg off macOS among them"
- `change_request.md` L23: "A test of the WebKit adapter fails when the leg is launched with a window, that is when its launch is not called with `headless=True`" → CP-776, `change_spec.md` L84: "fails when the launch is not called with `headless=True`"
- `change_request.md` L23: "A test run under `pytester` shows the WebKit leg FAILED, not skipped, when the build is absent, with a message naming the install command, the folder and the setting" → CP-777, `change_spec.md` L85-88: "every collected WebKit test ends as an error at setup; no test is skipped, xfailed or passed; the WebKit error's report contains `uv run playwright install webkit`, that temporary folder's absolute path, and `PLAYWRIGHT_BROWSERS_PATH`". The part reads two ways: a failure in a test's body, or any failing outcome that is not a skip. The spec carries the second, an error at setup, and records why at Locked Answers gap 4 (L207); the request's own part 5 has the leg fail "in the `browser` fixture's setup" (L20).
- `change_request.md` L23: "The existing `pytester` test of the release lines fails when a run's summary lacks a line for any of the three legs, or a WebKit line lacks the library's release" → CP-779, `change_spec.md` L92: "fails when the run's summary lacks a line for any of Chrome, Firefox or WebKit, or when the WebKit line lacks `(playwright <release>)`"
- `change_request.md` L23: "Each is shown red before it is green." → CP-776, CP-777 and CP-779, `change_spec.md` L84: "It is shown red, against an adapter whose launch asks for a window or leaves `headless` out, before it is green."; L90: "It is shown red before it is green."; L92: "It is shown red, against a summary missing one of those, before it is green." (finding 7)
- `change_request.md` L25: "the tracker's own code (`main.py`, `errors.py`, `domain`, `application`, `persistence`, `web`) is not touched, and `test_smoke.py`'s body is not changed" → CP-781, `change_spec.md` L97: "`git diff --quiet main -- main.py errors.py domain application persistence web` exits 0 at the seal. `tests/e2e/test_smoke.py`'s test body is not changed."
- `change_request.md` L25: "No test skips, xfails or branches on a browser's name or on the machine's operating system" → CP-782, `change_spec.md` L98: "No test skips, xfails or branches on a browser's name or on the operating system. CP-775 is the walk that checks the first half and CP-759's grep the second." (findings 3 and 4)
- `change_request.md` L25: "a WebKit behaviour that differs from the other legs is surfaced as a failure, not hidden" → CP-782, `change_spec.md` L98: "A WebKit behaviour that differs from the other legs fails its test in the WebKit leg, and no test works around it." (finding 8)
- `change_request.md` L25: "No test builds, pulls, installs or fetches: the WebKit build is installed only by the owner's setup command run with the network on" → CP-768, `change_spec.md` L60: "No test runs Playwright's install, and no end-to-end run fetches, downloads or installs a WebKit build. The WebKit leg runs only a build already in the folder"
- `change_request.md` L25: "The README, the four tracker17 end-to-end files, the page-requests test and the network-off run are not part of this change" → Out of Scope, `change_spec.md` L192: "They bind the README, which this change leaves as it is"; L193: "The four carried tracker17 end-to-end files, the page-requests test and the network-off run of SRS AC-2. They are the seed's `carried-e2e-through-browsers` and `network-off-run` stations' work"
- `change_request.md` L27: "no `safaridriver` under `tests/e2e/`" → CP-764, `change_spec.md` L48: "`grep -rn safaridriver tests/e2e` prints nothing"
- `change_request.md` L27: "`playwright` pinned and `uv lock --check` exiting 0" → CP-748 and CP-749, `change_spec.md` L23-24 (as quoted above)
- `change_request.md` L27: "the QC-76 walk failing on a Playwright install call and passing on the tree" → CP-774, `change_spec.md` L79 (as quoted above)
- `change_request.md` L27: "the WebKit leg collected as `webkit` on this Mac with no OS condition" → CP-759, `change_spec.md` L40: "`uv run --locked pytest --collect-only -q tests/e2e/test_smoke.py`, run in the product directory, lists `test_the_first_page_opens[chrome]`, `[firefox]` and `[webkit]`, in that order, and nothing else"
- `change_request.md` L27: "and failing its harness test when started with a window" → CP-776, `change_spec.md` L84 (as quoted above)
- `change_request.md` L27: "one release line per leg, the WebKit one with the library's release" → CP-772 and CP-771, `change_spec.md` L67: "A leg whose browser started gets exactly one release line, however many tests drove it"; L66 (as quoted above)
- `change_request.md` L27: "the absent-build `pytester` test and the QC-82 walk passing" → CP-777 and CP-775, `change_spec.md` L85-90 and L80: "The committed tree passes"
- `change_request.md` L27: "`uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`, with the WebKit build installed and both images built, exiting 0 with `test_smoke.py`'s test PASSED under `chrome`, `firefox` and `webkit` and no `SKIPPED`, `XFAIL` or `XPASS` line" → CP-783, `change_spec.md` L99: "exits 0. It shows `test_smoke.py::test_the_first_page_opens` PASSED under `chrome`, `firefox` and `webkit`, shows no `SKIPPED`, `XFAIL` or `XPASS` line"
- `change_request.md` L27: "and the project card's **Test command** exiting 0" → CP-784, `change_spec.md` L100: "The project card's `Test command:`, `system/projects/tracker18/project.md`, exits 0 on the committed tree"
- `change_request.md` L29: "Bar 7 is green at open and stays green." → CP-784, `change_spec.md` L100 (as quoted above)

### The records

- `nfdr.md` L318: "The suite's set — pytest, ruff, mypy, `selenium` and `playwright` — is declared in `pyproject.toml`'s `dev` group and fixed by `uv.lock`" (QC-39) → CP-748 and CP-749, `change_spec.md` L23-24 (as quoted above)
- `nfdr.md` L331: "`uv lock --check` from the product root" (QC-39) → CP-749, `change_spec.md` L24
- `nfdr.md` L349-350: "The WebKit build's advisories arrive with Playwright's releases, and a change that moves the `playwright` pin meets them" (QC-40) → CP-752, `change_spec.md` L27: "`uv audit --locked`, typed in the product directory, reads `playwright` 1.65.2 and every package its lock entry pulls in, and `development-security` answers any advisory it reports for them before its report passes"
- `nfdr.md` L256-257: "The harness puts Selenium and Playwright behind one port of its own, with one adapter module for each" (QC-74) → CP-753, `change_spec.md` L31 (as quoted above)
- `nfdr.md` L261-262: "No test above the harness names a Selenium or Playwright type" (QC-74) → CP-754, `change_spec.md` L32: "so no test above the harness names a Playwright type"
- `nfdr.md` L376-378: "The WebKit leg starts only the build already in Playwright's browser folder: no test runs Playwright's install, so a leg whose build is not there fails, naming the install command" (QC-76) → CP-768 and CP-766, `change_spec.md` L60 and L53-54 (as quoted above)
- `nfdr.md` L379-381: "a walk of `tests/e2e/` that fails when the harness module that starts a browser container names no refusal to pull, on any call in `tests/e2e/` that builds an image or runs `playwright install`" (QC-76) → CP-773 and CP-774, `change_spec.md` L71-79
- `nfdr.md` L382: "and the network-off run of SRS AC-2" (QC-76) → Out of Scope, `change_spec.md` L193, with Locked Answers gap 5 (L208): "SRS AC-2 is verified "by running the suite as FR-4 instructs", and those instructions are the README's setup text, which this change does not write". The reason holds against the request, which puts the network-off run out of this change (`change_request.md` L25).
- `nfdr.md` L562-565: "for WebKit, its build not in Playwright's browser folder, where the failure names the install command, the folder the leg looked in and the setting that chose it. No leg is dropped because of the machine it runs on." (QC-82) → CP-766 and CP-759, `change_spec.md` L53-56 and L40
- `nfdr.md` L566-568: "Every end-to-end run prints one line per leg naming what it drove: for Chrome and Firefox the release, read from the driver; for WebKit the version the build reports through the library, with the library's pinned release" (QC-82) → CP-769 to CP-772, `change_spec.md` L64-67
- `nfdr.md` L569-570: "a walk of `tests/e2e/` that fails on a `skip`, `skipif` or `xfail` marker or call keyed to a browser or a leg, with no exception" (QC-82) → CP-775, `change_spec.md` L80 (finding 2)
- `nfdr.md` L570-571: "a test of the harness, run under pytest's own `pytester`, that fails when a run's summary lacks a line for any of the three legs, or a WebKit line lacks the library's release" (QC-82) → CP-779, `change_spec.md` L92
- `nfdr.md` L385-386: "Every page a leg opens is addressed at `127.0.0.1` and the port of the tracker under test" (QC-86) → CP-756, `change_spec.md` L34
- `nfdr.md` L414-415: "No file under `tests/e2e/` names a path under the home, looks the home up" (QC-88) → CP-757, `change_spec.md` L35: "No file under `tests/e2e/`, the new adapter and the new failure included, names a path under the home folder or looks the home up"
- `nfdr.md` L424-425: "the commit-time isolation check `<CORE>/tools/check_test_isolation.py`, which refuses a test file it matches that names the home folder or looks it up" (QC-88) → CP-757, `change_spec.md` L35: "the commit-time isolation check `<CORE>/tools/check_test_isolation.py` raises nothing for any file this change adds or edits"
- `fdr.md` L169-171: "An end-to-end run that finds no WebKit build where it looks fails its WebKit leg, and does not skip it. The failure names R-140's step, the folder the leg looked in, and the setting that chooses that folder." (R-208) → CP-766, `change_spec.md` L53-58
- `fdr.md` L106-108, L128-129, L131-132, L159-160, L163, L167: what "the instructions" give for the three legs, the WebKit setup step and its Linux form, the systems the leg runs on and the one-shell rule (R-138, R-139, R-140, R-205, R-206, R-207) → Out of Scope, `change_spec.md` L192, parked in `deferred_decisions.md` L7-12. They bind the README, which the request puts out of this change (`change_request.md` L25).
- `adr/0009-….md` L50-53: "It runs the WebKit build that the pinned `playwright` release bundles, with no window, as a process on the machine and not in a container" → CP-755, `change_spec.md` L33
- `adr/0009-….md` L60-61: "so a run never fetches, and the build moves only when a change moves the pin" → CP-768, `change_spec.md` L60
- `adr/0009-….md` L62: "No leg depends on the machine being a Mac." → CP-759, `change_spec.md` L40
- `adr/0009-….md` L70-72: "A test sees a started browser, the page it opened and what the browser says about it, and no Selenium or Playwright type. Each library has one adapter module." → CP-753 and CP-754, `change_spec.md` L31-32
- `adr/0009-….md` L73: "`safaridriver`, `safaridriver --enable` and the Safari leg leave the layer" → CP-764, `change_spec.md` L48
- `SDD.md` L622: "no leg is conditional on the machine being a Mac" (TS-1) → CP-759, `change_spec.md` L40
- `SDD.md` L625: "the WebKit build not in Playwright's browser folder each fails its leg, naming the step that is missing" (TS-1) → CP-766, `change_spec.md` L53-54
- `SDD.md` L627-628: "For WebKit it names the version the build reports through the library and the library's own pinned release" (TS-1) → CP-771, `change_spec.md` L66
- `SDD.md` L631-632: "The WebKit leg starts no container, reads no socket and needs no way across" (TS-1) → CP-755, `change_spec.md` L33
- `SRS.md` L336-338: "No automated check runs in the released Safari. Every end-to-end run drives all three, whatever machine it runs on. Each run names the release of Chrome and of Firefox it drove, and the WebKit build it drove." (NFR-11) → CP-764, CP-759 and CP-769 to CP-771, `change_spec.md` L48, L40, L64-66

## Not carried

### 1. The page is not reported through the existing probe

`change_request.md` L17: "It exposes to the legs the same things `Session` exposes now — open an address, report the page through the existing `PROBE`, its release, close"
`change_spec.md` L32: "It reports the page, as the same three facts the served-page verdict in `tests/e2e/pages.py` reads: the document's address, the navigation's response status (or 0 where the browser reports none), and whether the body holds a child node."

The request fixes how the WebKit adapter reports the page: through the probe the Selenium session runs today. The spec fixes only which three facts the report carries, and says nothing about the probe. A WebKit adapter that reads the status from Playwright's own navigation response, rather than from the page through the probe, meets CP-754 as written and misses the request's part. Nothing in `deferred_decisions.md` parks it, and no Locked Answer records the departure.

## Contradicted

### 2. The skip walk drops the request's "keyed to a browser or a leg"

`change_spec.md` L80: "It fails on every `skip`, `skipif`, `xfail` or `importorskip` marker or call in a module under `tests/e2e/`"
`change_request.md` L22: "so it fails on any `skip`, `skipif` or `xfail` marker or call keyed to a browser or a leg, with no exception"
`nfdr.md` L569-570: "a walk of `tests/e2e/` that fails on a `skip`, `skipif` or `xfail` marker or call keyed to a browser or a leg, with no exception"

The request and NFDR QC-82 scope the walk to a skip keyed to a browser or a leg. CP-775 drops that qualifier and makes the walk fail on every skip, xfail or `importorskip` under `tests/e2e/`, whatever its condition. The request asks for "no exception" within that scope, not for a wider scope. No Locked Answer records the widening or gives a reason for it.

### 3. CP-775 is named as the check on branching by browser name, and it does not check branching

`change_spec.md` L98: "No test skips, xfails or branches on a browser's name or on the operating system. CP-775 is the walk that checks the first half and CP-759's grep the second."
`change_spec.md` L80: "It fails on every `skip`, `skipif`, `xfail` or `importorskip` marker or call in a module under `tests/e2e/`"
`change_request.md` L25: "No test skips, xfails or branches on a browser's name or on the machine's operating system"

CP-782 says CP-775 checks that no test skips, xfails or branches on a browser's name. CP-775, as the spec states it, fails only on skip and xfail markers and calls. A test that branches on the leg's name, for example an `if` on the leg inside a test body, is no marker and no call, so CP-775 does not check it. CP-782's statement of what checks it is contradicted by CP-775's own words, and the request's "branches on a browser's name" is left with no check the spec names.

### 4. CP-759's grep is named as the check on every test, and it reads `tests/e2e/` alone

`change_spec.md` L98: "No test skips, xfails or branches on a browser's name or on the operating system. CP-775 is the walk that checks the first half and CP-759's grep the second."
`change_spec.md` L40: "No module under `tests/e2e/` reads the operating system: `grep -rnE 'sys\.platform|platform\.(system|mac_ver|uname)|^\s*import platform|os\.uname' tests/e2e` prints nothing"
`change_request.md` L25: "No test skips, xfails or branches on a browser's name or on the machine's operating system"

The request's sentence and CP-782's first sentence are about every test. CP-782 says CP-759's grep checks that half, but the grep reads `tests/e2e` only. A test under `tests/integration/` or `tests/unit/` that branches on the operating system, such as one of the missing-build message's tests, passes the grep. CP-782's claim about what its check covers is contradicted by CP-759's own scope.

## Not checkable

### 5. "Only as far as a third leg with no container needs it" has no measure

`change_spec.md` L42: "The shared seam (`DrivenBrowser`, `_driving` and the `browser` fixture) changes only as far as a third leg with no container needs it."
`change_request.md` L18: "the shared seam (`DrivenBrowser`, `_driving`, the `browser` fixture) changes only as far as a third leg with no container needs it"

The rest of CP-761 names a `git diff` that exits 0. This clause names no command and no result. Whether a change to the seam goes further than a third leg needs rests on a judgement the spec does not bound, so no test or command could show it met or broken, and the spec does not say which review reads it.

### 6. The install finding's set is open beyond its planted cases

`change_spec.md` L79: "It is every call that would make Playwright's command line run its `install` or `install-deps` command, in whatever form the call takes. … The members beyond these three are not fixed here. Planted cases show it failing on the argument-list form and on the one-string form."
`change_request.md` L22: "it fails on any call in `tests/e2e/` that runs Playwright's install, shown by a planted case"

The planted cases make two forms checkable. The clause "every call … in whatever form the call takes" does not: the spec says its members beyond the named three are not fixed, so no test can show the walk meets it, and a later reader cannot tell a walk that catches enough forms from one that does not. The third example the spec names, "a call into Playwright's own Python package that runs its command line with `install`", has no planted case, so the spec does not say whether the walk must catch it.

### 7. "Shown red before it is green" leaves its evidence nowhere

`change_spec.md` L84: "It is shown red, against an adapter whose launch asks for a window or leaves `headless` out, before it is green."
`change_spec.md` L90: "It is shown red before it is green."
`change_spec.md` L92: "It is shown red, against a summary missing one of those, before it is green."
`change_request.md` L23: "Each is shown red before it is green."

Each clause describes something done during the work, not a state of the tree a later session can read. The spec does not say where the red run is recorded, whether as a commit that holds the failing test or as a report, so the audit and the seal have nothing to read that shows it happened.

### 8. "No test works around it" has no measure

`change_spec.md` L98: "A WebKit behaviour that differs from the other legs fails its test in the WebKit leg, and no test works around it."
`change_request.md` L25: "a WebKit behaviour that differs from the other legs is surfaced as a failure, not hidden"

The clause names no behaviour, no test and no observable result. Which WebKit behaviours differ is open (`change_spec.md` L196), so no test can show that each of them fails its test. "Works around" is not bounded by anything a command can read, apart from the skip and branch checks findings 3 and 4 already show do not cover it.
