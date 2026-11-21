# Change Design — the two browser images, the one command that builds them, the checks on their build definitions, and the driver fetch taken out

**Date:** 2026-11-20
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** yes — the build command's messages in the terminal: the line it prints for each image it built, the message when no container runtime answers at the socket or `DOCKER_HOST` is in neither form, the message when it finds no build definition or a definition carries no image name, and the message naming each image that was not built; and the words each build prints when it cannot pair its browser with a matching driver
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Language resolution:** Python — `project.md` `Languages:` (step 1) — `<CORE>/doctrine/engineering/languages/python/README.md` opened, every concern file it routes read; JavaScript — `project.md` `Languages:` (step 1) — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, every concern file it routes read, and no JavaScript file is touched; Shell — not declared on the card, resolved for the one bash file this design adds, logged as a divergence (Architect Review Notes, *Shell*) — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, every concern file it routes read

Every path below is written from the product root, as the spec writes it.

---

## 1. Change Summary

The product gains one new folder at its root, `images/`. It holds the two image build definitions,
`images/chrome/Dockerfile` and `images/firefox/Dockerfile`, and the one build command,
`images/build.sh`, a bash script typed from the product root as `images/build.sh`. Each definition
starts from the same plain Linux base, Debian 13 slim at a dated tag pinned by its digest. It installs
its browser from the vendor's signed Linux package repository, fetches the driver of the same release,
and fails its own build when the two do not match. Each definition carries one comment line naming the
image it builds, so the build command holds no image name, no base and no install step and builds
whatever definitions sit beside it. The command speaks the Docker Engine API with `curl` over the one
socket `DOCKER_HOST` names, or `/var/run/docker.sock`. It uses no runtime client, so no client's
context can send the build elsewhere, and a fresh Podman machine on a Mac, which brings no `docker`
client, needs nothing more. It attempts both builds and judges each one by whether the image's name now
names a new image ID. `tests/architecture/` gains the two layer-6 checks the records require of the
definitions: QC-87's signature-step check and QC-39's base-tag check, each shown failing on planted
trees. It also gains a check of the image-name line, and the Selenium import walk that the deleted
driver-fetch test carried, with its allowance moved from the driver fetch to `tests/e2e/`.
`tests/e2e/fetch_drivers.py` and `tests/architecture/test_driver_fetch.py` are deleted. No tracker
part changes.

---

## 2. Blast Radius

<!-- Each new piece of logic is named in the *What changes* cell of the module holding its owning part (docs/SDD.md § 3). With no § 3 parts table, say so in one line above the table. -->

`docs/SDD.md` § 3's parts table gives no part to the image build: it is setup tooling for the suite,
as `tests/` is test code, and neither has a row. So the new logic is placed under Architect Review
Notes, kind (e), and sits in `images/`. The six parts of `docs/nfdr.md` § 1.1 and § 1.2 are unchanged,
and no import edge between them moves, so no part is reached transitively.

| Module | Status | What changes |
|---|---|---|
| `domain/` | Unchanged | — |
| `application/` | Unchanged | — |
| `persistence/` | Unchanged | — |
| `web/` (with `web/surface/`) | Unchanged | — |
| `main.py` | Unchanged | — |
| `errors.py` | Unchanged | — |
| `.behave/` | Unchanged | — |
| `images/` | New | No part owns it (kind (e) note). `images/chrome/Dockerfile` and `images/firefox/Dockerfile`: each base, browser install, driver fetch, version match and image name. `images/build.sh`: the socket resolution, the runtime check, the two builds and each build's verdict, and the exit status with its messages |
| `tests/architecture/` | Modified | New `test_image_definitions.py`: the definition finder, the step reader, QC-87's forbidden-step check, QC-39's base-tag check and the image-name check, each with planted trees. New `test_selenium_imports.py`: the Selenium import walk, its allowance now `tests/e2e/`. `test_driver_fetch.py` deleted |
| `tests/e2e/` | Modified | `fetch_drivers.py` deleted. `.gitkeep` stays, so the folder and the collection rule in `tests/conftest.py` keep their target |
| `pyproject.toml`, `uv.lock` | Unchanged | `selenium==4.53.0` stays in the `dev` group and stays locked (CP-505) |

No modified signature: nothing importable changes.

---

## 3. Sub-jobs

### Sub-job A — `images/`
**Scope:** the two build definitions and the build command. Nothing outside `images/`.
**Exposes:**
- **Where a definition is.** One per image, at `images/<folder>/Dockerfile`, where `<folder>` is
  one directory level below `images/`. The committed folders are `chrome` and `firefox`.
- **The image-name line.** Each definition holds exactly one comment line of the form
  `# tracker18-image: <repository>:<tag>`, with any spacing after the colon. That value is the
  name and tag the image is stored under, and the only place either is written. The committed values
  are `tracker18-chrome:e2e` and `tracker18-firefox:e2e`. The build command, the layer-6 name check
  and the later harness read it from there.
- **The command.** `images/build.sh`, run with no arguments from any working directory. It finds the
  definitions beside itself, so a copy of `images/` in a temporary folder builds the copy's
  definitions. It exits 0 when every definition it found was built, and 1 otherwise. It reads
  `DOCKER_HOST` and nothing else from the environment that could change where it builds.
