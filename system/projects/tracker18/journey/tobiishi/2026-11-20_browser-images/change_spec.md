# Change Spec — the two browser images, the one command that builds them, the checks on their build definitions, and the driver fetch taken out

**Date:** 2026-11-20
**Category:** nfdr
**Behaviour:** changing
**Request:**

> Give the product the two browser images the end-to-end suite will run in, the one command that builds both, and the check that keeps their builds honest, and take out the driver fetch that those images replace.
>
> 1. A build definition for the Chrome image and one for the Firefox image, committed under `products/tracker18/`. Each starts `FROM` a base image named by an exact tag written in the file, installs the vendor's current Linux release of the browser from the vendor's signed package repository, and adds the matching driver: Chrome for Testing's chromedriver for Chrome, the geckodriver release that supports the installed Firefox for Firefox. A build that cannot pair the browser with a matching driver fails and leaves the previous image in place (SDD § 4 RT-4; NFDR QC-87; ADR-0008). Which base image, Selenium's own at a dated tag or a plain Linux image, is `development-design`'s to choose.
> 2. One build command that builds both images, run with the network on. It reaches the container runtime through the socket `DOCKER_HOST` names, or else `/var/run/docker.sock` (QC-88).
> 3. A layer-6 test under `products/tracker18/tests/architecture/` that reads each build definition and fails on a step holding `--allow-unauthenticated`, `[trusted=yes]`, `--nogpgcheck`, `--no-check-certificate`, `--insecure` or `curl -k`, and fails when it finds no build definition (QC-87).
> 4. `products/tracker18/tests/e2e/fetch_drivers.py` and `products/tracker18/tests/architecture/test_driver_fetch.py` are deleted, because the SDD now says `tests/e2e/` holds no driver fetch. `selenium` stays pinned in the `dev` group and locked.
>
> How it is shown: the build command exits 0 with the network on, and `curl --unix-socket /var/run/docker.sock http://d/images/json` then lists both images. The layer-6 test is run against a temporary copy of a definition that carries each kind of forbidden step and against a tree holding no definition: both runs fail, and the committed tree passes. `ls products/tracker18/tests/e2e` lists no driver fetch and `grep -rl fetch_drivers products/tracker18 --include='*.py'` prints nothing. `uv lock --check` exits 0 from `products/tracker18`, and the project card's Test command exits 0.
>
> What must not be weakened: the build is run by the one build command and by no test, so no test builds, pulls or starts an image (QC-87, QC-76). Nothing here starts a browser, adds a browser fixture, or writes a release line. The README's setup text stays as it is. The tracker's own code under `main.py`, `domain`, `application`, `persistence` and `web` is not touched. The fixture that drives the images and Safari, the card's end-to-end line, the README text and the run of the carried end-to-end tests belong to later stations.
>
> Sizing: one capability, setting up the two browser images and the proof that their builds are signed and matched (SDD § 4 RT-4, § 6 `first-board` *Artifact*), with the removal of the fetch they replace kept in the same merge because it is one reversal of the same ruling. It fits one flow. It turns no red case green, because none is red when it opens.

**Language resolution:** Python — `project.md` `Languages:` (step 1) — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — `project.md` `Languages:` (step 1) — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## Change Summary

tracker18 gains the two image build definitions, Chrome's and Firefox's, and the one command that builds both into the store of the container runtime at the suite's socket, as ADR-0008 decides. It also gains the layer-6 checks the records require of those definitions: QC-87's signature check and QC-39's base-tag check. The driver fetch the images replace, `tests/e2e/fetch_drivers.py` and its test, is removed.

**Sizing** (`<CORE>/prompts/pm_right_size.md` § *Right-size to one honest merge*): the unit of acceptance is one system responsibility, setting up the two browser images the suite runs in, accepted when both build from the one command with signed packages and matched drivers, and the records' checks on their definitions pass (SDD § 4 RT-4; ADR-0008; NFDR QC-39, QC-87). Removing the driver fetch is the same responsibility's other half, because the images replace it under one ruling. The harness and the setup text are separate responsibilities with their own acceptance, at later stations. It fits one flow, and it leaves no known red: nothing it adds stays failing for a later change.

Every path below is written from the product root, the directory `system/projects/tracker18/project.md` `Product path:` names. The request writes the same paths with the `products/tracker18/` prefix.

---

