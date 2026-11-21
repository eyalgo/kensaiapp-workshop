# Tech Lead instruction — 2026-11-20_browser-images: the two browser images, the one command that builds them, the checks on their build definitions, and the driver fetch taken out

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — `project.md` `Languages:` (step 1) — `<CORE>/doctrine/engineering/languages/python/README.md` opened, with `layout.md`, `quality_gates.md` and `conventions.md` read; JavaScript — `project.md` `Languages:` (step 1) — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, and no JavaScript file is touched; Shell — not declared on the card, resolved for the one bash file this change adds, as `change_design.md` logs it — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, with `toolchain.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md` and `testing.md` read
**Product root:** `products/tracker18` — every path below is relative to it.
**Scope:** add `images/` (two build definitions and the one command that builds them), add the layer-6 checks on the definitions and the Selenium import walk, and delete the driver fetch and its test. No tracker part changes.

---

## Project layout

```
products/tracker18/
  images/                              ← new folder (setup tooling for the suite; no Python in it)
    build.sh                           ← new, committed with mode 100755
    chrome/
      Dockerfile                       ← new
    firefox/
      Dockerfile                       ← new
  tests/
    architecture/
      test_image_definitions.py        ← new
      test_selenium_imports.py         ← new
      test_driver_fetch.py             ← deleted
    e2e/
      .gitkeep                         (stays)
      fetch_drivers.py                 ← deleted
  pyproject.toml, uv.lock              (unchanged — selenium==4.53.0 stays in the dev group and locked)
```

No parts table row covers `images/`: `docs/SDD.md` § 3 gives the image build no part, as it gives `tests/` none. Placement follows `change_design.md` §2 and its Architect Review Notes, *Placement*. `images/` holds no Python module, so QC-1's root listing test is unchanged. No `__init__.py` is created anywhere.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md`, or that lock what the input left implicit (each with its reason):

