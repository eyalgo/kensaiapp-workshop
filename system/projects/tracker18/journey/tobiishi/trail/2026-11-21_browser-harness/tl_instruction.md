# Tech Lead instruction — browser-harness: the end-to-end browser harness, its checks and the card's end-to-end run

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, every concern file it routes read (toolchain, layout, quality gates, conventions, errors and logging, environment), with `testing_python.md` for its testing concern; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, and no JavaScript file changes, so its concern files were not read; Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, and no shell file changes, so its concern files were not read
**Product root:** `products/tracker18` — every path below is relative to it, except the project card, `system/projects/tracker18/project.md`, which is written from the instance root.
**Scope:** The product's test tree gains its end-to-end harness under `tests/e2e/` (nine harness modules, the end-to-end `conftest.py`, one smoke test), the harness's own tests at layers 1 and 2, four layer-6 walks over `tests/e2e/` with one shared walk reader, two docstring corrections, and the card's `Test command:` ending again with the end-to-end run. Nothing in the tracker changes: `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` and `images/` stay as they are.

---

## Project layout

```
products/tracker18/
  tests/
    conftest.py                          ← modified (pytester turned on in Task 3; end_to_end_walk_of in Task 11)
    e2e/
      .gitkeep                           ← delete (Task 1, the first task to put a module here)
      failures.py                        ← new (Task 1)
      way_across.py                      ← new (Task 2)
      releases.py                        ← new (Task 3)
      pages.py                           ← new (Task 4)
      runtime.py                         ← new (Task 5)
      tracker.py                         ← new (Task 6)
      tracker_child.py                   ← new (Task 6)
      containers.py                      ← new (Task 7)
      drivers.py                         ← new (Task 8)
      legs.py                            ← new (Task 9)
      conftest.py                        ← new (Task 10)
      test_smoke.py                      ← new (Task 10)
    unit/
      test_e2e_failures.py               ← new (Task 1)
      test_e2e_releases.py               ← new (Task 3)
      test_e2e_pages.py                  ← new (Task 4)
      test_e2e_runtime.py                ← new (Task 5)
      test_e2e_containers.py             ← new (Task 7)
      test_e2e_legs.py                   ← new (Task 9)
    integration/
      test_e2e_way_across.py             ← new (Task 2)
      test_e2e_release_lines.py          ← new (Task 3)
      test_e2e_engine.py                 ← new (Task 5)
      test_e2e_tracker.py                ← new (Task 6)
      test_e2e_without_runtime.py        ← new (Task 10)
      test_e2e_collection.py             ← new (Task 16)
    architecture/
      test_e2e_walk_reader.py            ← new (Task 11)
      test_e2e_page_address.py           ← new (Task 12)
      test_e2e_runtime_socket.py         ← new (Task 13)
      test_e2e_no_skip.py                ← new (Task 14)
      test_e2e_no_fetch.py               ← new (Task 15)
      test_selenium_imports.py           ← modified (docstring only, Task 17)
      test_image_definitions.py          ← modified (docstring only, Task 17)
system/projects/tracker18/project.md     ← modified (Task 18, `Test command:` only)
```

`docs/SDD.md` § 3's parts table has no part that owns test code, so placement follows `change_design.md` §2 and NFDR § 9's layer-5 and layer-6 rows. No import of `docs/nfdr.md` § 1.2 needs allowing: the harness imports `main` only in `tracker_child.py` and `errors` for its failure base. The suite carries no `__init__.py`, so a new test module takes a basename no other test module has, and the harness modules import each other and are imported by tests as `tests.e2e.<module>`, the way `tests/architecture/test_contract_fakes.py` already imports `tests.conftest`.

**What every module under `tests/e2e/` meets, because the walks and sweeps below read it** (the walks themselves are Tasks 11 to 15; the standing ones read every file already):

- **A literal is a literal wherever it sits.** The walks read the syntax tree, so a docstring and an f-string head are string literals too. No string under `tests/e2e/`, a docstring included, begins `http://` or `https://` with a host other than `127.0.0.1`; ends `.sock` other than as `/var/run/docker.sock`; begins `unix://` with anything after it (the prefix a reader of `DOCKER_HOST` matches is a constant that is exactly `unix://`); names `/build` or the pull path of the Engine API; or names `fetch_drivers` as a file name.
- **The pointer test (`tests/architecture/test_trace.py`) reads every docstring and comment.** None writes the path of a file that does not exist, and none cites a change-spec number (`CP-…`), because the sweep refuses that form; cite SRS, NFDR and ADR identifiers instead. Every new test module's docstring names an SRS requirement or acceptance criterion: the layer-5 harness's are NFR-11 and AC-2, with NFDR QC-74 and the QC the module checks, as `tests/architecture/test_selenium_imports.py` writes them.
- **The standing walks.** No module changes `sys.path` or loads a module from a file path (QC-72), none but `tests/e2e/` imports `selenium` (QC-74, QC-19), and no harness class defines a method named like a contract method of `application/contracts.py` (`save`, `now`), as `tests/architecture/test_contract_fakes.py` reads it. Every new file under `tests/` also passes `check_test_isolation.py` when it is staged: no test names a path under the home or looks the home up.
- **The Python packet's collaborator rule.** A unit is handed everything it reaches the world through; the one place a concrete one is built is `tests/e2e/conftest.py` (Task 10). A function taking more than two collaborators takes them keyword-only, with no default; a plain value such as the 30-second bound may carry one. Failures derive from `errors.py`'s one base. Test-tree modules carry no `__version__`. Each unit test hands in `create_autospec(<class>, spec_set=True, instance=True)` for a class and `create_autospec(<function>)` for a function, never a bare `Mock`, and no test monkeypatches the module it checks.
- **Messages are the Content Editor's.** Every string a harness failure publishes, and each release line, comes verbatim from `change_text.md`, which the chain writes before the developer starts. A test asserts the facts a rule says a message names (a value, a path, an image name, `DOCKER_HOST`, `safaridriver --enable`), never the rest of the sentence.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Reordered — the `pytester` turn-on moves to Task 3.** The design puts it in Sub-job J, after the harness. Sub-job F's own test (`test_e2e_release_lines.py`) and Sub-job I's (`test_e2e_without_runtime.py`) use the `pytester` fixture and are written with their sub-jobs, before J, so under the design's order they could not pass. Task 3 turns it on in `tests/conftest.py`, beside its first user, and the conftest docstring correction rides that task and Task 11.
- **Task split — Sub-job I into Tasks 9 and 10.** `legs.py` (pure logic over handed-in collaborators, layer 1) and the composition root with the smoke test (`conftest.py`, `test_smoke.py`, layer 5, plus the layer-2 run without a runtime) are different responsibilities with different tests.
- **Task split — Sub-job J into Tasks 11 to 17.** The reader, each of the four walks, the collection test and the two docstrings are separate responsibilities. The four walks share only the reader (Task 11), so each depends on it and on nothing else.
- **Behaviour added — the walk reader gets tests of its own (Task 11, `test_e2e_walk_reader.py`).** The design tests the reader only through the four walks' empty-folder cases (CP-737). The reader is the one new piece of logic in a shared file, and `tests/architecture/test_source_walk.py` already shows the shape for the other reader. Its tests pin: every module under the folder of the root given, `__pycache__` skipped, a failure on a folder with no module or no folder, and the product as the default root.
- **Behaviours added from the design's own words, absent from §5.**
  - Task 1: `NoImageName` names the definition and `TrackerDidNotStart` carries what the child wrote; §3 states both, §5 tests neither.
  - Task 2: the way across closes its listener when the block exits (§3 states it).
  - Task 3: a second in-process run starts with no lines (§4's hint states it).
  - Task 5: a socket path over the platform's `AF_UNIX` cap raises `NoRuntime` (§4's hint states it); a successful request returns the status, the body and the JSON payload sent.
  - Task 7: `listed_forms` order; an image whose `RepoTags` is null is passed over (the runtimes list an untagged image that way, and `find_image` must not fail on it); the create request publishes the driver port on loopback only.
  - Task 9: a failing body still closes the session and removes the container; `DrivenBrowser.page_opened` judges the report against the address it opened.
  - Tasks 12 to 15: each walk lets its allowed form through (a loopback start on port 0; `/var/run/docker.sock`; a Safari skip off macOS; a `Safari` call with a driver path) and fails on the f-string, `setattr` and `pytest.param(…, marks=…)` forms §4's hints name.