## Rules

### The two build definitions

- **CP-487:** The product holds exactly two image build definitions, committed in the repository under the product root. One builds the Chrome image and one builds the Firefox image. No definition builds an Edge image (ADR-0008 § Decision; SDD § 4 RT-4; SDD § 6 `first-board` *Artifact*). Each definition is a tracked file: `git ls-files` from the product root lists it, and no ignore rule of the repository covers it.
- **CP-488:** Every `FROM` line in a build definition names its base image by an exact tag written literally on that line (SRS C-8; ADR-0008 § Decision; SDD § 4 RT-4; NFDR QC-39). A `FROM` line is refused when its image reference has no tag, when the tag is `latest`, `stable`, `beta`, `dev` or `nightly`, or when the reference is not written out on the line but comes from a build argument or another substitution. Two `FROM` forms are not base images and are not refused: one naming an earlier stage of the same definition, and `FROM scratch`.
- **CP-489:** Each build installs its browser from the vendor's signed Linux package repository, Google's for Chrome and Mozilla's for Firefox, with the package's signature verified. The browser in the built image is that vendor's current Linux release on the day of the build, installed by this build, even when the base image already carries a browser (ADR-0008 § Decision; SDD § 4 RT-4; NFDR QC-87). Each definition builds for the architecture of the runtime that builds it, amd64 or arm64 Linux (ADR-0008 § Decision, the *Linux* bullet; SDD § 4 RT-4).
- **CP-490:** Each build adds the driver that matches its browser (NFDR QC-87; SDD § 4 RT-4). For Chrome, that is Chrome for Testing's chromedriver whose version is the installed Chrome's version, all four parts the same. For Firefox, it is the newest geckodriver release whose published support covers the installed Firefox version. When no such driver exists, the build fails under CP-491.
- **CP-491:** A build that cannot finish fails, and the image it would have replaced stays as it was (ADR-0008 § Decision and § Consequences; NFDR QC-87; SDD § 4 RT-4). That covers a package signature that cannot be verified, no matching driver under CP-490, and a vendor repository or the base image's registry that cannot be reached. After a failed build, the image's name in the runtime's store names the same image ID it named before the command ran. If no image held that name before, none holds it after.
- **CP-492:** Each image is stored in the runtime under a name and tag that are committed in the repository. The two names differ from each other, and each is tracker18's own, so neither is a publisher's image name such as `selenium/standalone-chrome`. A listing of the runtime's images can then be met only by images this command built.

### The build command

- **CP-493:** One command, typed from the product root, builds both images (FDR R-202; SDD § 4 RT-4; ADR-0008 § Decision). Run with the network on and a runtime answering at the socket CP-494 names, it exits 0. After that, a listing of that runtime's images (`GET /images/json` over the socket) shows both names CP-492 fixes, each with a creation time later than the moment the command started.
- **CP-494:** The command reaches the container runtime only at the socket `DOCKER_HOST` names, or at `/var/run/docker.sock` when `DOCKER_HOST` is not set, so the images land in the store of the runtime that answers there (SDD § 4 RT-4, "the build command reaches the runtime the same way the run does"; FDR R-204; ADR-0008 § Decision). This holds even when a runtime client on the machine has chosen a context or connection that names another runtime. `DOCKER_HOST` is read in two forms: `unix://` followed by an absolute path, and an absolute path alone.
- **CP-495:** If no runtime answers at that socket, the command exits non-zero, builds nothing and replaces no image. That covers nothing at the path, a refused connection, no answer, and a `DOCKER_HOST` in neither of CP-494's forms. Before it exits, it prints a message to standard error that names `DOCKER_HOST` and the socket path it tried, or `DOCKER_HOST`'s value when that value is in neither form.
- **CP-496:** The command attempts both builds even when the first one fails. Each image is replaced only by its own successful build, so a failed Firefox build leaves a successful Chrome build in place, and the other way round. If either build fails, the command exits non-zero, and standard error names each image that was not built.
- **CP-497:** The command needs nothing on the machine beyond uv, the test environment `uv sync --locked` makes, the system's own tools, and the container runtime FDR R-138 names. A runtime client that comes with the runtime's own install counts as part of that runtime. One installed apart from it does not. The command adds no declared dependency: `pyproject.toml`'s `dev` group still names exactly mypy, pytest, ruff and `selenium`, at the pins it holds today (NFDR QC-39; FDR R-138).
- **CP-498:** The build is run by the one command and by no test (NFDR QC-87, "by no test"; NFDR QC-76). No file under `tests/` or `.behave/` builds, pulls or starts an image, or runs the build command. The command does not sit under `tests/e2e/`, because QC-76's walk of that folder fails on any call there that builds an image. The project card's `Test command:` exits 0 with `DOCKER_HOST` set to a path in a temporary folder where nothing listens.
- **CP-499:** The change adds no top-level code part beyond the set NFDR QC-1 names: `domain/`, `application/`, `persistence/`, `web/`, `main.py`, `errors.py`, `tests/` and `.behave/`. QC-1's root listing test still passes. Where the build definitions and the command sit is `development-design`'s to decide, within this rule and CP-498.