- **Task cut and order.** `change_design.md` §3 has three sub-jobs (A `images/`, B `tests/architecture/`, C `tests/e2e/`) and a parallel start. The plan cuts six tasks: the Chrome definition (1), the Firefox definition (2), the build command (3), the Selenium walk (4), the image-definition checks (5), the deletions (6). Reasons: A bundles three files with three different approaches and three different sets of runs, so it splits (atomicity); B's two modules are independent, so they split; B's committed-tree tests read A's definitions, so Task 5 goes after Tasks 1 and 2; and the Selenium walk (Task 4) goes before the deletion that retires the old walk (Task 6), so QC-74's and QC-19's Selenium clause is proved at every point of the sequence. The design's build sequence allowed this ordering ("After A: Sub-job B's committed-tree tests pass").
- **Behaviour locked — the two test modules have no red phase.** Each holds its own helpers, as the retiring `test_driver_fetch.py` does, so no production module is absent when its tests are written; and the committed-tree tests of Task 5 read definitions that Tasks 1 and 2 have landed by then. Tasks 4 and 5 are written in the already-green shape with a `Reason:` line, and the order is not bent to manufacture a red. The design's "red where they have a subject" has no subject outside the modules themselves.
- **Behaviour locked — Tasks 1 to 3 have no suite test.** `change_design.md` §5 and CP-498 rule out any test that builds an image or runs the command, and what a definition installs and matches is true only on the day of a build. Each task is written in the review-verified shape. The runs D1 to D14 of design §5 are its criteria, and the developer records each run's output in Developer Review Notes. Tasks 1 and 2 carry the definition's checkable properties (no forbidden step, a dated tag, one image-name line) as criteria too, because Task 5's tests will read them later.
- **Hints carried in `What to build:`, not under `#### Implement`.** `#### Implement` for the review-verified shape is the exact marker and nothing more (§ Implement section rules), so the §4 hints for Tasks 1 to 3 sit in a `Hint:` paragraph of each task's `What to build:`. None was dropped; the long §4 rows are cut to the approach in each case, and the digests, URLs and message words are the design's and `change_text.md`'s, not restated beyond what the approach needs.
- **Behaviours added to Task 5 (implied by §3 and §4, absent from §5):** `test_the_finder_reads_each_definition_name_form` and `test_the_finder_skips_the_folders_it_is_told_to_skip` (the finder's rule is in §4 and nothing proves it); `test_a_forbidden_flag_on_a_comment_line_inside_a_continuation_is_dropped` and `test_a_forbidden_flag_on_a_comment_line_inside_a_heredoc_body_is_a_finding` (the two opposite readings of a `#` line, §4 and Architect Review Notes, *CP-500, what counts as a step*); `test_a_heredoc_body_closed_by_a_tab_indented_word_ends_at_that_line` (the `<<-` form in §4); `test_a_curl_without_k_in_its_short_options_passes` and `test_a_k_option_on_another_command_is_no_curl_k` (CP-500's cluster rule must not over-fire: `curl -fsSL` passes, and `-k` after `&&` belongs to the next command); `test_a_long_option_holding_k_is_no_curl_k` (`--keepalive-time` is not a cluster). Each exercises a boundary the developer would otherwise hit unguided.
- **Gate command not re-run.** `change_spec.md` § Verified Claims ran the card's `Test command:` at the base: exit 0, 3521 passed, 2 skipped, in 788 s. It runs the suite and the spec measured it, so no divergence in the command is found and none is logged. Per-task gates name that command once, and a narrower pytest run for the red-and-green loop.
- **Not planned, records the design already carries.** Two sentences in product records go false when this change lands (below, *Owed outside this change's reach*). Neither contradicts a record in a way that holds the plan, so neither is a records defect.
- **Every published string comes from `change_text.md`.** `change_design.md` says `Publishes text: yes`. The build command's messages and the words each build prints when it cannot pair its browser with a driver are written by the Content Editor into `change_text.md` before implementation, and the developer writes no string of that kind. A string that cannot be placed as written goes in Developer Review Notes, not reworded (`<CORE>/roles/CROSS_ROLE.md` § 2).

## Corrections owed while there

- Owed outside this change's reach: `docs/nfdr.md` § 1.1, QC-1 — QC-1 lists what the product root holds and names `.behave/` as test code outside both units. After this change the root also holds `images/`, which QC-1 does not name → QC-1 should also say that the root holds `images/`, the two image build definitions and the bash command that builds them, setup tooling for the end-to-end suite, outside both units and no part of the tracker.
- Owed outside this change's reach: `docs/SDD.md` § 3, *The units* — the paragraph places `main.py`, `errors.py`, `pyproject.toml`, `uv.lock` and `tests/` in the root unit's frame and says the card's `Languages:` line reads `Python, JavaScript` for the units table and the card to agree. After this change the product also holds `images/` and one bash file, which neither the frame nor `Languages:` names → § 3 should place `images/` in the root unit's frame and say whether its bash command makes the card name `Shell`.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files | grep -iE '(^|/)(\\.github|\\.gitlab-ci|\\.circleci|azure-pipelines|Jenkinsfile|\\.travis|bitbucket-pipelines|\\.buildkite|appveyor|\\.drone)' listed no file in the change worktree; products/tracker18/docs/nfdr.md § 8 says the repository tracks no CI configuration"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

---

### Task 1: The Chrome image definition (`images/chrome/Dockerfile`)

**Dependencies:** None

**What to build:** the build definition for the image `tracker18-chrome:e2e`. It starts from the shared base, installs Google's signed `google-chrome-stable`, fetches the chromedriver of the same four-part version, and fails its own step when the two differ. Every string it prints is `change_text.md`'s.

Hint (`change_design.md` §4):
- **Base, the same in both definitions:** `FROM debian:trixie-20261104-slim@sha256:a72b4433de1cf7d6bae0c4cee74d0547f58601a643b3375f070c51600d63b6b2`, the multi-architecture index digest, with no `--platform`, so each build takes the runtime's own architecture (CP-489). The one image-name comment line, `# tracker18-image: tracker18-chrome:e2e`, sits in the file, and it is the only place the name is written.
- **What both builders parse:** no `# syntax=` line and no heredoc `RUN`; a plain `RUN` chained with `&&` and continued with `\`. Every `RUN` ends at its first failing command, and a check that finds a mismatch prints what it found and exits non-zero, so the engine never tags the image (CP-491). Fetch with `curl` options that fail on an HTTP error and never `-k` or `--insecure`, each short option in its own cluster without `k` (`curl -fsSL`). `ca-certificates`, `curl` and `unzip` come from Debian's own signed repository first.
- **Key and source:** fetch Google's key from `https://dl.google.com/linux/linux_signing_key.pub` over HTTPS and save it as an ASCII-armoured `.asc` under `/etc/apt/keyrings/`; apt reads that form under `signed-by=`, so the image needs no `gpg`. The source line names that key and no trust option; the source is `https://dl.google.com/linux/chrome/deb/ stable main`.
- **Version and driver:** read the installed version from the package (`dpkg-query`), dropping the Debian revision after the last `-`. Fetch Chrome for Testing's chromedriver for that exact version from `https://storage.googleapis.com/chrome-for-testing-public/<version>/<platform>/chromedriver-<platform>.zip`, with `<platform>` `linux64` for amd64 and `linux-arm64` for arm64, both read from `dpkg --print-architecture`; any other architecture fails the build with a message naming it. A version Chrome for Testing has not published answers 404 and the failing fetch fails the build (CP-490). After the install, the version `chromedriver --version` reports must equal Chrome's, all four parts, or the step fails printing both. Put the driver on the `PATH`, such as `/usr/local/bin/`.
- **What it does not set:** no `CMD`, `ENTRYPOINT`, `USER` or exposed port (`deferred_decisions.md`, the harness entry).

#### Deliverables verified by review (no test asserts these — the gate is the diff and the recorded runs)

- `images/chrome/Dockerfile` has one `FROM` line reading the base above, with its tag and digest written literally and no `$` in it — read against CP-488 and CP-489; Task 5's test reads it later.
- It holds exactly one line of the form `# tracker18-image: tracker18-chrome:e2e` — read against CP-492 and the design's *The image-name line*.
- No step holds `--allow-unauthenticated`, `--nogpgcheck`, `--no-check-certificate`, `--insecure`, `trusted=yes` in an option list, or `curl` with `k` in a short-option cluster — read against CP-500, and `grep -nE 'allow-unauthenticated|nogpgcheck|no-check-certificate|insecure|trusted=yes' images/chrome/Dockerfile` prints nothing.
- The Chrome install is from Google's repository with `signed-by` set to the saved key, and the definition holds no account, password, token or key other than that public signing key — CP-489, CP-507.
- The driver is fetched by the installed package's exact version and a mismatch fails the step — shown by run D9 (a never-published version fails on the 404 and the name keeps its earlier ID) and run D8 (a source line naming Mozilla's key in place of Google's fails at apt's signature check and the name keeps its earlier ID), each on a temporary copy of the definition built through Task 3's command, outputs recorded in Developer Review Notes.
- The definition sets no `CMD`, `ENTRYPOINT`, `USER` or exposed port — read against `deferred_decisions.md`.
- `git ls-files images/chrome/Dockerfile` lists it, and `git check-ignore -v images/chrome/Dockerfile` reports nothing — CP-487, run D13.