- **Hint carried in `What to build`, not `#### Implement` (Task 8).** Task 8 is the review-verified shape, whose `#### Implement` text is exact, so the design's §4 hint for Sub-job H sits under `What to build`. Nothing in it is dropped.
- **No layer-1 test of `Drivers` (Task 8), kept as the design has it.** A checked mock of Selenium's `Remote`, `Safari` or `Service` needs a Selenium type, and QC-19's walk forbids that import outside `tests/e2e/`. So the adapter's behaviours have no test of their own before the smoke run, and Task 8 states each as a deliverable with the criterion a reader checks it by, not as invented behaviours. Task 10's smoke run is where they are first exercised.
- **Already-green shape (Task 16).** The collection rule that `test_e2e_collection.py` holds already stands in `tests/conftest.py` (§5 calls the rule kept, not changed), so the test cannot go red; the `Reason:` line says so.
- **Behaviour locked — what the QC-88 walk calls `unix://` followed by anything.** The input left it implicit. The walk reads a string literal that *begins* `unix://` with more after it, so a message sentence that only mentions the form does not trip it, and the prefix constant in `runtime.py` is exactly `unix://`.
- **Behaviour locked — the `.gitkeep` goes.** §2 says it "may go once the folder holds modules". Task 1 deletes it, so the folder's contents are decided once and no later task leaves a stray placeholder.
- **Hints.** The design's §4 hints for Sub-jobs B, C, D, E, F, I and J, and the one for the Python packet's test-module rule, are carried into the tasks below; the J hint is split across Tasks 11 to 15 by walk. Sub-jobs A, G and K have none.

## Corrections owed while there

- `tests/conftest.py:1` — the module docstring says "Three duties for every test run"; this change gives the file two more (the `pytester` plugin turned on, and the `end_to_end_walk_of` fixture) → state them in the docstring. Rides Task 3 (the plugin) and Task 11 (the fixture), the two tasks that open this file.
- `tests/architecture/test_selenium_imports.py:3` and `tests/architecture/test_image_definitions.py:4` — each docstring says "each of the four browsers" → "each of the three browsers, Chrome, Firefox and Safari", and nothing else in either file changes. Rides Task 17.
- Owed outside this change's reach: `docs/nfdr.md` § 9, the bullet *The script has no layer 1 to 4 of its own*, its last sentence ("Whether any leg catches a parse error or runs green under that empty home has not been measured, because `tests/e2e/` holds no test yet and the card's `Test command:` does not run it (§ 10).") — this change gives `tests/e2e/` its smoke test and the card runs it → it should say that the card's `Test command:` runs `pytest tests/e2e/` under the gate tool's empty home, and that whether a leg catches a `motion.js` parse error is still not measured, because no test yet relies on the script.
- Owed outside this change's reach: `docs/nfdr.md` § 9, the bullet *Layer 5 reads the machine in two ways* ("No run under the gate tool itself has been measured, because `tests/e2e/` holds no test yet.") — the gate runs the end-to-end layer from this change on → it should name the first gated run, the seal of this change, as the measurement.
- Owed outside this change's reach: `docs/nfdr.md` § 10's opening paragraph ("Until then the card leaves that run out, by the owner's call, because a pytest run that collects nothing fails every seal, so no gate yet runs a row whose command is `pytest tests/e2e/`.") — the card runs it from this change on → it should say that the card runs `pytest tests/e2e/` since this change, and that a row whose command is `pytest tests/e2e/` is gated only as far as its layer-5 test exists.
- Owed outside this change's reach: `docs/nfdr.md` QC-80, *verified by* ("that change also first puts a test in `tests/e2e/`, which brings the card's end-to-end run in (§ 10's opening), so a later exclusion would leave the first seal after it running the measurement.") — this change, not the one that writes `first-board`'s timing test, is the first to put a test in `tests/e2e/` and bring the run in → it should say that the exclusion lands in the change that writes the timing test, because the card's end-to-end run, already in the card, would otherwise run the measurement at that change's seal. The rule itself does not move.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript", "shell"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files over the change worktree, filtered for CI configuration names (a .github folder, .gitlab-ci, .circleci, azure-pipelines, Jenkinsfile, .travis, bitrise, buildkite, appveyor, cloudbuild, drone, woodpecker), returned no line from 1938 tracked files"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

### Task 1: The harness's named failures (`tests/e2e/failures.py`, `tests/unit/test_e2e_failures.py`; delete `tests/e2e/.gitkeep`)

**Dependencies:** None

**What to build:** The harness's named failures, one per way a leg or the run's tracker can fail to start, each composing its own message from the fields it is given. `LegDidNotStart(AppError)` is the one harness base, subclassing `errors.py`'s single base. Its subclasses are `UnreadableDockerHost(value)`, `NoRuntime(socket, docker_host_set)`, `ImageNotBuilt(image)`, `NoImageName(definition, count)` (the definition names no image, or more than one), `SafariDidNotStart(error)` (always names `safaridriver --enable`, and carries the error), `BrowserDidNotStart(browser, error)` (carries the error) and `TrackerDidNotStart(output)` (carries what the child wrote). `UnreadableDockerHost` names `DOCKER_HOST`, the value it holds and the two forms it may take; `NoRuntime` names `DOCKER_HOST` and the socket path tried; `ImageNotBuilt` names the image and `images/build.sh`. Delete `tests/e2e/.gitkeep` with this task. The words of every message are `change_text.md`'s, verbatim.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_failures.py`)

- `test_an_unreadable_docker_host_names_the_setting_the_value_and_both_forms` — layer 1 — fakes: none — the message holds `DOCKER_HOST`, the value given, and both forms the setting may take
- `test_no_runtime_names_docker_host_and_the_socket_path_tried` — layer 1 — fakes: none — the message holds `DOCKER_HOST` and the path given, whether or not `docker_host_set` is true
- `test_an_image_not_built_names_the_image_and_the_build_command` — layer 1 — fakes: none — the message holds the image name given and `images/build.sh`
- `test_no_image_name_names_the_definition` — layer 1 — fakes: none — the message holds the definition given, for a count of zero and for a count of two
- `test_a_safari_failure_always_names_safaridriver_enable_and_carries_the_error` — layer 1 — fakes: none — the message holds `safaridriver --enable` and the error given, whatever the error is
- `test_a_browser_failure_carries_the_error` — layer 1 — fakes: none — the message holds the error given
- `test_a_tracker_failure_carries_what_the_child_wrote` — layer 1 — fakes: none — the message holds the output given
- `test_every_harness_failure_is_a_leg_failure_and_an_app_error` — layer 1 — fakes: none — each of the seven is an instance of `LegDidNotStart` and of `AppError`

#### Implement

Infer from failing tests.

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_failures.py`, then the whole card `Test command:` (`system/projects/tracker18/project.md`; its Ruff format and lint steps cover the new files).

Pass criteria: this task's tests pass; no new failures elsewhere. `tests/e2e/` holds the one module and no `.gitkeep`.

### Task 2: The forwarding proxy (`tests/e2e/way_across.py`, `tests/integration/test_e2e_way_across.py`)

**Dependencies:** None

**What to build:** The small forwarding proxy that lets a browser in a container open `http://127.0.0.1:<port>` on the machine. `HOST_IN_CONTAINER` is `host.containers.internal`, the runtime's name for the host. `way_across(tracker_port)` is a context manager that yields the proxy's own port on `127.0.0.1`. It forwards a request only when its target is `http://127.0.0.1:<tracker_port>`, and answers any other target, `CONNECT` included, with a refusal that carries no body. It rewrites the request line from absolute form to origin form, drops `Proxy-Connection`, sets `Connection: close`, and passes every other byte through unchanged, `Host` and `Sec-Fetch-Site` included. It closes its listener and every open connection when the block exits.

#### Behaviours to verify (developer adds tests to `tests/integration/test_e2e_way_across.py`)

- `test_an_absolute_form_request_for_the_allowed_origin_reaches_the_server_in_origin_form` — layer 2 — fakes: none — a real loopback HTTP server the test starts and a real client; the server sees `GET /…` and not the absolute form
- `test_host_and_sec_fetch_site_reach_the_server_unchanged` — layer 2 — fakes: none — both headers the client sent arrive with their values, and `Connection: close` is present with no `Proxy-Connection`
- `test_a_request_for_another_port_is_refused_with_no_body_and_the_server_sees_nothing` — layer 2 — fakes: none — the answer has no body and the server received no request
- `test_a_request_for_another_host_is_refused_with_no_body_and_the_server_sees_nothing` — layer 2 — fakes: none — same, for a host other than `127.0.0.1`
- `test_a_connect_request_is_refused_with_no_body` — layer 2 — fakes: none — same, for `CONNECT`
- `test_leaving_the_block_closes_the_listener` — layer 2 — fakes: none — a connection to the proxy's port after the block ends is refused

#### Implement

Infer from failing tests.

```
# Hint: a socketserver.ThreadingTCPServer on ("127.0.0.1", 0), with daemon threads, and every socket
# operation bounded by a timeout so that a stalled browser cannot hang teardown. Per connection: read
# the head up to the blank line, check the absolute-form target against the one allowed origin, rewrite
# the head, then relay bytes both ways until either side closes. Chrome and Firefox send absolute-form
# request lines to a proxy, and the tracker's router reads only origin form. One request per connection,
# by Connection: close, means no later request on the same connection goes un-rewritten.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_e2e_way_across.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 3: The release lines, and `pytester` turned on (`tests/e2e/releases.py`, `tests/unit/test_e2e_releases.py`, `tests/integration/test_e2e_release_lines.py`, `tests/conftest.py`)

**Dependencies:** None

**What to build:** The release lines, as a pytest plugin module. `ReleaseLines` has `record(browser, version)` (a browser's first record is kept and a later one is ignored) and `lines()` (one `"<Browser> release: <version>"` per recorded browser, in the leg order Chrome, Firefox, Safari, the version unchanged). The module holds the fixture `release_lines`, which gives the config's one `ReleaseLines`, and the hook `pytest_terminal_summary`, which writes `lines()`, each on its own line, into the run's output. It loads as a plugin with `-p tests.e2e.releases`. In `tests/conftest.py`, turn on pytest's own `pytester` plugin for the suite, and bring the module docstring in line with the duties the file now holds. The exact shape of the line is `change_text.md`'s.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_releases.py` and `tests/integration/test_e2e_release_lines.py`)