### The checks on the build definitions

- **CP-500:** A layer-6 test under `tests/architecture/` finds every build definition by reading the tree from disk, and fails on any step that holds one of six forms. It also fails when it finds no build definition. The committed tree passes it, and the card's `Test command:` runs it (NFDR QC-87). A step is one instruction of the definition together with its continuation lines and any heredoc body it carries. A comment line is not a step. The six forms are read as follows:
  - `--allow-unauthenticated`, `--nogpgcheck`, `--no-check-certificate` and `--insecure` fail wherever they appear in a step.
  - `[trusted=yes]` fails as any bracketed apt source option list that holds `trusted=yes` among its options, whatever other options it holds and however it is spaced (`[trusted=yes]`, `[arch=arm64 trusted=yes]`, `[ trusted=yes ]`).
  - `curl -k` fails as any `curl` invocation that carries `k` in a single-dash short-option cluster (`curl -k`, `curl -fsSLk`).

  The domain QC-87 sets is any step that turns a signature or certificate check off. These six forms are the floor this test must catch, not the whole set, and `development-design` may add forms. The rest of the domain is held by the review CP-503 names.
- **CP-501:** A layer-6 test under `tests/architecture/` reads every build definition and fails on each `FROM` line that CP-488 refuses. It also fails when it finds no build definition. The committed tree passes it, and the card's `Test command:` runs it (NFDR QC-39, its layer-6 test of the image build definitions). The domain QC-39 sets is a tag "its publisher moves with every build". `latest`, `stable`, `beta`, `dev` and `nightly` are the floor this test must catch, not the whole set. Whether a versioned tag names one build is the review CP-503 names.
- **CP-502:** The tests of CP-500 and CP-501 show their own failures, each against a tree in a temporary folder. For CP-500, one planted definition per form in its three bullets fails, each of the two non-literal readings included. For CP-501, one planted definition per refused `FROM` form fails. For both tests, a tree with no build definition fails, and a clean planted definition passes.
- **CP-503:** The `development-design` review of this change records three readings of the build definitions and the build command. First, that a mismatched driver or a failed signature fails the build and keeps the previous image (NFDR QC-87; § 10's note under QC-87's row). Second, the base publisher's own statement that each committed tag names one build, for amd64 and for arm64 (NFDR QC-39; ADR-0008 § *Dependence*, the base image's publisher). Third, that publisher's advisories for each committed tag (NFDR QC-40). The same review reads that each definition builds for amd64 as well as arm64 (CP-489), because only an arm64 runtime is in reach of this change's checks.

### The driver fetch taken out

- **CP-504:** `tests/e2e/fetch_drivers.py` and `tests/architecture/test_driver_fetch.py` no longer exist (SDD § 6 `first-board` *Artifact*, "`tests/e2e/` holds no driver fetch"; SDD § 4 RT-4; ADR-0008 § Consequences). `grep -rl fetch_drivers . --include='*.py'`, typed from the product root, prints nothing. `tests/e2e/` holds no driver fetch, and it may be absent, since it holds nothing else today.
- **CP-505:** `selenium` stays declared as `selenium==4.53.0` in `pyproject.toml`'s `dev` group and locked by `uv.lock` at that version. `uv lock --check`, typed from the product root, exits 0 (ADR-0008 § Decision; SDD § 4 RT-4; NFDR QC-39).
- **CP-506:** No file under `main.py`, `domain/`, `application/`, `persistence/` or `web/` changes. After the change, the project card's `Test command:`, run from the instance root as the card states it, exits 0.

---

## Examples