#### Implement

Verified by review — no test.

#### Verification gate

Run `(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/` from the change worktree's root.

Pass criteria: every criterion above is met on reading the diff, with runs D8 and D9 recorded once Task 3's command exists; the full suite has no new failures.

---

### Task 2: The Firefox image definition (`images/firefox/Dockerfile`)

**Dependencies:** None

**What to build:** the build definition for the image `tracker18-firefox:e2e`. It starts from the same base as Task 1, installs Mozilla's signed `firefox` as the release build, fetches the newest geckodriver whose published support covers the installed major version, and fails its own step when none qualifies or the fetched driver does not name the chosen version. Every string it prints is `change_text.md`'s.

Hint (`change_design.md` §4):
- **Base and general form:** exactly as Task 1's hint — the same `FROM` line, no `--platform`, no `# syntax=`, no heredoc `RUN`, every `RUN` ending at its first failing command, `curl -fsSL`-style fetches, tools from Debian's own repository first, the architecture read with `dpkg --print-architecture` (`amd64` to `linux64`, `arm64` to `linux-aarch64`, anything else failing with a message naming it), and no `CMD`, `ENTRYPOINT`, `USER` or exposed port. The image-name line is `# tracker18-image: tracker18-firefox:e2e`.
- **Key and source:** Mozilla's key is `https://packages.mozilla.org/apt/repo-signing-key.gpg`, which is ASCII-armoured despite its name, saved under `/etc/apt/keyrings/`; the source line is `https://packages.mozilla.org/apt mozilla main`. Add a preferences file pinning origin `packages.mozilla.org` at priority 1000, as Mozilla's own instructions give, so `firefox` is Mozilla's release build.
- **The major version** comes from `dpkg-query`, such as `160` from `160.0.1~build1`.
- **"Published support" is Mozilla's geckodriver support table** at `https://firefox-source-docs.mozilla.org/testing/geckodriver/Support.html`. Each row gives a geckodriver version, a minimum Firefox written like `115 ESR` (its leading number counts) and a maximum, where `n/a` means no upper bound. Take the highest geckodriver version whose minimum is at most the installed major and whose maximum is `n/a` or at least that major. When no row qualifies, the build fails, naming the Firefox version (CP-490). This is format parsing of an HTML table; the slim image's own `sed`, `grep` and `mawk` are enough, or a parser installed from Debian's signed repository. Which one is the developer's call.
- **The driver** is `https://github.com/mozilla/geckodriver/releases/download/v<version>/geckodriver-v<version>-<platform>.tar.gz`, fetched with no token (CP-507). After the install, `geckodriver --version` must name the chosen version, or the step fails.