- `test_one_line_per_recorded_browser_in_leg_order_with_the_version_unchanged` — layer 1 — fakes: none — record Safari, Chrome, Firefox in that order; `lines()` has three lines, Chrome first, each `<Browser> release: <version>`
- `test_a_second_record_for_a_browser_changes_nothing` — layer 1 — fakes: none — the first version stays, and the browser still has one line
- `test_an_unrecorded_browser_gets_no_line` — layer 1 — fakes: none — `lines()` of an empty `ReleaseLines` is empty, and a browser never recorded is absent
- `test_a_recorded_browser_gets_its_line_in_the_run_output` — layer 2 — fakes: none — pytest's `pytester`, in-process, with `-p tests.e2e.releases`; a run whose test records Firefox has `Firefox release: <version>` in its output
- `test_two_tests_recording_one_browser_give_one_line` — layer 2 — fakes: none — same harness; the line appears once
- `test_a_failing_test_that_recorded_a_browser_still_gives_its_line` — layer 2 — fakes: none — same harness; the run fails and the line is in its output
- `test_a_run_that_records_no_chrome_gives_no_chrome_line` — layer 2 — fakes: none — same harness; the output holds no `Chrome release:` line
- `test_a_second_in_process_run_starts_with_no_lines` — layer 2 — fakes: none — two `pytester` runs in one process, the first recording Firefox and the second recording nothing; the second's output holds no release line

#### Implement

Infer from failing tests.

```
# Hint: keep the one ReleaseLines on the config through config.stash, not in a module-level global.
# The in-process pytester run must not share lines with the outer run. pytest ships pytester off by
# default, and refuses pytest_plugins in a conftest below the root one, so turn it on in tests/conftest.py.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_releases.py products/tracker18/tests/integration/test_e2e_release_lines.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 4: The served-page verdict (`tests/e2e/pages.py`, `tests/unit/test_e2e_pages.py`)

**Dependencies:** None

**What to build:** The verdict on whether a page opened, with no Selenium in it. `PROBE` is the one-expression script a session runs, returning the document's address (`document.documentURI`), the navigation entry's response status (0 where the browser reports none) and whether the body holds any child node. `PageReport(document_address, status, has_content)` is a frozen value. `page_opened(report, address)` is true exactly when the document address equals the address the leg opened (which rules out the browser's own error page, whose address differs), the status is 200 or 0, and the body has content (which rules out the tracker's refusal, sent with an empty body). It reads no title, string or element the tracker writes.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_pages.py`)

- `test_a_200_report_at_the_opened_address_with_content_is_opened` — layer 1 — fakes: none — true
- `test_a_zero_status_report_at_the_opened_address_with_content_is_opened` — layer 1 — fakes: none — true
- `test_a_403_with_no_content_is_not_opened` — layer 1 — fakes: none — false
- `test_chromes_own_error_page_is_not_opened` — layer 1 — fakes: none — a report at `chrome-error://chromewebdata/` is false
- `test_firefoxs_own_error_page_is_not_opened` — layer 1 — fakes: none — a report at an `about:neterror?…` address is false
- `test_a_report_at_another_address_is_not_opened` — layer 1 — fakes: none — false
- `test_a_200_with_no_content_is_not_opened` — layer 1 — fakes: none — false