| Scenario | Expected behavior | Rule |
|---|---|---|
| `git ls-files` from the product root after the change | Lists exactly two build definitions, one for Chrome and one for Firefox, and none for Edge | CP-487 |
| A definition that would sit in a folder named `build/` | It is ignored by the product's `.gitignore`, so it is not committed, and CP-487 fails | CP-487 |
| A definition reading `FROM debian:latest`, `FROM debian`, `FROM selenium/standalone-chrome:stable` or `FROM ${BASE}` | Refused | CP-488 |
| A definition reading `FROM selenium/standalone-chrome:<dated tag>` and later `FROM build-stage` naming its own earlier stage | Not refused | CP-488 |
| A base image that already carries Chrome 157, built on a day Google's repository serves Chrome 158.0.8127.36 | The built image carries Chrome 158.0.8127.36 from Google's repository, with its signature verified | CP-489 |
| Chrome 158.0.8127.36 installed, and Chrome for Testing publishes chromedriver 158.0.8127.36 | The build adds chromedriver 158.0.8127.36 | CP-490 |
| Chrome 158.0.8127.50 installed, and Chrome for Testing has no chromedriver 158.0.8127.50 yet | The build fails (CP-491) | CP-490 |
| Firefox 160.0.1 installed, and geckodriver v0.37.1 is the newest release that supports it | The build adds geckodriver v0.37.1 | CP-490 |
| The Chrome image was built yesterday, and today's build runs with the network off | The build fails, and the Chrome image's name still names yesterday's image ID | CP-491 |
| The runtime already holds `selenium/standalone-chrome:latest` and `selenium/standalone-firefox:latest`, and the build has not run | A listing of the runtime's images shows neither of CP-492's names | CP-492 |
| The build command runs from the product root with the network on and `DOCKER_HOST` not set | Exits 0, and `curl --unix-socket /var/run/docker.sock http://d/images/json` lists both of CP-492's names, each created after the command started | CP-493 |
| `DOCKER_HOST` is not set, and the Docker client's chosen context names another socket where no runtime runs, while `/var/run/docker.sock` answers | Both images land in the store at `/var/run/docker.sock`, and the command exits 0 | CP-494 |
| `DOCKER_HOST=unix:///tmp/x/podman.sock`, or `DOCKER_HOST=/tmp/x/podman.sock`, with a runtime answering there | Both images land in that runtime's store | CP-494 |
| `DOCKER_HOST` names a path in an empty temporary folder | Exits non-zero, builds nothing, and standard error names `DOCKER_HOST` and that path | CP-495 |
| `DOCKER_HOST=tcp://127.0.0.1:2375` | Exits non-zero, builds nothing, and standard error names `DOCKER_HOST` and `tcp://127.0.0.1:2375` | CP-495 |
| The Firefox build fails for want of a matching geckodriver, and the Chrome build succeeds | The Chrome image is replaced by the new build, the Firefox image stays as it was, the command exits non-zero, and standard error names the Firefox image | CP-496 |
| A machine with uv, `uv sync --locked` run, and a container runtime whose own install brings its client | The command runs with nothing else installed, and the `dev` group still names exactly mypy, pytest, ruff and `selenium` | CP-497 |
| The card's `Test command:` runs with `DOCKER_HOST` naming a path in a temporary folder where nothing listens | Exits 0. No test reached for the runtime | CP-498 |
| `ls tests/e2e/` after the change | Shows no build command, or the folder is absent | CP-498 |
| The root listing test of QC-1 runs after the change | Passes | CP-499 |
| CP-500's test runs over the committed tree | Passes | CP-500 |
| A planted definition with `RUN apt-get install --allow-unauthenticated chromium`, or `RUN echo "deb [arch=arm64 trusted=yes] https://dl.google.com/linux/chrome/deb/ stable main" > /etc/apt/sources.list.d/c.list`, or `RUN curl -fsSLk https://example.invalid/x` | CP-500's test fails, naming the definition and the step | CP-500 |
| A planted definition whose only mention of `--insecure` is on a comment line | CP-500's test passes | CP-500 |
| CP-501's test runs over the committed tree | Passes | CP-501 |
| CP-501's test runs over a planted `FROM firefox:nightly` | Fails, naming the definition and the line | CP-501 |
| CP-500's and CP-501's tests run against a temporary tree that holds no build definition | Both fail | CP-502 |
| The `development-design` review of this change | Records the three readings CP-503 names, and the amd64 reading | CP-503 |
| `grep -rl fetch_drivers . --include='*.py'` from the product root after the change | Prints nothing | CP-504 |
| `uv lock --check` from the product root after the change | Exits 0, and `selenium==4.53.0` is still in the `dev` group | CP-505 |
| `git diff --stat main...<branch> -- main.py domain application persistence web`, typed from the product root | Shows no file | CP-506 |
| The card's `Test command:` after the change | Exits 0 | CP-506 |

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| CP-505: `selenium` stays pinned and locked, and `uv lock --check` exits 0 from the product root | `uv lock --check`, run from the product root in the change's worktree | Base `5ab4ce12`: "Resolved 30 packages", exit 0 |
| CP-497 and CP-505: the `dev` group names exactly mypy, pytest, ruff and `selenium`, and the lock fixes each at its pin | `tests/architecture/test_pins.py::test_the_dev_group_names_exactly_mypy_pytest_ruff_and_selenium` and `tests/architecture/test_pins.py::test_uv_lock_fixes_every_declared_dependency_at_its_declared_version`, each run by its id | Base `5ab4ce12`: both passed |
| CP-499: QC-1's root listing test passes, and a new top-level code part would fail it | `tests/architecture/test_shapes.py::test_the_top_level_parts_are_the_five_the_sdd_names`, run by its id; `tests/conftest.py` docstring, lines 18–23 (a code-holding root folder under any other name is walked) | Base `5ab4ce12`: passed |
| CP-504: the driver fetch and its test are the only Python files that name `fetch_drivers` | `grep -rl fetch_drivers . --include='*.py'` from the product root; a second grep of every file under the product root, `docs/` left out | Base `5ab4ce12`: `tests/architecture/test_driver_fetch.py` and `tests/e2e/fetch_drivers.py`, and no other file outside `docs/` |
| CP-504: `tests/e2e/` holds nothing but the driver fetch, so it may be empty or absent after the change | `ls tests/e2e` from the product root | Base `5ab4ce12`: `fetch_drivers.py` alone |
| CP-504: deleting `test_driver_fetch.py` also removes its walk that only the driver fetch imports `selenium`. QC-19's own walks live elsewhere | `tests/architecture/test_driver_fetch.py` docstring (cites QC-74 and QC-19 for that walk); `tests/architecture/test_imports.py:82` and `tests/architecture/test_behave_imports.py:3` (QC-19's walks); NFDR QC-74 (verified by review, with no test) | QC-19 keeps two walks after the change, and QC-74 has no test to lose |
| CP-506: the card's `Test command:` passes at the base | The card's `Test command:`, run from the change worktree's root | Base `5ab4ce12`: `ruff format --check` "231 files already formatted", `ruff check` "All checks passed!", `mypy` "no issues found in 28 source files", pytest "3521 passed, 2 skipped in 788.04s", exit 0 |
| CP-487: a folder named `build/` under the product root is ignored, so a definition there would not be committed | `git check-ignore -v products/tracker18/build/x` from the instance root | Base `5ab4ce12`: matched by `products/tracker18/.gitignore:7`, `build/` |
| CP-493 and CP-494: a runtime answers at `/var/run/docker.sock` with `DOCKER_HOST` not set | `curl --unix-socket /var/run/docker.sock http://d/_ping` and `http://d/version`, with `DOCKER_HOST` unset | `OK`. Podman Engine 6.1.3, `linux/arm64` |
| CP-494: the Docker client's chosen context names a socket other than `/var/run/docker.sock` on the machine these checks run on | `docker context ls` | The selected context names a socket under the home folder, not `/var/run/docker.sock`, while `/var/run/docker.sock` answers as above. This is the case SDD § 4 RT-4 and ADR-0008 § Context describe |
| CP-492: a listing of "both images" is met today by images this change did not build | `curl --unix-socket /var/run/docker.sock http://d/images/json`, tags read | The store already holds `docker.io/selenium/standalone-chrome:latest` and `docker.io/selenium/standalone-firefox:latest` |
| Out of Scope, the setup instructions: the README names no build command or image today | `grep -n "build\|image\|Chrome\|Firefox\|docker" README.md` from the product root; `README.md:140-157`, § Running the tests | Base `5ab4ce12`: no line names a build command, an image, Chrome, Firefox or a container runtime. § Running the tests gives `uv sync --locked` and `uv run pytest tests/` only |