#### Deliverables verified by review (no test asserts these — the gate is the diff and the recorded runs)

- `images/firefox/Dockerfile` has one `FROM` line reading the same base as Task 1, written literally with tag and digest and no `$` — CP-488, CP-489.
- It holds exactly one line of the form `# tracker18-image: tracker18-firefox:e2e`, and the name differs from Task 1's — CP-492.
- No step holds a form of CP-500's six, and the `grep -nE` of Task 1's criterion over this file prints nothing.
- The Firefox install is from Mozilla's repository with `signed-by` set to the saved key and the priority pin present, and the definition holds no credential other than that public key — CP-489, CP-507.
- The build fails and names the Firefox version when no support-table row qualifies, and when `geckodriver --version` does not name the chosen version — read against CP-490.
- The geckodriver chosen for the installed Firefox, and that version's presence in the built image, are shown by run D1 (below, Task 3), output recorded in Developer Review Notes.
- `git ls-files images/firefox/Dockerfile` lists it, and `git check-ignore -v images/firefox/Dockerfile` reports nothing — CP-487, run D13.
- `images/` holds exactly two definitions, one for Chrome and one for Firefox, and none for Edge — CP-487.

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's `Test command:` as in Task 1.

Pass criteria: every criterion above is met on reading the diff, with run D1 recorded once Task 3's command exists; the full suite has no new failures.

---

### Task 3: The build command (`images/build.sh`)

**Dependencies:** Task 1, Task 2

**What to build:** one bash command, run with no arguments from any working directory, that finds every `images/*/Dockerfile` beside itself, builds each through the Docker Engine API over the one socket `DOCKER_HOST` names (or `/var/run/docker.sock`), judges each build by whether the image's name now names a new image ID, attempts every definition even after one fails, and exits 0 only when every definition found was built. It holds no image name, base or install step. Every message it prints is `change_text.md`'s.

Hint (`change_design.md` §4):
- **Form (shell packet):** `#!/usr/bin/env bash`, a header block with `# Version: 1.0.0`, `# WHY THIS EXISTS` and `# USAGE`, then `set -euo pipefail`; bash 3.2 at most and BSD-portable flags; mode `100755`; `die` sends a message prefixed with the command's own name to stderr and exits 1.
- **Definitions:** the glob `images/*/Dockerfile` resolved from the script's own folder (`dirname "$0"`), never from the working directory. Finding none exits 1 before anything is built. A definition with no image-name line, or more than one, counts as not built.
- **The socket (CP-494, CP-495):** `DOCKER_HOST` unset or empty means `/var/run/docker.sock`; `unix://` followed by an absolute path means that path; an absolute path alone means itself; any other value exits 1 naming `DOCKER_HOST` and its value.
- **`curl` is the one collaborator** and is reached through an override variable, as the shell packet's collaborator rule asks. Every call passes `--disable` first, then `--noproxy '*'` and `--unix-socket <path>`, with a placeholder host in the URL.
- **Is a runtime there:** `GET /_ping`, bounded by `--connect-timeout` and `--max-time` to well under CP-495's 30 seconds in total. Anything but a body of `OK` exits 1 naming `DOCKER_HOST` and the path.
- **Each build, one after the other:** (1) read the image ID the name names now from `GET /images/<name>/json`, where a 404 means none. (2) `POST /build?t=<name>&nocache=1&rm=1&forcerm=1` with `Content-Type: application/x-tar`; the body is a tar of that definition alone, named `Dockerfile` at the tar's root, with `COPYFILE_DISABLE=1` set for the tar call. Send no registry-auth header (CP-507). `nocache` is load-bearing: a cached layer would keep yesterday's browser (CP-489). (3) Keep the response stream in a temporary file under one `mktemp -d` folder removed by a trap on exit; how much of it to show as progress is the developer's choice. (4) The verdict is not read from the stream: read the name's image ID again, and the build succeeded only when that ID exists and differs from the one in (1). On failure print the stream's last `"error"` text to stderr with the image's name.
- **The end:** attempt every definition even after one fails (CP-496). Exit 0 when all were built; otherwise exit 1, naming each image not built. The command calls no `docker`, `podman` or other runtime client and reads no `DOCKER_CONTEXT`, `DOCKER_CONFIG` or `CONTAINER_HOST`.