#### Implement

Infer from failing tests.

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_pages.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 5: The runtime socket and its adapter (`tests/e2e/runtime.py`, `tests/unit/test_e2e_runtime.py`, `tests/integration/test_e2e_engine.py`)

**Dependencies:** Task 1 (`UnreadableDockerHost`, `NoRuntime`)

**What to build:** Reading the socket path from `DOCKER_HOST`, and the one adapter that speaks to the runtime over it. `DEFAULT_SOCKET` is `/var/run/docker.sock`. `socket_path(docker_host)` returns a `Path` or raises `UnreadableDockerHost`: `None` or `""` gives the default; `unix://` followed by an absolute path gives that path; an absolute path gives that path; anything else raises, `unix://` with a relative or empty path among it. `Answer` is a frozen value of `status` and `body`, with `json()`. `Engine(socket, *, docker_host_set, answer_within=30.0)` is a plain class that is both the port and its adapter. `request(method, path, payload=None)` returns an `Answer`, one request per connection, `payload` sent as JSON. It raises `NoRuntime` when nothing listens at the path, when the socket refuses the connection, when the connect fails in any other way, or when no reply has come `answer_within` seconds after the request. `ping()` calls `GET /_ping` and raises `NoRuntime` unless the answer is `OK`.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_runtime.py` and `tests/integration/test_e2e_engine.py`)

- `test_an_unset_or_empty_value_reads_the_default_socket` — layer 1 — fakes: none — `None` and `""` both give `/var/run/docker.sock`
- `test_a_unix_url_with_an_absolute_path_reads_that_path` — layer 1 — fakes: none — `unix:///run/user/1000/podman/podman.sock` gives `/run/user/1000/podman/podman.sock`
- `test_an_absolute_path_reads_itself` — layer 1 — fakes: none — `/run/user/1000/podman/podman.sock` gives itself
- `test_every_other_value_is_refused_naming_the_value` — layer 1 — fakes: none — `tcp://127.0.0.1:2375`, `unix://relative.sock`, `relative.sock` and `unix://` alone each raise `UnreadableDockerHost` carrying that value; the same eight values give what `images/build.sh` gives them
- `test_a_path_where_nothing_listens_raises_no_runtime_naming_docker_host_and_the_path` — layer 2 — fakes: none — real `AF_UNIX` sockets in a folder the test makes with `tempfile.mkdtemp`, short enough for the path cap
- `test_a_socket_that_refuses_the_connection_raises_no_runtime` — layer 2 — fakes: none — a socket bound and not listening
- `test_a_socket_that_accepts_and_never_replies_raises_no_runtime_after_the_bound` — layer 2 — fakes: none — `answer_within` handed in small, and the raise comes after that bound
- `test_a_socket_path_over_the_platform_cap_raises_no_runtime` — layer 2 — fakes: none — a path well over the cap, which the connect refuses with an `OSError`
- `test_the_engine_waits_thirty_seconds_by_default` — layer 2 — fakes: none — `Engine`'s `answer_within` defaults to 30
- `test_a_request_returns_the_status_the_body_and_the_json_sent` — layer 2 — fakes: none — a real server answers 200 with a JSON body; `Answer.status` and `Answer.json()` read it and the server received the payload as JSON
- `test_ping_passes_on_ok_and_raises_on_anything_else` — layer 2 — fakes: none — one server answering `OK`, one answering something else

#### Implement

Infer from failing tests.

```
# Hint: socket_path mirrors the `case` in images/build.sh, line for line: empty, unix:///*, /*, and
# everything else refused. Engine subclasses http.client.HTTPConnection, and its connect opens an
# AF_UNIX socket with settimeout(answer_within) before connecting to the path. The Host header is a
# fixed bare name: the module writes no http:// URL other than one at 127.0.0.1. FileNotFoundError,
# ConnectionRefusedError and any other OSError from the connect, and TimeoutError while reading, each
# become NoRuntime, raised `from` the caught error. Both platforms cap an AF_UNIX path near 104 bytes,
# and an over-long path is one more connect OSError.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_runtime.py products/tracker18/tests/integration/test_e2e_engine.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 6: The run's own tracker (`tests/e2e/tracker.py`, `tests/e2e/tracker_child.py`, `tests/integration/test_e2e_tracker.py`)

**Dependencies:** Task 1 (`TrackerDidNotStart`)

**What to build:** The run's own tracker. `tracker_child.py` is an entry point run as `python -m tests.e2e.tracker_child <location>` from the product root; its `main(argv)` returns `main.start(("127.0.0.1", 0), Path(argv[0]))`, and it is a module, not a `-c` string, so a walk can read the call in it. `running_tracker(*, launch, python, product_root, location)` is a context manager that yields a `RunningTracker(port)`. `launch` is the process-start collaborator and `python` the interpreter path. It reads the ready line within a bound and takes the port from it. When the child ends, or writes no ready line within that bound, it raises `TrackerDidNotStart`, carrying what the child wrote. On exit it sends SIGINT, waits within a bound, and kills the child when that bound passes.

#### Behaviours to verify (developer adds tests to `tests/integration/test_e2e_tracker.py`)

- `test_the_runs_tracker_answers_on_a_port_that_is_not_8018` — layer 2 — fakes: none — a real child started with `subprocess.Popen`, in the test's own temporary folder; the yielded port is not 8018 and a request to it is answered
- `test_the_ready_line_names_a_saved_data_location_inside_the_tests_temporary_folder` — layer 2 — fakes: none — the location in the ready line is the one handed in
- `test_the_tracker_stops_when_the_block_ends` — layer 2 — fakes: none — after the block the port no longer answers and the child has ended
- `test_a_second_start_on_the_same_location_raises_carrying_the_childs_another_tracker_line` — layer 2 — fakes: none — `TrackerDidNotStart` carries the child's "another tracker" output

#### Implement

Infer from failing tests.

```
# Hint: follow tests/integration/test_ready_start.py: the same ready-line pattern, select on the child's
# output with a deadline, SIGINT and then kill. The child's working folder is the product root, and -m
# puts it on the import path, so nothing changes sys.path (QC-72).
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_e2e_tracker.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 7: The browser container (`tests/e2e/containers.py`, `tests/unit/test_e2e_containers.py`)

**Dependencies:** Task 1 (`NoImageName`, `ImageNotBuilt`, `BrowserDidNotStart`), Task 5 (`Engine.request`, `Answer`)