**Depends on:** none.

### Sub-job B — `tests/architecture/`
**Scope:** the two new test modules and the deletion of `test_driver_fetch.py`.
**Exposes:** nothing that another sub-job imports.
**Depends on:** Sub-job A's committed definitions, for the committed-tree tests to pass: the finder's
paths and the image-name line above. The planted-tree tests and the Selenium walk depend on nothing.

### Sub-job C — `tests/e2e/`
**Scope:** delete `fetch_drivers.py`.
**Exposes:** nothing.
**Depends on:** none. The new Selenium walk allows imports under `tests/e2e/`, and the old
driver-fetch walks pass with or without the script, so neither deletion has to land before the
other.

**Build sequence:**
```
Parallel start: Sub-job A, Sub-job B (planted-tree tests and the Selenium walk first, red where they have a subject), Sub-job C
After A: Sub-job B's committed-tree tests pass
```
No pair here lacks a green point between its parts, so the sequence carries no atomic-landing edge.

---

## 4. Code Strategy

<!-- A hint only where the approach is non-obvious: a non-obvious algorithm, a library-specific pattern, format parsing, a protocol constraint. Everywhere else the row reads `None`. A hint names the approach — algorithm shape, data layout, atomicity pattern, key library call — never production code, type annotations, working definitions, or complete logic. Every sub-job has a row; `None` is a stated answer, a missing row is not. There is no `Complexity` column: retired 2026-09-09, the owner's call. A write into a repository that is neither the instance worktree nor the product worktree puts its commands in this column, and they are not a hint: each one plain call, the status check and the undo included, naming the allow rule each matches or carrying a `No allow rule:` line (SKILL.md Step 4). -->

