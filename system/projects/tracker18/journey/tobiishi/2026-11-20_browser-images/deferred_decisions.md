# Deferred Decisions — browser-images

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry is stamped with the stage that wrote it.

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner.

---

## The setup instructions' test section — record gap, handed on by development-specs (2026-11-20)
**Record:** fdr.md R-11, R-138, R-202, R-203 and R-204; SDD.md § 6 `first-board` *Artifact*, its README lines (the container runtime and its socket, the one command that builds the Chrome and Firefox images, running it again to catch up with a vendor's release, that the run names the release each leg drove, and how a machine whose runtime offers no such socket makes one).
**Product today:** `README.md:140-157`, § Running the tests, gives `uv sync --locked` and `uv run pytest tests/` only. It names no container runtime, no socket, no build command and no image.
**Why not this change:** the requirement binds the setup instructions, which this change leaves as they are, and the request rules it out in its words: "The README's setup text stays as it is." The build command this change adds is the one R-202 has the instructions give. It reads `DOCKER_HOST` in two forms, `unix://` followed by an absolute path and an absolute path alone (change_spec.md CP-494), so the step R-204 writes may give either form. The seed's `setup-text` station carries it.
**Owner:** none — for shukuba-refine
**Status:** open

## The end-to-end harness that starts each browser from its image — record gap, handed on by development-specs (2026-11-20)
**Record:** SDD.md § 4 TS-1; ADR-0008 § Decision (a run never builds or pulls; every browser, every test; the tracker reached at its own address; the runtime reached through one socket, never through the home); nfdr.md QC-76's harness clauses, QC-82, QC-86 and QC-88, with their layer-6 walks of `tests/e2e/` and their harness tests.
**Product today:** `tests/e2e/` holds only `fetch_drivers.py`, which this change deletes. No module starts a browser from an image, and no test runs under `tests/e2e/`.
**Why not this change:** the requirement binds the end-to-end harness, which this change does not add, and the request rules it out in its words: "Nothing here starts a browser, adds a browser fixture, or writes a release line." The harness must start each browser from the images under the names change_spec.md CP-492 commits, and reach the runtime at the same socket the build command does (SDD § 4 RT-4), reading `DOCKER_HOST` in the same two forms CP-494 accepts. The seed's `browser-harness` station carries it.
**Owner:** none — for shukuba-refine
**Status:** open

## What the harness must match in the images and the build command — handed on by development-design (2026-11-20)
**Record:** SDD.md § 4 TS-1 (the harness reads `DOCKER_HOST` itself; how it carries the way across is the change design's); ADR-0008 § Consequences, *A way across is needed inside the container*; nfdr.md QC-74, QC-86 and QC-88.
**Product today:** after this change, `images/chrome/Dockerfile` and `images/firefox/Dockerfile` build `tracker18-chrome:e2e` and `tracker18-firefox:e2e`, each named on its definition's one `# tracker18-image:` line. The images set no start command, no user and no exposed port, and carry no forward from the container's `127.0.0.1` to the machine's. `images/build.sh` reads an empty `DOCKER_HOST` as not set, as Docker's own client does. On Podman the runtime lists each image with a `localhost/` prefix.
**Why not this change:** the request rules out a browser start, a fixture and a release line here, and ADR-0008 leaves the way across to the harness's design under QC-86. The harness must read `DOCKER_HOST` as the build command does, an empty value included, or the two can reach different runtimes. It takes the image names from the definitions' `# tracker18-image:` lines, or names them itself under `tests/e2e/`. Where it needs a start command, a user or a forwarder in the image, it changes the two definitions, which QC-74 and CP-508 allow, and leaves the build command alone. The seed's `browser-harness` station carries it.
**Owner:** none — for shukuba-refine
**Status:** open