**What to build:** The module that starts a browser container. It holds the one `# tracker18-image:` marker under `tests/e2e/` (`grep -rn 'tracker18-image' tests/e2e --include='*.py'` matches only here). `IMAGE_NAME_MARKER`; `image_name(definition_text, definition)` returns the value on the one marker line and raises `NoImageName` on zero marker lines or more than one; `listed_forms(name)` returns the bare name, `localhost/<name>` and `docker.io/library/<name>`, in that order; `find_image(engine, name)` returns the ID of the first image in one `GET /images/json` listing whose `RepoTags` hold one of the three forms exactly, and raises `ImageNotBuilt` when none does. That raise is the refusal to pull; the module never names the Engine API's pull path and never builds. `browser_container(engine, *, image_id, command, driver_port)` is a context manager yielding `Container(id, driver_address)`, with `driver_address` being `("127.0.0.1", <published port>)`. It creates the container from the image ID, starts it, removes it with `force` when anything fails after the create and again when the block exits for any reason, and raises `BrowserDidNotStart` carrying the status and the runtime's message when an answer is outside 2xx.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_containers.py`)

- `test_the_image_name_is_read_from_the_one_marker_line_and_follows_a_changed_line` — layer 1 — fakes: none — `tracker18-chrome:e2e` from the definition text, and `tracker18-chrome:next` from the same text with the line changed
- `test_zero_marker_lines_or_two_raise_no_image_name` — layer 1 — fakes: none — each raises `NoImageName`
- `test_the_listed_forms_are_the_bare_name_localhost_and_docker_io_library_in_that_order` — layer 1 — fakes: none — exactly three, in order
- `test_an_image_listed_under_each_of_the_three_forms_is_found` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — `find_image` returns the ID for the bare name, for `localhost/…` and for `docker.io/library/…`
- `test_an_image_listed_only_under_another_registry_raises_image_not_built` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — `registry.example/tracker18-chrome:e2e` alone raises `ImageNotBuilt`, naming `tracker18-chrome:e2e` and `images/build.sh`
- `test_an_image_with_no_tags_is_passed_over` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — a listing entry whose `RepoTags` is null does not fail the lookup, and a later entry that matches is found
- `test_no_request_names_the_pull_or_build_path` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — across a find and a container run, no request on the mock names `/images/create` or `/build`
- `test_the_container_is_created_from_the_image_id_not_the_name` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — the create request's `Image` is the ID the listing gave
- `test_the_create_request_publishes_the_driver_port_on_loopback_only` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — the port binding is to `127.0.0.1` with an empty host port, and `driver_address` is loopback with the port the runtime reports
- `test_the_container_is_removed_with_force_when_the_block_raises` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — a force delete of the container's ID
- `test_the_container_is_removed_when_the_start_fails_after_the_create` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — same
- `test_the_container_is_removed_when_the_block_ends_normally` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — same
- `test_a_non_2xx_create_raises_browser_did_not_start_carrying_the_runtimes_message` — layer 1 — fakes: a checked mock of `Engine`, handed as `engine` — the raise carries the status and the message

#### Implement

Infer from failing tests.

```
# Hint: match RepoTags exactly against listed_forms, never by asking the runtime to resolve a name: a
# lookup by name may resolve a short name through a registry search, and that would find the
# registry.example/… image that must fail. The create call: POST /containers/create, with Image set to
# the ID, Cmd set to the driver command, the driver port in ExposedPorts, and HostConfig.PortBindings
# binding it to 127.0.0.1 with an empty host port, so the runtime picks one. HostConfig.ShmSize is a
# few hundred megabytes, because a browser needs more shared memory than the default. Then
# POST /containers/<id>/start, and read the published port from GET /containers/<id>/json at
# NetworkSettings.Ports. Remove with DELETE /containers/<id>?force=true, registered the moment the
# create answers, so that a failed start, a failed session and a failing test all remove it.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_containers.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere; `grep -rn 'tracker18-image' products/tracker18/tests/e2e --include='*.py'` matches in `containers.py` and nowhere else under `tests/e2e/`.

### Task 8: The Selenium adapter (`tests/e2e/drivers.py`)

**Dependencies:** Task 1 (`BrowserDidNotStart`, `SafariDidNotStart`), Task 2 (`HOST_IN_CONTAINER`), Task 4 (`PROBE`, `PageReport`)

**What to build:** The Selenium adapter, the only harness module that imports `selenium`. `SAFARI_DRIVER` is `/usr/bin/safaridriver`. `Drivers` is a plain class, the port and its adapter, built at the composition root with Selenium's `Remote`, `Safari` and Safari `Service` constructors handed in. `remote(*, browser, driver_address, proxy_port)` (`browser` is `"Chrome"` or `"Firefox"`) returns a `Session`: it waits, within a bound, for the driver to report itself ready, then opens a headless session whose proxy is `HOST_IN_CONTAINER:<proxy_port>`, with loopback not bypassed, and raises `BrowserDidNotStart` carrying the error on any `WebDriverException`, on an `OSError`, or when the driver is not ready in time. `safari()` returns a `Session` started with `Service(executable_path=SAFARI_DRIVER)` and raises `SafariDidNotStart` on any `WebDriverException` or `OSError`. `Session` wraps one WebDriver session and exposes no Selenium type: `open(address)`, `report()` (runs `PROBE`, returns a `PageReport`), `release()` (the session's reported `browserVersion`, unchanged) and `close()`.

Approach, carried from `change_design.md` §4. **Chrome:** headless; the proxy as `--proxy-server=<HOST_IN_CONTAINER>:<port>`, with no scheme, so no non-loopback `http://` literal appears; `--proxy-bypass-list=<-loopback>`, because Chrome sends loopback addresses past a proxy by default; and `--no-sandbox`, because Chrome refuses to start as root in a container without it. **Firefox:** `-headless`; the preferences `network.proxy.type` set to 1, `network.proxy.http` and `network.proxy.http_port` set to the proxy, and `network.proxy.allow_hijacking_localhost` set to true, because Firefox never proxies loopback without it. Add no flag that changes how a page is fetched, parsed or drawn: ADR-0008 rules out `--single-process` and `--no-zygote` for that reason. **The driver:** the container's command makes it listen on every container interface and accept the published port's connections, through chromedriver's allowed-IPs option and through geckodriver's host and allowed-hosts options; confirm each option's name against the driver's own `--help` in the built image rather than from memory. Wait for `GET /status` to report it ready before the session opens. **Connections:** `Remote` connects at `http://127.0.0.1:<published port>`. `Safari` gets `service=Service(executable_path=SAFARI_DRIVER)`: with a path given, Selenium's driver finder never starts `selenium-manager`. The release is `capabilities["browserVersion"]`. `close()` is best-effort, and says so in its docstring.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `tests/e2e/drivers.py` imports `selenium`, and no other file under `tests/` does — `git grep -nE '^\s*(import|from) selenium' -- products/tracker18/tests` lists `drivers.py` lines only
- `Drivers` takes `Remote`, `Safari` and `Service` through its constructor, keyword-only, with no default, and the module builds no Selenium object at import time and reads no environment variable — reading `Drivers.__init__` and the module body
- `Drivers.remote` raises `BrowserDidNotStart` carrying the error on `WebDriverException`, on `OSError` and on a driver not ready in time — reading the three paths
- Chrome's options are exactly headless, `--proxy-server=<HOST_IN_CONTAINER>:<port>` with no scheme, `--proxy-bypass-list=<-loopback>` and `--no-sandbox`; Firefox's are `-headless` and the five proxy preferences the approach lists — reading the option builders, with no flag that changes how a page is fetched, parsed or drawn
- `Drivers.safari` starts `Safari` with `service=Service(executable_path=SAFARI_DRIVER)`, `SAFARI_DRIVER` is `/usr/bin/safaridriver`, and any `WebDriverException` or `OSError` becomes `SafariDidNotStart` — reading the one method
- No `webdriver.Chrome(` or `webdriver.Firefox(` local driver is built anywhere — `git grep -nE 'webdriver\.(Chrome|Firefox)\(' -- products/tracker18/tests/e2e` finds nothing
- `Session` has `open`, `report`, `release` and `close`; none returns or takes a Selenium type; `release()` returns `capabilities["browserVersion"]` unchanged; `close()`'s docstring says it is best-effort — reading the class
- The module imports: `uv run --locked python -c "import tests.e2e.drivers"`, run from `products/tracker18`, exits 0

