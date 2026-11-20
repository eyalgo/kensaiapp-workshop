# 宿場 Shukuba — the two browser images build from one command, and the driver fetch is gone

*Item 2 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Slug: `browser-images`.*

## What it is

The product gains the build definitions for the Chrome image and the Firefox image, and the one command that builds both. Each definition starts from a base image named by an exact tag committed in the product, installs the vendor's current Linux release of the browser from the vendor's signed package repository, and adds the matching driver (SDD § 4 RT-4; § 6 `first-board` *Artifact*; ADR-0008; NFDR QC-87). A layer-6 test reads the definitions and fails on a step that turns a signature or certificate check off. The same change removes the driver fetch the earlier station built, `tests/e2e/fetch_drivers.py` and its test, because the SDD's artifact line now says `tests/e2e/` holds no driver fetch. It is one station because the images and the removal are one reversal of the same ruling. The harness that starts the images is the next station's.

## Reached when

1. The build definition for the Chrome image and for the Firefox image is committed under `products/tracker18/`. Each starts `FROM` a base image named by an exact tag, and installs the browser from the vendor's signed package repository with the matching driver (Chrome for Testing's chromedriver for Chrome, the geckodriver release that supports the installed Firefox).
2. The one build command, run with the network on, exits 0 and leaves both images in the store of the runtime answering at `/var/run/docker.sock`. A fresh session checks it by running the command, then listing the images through that socket (`curl --unix-socket /var/run/docker.sock http://d/images/json`) and finding both.
3. A layer-6 test under `products/tracker18/tests/architecture/` reads each build definition and fails on a step that holds `--allow-unauthenticated`, `[trusted=yes]`, `--nogpgcheck`, `--no-check-certificate`, `--insecure` or `curl -k`, and fails when it finds no build definition (QC-87). Each failure is shown by running the test against a temporary copy of a definition that carries the step, and against a tree that holds no definition. Both runs fail, and the committed tree passes.
4. `products/tracker18/tests/e2e/fetch_drivers.py` and `products/tracker18/tests/architecture/test_driver_fetch.py` do not exist. `ls products/tracker18/tests/e2e` lists no driver fetch, and `grep -rl fetch_drivers products/tracker18 --include='*.py'` prints nothing.
5. `selenium` stays pinned in the `dev` group and locked, and `uv lock --check` exits 0, run from `products/tracker18`.
6. The project card's **Test command** exits 0. `tests/e2e/` holds no test yet, so the card does not run it, as it stands today.

## Guardrail

- The build is run by the one build command and by no test (QC-87). No test builds, pulls or starts an image.
- No browser fixture, no run of a browser and no release line. The browser is not driven here.
- The base image's choice, Selenium's own at a dated tag or a plain Linux image, is `development-design`'s (SDD § 4 RT-4). The station fixes only that it is an exact tag.
- The README's setup text is left as it is. The seed's `setup-text` station rewrites it.
- The tracker's own code under `main.py`, `domain`, `application`, `persistence` and `web` is not touched.
- **Not here:** the fixture that drives the images and Safari, and the card's end-to-end line, are `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`'s `browser-harness` station. The README's setup text is its `setup-text` station. The run of the carried end-to-end tests is `carried-e2e-through-browsers`.