| Sub-job / change | Hint |
|---|---|
| A — both definitions, what they share | **The base, the same in both:** `FROM debian:trixie-20261104-slim@sha256:a72b4433de1cf7d6bae0c4cee74d0547f58601a643b3375f070c51600d63b6b2`, the multi-architecture index digest, which names one amd64 image and one arm64 image (Architect Review Notes, *Base*). No `--platform` on the `FROM` line, so each build takes the runtime's own architecture (CP-489). **What the builders parse:** no `# syntax=` line and no heredoc `RUN`. The Engine API's default builder and Podman's both accept a plain `RUN` chained with `&&` and continued with `\`. **Failure stops the step:** every `RUN` ends at its first failing command. A check that finds a mismatch prints what it found and exits non-zero, so the engine never tags the image (CP-491). **Fetching:** `curl` with options that fail on an HTTP error and never with `-k` or `--insecure`, each short option written in its own cluster with no `k` in it (CP-500 reads `curl -fsSL`). The tools a step needs, `ca-certificates`, `curl` and `unzip` or `tar`, come from Debian's own signed repository first. **Vendor keys:** each key is fetched over HTTPS from the vendor's own host and saved as an ASCII-armoured `.asc` file under `/etc/apt/keyrings/`. apt reads that form directly under `signed-by=`, so the image needs no `gpg`. The source line names that key and no trust option. **Architecture:** read with `dpkg --print-architecture`. `amd64` and `arm64` map to each vendor's platform name, and any other value fails the build with a message naming it. **What a definition does not set:** no `CMD`, `ENTRYPOINT`, `USER` or exposed port. How the harness starts the browser, and the way across QC-86 needs, belong to the `browser-harness` station (`deferred_decisions.md`). |
| A — `images/chrome/Dockerfile` | **Chrome from Google:** key `https://dl.google.com/linux/linux_signing_key.pub`; source `https://dl.google.com/linux/chrome/deb/ stable main`; package `google-chrome-stable`. **The version is read from the package, not the binary:** `dpkg-query` gives the installed version, such as `158.0.8127.36-1`, and the Debian revision after the last `-` is dropped. **The driver by that exact version:** Chrome for Testing serves it at `https://storage.googleapis.com/chrome-for-testing-public/<version>/<platform>/chromedriver-<platform>.zip`, with `<platform>` `linux64` for amd64 and `linux-arm64` for arm64. A version Chrome for Testing has not published answers 404, and the failing fetch fails the build (CP-490, the Example of 158.0.8127.50). **Check after install:** the version `chromedriver --version` reports must equal Chrome's, all four parts, or the step fails, printing both. The driver goes on the `PATH`, for example `/usr/local/bin/`. |
| A — `images/firefox/Dockerfile` | **Firefox from Mozilla:** key `https://packages.mozilla.org/apt/repo-signing-key.gpg`, which is ASCII-armoured despite its name; source `https://packages.mozilla.org/apt mozilla main`; a preferences file pinning origin `packages.mozilla.org` at priority 1000, as Mozilla's own instructions give, so `firefox` is Mozilla's release build; package `firefox`. **The major version** comes from `dpkg-query`, such as `160` from `160.0.1~build1`. **"Published support" is Mozilla's geckodriver support table** at `https://firefox-source-docs.mozilla.org/testing/geckodriver/Support.html`. Each row gives a geckodriver version, a minimum Firefox written like `115 ESR` (its leading number counts) and a maximum, where `n/a` means no upper bound. The build takes the highest geckodriver version whose minimum is at most the installed major and whose maximum is `n/a` or at least that major. When no row qualifies, the build fails, naming the Firefox version (CP-490). This is format parsing of an HTML table. The slim image's own `sed`, `grep` and `mawk` are enough, or a parser installed from Debian's signed repository. Which one is the Developer's call. **The driver:** `https://github.com/mozilla/geckodriver/releases/download/v<version>/geckodriver-v<version>-<platform>.tar.gz`, with `<platform>` `linux64` or `linux-aarch64`, fetched with no token (CP-507). **Check after install:** `geckodriver --version` must name the chosen version, or the step fails. |
| A — `images/build.sh` | **The shell packet's form:** `#!/usr/bin/env bash`, a header block with `# Version: 1.0.0`, `# WHY THIS EXISTS` and `# USAGE`, then `set -euo pipefail`; bash 3.2 at most and BSD-portable flags; committed with mode `100755`; `die` sends a message prefixed with the command's own name to stderr and exits 1. The words of every message are `change_text.md`'s. **Definitions:** the glob `images/*/Dockerfile`, resolved from the script's own folder (`dirname "$0"`), never from the working directory. Finding none exits 1 before anything is built. A definition with no image-name line, or more than one, counts as not built. **The socket (CP-494, CP-495):** `DOCKER_HOST` unset or empty means `/var/run/docker.sock`. `unix://` followed by an absolute path means that path. An absolute path alone means itself. Any other value exits 1, naming `DOCKER_HOST` and its value. **`curl` is the one collaborator.** It is reached through an override variable, as the shell packet's collaborator rule asks. Every call passes `--disable` first, so no `.curlrc` adds options, then `--noproxy '*'` and `--unix-socket <path>`, with a placeholder host in the URL. **Is a runtime there:** `GET /_ping`, bounded by `--connect-timeout` and `--max-time` to well under CP-495's 30 seconds in total. Anything but a body of `OK` exits 1, naming `DOCKER_HOST` and the path. **Each build, one after the other:** (1) read the image ID the name names now, from `GET /images/<name>/json`, where a 404 means none. (2) `POST /build?t=<name>&nocache=1&rm=1&forcerm=1` with `Content-Type: application/x-tar`. The body is a tar of that definition alone, named `Dockerfile` at the tar's root, with `COPYFILE_DISABLE=1` set for the tar call so macOS adds no metadata entries. Send no registry-auth header (CP-507). `nocache` is load-bearing: a cached layer would keep yesterday's browser (CP-489). (3) Keep the response stream in a temporary file under one `mktemp -d` folder, removed on exit by a trap. How much of the stream to show as progress is the Developer's choice. (4) **The verdict is not read from the stream.** Read the name's image ID again. The build succeeded only when that ID exists and differs from the one in (1). The engine tags the name only when every step passes, so a failed build leaves the old ID in place by construction (CP-491). On failure, print the stream's last `"error"` text to stderr with the image's name. **The end:** attempt every definition even after one fails (CP-496). Exit 0 when all were built. Otherwise exit 1, naming each image not built. The command calls no `docker`, `podman` or other runtime client, and reads no client settings and no `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`. |
| B — `test_image_definitions.py` | **Finder:** walk the root given, defaulting to the product root, skipping `.venv` at the root and in `.behave/`, `.git`, and any `__pycache__`, `.mypy_cache`, `.ruff_cache` or `.pytest_cache`. A definition is a file named `Dockerfile` or `Containerfile`, or one with a `.Dockerfile`/`.Containerfile` suffix or a `Dockerfile.`/`Containerfile.` prefix, compared case-insensitively. The finder asserts it found at least one, as `SourceWalk.modules` does in `tests/conftest.py`, so every check fails on a tree with none (CP-502). **Step reader:** line by line. Outside a heredoc body, a line whose first non-blank character is `#` is a comment: it is dropped, and inside a continuation it is skipped, as the engine skips it. A line ending in `\` joins the next. An instruction line holding `<<WORD`, `<<-WORD`, `<<"WORD"` or `<<'WORD'` takes the following lines into the same step, `#` lines included, up to a line that is `WORD` (with leading tabs dropped for `<<-`). Each step keeps its definition's path and its first line number for the failure message. **QC-87 forms (CP-500):** the four flags as plain substrings. `trusted=yes` as a token inside any `[` … `]` option list, by a regular expression. Each `curl` invocation runs from the word `curl` to the next `&&`, `\|\|`, `;` or `\|`, and fails on a token that is one dash then letters including `k`. The added forms are named under Architect Review Notes. **QC-39 `FROM` reading (CP-501):** the keyword is matched case-insensitively. Tokens starting `--` are skipped, and the next token is the reference. Stage names from `AS <name>` are collected as the file is read, so a reference to an earlier stage, or `scratch`, is not a base. A reference holding `$` is refused. For the tag, drop any `@<digest>`, then take the part after the last `/`. Its text after the last `:` is the tag, and none means refused. The refused tags, compared case-insensitively, are the five plus those Architect Review Notes add. **Image-name check (CP-492):** a regular expression for the image-name line. Every planted tree is written under `tmp_path`, and the finder is handed that root. |
| B — `test_selenium_imports.py` | The walk carries over the deleted module's Selenium walk shape: an AST read of every module under the product root, `tests/` and `.behave/` included, skipping `.venv` at the root and in `.behave/` and every `__pycache__`, and failing when it reads no module. Its one change is the allowance: a module under `tests/e2e/` may import `selenium`, and no other may. The new module's text must not name the deleted script at all, or CP-504's grep prints it. |
| B — delete `test_driver_fetch.py` | None |
| C — delete `tests/e2e/fetch_drivers.py` | None |