#### Implement

Verified by review — no test.

#### Verification gate

From `products/tracker18`, run `uv run --locked python -c "import tests.e2e.drivers"`; from the worktree root, run the whole card `Test command:`.

Pass criteria: every criterion above is met on reading the diff; the import exits 0; the full suite has no new failures. The adapter's behaviour is first exercised by the smoke run, which is where a wrong option name or a driver that never reports ready shows.

### Task 9: The legs (`tests/e2e/legs.py`, `tests/unit/test_e2e_legs.py`)

**Dependencies:** Task 1, Task 2 (the `way_across` function the test hands in a checked mock of), Task 3 (`ReleaseLines`), Task 4 (`page_opened`), Task 5 (`socket_path`, `Engine`), Task 7 (`image_name`, `find_image`, `browser_container`), Task 8 (`Drivers`, `Session`)

**What to build:** The legs, over handed-in collaborators. `Leg(name, test_id)`; `ContainerLeg(name, test_id, definition, command, driver_port)` for Chrome and Firefox, where `definition` is `images/chrome/Dockerfile` or `images/firefox/Dockerfile` and `command` is the driver command that image carries (read each image's definition for the driver binary it installs); `SAFARI`. `legs_for(on_mac)` gives Chrome and Firefox, then Safari only when `on_mac`; Safari off macOS is not collected. `drive_in_container(leg, *, docker_host, open_engine, definition_text, way_across, drivers, releases, tracker_port)` is a context manager yielding a `DrivenBrowser`. Its steps, in order: resolve the socket (`UnreadableDockerHost` comes before any request); `open_engine(socket)` and `ping()`; read the image name and `find_image`; open the way across; run `browser_container`; `drivers.remote`; record the release; yield; close the session, after which the container and the way across close. `drive_safari(*, drivers, releases, tracker_port)` is the same through `drivers.safari()`. `DrivenBrowser` is the one thing a test sees: `open(path)` opens `http://127.0.0.1:<tracker_port><path>`; `page_opened()` gives `page_opened(session.report(), <the address opened>)`; `release`.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_legs.py`)

- `test_legs_for_a_mac_are_chrome_firefox_and_safari_with_ids_naming_each` — layer 1 — fakes: none — ids `chrome`, `firefox`, `safari`, in that order
- `test_legs_for_a_machine_that_is_not_a_mac_leave_out_safari` — layer 1 — fakes: none — ids `chrome`, `firefox` only
- `test_a_tcp_docker_host_raises_unreadable_before_the_engine_is_opened` — layer 1 — fakes: checked mocks of the `open_engine` factory and `Drivers`, handed through `open_engine=` and `drivers=` — `UnreadableDockerHost` raised and `open_engine` never called
- `test_no_runtime_from_ping_propagates_unchanged` — layer 1 — fakes: checked mock of `Engine` (the factory's return), handed through `open_engine=` — `NoRuntime` raised by `ping` reaches the caller as it is
- `test_a_listing_without_the_image_raises_image_not_built_and_remote_is_never_called` — layer 1 — fakes: checked mocks of `Engine` and `Drivers` — `ImageNotBuilt`, and no call of `drivers.remote`
- `test_a_browser_that_does_not_start_propagates_and_the_container_is_removed` — layer 1 — fakes: checked mocks of `Engine` and `Drivers` — `BrowserDidNotStart` from `drivers.remote` reaches the caller and the container's force delete was sent
- `test_a_container_leg_hands_the_drivers_the_containers_driver_address_and_the_way_across_port` — layer 1 — fakes: checked mocks of `Engine`, `Drivers` and the `way_across` function — `drivers.remote` is called with the container's driver address and the way-across port, and the way across is opened for the tracker's port
- `test_safari_calls_the_safari_driver_and_never_the_engine_or_remote` — layer 1 — fakes: checked mocks of `Drivers` and `ReleaseLines` — `drivers.safari` called; no engine opened, no `remote`
- `test_the_release_is_recorded_once_before_the_yield_and_not_at_all_when_the_start_fails` — layer 1 — fakes: checked mocks of `Engine`, `Drivers` and `ReleaseLines` — one record before the yield, none when `drivers.remote` raises
- `test_a_failing_body_still_closes_the_session_and_removes_the_container` — layer 1 — fakes: checked mocks of `Engine`, `Drivers` (and its `Session`) — the session's close and the container's force delete happen when the block raises
- `test_opening_the_root_path_opens_the_trackers_loopback_address` — layer 1 — fakes: a checked mock of `Session` — `DrivenBrowser.open("/")` opens `http://127.0.0.1:<tracker port>/`
- `test_page_opened_judges_the_report_against_the_address_opened` — layer 1 — fakes: a checked mock of `Session` returning a `PageReport` — true for a report at that address with content, false for the same report at another address

#### Implement

Infer from failing tests.

```
# Hint: let every unexpected error propagate unchanged. pytest prints it, and nothing catches it into a
# skip. Record the release before the yield, so a leg whose test then fails keeps its line. Safari alone
# never touches the engine, the image, the container or the way across.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_legs.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 10: The composition root and the smoke test (`tests/e2e/conftest.py`, `tests/e2e/test_smoke.py`, `tests/integration/test_e2e_without_runtime.py`)

**Dependencies:** Task 3 (the release fixture and hook), Task 5 (`Engine`), Task 6 (`running_tracker`), Task 8 (`Drivers`), Task 9 (the legs)

**What to build:** `tests/e2e/conftest.py` is the composition root: it reads `DOCKER_HOST` and the platform here and nowhere else, builds `Engine`, `Drivers` (with Selenium's `Remote`, `Safari` and Safari `Service`) and `subprocess.Popen`, and reads each definition's text when its leg starts. It holds the session-scoped `tracker` fixture, with its location in the run's `tmp_path_factory` folder; the session-scoped `browser` fixture, parametrized by `legs_for(on_mac)` with ids `chrome`, `firefox` and `safari`; and it binds `releases.py`'s fixture and hook in its own namespace. `tests/e2e/test_smoke.py` holds one test, `test_the_first_page_opens(browser)`: it opens `/`, then asserts `browser.page_opened()` and a non-empty `browser.release`. It names no Selenium type, image or runtime, and catches nothing.

#### Behaviours to verify (developer adds tests to `tests/integration/test_e2e_without_runtime.py` and `tests/e2e/test_smoke.py`)

- `test_chrome_and_firefox_each_fail_naming_docker_host_when_nothing_listens` — layer 2 — fakes: none — pytest's `pytester`, as a subprocess run of `tests/e2e/` with `-k "chrome or firefox"` and `-p no:cacheprovider`, with `DOCKER_HOST` set to a path in the test's temporary folder where nothing listens; the Chrome and Firefox legs each end in an error whose message names `DOCKER_HOST` and that path
- `test_neither_leg_is_skipped_when_nothing_listens` — layer 2 — fakes: none — same run; the outcome counts two errors and no skip, and Safari is not selected, so the test needs no browser
- `test_the_first_page_opens` — layer 5 — fakes: none — once per leg, in the real browsers: opens `http://127.0.0.1:<port>/`, the page is served and the driver names a release

#### Implement

Infer from failing tests.

```
# Hint: `browser` is one session-scoped fixture with three params. pytest groups a session-scoped
# parametrized fixture's tests by param, and finishes one param's instance before it sets up the next.
# That gives one browser at a time, and Safari alone and in order, with no lock. A leg that cannot start
# raises in that fixture's setup. pytest caches the raise for that param, so each of its tests errors
# with the same message, and the next param starts fresh. Let every unexpected error propagate
# unchanged. pytest prints it, and nothing catches it into a skip. Record the release before the yield.
# The smoke test passes no Selenium type, and catches nothing.
```

#### Verification gate

From the worktree root, run in turn: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_e2e_without_runtime.py`; `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ --collect-only -q`; the whole card `Test command:`; and, on a machine where a container runtime answers, both images are built and Safari's driver is on, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`.

Pass criteria: the first command passes; the second lists `test_the_first_page_opens` three times, its ids naming `chrome`, `firefox` and `safari`; the card command has no new failures; the last command exits 0 and its output holds one `Chrome release:`, one `Firefox release:` and one `Safari release:` line. Where the run cannot start a leg because the runtime, an image or Safari's driver is not there, that leg's error is the harness working: record the leg and the message in Developer Review Notes, and leave the verdict to the closing run on the machine that has them. Turning Safari's driver on asks for the owner's password and is not this run's step.

### Task 11: The end-to-end walk reader (`tests/conftest.py`, `tests/architecture/test_e2e_walk_reader.py`)

**Dependencies:** Tasks 1 to 10 (the harness modules its default-root case reads)

**What to build:** `end_to_end_walk_of(root)`, a fixture in `tests/conftest.py` beside `walk_of`. It returns the parsed modules under `<root>/tests/e2e/`, with `__pycache__` skipped, and fails when it finds none (a missing folder included); `root` defaults to the product root. Each walk takes a root, so a planted case reads a copy in the test's own temporary folder. The conftest module docstring states the new duty (a correction that rides this task).

#### Behaviours to verify (developer adds tests to `tests/architecture/test_e2e_walk_reader.py`)

- `test_the_reader_returns_every_module_under_the_end_to_end_folder_of_the_root` — layer 6 — fakes: none — a tree planted in the test's temporary folder with modules at two depths; each appears, with its path and its parsed tree
- `test_the_reader_skips_compiled_file_folders` — layer 6 — fakes: none — a module under a `__pycache__` folder is not returned
- `test_the_reader_fails_when_the_folder_holds_no_module` — layer 6 — fakes: none — a root whose `tests/e2e/` holds no `.py` file, and a root with no such folder, each fail
- `test_the_default_root_is_the_product_itself` — layer 6 — fakes: none — with no root given, the reader returns the harness modules, `failures.py` among them

#### Implement

Infer from failing tests.

```
# Hint: shape it as walk_of is shaped: a fixture returning a callable that builds a small walk object over a
# root, with the same Module value (path, part, parsed tree) the other reader returns.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_e2e_walk_reader.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 12: The QC-86 walk — page address (`tests/architecture/test_e2e_page_address.py`)

**Dependencies:** Task 11 (`end_to_end_walk_of`)

**What to build:** The layer-6 walk that holds NFDR QC-86 over `tests/e2e/`. It fails on a string literal, or an f-string head, that begins `http://` or `https://` with a host other than `127.0.0.1`; on any import of `web` or from it; on a call of `main`'s `start` whose address is not a tuple with the literal host `"127.0.0.1"`; and on any assignment or `setattr` onto `main`. It fails through the shared reader on a folder with no module. The walk's reading logic sits in the module beside its cases, as `test_selenium_imports.py` does.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_e2e_page_address.py`)

- `test_the_harness_as_it_stands_passes` — layer 6 — fakes: none — the walk over the product's own `tests/e2e/` finds nothing
- `test_a_planted_localhost_address_fails` — layer 6 — fakes: none — a copy planted in the test's temporary folder with `http://localhost:<port>/`
- `test_a_planted_f_string_address_with_another_host_fails` — layer 6 — fakes: none — `f"http://localhost:{port}/"`
- `test_a_planted_start_on_another_host_fails` — layer 6 — fakes: none — `main.start(("0.0.0.0", 0), …)`
- `test_a_planted_start_on_loopback_port_zero_passes` — layer 6 — fakes: none — `main.start(("127.0.0.1", 0), …)` passes
- `test_a_planted_import_from_web_fails` — layer 6 — fakes: none — `import web` and `from web import …` each fail
- `test_a_planted_assignment_or_setattr_onto_main_fails` — layer 6 — fakes: none — `main.ADDRESS = …` and `setattr(main, "ADDRESS", …)` each fail
- `test_a_folder_with_no_module_fails` — layer 6 — fakes: none — fails through the shared reader

#### Implement

Infer from failing tests.

```
# Hint: read every module as a syntax tree, as tests/architecture/test_selenium_imports.py does, from a
# root handed in. Check each string literal and each f-string's leading constant part. Each walk's
# planted cases write their copy into the test's own temporary folder, and never a home lookup into it.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_e2e_page_address.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 13: The QC-88 walk — one socket (`tests/architecture/test_e2e_runtime_socket.py`)

**Dependencies:** Task 11 (`end_to_end_walk_of`)

**What to build:** The layer-6 walk that holds NFDR QC-88 over `tests/e2e/`. It fails on a string ending `.sock` other than `/var/run/docker.sock`, and on a string beginning `unix://` with anything after it; on the names `DOCKER_CONTEXT`, `DOCKER_CONFIG` and `CONTAINER_HOST`; on the names `.docker`, `config.json` and `containers.conf`; and on a string whose first word is `podman` (a start of it). A separate test function in the same module fails on a start of `docker`, with the walk's own list left as QC-88 sets it. It fails through the shared reader on a folder with no module.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_e2e_runtime_socket.py`)

- `test_the_harness_as_it_stands_passes` — layer 6 — fakes: none — the walk over the product's own `tests/e2e/` finds nothing, the default socket and the `unix://` prefix constant included
- `test_each_of_these_planted_forms_fails` — layer 6 — fakes: none — one case each for `/tmp/other.sock`, `unix:///tmp/x.sock`, `DOCKER_CONTEXT`, `DOCKER_CONFIG`, `CONTAINER_HOST`, `.docker`, `config.json`, `containers.conf` and a start of `podman`
- `test_a_planted_default_socket_passes` — layer 6 — fakes: none — `/var/run/docker.sock` alone passes
- `test_a_planted_start_of_docker_fails_in_its_own_test_function` — layer 6 — fakes: none — the `docker` client check
- `test_a_folder_with_no_module_fails` — layer 6 — fakes: none — fails through the shared reader

#### Implement

Infer from failing tests.

```
# Hint: the `docker` client check is its own test function beside the walk, and leaves the walk's failure
# list as QC-88 sets it. The walk reads a literal that begins unix:// with more after it, so a sentence in a
# message that merely names the form does not fail it.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_e2e_runtime_socket.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 14: The QC-82 walk — no skip (`tests/architecture/test_e2e_no_skip.py`)

**Dependencies:** Task 11 (`end_to_end_walk_of`)

**What to build:** The layer-6 walk that holds NFDR QC-82 over `tests/e2e/`. Every `skip`, `skipif` or `xfail` marker or call, and every `pytest.param(…, marks=…)`, counts as keyed to a browser, because each end-to-end test runs once per leg; the walk fails on each, and lets through only one whose condition names Safari and a check that the platform is not macOS. It fails through the shared reader on a folder with no module.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_e2e_no_skip.py`)

- `test_the_harness_as_it_stands_passes` — layer 6 — fakes: none — the walk over the product's own `tests/e2e/` finds nothing
- `test_a_planted_skipif_keyed_to_firefox_fails` — layer 6 — fakes: none — `pytest.mark.skipif` naming Firefox
- `test_a_planted_pytest_skip_call_fails` — layer 6 — fakes: none — `pytest.skip(…)`
- `test_a_planted_xfail_fails` — layer 6 — fakes: none — an `xfail` marker
- `test_a_planted_param_with_a_skip_mark_fails` — layer 6 — fakes: none — `pytest.param(…, marks=pytest.mark.skip)`
- `test_a_planted_skip_of_safari_off_macos_passes` — layer 6 — fakes: none — a skip whose condition names Safari and a not-macOS platform check is let through
- `test_a_folder_with_no_module_fails` — layer 6 — fakes: none — fails through the shared reader

#### Implement

Infer from failing tests.

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_e2e_no_skip.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 15: The QC-76 walk — nothing built, pulled or fetched (`tests/architecture/test_e2e_no_fetch.py`)

**Dependencies:** Task 11 (`end_to_end_walk_of`)

**What to build:** The layer-6 walk that holds NFDR QC-76 over `tests/e2e/`. It fails when the module that names `/containers/create` raises no `ImageNotBuilt`; on a string naming the Engine API's `/build` or pull path; on a process-starting call whose arguments name `build.sh`; on a `Safari(…)` call with no `service=` in a module where no `Service(executable_path=…)` call appears; and on any import of `fetch_drivers` from any module under `tests/`. A separate test function in the same module fails on `webdriver.Chrome(` or `webdriver.Firefox(` as a local driver, and on `Safari` created with no driver path. It fails through the shared reader on a folder with no module.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_e2e_no_fetch.py`)

- `test_the_harness_as_it_stands_passes` — layer 6 — fakes: none — the walk over the product's own `tests/e2e/` finds nothing
- `test_a_container_starting_module_that_raises_no_image_not_built_fails` — layer 6 — fakes: none — a planted module naming `/containers/create` with no such raise
- `test_a_planted_build_path_fails` — layer 6 — fakes: none — a string naming `/build`
- `test_a_planted_pull_path_fails` — layer 6 — fakes: none — a string naming the Engine API's pull path
- `test_a_planted_process_call_naming_the_build_script_fails` — layer 6 — fakes: none — a call that starts `build.sh`
- `test_a_planted_safari_call_with_no_driver_path_fails` — layer 6 — fakes: none — `Safari(…)` with no `service=`
- `test_a_planted_safari_call_with_a_driver_path_passes` — layer 6 — fakes: none — `Safari(service=Service(executable_path=…))`
- `test_a_planted_import_of_fetch_drivers_fails` — layer 6 — fakes: none — from a module under `tests/`
- `test_a_planted_local_chrome_or_firefox_driver_fails_in_its_own_test_function` — layer 6 — fakes: none — `webdriver.Chrome(` and `webdriver.Firefox(`, each failing the driver-manager check
- `test_a_folder_with_no_module_fails` — layer 6 — fakes: none — fails through the shared reader

#### Implement

Infer from failing tests.

```
# Hint: the driver-manager check is its own test function beside the walk, and leaves the walk's failure
# list unchanged. Read the module that names /containers/create for its raise of ImageNotBuilt: that raise
# is where a leg fails instead of pulling.
```

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_e2e_no_fetch.py`, then the whole card `Test command:`.

Pass criteria: this task's tests pass; no new failures elsewhere.

### Task 16: The collection rule is kept (`tests/integration/test_e2e_collection.py`)

**Dependencies:** Task 3 (`pytester` turned on)

**What to build:** A test that fixes the rule `tests/conftest.py` already holds: a run of `pytest tests/` collects nothing under `tests/e2e/`, and the end-to-end tests run only where the command names `tests/e2e/`. It runs pytest's `pytester` as a subprocess `--collect-only -q` run of `tests/` with `-p no:cacheprovider`, so it writes no cache into the product.

#### Behaviours to verify (developer adds tests to `tests/integration/test_e2e_collection.py`)

- `test_no_collected_id_lies_under_the_end_to_end_folder` — layer 2 — fakes: none — a `--collect-only -q` run of the whole `tests/` tree lists no id under `tests/e2e/`, while it does list tests from `tests/unit/`

#### Implement

Tests cannot go red.

Reason: the collection rule (`pytest_ignore_collect` in `tests/conftest.py`) stands at the change's base, and `change_spec.md` § Verified Claims measured the whole-suite run collecting 3617 tests and none under `e2e/`. The test fixes a rule this change keeps and does not change.

#### Verification gate

From the worktree root, run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_e2e_collection.py`, then the whole card `Test command:`.

Pass criteria: this task's test passes; no new failures elsewhere.

### Task 17: Two stale docstrings (`tests/architecture/test_selenium_imports.py`, `tests/architecture/test_image_definitions.py`)

**Dependencies:** None

**What to build:** The module docstrings of the two files stop saying "each of the four browsers" and say the three SRS NFR-13 names: Chrome, Firefox and Safari. Nothing else in either file changes. Keep each line within 100 columns.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `tests/architecture/test_selenium_imports.py` line 3 names Chrome, Firefox and Safari as the three browsers — reading the line; `grep -n 'four browsers' products/tracker18/tests/architecture/*.py` finds nothing
- `tests/architecture/test_image_definitions.py` line 4 names the same three — reading the line; the same grep finds nothing
- Nothing but those docstring lines changes in either file — `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/architecture/test_selenium_imports.py products/tracker18/tests/architecture/test_image_definitions.py` shows hunks inside the two module docstrings only

#### Implement

Verified by review — no test.

#### Verification gate

From the worktree root, run the whole card `Test command:`.

Pass criteria: every criterion above is met on reading the diff; the full suite has no new failures.

### Task 18: The card's end-to-end run (`system/projects/tracker18/project.md`)

**Dependencies:** Task 10 (with no test under `tests/e2e/`, the added run exits 5 and the card's command fails)

**What to build:** The project card's `Test command:` is the command it holds today with ` && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` added at its end, after `pytest products/tracker18/tests/`. The line carries an HTML comment after the command, so the clause goes at the end of the command, before that comment. Nothing else on the card changes.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `system/projects/tracker18/project.md` `Test command:` ends, before its trailing comment, `… pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` — `git diff "$(git merge-base main HEAD)" -- system/projects/tracker18/project.md` shows one changed line, with that clause added and no other text moved
- The whole new command exits 0 on a machine that has the runtime, both images and Safari's driver — the closing run of the card's command through `<CORE>/prompts/gate_suite.md`, whose output holds one `Chrome release:`, one `Firefox release:` and one `Safari release:` line

#### Implement

Verified by review — no test.

#### Verification gate

From the worktree root, run the whole card `Test command:` as it reads after this task, through the gate call.

Pass criteria: every criterion above is met on reading the diff and the run's output; the full suite has no new failures. Where a leg cannot start for want of the runtime, an image or Safari's driver, the run's error names why (the harness working), and the verdict is left to the machine that has them, as Task 10 says.