No rule pins output that renders a language-level fact, so the spec has no language-rendering rows. Every output pinned here (exit statuses, messages on standard error, image names) is product-chosen.

---

## Out of Scope

- **The setup instructions.** The README's setup text stays as it is, by the request's words: "The README's setup text stays as it is." FDR R-11, R-138, R-202, R-203 and R-204, and SDD § 6 `first-board` *Artifact*'s README lines, state instructions that name the container runtime and its socket, the build command, the rebuild that catches up with a vendor's release, and the step that makes a socket. The README does otherwise today: `README.md:140-157`, § Running the tests, gives `uv sync --locked` and `uv run pytest tests/` and nothing else. This is parked in `deferred_decisions.md` as a record gap, and the seed's `setup-text` station carries it.
- **The end-to-end harness.** Nothing here starts a browser, adds a browser fixture, or writes a release line, by the request's words: "Nothing here starts a browser, adds a browser fixture, or writes a release line." SDD § 4 TS-1 and ADR-0008 § Decision state how a run starts each browser from its image, reaches the tracker at `127.0.0.1`, reaches the runtime at the socket, fails a leg that cannot start, and prints one release line per browser. NFDR QC-76's harness clauses, QC-82, QC-86 and QC-88 bind that harness, and their walks of `tests/e2e/` read it and are written with it (NFDR § 9, "layer 6 is written … with the change that first builds what it checks"). This change adds nothing under `tests/e2e/`, so none of those walks is required of it. The product does otherwise today: `tests/e2e/` holds only `fetch_drivers.py`. This is parked in `deferred_decisions.md` as a record gap, and the seed's `browser-harness` station carries it.
- The project card's end-to-end line, and running `pytest tests/e2e/` at any gate. That is the `browser-harness` station's.
- Running the carried end-to-end tests through the browsers. That is the `carried-e2e-through-browsers` station's.
- The build's own report of which browser and driver release it installed. The release the end-to-end run names is the harness's (QC-82), and the request rules out a release line here.
- Removing images that a rebuild replaces from the runtime's store.
- Files that a build step copies into an image from the repository. CP-500's test reads the definitions' steps, not those files. The review CP-503 names reads them.
- A rebuild while an end-to-end run is under way. That run's image is the harness's concern (ADR-0008 § Consequences).
- Widening the house testing rule's end-to-end exception. That is shared core's to write (ADR-0008 § Consequences).
- Editing any product document. The NFDR's and the SDD's mentions of `tests/e2e/fetch_drivers.py` stay as written. QC-76's clause on it holds "while that file remains".
- Edge, in any image or leg (ADR-0008 § Decision).