#### Deliverables verified by review (no test asserts these — the gate is the diff and the recorded runs)

Each run is a hand run, never a test (CP-498, NFDR QC-87). "A temporary copy" is `images/` copied into a `mktemp -d` folder with planted definitions under names such as `tracker18-demo-a:e2e`, run as `<copy>/images/build.sh`, its demo images removed afterwards through `DELETE /images/<name>` on the same socket; each listing is `curl --unix-socket <socket> http://d/images/json`. The output of each run is recorded in Developer Review Notes.

- `images/build.sh` is tracked with mode `100755` and `bash -n images/build.sh` exits 0 — `git ls-files -s images/build.sh`; run D11.
- It names `bash`, `curl`, `tar`, `mktemp` and text tools only, and none of `docker`, `podman`, `uv` or `python`; it reads `DOCKER_HOST` and no other client setting — read against CP-497, CP-494; run D11.
- D1 — the time is recorded, then `images/build.sh` is run from the product root with the network on and `DOCKER_HOST` not set: exit 0, both committed names listed with `Created` later than the recorded time, the stream showing Chrome's package version equal to the chromedriver version and the geckodriver version chosen, and no auth header sent (CP-493, CP-489, CP-490, CP-492, CP-507). Run once more with `DOCKER_HOST=` (empty), which is read as not set.
- D2 — the machine's Docker client selects a context naming another socket (recorded with D1), and D1's images are in the store at `/var/run/docker.sock` (CP-494).
- D3 — a temporary copy with `DOCKER_HOST=unix:///var/run/docker.sock`, then with `DOCKER_HOST=/var/run/docker.sock`: each exits 0 and the demo image is listed with a new ID each time (CP-494).
- D4 — `DOCKER_HOST` naming a path in an empty `mktemp -d` folder: exit 1, stderr names `DOCKER_HOST` and that path, and the listing is unchanged (CP-495).
- D5 — `DOCKER_HOST` naming a socket that accepts every connection and never answers, held open by a one-line listener the developer starts by hand, timed with `time`: exit 1 within 30 seconds, stderr names `DOCKER_HOST` and the path, nothing built (CP-495).
- D6 — `DOCKER_HOST=tcp://127.0.0.1:2375`, and once `DOCKER_HOST=unix://relative.sock`: each exits 1, stderr names `DOCKER_HOST` and its value, nothing built (CP-495).
- D7 — a temporary copy holding one passing demo definition and one whose `RUN` fails, the failing one's name already built once, and once more with a definition holding no image-name line: exit 1, the passing name has a new ID, the failing name keeps its old ID, stderr names each image not built (CP-496, CP-491).
- D10 — a temporary copy of a definition whose vendor source names a host under `.invalid`: the build fails and the name keeps its earlier ID (CP-491, the unreachable-source case).
- D12 — the card's `Test command:` run with `DOCKER_HOST` set to a path in a `mktemp -d` folder where nothing listens exits 0 (CP-498).
- D13 — `git ls-files images/` from the product root lists `images/build.sh` and the two definitions, and no definition is ignored (CP-487).
- The command holds no image name, tag, base or install step: `grep -nE 'tracker18-(chrome|firefox)|debian|google-chrome|firefox' images/build.sh` prints nothing outside comments — CP-508, NFDR QC-74.
- The command contains no account, password, token or key and asks the operator for none — CP-507.
- Every string the command prints is a string of `change_text.md`, verbatim.

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's `Test command:` as in Task 1, and make each hand run listed above (D1 to D7, D10 to D13), recording its output.

Pass criteria: every criterion above is met on reading the diff and the recorded runs; the full suite has no new failures, and no test builds, pulls or starts an image.

---