---

## 5. Test Additions

<!-- Layer: the layer's number and name from `<CORE>/doctrine/engineering/testing_doctrine.md`. Fakes handed in: each collaborator the test fakes and the seam it arrives through, or `none` (`testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing real*). -->

Both new modules open with a docstring naming what they check, as QC-11's pointer test reads it:
SRS NFR-11, AC-2 and C-8, and C-2 for the image-name module, with NFDR QC-87, QC-39 and QC-74. Neither
module names the deleted script or the old product. No test reads the network, starts a process, or
names the home folder.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `tests/architecture/test_image_definitions.py` | 6 — Architecture | none: each test reads files, the committed tree or a tree planted under `tmp_path` | **Committed tree (CP-500, CP-501, CP-487, CP-492):** no definition holds a forbidden step; no `FROM` line is refused; exactly two definitions are found; each holds exactly one image-name line; the two names differ; and each name has a tag, a repository part holding `tracker18`, and no `/` in its repository part |
| B | same | 6 — Architecture | none | **Planted failures, CP-500 (CP-502):** one planted definition per form, each failing and naming the definition and the step's line: `--allow-unauthenticated`, `--nogpgcheck`, `--no-check-certificate`, `--insecure`; `[trusted=yes]`, `[arch=arm64 trusted=yes]` and `[ trusted=yes ]`; `curl -k` and `curl -fsSLk https://example.invalid/x`; the three Examples' lines verbatim; a form on a continuation line; a form inside a heredoc body; and each added form. **Planted passes:** a definition whose only `--insecure` is on a comment line; a clean definition |
| B | same | 6 — Architecture | none | **Planted failures, CP-501 (CP-502):** `FROM debian`; `FROM debian:latest`; `FROM selenium/standalone-chrome:stable`; `:beta`, `:dev`, `FROM firefox:nightly` (naming the definition and the line); `FROM ${BASE}`; `ARG BASE=debian:13.7-slim` then `FROM ${BASE}`; `FROM $BASE`; a digest with no tag; `FROM localhost:5000/debian`, where the port's colon is no tag; `from debian:latest` in lower case; each added tag. **Planted passes:** `FROM selenium/standalone-chrome:4.52.0-20261101`; `FROM debian:trixie-20261104-slim@sha256:<digest>`; `FROM localhost:5000/debian:13.7`; a dated tag `AS build-stage` then `FROM build-stage`; `FROM scratch`; a `--platform=…` flag before a tagged reference |
| B | same | 6 — Architecture | none | **Planted failures, image names (CP-492):** `someone/tracker18-chrome:e2e`; `chrome-images:e2e`; a name with no tag; a definition with no image-name line; one with two. **Planted pass:** `tracker18-chrome:e2e` |
| B | same | 6 — Architecture | none | **Empty tree (CP-502):** a `tmp_path` tree holding no definition makes the CP-500 check, the CP-501 check and the name check each fail |
| B | `tests/architecture/test_selenium_imports.py` | 6 — Architecture | none | **Re-proves the walk the deletion retires (QC-74, QC-19):** the committed tree passes; planted `import selenium` under `domain/`, `from selenium.webdriver import Chrome` and `import selenium.webdriver` under `tests/unit/`, and `import selenium` in a `.behave/` step each fail; `import selenium` in `tests/e2e/harness.py` passes; a module naming `selenium` only in a string passes; `.venv`, `.behave/.venv` and `__pycache__` are not read; a tree with no module fails |
| B | `tests/architecture/test_driver_fetch.py` | — | — | **Deleted. What it stops proving:** (1) `test_no_test_imports_or_runs_the_driver_fetch` and its planted-use cases (QC-76's last clause, "while that file remains"). That clause is gone with the file. (2) `test_only_the_driver_fetch_imports_selenium` and its planted-import cases. Re-proved by `test_selenium_imports.py`, the row above, with the allowance moved to `tests/e2e/` |
| C | `tests/e2e/fetch_drivers.py` | — | — | Deleted. No test exercised its behaviour (spec, Verified Claims), so no assertion is retired by it |
| — | existing `tests/architecture/test_shapes.py::test_the_top_level_parts_are_the_five_the_sdd_names` | 6 — Architecture | none | Unchanged; still passes, because `images/` holds no Python module (CP-499) |
| — | existing `tests/architecture/test_pins.py` | 6 — Architecture | none | Unchanged; still passes: the `dev` group names exactly mypy, pytest, ruff and `selenium` at their pins, and `uv.lock` fixes each (CP-497, CP-505) |

**The build command and the builds are shown by runs outside the suite, not by tests.** CP-498 and
NFDR QC-87 ("by no test") rule out any test that runs the command or builds an image. So each rule
below is shown by a run the Developer makes by hand and records with its output in the Developer Review
Notes. "A temporary copy" means `images/` copied into a `mktemp -d` folder, with planted definitions
under names such as `tracker18-demo-a:e2e`, run as `<copy>/images/build.sh`, its demo images
removed afterwards through `DELETE /images/<name>` on the same socket. A planted definition may be as
small as a dated base and a `RUN true`, so most runs take seconds. Every listing is
`curl --unix-socket <socket> http://d/images/json`. On Podman it shows a locally built name with
the `localhost/` prefix Podman gives it (Architect Review Notes, *Listing*).

| # | Rule | The run | What it must show |
|---|---|---|---|
| D1 | CP-493, CP-489, CP-490, CP-492, CP-507 | Record the time, then `images/build.sh` from the product root with the network on and `DOCKER_HOST` not set, then the listing | Exit 0. Both committed names listed, each with `Created` later than the recorded time. The build stream shows Chrome's package version equal to the chromedriver version, the geckodriver version chosen for the installed Firefox, and no step asking for a login. No registry login is used: the command sends no auth header |
| D2 | CP-494 | The machine's state recorded with D1: its Docker client's selected context names a socket other than `/var/run/docker.sock` (spec, Verified Claims) | D1's images are in the store at `/var/run/docker.sock` |
| D3 | CP-494 | A temporary copy, with `DOCKER_HOST=unix:///var/run/docker.sock`, then `DOCKER_HOST=/var/run/docker.sock` | Each exits 0, and the demo image is listed with a new ID each time |
| D4 | CP-495 | `DOCKER_HOST` set to a path in an empty `mktemp -d` folder | Exit 1, stderr names `DOCKER_HOST` and that path, and the listing is unchanged |
| D5 | CP-495 | `DOCKER_HOST` set to a socket in a temporary folder that accepts every connection and never answers, held open by a one-line listener the Developer starts by hand, timed with `time` | Exit 1 within 30 seconds, stderr names `DOCKER_HOST` and the path, nothing built |
| D6 | CP-495 | `DOCKER_HOST=tcp://127.0.0.1:2375` | Exit 1, stderr names `DOCKER_HOST` and `tcp://127.0.0.1:2375`, nothing built |
| D7 | CP-496, CP-491 | A temporary copy holding one passing demo definition and one whose `RUN` fails, the failing one's name already built once | Exit 1. The passing name has a new ID. The failing name keeps its old ID. stderr names the failing image |
| D8 | CP-491, the signature half | A temporary copy of the Chrome definition whose source line names Mozilla's key in place of Google's | The build fails at apt's signature check, and the name keeps its earlier ID, or holds none if it held none before |
| D9 | CP-490, CP-491, a driver not yet published | A temporary copy of the Chrome definition with the version it asks Chrome for Testing for replaced by one never published, such as `158.0.8127.50` | The build fails on the 404 and the name keeps its earlier ID |
| D10 | CP-491, a source that cannot be reached | A temporary copy of a definition whose vendor source names a host under `.invalid` | The build fails and the name keeps its earlier ID. This stands in for the Example's network-off day, which a Mac's runtime machine cannot show alone |
| D11 | CP-497 | The machine's runtime, Podman's machine as its installer left it, read with `curl --unix-socket /var/run/docker.sock http://d/version`; `bash -n images/build.sh`; and a read of the programs the script names | Engine reported. Parse exit 0. The script names `bash`, `curl`, `tar`, `mktemp` and text tools only, and no `docker`, `podman`, `uv` or `python` |
| D12 | CP-498 | The card's `Test command:` with `DOCKER_HOST` set to a path in a `mktemp -d` folder where nothing listens | Exit 0 |
| D13 | CP-487 | `git ls-files` of `images/` from the product root, and `git check-ignore -v` of each definition | Lists `images/build.sh` and the two definitions. Neither definition is ignored |
| D14 | CP-504, CP-505, CP-506 | `ls tests/e2e`; `grep -rl fetch_drivers . --include='*.py'`; `uv lock --check`; `git diff --stat main...<branch> -- main.py domain application persistence web`; the card's `Test command:` | No driver fetch listed; grep prints nothing; exit 0; no file; exit 0 |

**Every Example in the spec, and where it is covered:**

| Example (Rule) | Covered by |
|---|---|
| `git ls-files` lists exactly two definitions, none for Edge (CP-487) | The committed-tree count test; D13 |
| A definition under `build/` is ignored (CP-487) | D13: no definition sits under `build/`, and `git check-ignore` reports neither definition |
| `FROM debian:latest` / `FROM debian` / `…:stable` / `FROM ${BASE}` refused (CP-488) | CP-501 planted failures |
| A dated tag and a later stage reference not refused (CP-488) | CP-501 planted passes |
| `ARG BASE=…` then `FROM ${BASE}` refused (CP-488) | CP-501 planted failures |
| A base already carrying Chrome 157, Chrome 158 served (CP-489) | Covered by the base choice: the Debian base carries no browser, so the browser is always this build's install from Google (Architect Review Notes, *Base*); D1 |
| chromedriver of the same version added (CP-490) | D1 |
| No chromedriver for the installed version: the build fails (CP-490) | D9 |
| Newest geckodriver supporting Firefox 160.0.1 added (CP-490) | D1; the reading of the support table in §4 |
| Network off: the build fails, the old image ID stays (CP-491) | D10, with D7 and D8 for the old ID kept |
| Selenium's images present, the build not run: neither committed name listed (CP-492) | D1's listing before the command runs; the committed-tree name test (no `/`, `tracker18` in each name) |
| `someone/tracker18-chrome` and `chrome-images` break CP-492 | Image-name planted failures |
| Build with the network on, `DOCKER_HOST` not set: exit 0, both listed, created after the start (CP-493) | D1 |
| A client context naming another socket: images land at `/var/run/docker.sock` (CP-494) | D2 |
| `DOCKER_HOST` in both forms (CP-494) | D3 |
| `DOCKER_HOST` in an empty folder (CP-495) | D4 |
| A socket that never answers, within 30 seconds (CP-495) | D5 |
| `DOCKER_HOST=tcp://127.0.0.1:2375` (CP-495) | D6 |
| Firefox fails, Chrome succeeds (CP-496) | D7, with the failing build planted |
| A fresh Podman machine and nothing else (CP-497) | D11; `test_pins.py` for the `dev` group |
| `Test command:` with a dead `DOCKER_HOST` exits 0 (CP-498) | D12 |
| `ls tests/e2e/` shows no build command (CP-498) | D14 |
| QC-1's root listing test passes (CP-499) | `test_shapes.py`, unchanged |
| No registry login, no credential (CP-507) | D1, with no auth header sent by construction; Architect Review Notes, *Reviews*, the read of every file the command reads |
| A read of the definitions and the command finds no credential (CP-507) | Architect Review Notes, *Reviews* |
| A later replacement touches the definitions and `tests/e2e/` only (CP-508) | Architect Review Notes, *Reviews*, QC-74 |
| CP-500 passes on the committed tree | Committed-tree test |
| The three planted forbidden lines fail, naming the definition and the step (CP-500) | CP-500 planted failures |
| `--insecure` only on a comment line passes (CP-500) | CP-500 planted passes |
| CP-501 passes on the committed tree | Committed-tree test |
| `FROM firefox:nightly` fails, naming the definition and the line (CP-501) | CP-501 planted failures |
| A tree with no definition fails both (CP-502) | Empty-tree test |
| The design review records CP-503's readings | Architect Review Notes, *Reviews* |
| `grep -rl fetch_drivers` prints nothing (CP-504) | D14 |
| `uv lock --check` exits 0, `selenium==4.53.0` kept (CP-505) | D14; `test_pins.py` |
| No file under the tracker's parts changes (CP-506) | D14 |
| The card's `Test command:` exits 0 (CP-506) | D14 |

**Rule-implied edges:** CP-494's empty `DOCKER_HOST` is read as not set, covered by D1, where the
Developer runs it once with `DOCKER_HOST=` as well. CP-495's relative `unix://` path is in neither form,
covered by D6's message path, run once with `DOCKER_HOST=unix://relative.sock`. CP-496's case of a
definition with no image-name line is covered by the name planted failures and by D7 with one such
definition planted. CP-491's case of a name that held no image before is covered by D8's "or holds
none".

## Testing the change from outside the code

- None of this change's behaviour is reached through the way in the NFDR records, `browser`
  (`docs/nfdr.md` § 9, `**Behave way in:** browser`). The definitions, the images in the
  runtime's store, the build command's exit status and messages, and the layer-6 checks live in the
  suite's tooling, and no page the tracker serves shows any of them. QA's record for this change says
  the same in its no-reach form, so no scenario is written through that way in, and this design picks
  no other.

---

## Records this change makes false

<!-- Always present. Every sentence in a product record — `adr/`, `nfdr.md`, `fdr.md`, `SDD.md` § 3 under the product's docs/ — that goes false when this change lands. This skill never edits a record; development-plan carries each line into its "Owed outside this change's reach" correction. The zero form names what was read. -->

- `docs/nfdr.md` § 1.1, QC-1 — QC-1 lists what the product root holds and names `.behave/` as test
  code outside both units. After this change the root also holds `images/`, which QC-1 does not name.
  On the reading this design takes, QC-1's "No other top-level code part exists" stays true, because
  `images/` holds no Python part and its root listing test still passes (Architect Review Notes,
  *Placement*). But a reader of QC-1 alone meets a root folder it does not account for. → QC-1 should
  also say: the root holds `images/`, the two image build definitions and the bash command that builds
  them, setup tooling for the end-to-end suite, outside both units and no part of the tracker.
- `docs/SDD.md` § 3, *The units* — the paragraph places `main.py`, `errors.py`, `pyproject.toml`,
  `uv.lock` and `tests/` in the root unit's frame, and says the card's `Languages:` line reads
  `Python, JavaScript` for the units table and the card to agree. After this change the product also
  holds `images/` and one bash file, which neither the frame nor `Languages:` names. → § 3 should
  place `images/` in the root unit's frame, and say whether its bash command makes the card name
  `Shell`. That is the CTO's call, and a `Languages:` change is the card's.

Read for this list: `docs/adr/` (ADR-0001 to ADR-0008 and the index), `docs/nfdr.md`,
`docs/fdr.md` R-11, R-138 and R-202 to R-204, and `docs/SDD.md` § 3, § 4 RT-4 and TS-1 and § 6
`first-board` *Artifact*. Nothing else in them goes false. QC-76's clause on the driver fetch is
written "while that file remains", and ADR-0008's base-image dependence still holds, narrowed by the
digest to the base staying available.

---

## Architect Review Notes

- **Placement (kind (e), and (b)):** no part in `docs/SDD.md` § 3 owns building the suite's images, so
  `images/` holds the definitions and the command together. The place is forced by four records. Not
  under `tests/`, by CP-498. Not a Python file anywhere outside `tests/`, `.behave/` and `.venv/`,
  because the root listing test of QC-1 counts any such module as a new part (CP-499;
  `tests/conftest.py` `SourceWalk`). Not under `build/`, which `.gitignore` ignores (CP-487). And
  outside `tests/e2e/`, which QC-76's walk keeps free of image builds. Keeping the command beside the
  definitions, finding them by glob and reading each image's name from its definition is what lets a
  later replacement change a definition alone (CP-508).
- **Shell (packet divergence, logged):** the command is bash, the one language that runs outside
  `tests/` without adding a QC-1 part and with nothing installed (CP-497). The card declares Python and
  JavaScript only. The shell packet is resolved for this one file and binds its form (§4). Two packet
  lines yield to the product's records. The shell `testing.md` has a shell file tested by a suite
  that runs it, but NFDR QC-87 and CP-498 say the build is run by no test. A product decision file
  outranks the packet (`languages/README.md` § Precedence), so the command is shown by runs D1 to D14,
  not by tests. That table departs from this skill's test-row shape, kind (d). The shell packet's
  Layout routes to `kensaiapp_structure.md`, which places the instance's own shell files and has no
  rule for a product's, so the parts reading above places the file. The card and § 3 are listed under
  *Records this change makes false*.
- **Talking to the runtime (b):** the command uses the Docker Engine API over the socket with `curl`, and
  no runtime client. A client can follow its own context to another runtime, as on this machine
  (CP-494; SDD § 4 RT-4). A Podman machine's installer brings no `docker` client (CP-497). macOS and
  common Linux systems ship `curl`, `tar` and bash. The API's default builder is the classic one,
  which Docker marks deprecated but still serves. Podman serves the same endpoint through its
  compatibility layer. If a runtime stops serving it, the command fails and names the image, and the
  previous image stays.
- **Success is read from the image ID, not the stream (b, realized by construction):** CP-491 and
  CP-496 hold because the engine applies the name only when every step passes, and the command
  judges each build by the name now naming a new ID. The stream's wording differs between Docker and
  Podman, so the stream supplies only the error text shown to the operator.
- **`nocache` (b, realized by construction):** CP-489 asks for the vendor's current release "installed
  by this build". A cached install layer would keep an older browser, so every build runs every step.
- **Base (b), with CP-503's second reading:** Debian 13 slim, the dated tag `trixie-20261104-slim`,
  pinned by its index digest `sha256:a72b4433…b6b2`. Its amd64 entry is
  `sha256:7378260c…d392` and its arm64 entry `sha256:24a01011…5232` (registry manifest, read
  2026-11-20). A plain Linux base was chosen over Selenium's dated images because it carries no
  browser, so the browser is always this build's own install. It carries no Grid either. And Debian
  publishes both architectures under every dated tag. **The publisher's statement** (Docker Hub's
  `debian` page, read 2026-11-20): each dated tag is built by `debuerreotype` from a fixed
  `snapshot.debian.org` timestamp, "transparent and reproducible", with each build's package list
  published per architecture. The page does not say a dated tag is never pushed again, and one was:
  `stable-20260803-slim` was pushed on 2026-08-11 with digest `sha256:1710bde3…502b`, a week
  after `trixie-20260803-slim`, the same suite and date, was pushed with `sha256:3a39a059…f258`
  (Docker Hub tag API, read 2026-11-20). So the tag alone does not name one build, and the digest
  is what makes the reference name one build for amd64 and for arm64. The tag stays on the line
  because CP-488 requires it.