---

## Locked Answers (the divergence record — self-review 2026-11-20)

- **Gap 1 — QC-39's base-tag test (e):** CP-501 states a layer-6 test the request does not name. NFDR QC-39's *verified by* requires "a test that reads each image build definition and fails on a base named with no tag, or by `latest` or another tag its publisher moves with every build (`stable`, `beta`, `dev`, `nightly`), and fails when it finds no build definition". This change adds the definitions that test reads, so the test binds this change.
- **Gap 2 — the three design-review readings (e):** CP-503 states the reviews that NFDR QC-87, QC-39 and QC-40 require at `development-design` for a change to a build definition or the build command. The request names none of them. Each record names this kind of change as the moment its review happens.
- **Gap 3 — the signature half of the failure (e):** The request's item 1 says a build that cannot pair a driver fails and keeps the previous image. It does not say the same of an unverifiable signature. NFDR QC-87 and ADR-0008 § Decision state both halves, and ADR-0008 § Consequences adds an unreachable repository or registry. CP-491 states all three, because each binds the build this change adds.
- **Gap 4 — where the command may not sit (e):** CP-498 keeps the build command out of `tests/e2e/`, and CP-499 keeps it, and the definitions, inside QC-1's parts. The request leaves placement to the design. NFDR QC-76's walk of `tests/e2e/` fails "on any call in `tests/e2e/` that builds an image". NFDR QC-1 says "No other top-level code part exists", and its root listing test fails on a new code-holding root folder. A placement that broke either would fail a check the records require.
- **Gap 5 — every `FROM`, written literally (b):** The request says "a base image named by an exact tag written in the file". CP-488 applies that to every `FROM` line, not only the first, because a later stage pulls its base just as the first does. It refuses a reference built from a build argument, because then the file does not hold the tag. It exempts a stage reference and `scratch`, because neither pulls an image. This is reversible, and it makes the check stricter.
- **Gap 6 — what "matching" means (b):** The request and QC-87 say "the matching driver" and "the driver of the same release". CP-490 reads Chrome's match as the same four-part version, which is the strictest reading of "the Chrome release installed". It picks the newest geckodriver that supports the installed Firefox, so that a later geckodriver fix is taken. When the match does not exist yet, the build fails and keeps the previous image, which the records already accept as the cost.
- **Gap 7 — one image fails, the other succeeds (b):** The request does not say what the one command does when only one build fails. CP-496 replaces each image on its own success and exits non-zero naming the failure. A vendor's outage on one browser then does not hold back the other browser's security release, which QC-40 says the operator meets by rebuilding. No image is lost either way, so the choice is reversible.
- **Gap 8 — the socket's failure, and `DOCKER_HOST`'s forms (b):** The request says the command reaches the runtime at the socket and says nothing of what happens when no runtime answers there. CP-495 makes the command fail without building, naming `DOCKER_HOST` and the path. That matches what FDR R-204 has the instructions say of the run, which reaches the runtime the same way. CP-494 accepts both `unix://<absolute path>` and a bare absolute path, because R-204 has the operator set `DOCKER_HOST` to "that socket's full path". Accepting both refuses nothing that wording allows. The harness must read `DOCKER_HOST` the same way, and the record-gap entry for the harness says so.
- **Gap 9 — the client's own context (b):** CP-494 states that the images land at the socket even when a client's chosen context names another runtime. The request implies this and does not say it. SDD § 4 RT-4 gives the reason: "A client that resolves its own context can build into a different runtime than the one the run reaches". The machine these checks run on is in exactly that state (Verified Claims). ADR-0008 § Consequences says the build runs "with the operator's own runtime client and home". That still holds: the client may be the operator's own and run with the operator's home, so long as it reaches the runtime at this socket.
- **Gap 10 — image names of tracker18's own (b):** The request's proof is that the listing "lists both images". The runtime here already holds `selenium/standalone-chrome:latest` and `selenium/standalone-firefox:latest` (Verified Claims), so a listing of a Chrome image and a Firefox image would prove nothing. CP-492 and CP-493 make the proof hold only for images this command built, by their own names and by a creation time after the command started. The names themselves are the design's.
- **Gap 11 — what the command may need (b):** The request does not say what the command needs installed. FDR R-138 has the instructions name "the one thing the suite needs beyond what setting up the tracker needs", the container runtime. So CP-497 keeps the command within uv, its locked environment, the system's tools and that runtime, and keeps the `dev` group as `test_pins.py` already holds it. A client that comes with the runtime's own install counts as part of the runtime, because Docker Desktop, OrbStack and Podman each ship their own.
- **Gap 12 — reading the six forms (b):** The request lists `[trusted=yes]` and `curl -k` as literal text. CP-500 reads them by what they do: an apt option list holding `trusted=yes` among other options, and `k` inside a `curl` short-option cluster. Either written another way turns the same check off and would pass a literal match. It reads a step as an instruction with its continuation lines and heredoc, and leaves comment lines out, so a comment that warns against a flag does not fail the test. It states QC-87's domain and calls the six forms its floor, so the list does not read as closed. This makes the check stricter, and it is reversible.
- **Gap 13 — `tests/e2e/` may be absent (b):** The request's proof is that `ls products/tracker18/tests/e2e` lists no driver fetch. Once `fetch_drivers.py` goes, the folder holds nothing, and a fresh clone has no empty folder. CP-504 accepts an absent folder as meeting the proof, and requires nothing to be added there to keep it.
- **Gap 14 — typed from the product root (b):** The request does not say where the command is typed. CP-493 has it typed from the product root, as SDD § 6's preamble has every suite command typed, and as the README's test commands already are.
- **Gap 15 — an amd64 reading at design (b):** CP-489 binds both architectures, as ADR-0008 does. Only an arm64 runtime is in reach of this change's checks, so CP-503 adds an amd64 reading to the design review instead of leaving it unread.