### Task 4: The Selenium import walk (`tests/architecture/test_selenium_imports.py`)

**Dependencies:** None

**What to build:** a layer-6 module holding the AST walk that fails on any module importing `selenium`, with its allowance now `tests/e2e/`: a module under `tests/e2e/` may import it, and no other may. It carries over the shape of the walk in `tests/architecture/test_driver_fetch.py`: every module under the product root, `tests/` and `.behave/` included, skipping `.venv` at the root and in `.behave/` and every `__pycache__`, and failing when it reads no module. The module opens with a docstring naming what it checks, in the form `tests/architecture/` test modules use: SRS NFR-11, AC-2 and C-8 and NFDR QC-74, QC-19 and QC-76. It names no deleted script and no old product; the string `fetch_drivers` appears nowhere in it, so `grep -rl fetch_drivers . --include='*.py'` prints nothing (CP-504). It reads files and plants trees under `tmp_path`, touches no network and starts no process.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_selenium_imports.py`)

- `test_no_module_but_one_under_the_end_to_end_folder_imports_selenium` — layer 6 Architecture — fakes: none — the committed tree gives no finding.
- `test_a_planted_selenium_import_outside_the_end_to_end_folder_is_found` — layer 6 Architecture — fakes: none (planted trees under `tmp_path`) — parametrised: `import selenium` under `domain/`; `from selenium.webdriver import Chrome` and `import selenium.webdriver` under `tests/unit/`; `import selenium` in a `.behave/` step module. Each gives one finding that names the planting module.
- `test_a_selenium_import_under_the_end_to_end_folder_is_allowed` — layer 6 Architecture — fakes: none — `import selenium` in `tests/e2e/harness.py` gives no finding.
- `test_a_module_that_only_names_selenium_in_a_string_is_no_importer` — layer 6 Architecture — fakes: none — a string constant and `import seleniumx` give no finding.
- `test_the_virtual_environments_and_compiled_folders_are_not_read` — layer 6 Architecture — fakes: none — `.venv`, `.behave/.venv` and `__pycache__` holding `import selenium` give no finding.
- `test_the_walk_fails_when_it_reads_no_module` — layer 6 Architecture — fakes: none — a tree with no module raises the walk's own no-module failure.

#### Implement

Tests cannot go red.

Reason: the walk's helpers live in the test module itself, as the retiring `test_driver_fetch.py` holds its own, so no production module is absent when its tests are written; and the committed tree already satisfies the walk, because `tests/e2e/fetch_drivers.py`, the one module that imports `selenium`, sits under the folder the new allowance names.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_selenium_imports.py` for the loop, then the card's `Test command:` as in Task 1.

Pass criteria: this module's tests pass, the module is formatted and lint-clean under the card's `ruff` commands, and there are no new failures elsewhere.

---

### Task 5: The checks on the image build definitions (`tests/architecture/test_image_definitions.py`)

**Dependencies:** Task 1, Task 2

**What to build:** a layer-6 module that reads the product's build definitions from disk and checks three things: QC-87's forbidden steps, QC-39's base tags, and the one-image-name-line rule. Each check is shown failing on planted trees under `tmp_path`, and a tree with no definition fails each. Its helpers live in the module, as `test_driver_fetch.py`'s do. It opens with a docstring naming what it checks: SRS NFR-11, AC-2, C-8 and C-2, and NFDR QC-87, QC-39 and QC-74. It names no deleted script and no old product. No test reads the network, starts a process or names the home folder; a definition is a file only, so no test builds or starts an image (CP-498, NFDR QC-87).