- **Base advisories, CP-503's third reading (QC-40):** Debian's DSA feed, read 2026-11-20, lists 30
  advisories from 2026-11-08 to 2026-11-19. None names a package in the base. The base holds 78
  packages (`rootfs.manifest` on the publisher's `dist-arm64v8` and `dist-amd64` branches, read
  2026-11-20, which hold the suite's newest build, a later one than this tag). The days 2026-11-04 to
  2026-11-07 are not in either feed this run read, so they were not read. The browser packages and
  their dependencies come from the vendors' and Debian's repositories on the day of each build, not
  from the base.
- **CP-503's first reading (QC-87):** a failed signature fails the build. apt refuses an index whose
  signature does not verify against the `signed-by` key, the install of the named package then fails,
  and the step fails. CP-500's check keeps out every step that would switch that off. A mismatched
  driver fails the build, because the Chrome step fetches by the exact version and compares, and the
  Firefox step fails when no row qualifies and checks the version it fetched. Either failure keeps the
  previous image, because the engine never tags a failed build and the command removes or retags
  nothing. Runs D7 to D10 show it.
- **CP-503's amd64 reading (CP-489):** the definitions name no architecture. Each maps `amd64` to
  `linux64` for both drivers, and the base index carries an amd64 image. On 2026-11-20 Google's
  repository served `google-chrome-stable` 158.0.8127.36-1 for amd64 and for arm64, Chrome for
  Testing's last-known-good Stable 158.0.8127.36 listed `linux64` and `linux-arm64`, Mozilla's
  repository indexes `firefox` for both, and geckodriver v0.37.1 published `linux64` and
  `linux-aarch64` (each read 2026-11-20). Only an arm64 runtime is in reach, so amd64 rests on this
  reading.
- **Reviews the records delegate to this stage:** QC-87, QC-39 and QC-40 as above. **QC-40's
  every-review moment** (tracker17's QC-40, carried): `uv audit --locked` found no known
  vulnerability in the 29 packages `uv.lock` fixes, and `uv audit --locked --project .behave` none in
  `.behave/uv.lock`'s 16 (run 2026-11-20 in the change worktree). The package feed is still down: the
  repository's Dependabot alerts endpoint refused with "Dependabot alerts are disabled for this
  repository", so that moment stays owed. The Behave browser build stands under the dated exception in
  force, NFDR RN-20, until its pin moves or 2027-01-15. No end-to-end run has happened, so there is
  no release line to read. **QC-74 and CP-508:** the command holds no base, install step, image name
  or tag; it builds whatever definitions sit beside it. Replacing an image, its definition or its base
  changes only that definition and the harness under `tests/e2e/`. Replacing Selenium touches neither
  the definitions nor the command. **CP-507:** neither definition nor the command holds an account,
  password, token or key, apart from the two vendors' public signing keys. The command sends no
  registry-auth header and asks the operator for nothing. **QC-1:** the reading under *Placement*;
  `images/` holds no Python. QC-23, QC-27 and QC-73 are not reached: no part, page builder or surface
  file changes.
- **Image names (b):** `tracker18-chrome:e2e` and `tracker18-firefox:e2e`. The tag is not `latest`, so
  nothing reads it as a moving publisher tag.
- **Listing (b):** Podman stores a locally built `tracker18-chrome:e2e` as
  `localhost/tracker18-chrome:e2e`, and its listing shows that form. CP-493's "shows both names" is
  read as met when an entry, once a leading `localhost/` is dropped, is the committed name. The
  committed name itself holds no `/` (CP-492).
- **Empty `DOCKER_HOST` (b):** read as not set, as Docker's own client reads it. The harness must
  read it the same way, so a `deferred_decisions.md` entry carries it to the `browser-harness`
  station.
- **CP-500, what counts as a step (b):** inside a heredoc body every line belongs to the step, `#`
  lines included. That is stricter than leaving them out, because a heredoc body is a script and its
  `#` lines may be data. Comment lines inside a continuation are dropped, as the engine drops them.
  **Added forms** (CP-500 allows them): `--allow-insecure-repositories`, `AllowInsecureRepositories`,
  `AllowUnauthenticated`, and a deb822 `Trusted: yes` field, compared case-insensitively. Each
  switches off apt's signature check in a spelling the six miss.
- **CP-501 (b):** added refused tags `testing`, `unstable`, `sid`, `edge`, `canary` and `rolling`,
  each a name its publisher moves with every build. A digest with no tag is refused, as CP-488's
  "no tag" reads. In `localhost:5000/debian` the colon belongs to the registry, not the tag. A
  `--platform` flag is skipped rather than refused, so CP-489's native build is held by review, above.
- **geckodriver's "published support" (b):** CP-490 says "published support" and names no source.
  Mozilla's own support table is the publication, and §4 states how it is read.
- **Chrome's version from the package (b):** read from `dpkg-query`, not from what the browser
  prints, because the package version is the four-part release with nothing around it.
- **What the images leave out (b):** no start command, user or way across. ADR-0008 § Consequences
  leaves the way across to the harness's design under QC-86, and the harness station may change the
  definitions for it (QC-74; CP-508). A `deferred_decisions.md` entry says so.
- **The Selenium walk kept (b):** the spec accepts losing `test_driver_fetch.py`'s walk that only
  the driver fetch imports `selenium`. This design keeps its clause proved, moved to
  `test_selenium_imports.py` with `tests/e2e/` as the allowance, because QC-74's "no test above the
  harness names a Selenium type" would otherwise have no check until the harness lands.
- **QA's step:** not asked. QA's record is in its no-reach form, and nothing in this design needs its
  scenarios changed.