Hint (`change_design.md` §4):
- **Finder:** walk the root given, defaulting to the product root, skipping `.venv` at the root and in `.behave/`, `.git`, and any `__pycache__`, `.mypy_cache`, `.ruff_cache` or `.pytest_cache`. A definition is a file named `Dockerfile` or `Containerfile`, or one with a `.Dockerfile`/`.Containerfile` suffix or a `Dockerfile.`/`Containerfile.` prefix, compared case-insensitively. The finder asserts it found at least one, as `SourceWalk.modules` does in `tests/conftest.py`, so every check fails on a tree with none (CP-502).
- **Step reader:** line by line. Outside a heredoc body, a line whose first non-blank character is `#` is a comment: dropped, and inside a continuation skipped, as the engine skips it. A line ending in `\` joins the next. An instruction line holding `<<WORD`, `<<-WORD`, `<<"WORD"` or `<<'WORD'` takes the following lines into the same step, `#` lines included, up to a line that is `WORD` (leading tabs dropped for `<<-`). Each step keeps its definition's path and its first line number for the failure message.
- **QC-87 forms (CP-500):** the four flags as plain substrings. `trusted=yes` as a token inside any `[` … `]` option list, by a regular expression. Each `curl` invocation runs from the word `curl` to the next `&&`, `||`, `;` or `|`, and fails on a token that is one dash then letters including `k`. The added forms, compared case-insensitively, are `--allow-insecure-repositories`, `AllowInsecureRepositories`, `AllowUnauthenticated` and a deb822 `Trusted: yes` field.
- **QC-39 `FROM` reading (CP-501):** the keyword is matched case-insensitively. Tokens starting `--` are skipped and the next token is the reference. Stage names from `AS <name>` are collected as the file is read, so a reference to an earlier stage, or `scratch`, is not a base. A reference holding `$` is refused. For the tag, drop any `@<digest>`, then take the part after the last `/`; its text after the last `:` is the tag, and none means refused. The refused tags, compared case-insensitively, are `latest`, `stable`, `beta`, `dev`, `nightly`, `testing`, `unstable`, `sid`, `edge`, `canary` and `rolling`.
- **Image-name check (CP-492):** a regular expression for the image-name line. Every planted tree is written under `tmp_path`, and the finder is handed that root.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_image_definitions.py`)

Committed tree (CP-500, CP-501, CP-487, CP-492):
- `test_no_committed_definition_holds_a_forbidden_step` — layer 6 Architecture — fakes: none — the committed tree gives no finding.
- `test_no_committed_from_line_is_refused` — layer 6 Architecture — fakes: none — the committed tree gives no finding.
- `test_exactly_two_definitions_are_committed` — layer 6 Architecture — fakes: none — the finder returns two, `images/chrome/Dockerfile` and `images/firefox/Dockerfile`.
- `test_each_definition_holds_exactly_one_image_name_line` — layer 6 Architecture — fakes: none — and the two names differ.
- `test_each_image_name_has_a_tag_a_tracker18_repository_part_and_no_slash` — layer 6 Architecture — fakes: none — each repository part holds `tracker18` and no `/`.

Finder:
- `test_the_finder_reads_each_definition_name_form` — layer 6 Architecture — fakes: none — `Dockerfile`, `Containerfile`, `x.Dockerfile`, `x.Containerfile`, `Dockerfile.x`, `Containerfile.x` and a lower-case `dockerfile` are each found.
- `test_the_finder_skips_the_folders_it_is_told_to_skip` — layer 6 Architecture — fakes: none — a definition under `.venv`, `.behave/.venv`, `.git` and `__pycache__` is not found.

Planted failures, CP-500 (CP-502) — each failing and naming the definition and the step's line:
- `test_a_planted_forbidden_flag_is_found` — layer 6 Architecture — fakes: none — parametrised: `--allow-unauthenticated`, `--nogpgcheck`, `--no-check-certificate`, `--insecure`; `[trusted=yes]`, `[arch=arm64 trusted=yes]` and `[ trusted=yes ]`; `curl -k` and `curl -fsSLk https://example.invalid/x`; the three Examples' lines of the spec, verbatim; a form on a continuation line; a form inside a heredoc body; and each of the four added forms.
- `test_a_forbidden_flag_on_a_comment_line_is_no_finding` — layer 6 Architecture — fakes: none — a definition whose only `--insecure` is on a comment line passes.
- `test_a_forbidden_flag_on_a_comment_line_inside_a_continuation_is_dropped` — layer 6 Architecture — fakes: none — passes.
- `test_a_forbidden_flag_on_a_comment_line_inside_a_heredoc_body_is_a_finding` — layer 6 Architecture — fakes: none — fails, naming the step.
- `test_a_heredoc_body_closed_by_a_tab_indented_word_ends_at_that_line` — layer 6 Architecture — fakes: none — a `<<-WORD` body ends at a tab-indented `WORD`, and a flag after it is judged as its own step.
- `test_a_curl_without_k_in_its_short_options_passes` — layer 6 Architecture — fakes: none — `curl -fsSL https://example.invalid/x` is no finding.
- `test_a_k_option_on_another_command_is_no_curl_k` — layer 6 Architecture — fakes: none — `curl -fsSL u && tar -xzk` is no finding.
- `test_a_long_option_holding_k_is_no_curl_k` — layer 6 Architecture — fakes: none — `curl --keepalive-time 5 u` is no finding.
- `test_a_clean_planted_definition_passes_every_check` — layer 6 Architecture — fakes: none — a definition with one tagged `FROM`, one image-name line and no forbidden step gives no finding from any check.

Planted failures, CP-501 (CP-502) — each failing and naming the definition and the line:
- `test_a_planted_refused_from_line_is_found` — layer 6 Architecture — fakes: none — parametrised: `FROM debian`; `FROM debian:latest`; `FROM selenium/standalone-chrome:stable`; `:beta`; `:dev`; `FROM firefox:nightly`; `FROM ${BASE}`; `ARG BASE=debian:13.7-slim` then `FROM ${BASE}`; `FROM $BASE`; a digest with no tag; `FROM localhost:5000/debian`, where the port's colon is no tag; `from debian:latest` in lower case; and each of the added refused tags.
- `test_a_planted_unrefused_from_line_passes` — layer 6 Architecture — fakes: none — parametrised: `FROM selenium/standalone-chrome:4.52.0-20261101`; `FROM debian:trixie-20261104-slim@sha256:<digest>`; `FROM localhost:5000/debian:13.7`; a dated tag `AS build-stage` then `FROM build-stage`; `FROM scratch`; and a `--platform=…` flag before a tagged reference.

Planted failures, image names (CP-492):
- `test_a_planted_bad_image_name_is_found` — layer 6 Architecture — fakes: none — parametrised: `someone/tracker18-chrome:e2e`; `chrome-images:e2e`; a name with no tag; a definition with no image-name line; a definition with two.
- `test_a_planted_good_image_name_passes` — layer 6 Architecture — fakes: none — `tracker18-chrome:e2e` passes.

Empty tree (CP-502):
- `test_a_tree_with_no_definition_fails_each_check` — layer 6 Architecture — fakes: none — a `tmp_path` tree holding no definition makes the CP-500 check, the CP-501 check and the image-name check each fail.

#### Implement

Tests cannot go red.

Reason: the finder, the step reader and the three checks are helpers inside this module, as the retiring `test_driver_fetch.py` holds its own, so no production module is absent when its tests are written; and its committed-tree tests read the two definitions that Tasks 1 and 2 land before this task.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_image_definitions.py` for the loop, then the card's `Test command:` as in Task 1.

Pass criteria: this module's tests pass; the module is formatted and lint-clean under the card's `ruff` commands; there are no new failures elsewhere, and `tests/architecture/test_shapes.py::test_the_top_level_parts_are_the_five_the_sdd_names` still passes.

---

### Task 6: Take out the driver fetch (`tests/e2e/fetch_drivers.py`, `tests/architecture/test_driver_fetch.py`)

**Dependencies:** None

**What to build:** delete `tests/e2e/fetch_drivers.py` and `tests/architecture/test_driver_fetch.py`. What the second stops proving is carried by Task 4: its walk that only the fetch imports `selenium`, re-proved with the allowance moved to `tests/e2e/`; its walk that no test imports or runs the fetch ends with the file (QC-76's last clause holds "while that file remains"). `tests/e2e/.gitkeep` stays, so the folder and the collection rule in `tests/conftest.py` keep their target. `selenium==4.53.0` stays in the `dev` group and locked; nothing in `pyproject.toml` or `uv.lock` changes.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `ls tests/e2e` from the product root lists no driver fetch; `.gitkeep` remains — CP-504.
- `grep -rl fetch_drivers . --include='*.py'` from the product root prints nothing — CP-504.
- `git diff "$(git merge-base main HEAD)" --stat -- pyproject.toml uv.lock` from the product root shows no file, and `uv lock --check` exits 0 from the product root — CP-505; `tests/architecture/test_pins.py` still passes.
- `git diff "$(git merge-base main HEAD)" --stat -- main.py domain application persistence web` from the product root shows no file — CP-506; the check is against the branch's merge base, never a pinned SHA, and it ends with the change.
- Task 4's module is present and its tests pass, so no Selenium import walk is left without a module — QC-74, QC-19.

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's `Test command:` as in Task 1, from the change worktree's root, and the criteria's commands above from the product root.

Pass criteria: every criterion above is met on reading the diff; the full suite has no new failures, and the card's `Test command:` exits 0.
