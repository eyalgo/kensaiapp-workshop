# Change request — 2026-11-20_browser-images

**Request:** Give the product the two browser images the end-to-end suite will run in, the one command that builds both, and the check that keeps their builds honest, and take out the driver fetch that those images replace.

1. A build definition for the Chrome image and one for the Firefox image, committed under `products/tracker18/`. Each starts `FROM` a base image named by an exact tag written in the file, installs the vendor's current Linux release of the browser from the vendor's signed package repository, and adds the matching driver: Chrome for Testing's chromedriver for Chrome, the geckodriver release that supports the installed Firefox for Firefox. A build that cannot pair the browser with a matching driver fails and leaves the previous image in place (SDD § 4 RT-4; NFDR QC-87; ADR-0008). Which base image, Selenium's own at a dated tag or a plain Linux image, is `development-design`'s to choose.
2. One build command that builds both images, run with the network on. It reaches the container runtime through the socket `DOCKER_HOST` names, or else `/var/run/docker.sock` (QC-88).
3. A layer-6 test under `products/tracker18/tests/architecture/` that reads each build definition and fails on a step holding `--allow-unauthenticated`, `[trusted=yes]`, `--nogpgcheck`, `--no-check-certificate`, `--insecure` or `curl -k`, and fails when it finds no build definition (QC-87).
4. `products/tracker18/tests/e2e/fetch_drivers.py` and `products/tracker18/tests/architecture/test_driver_fetch.py` are deleted, because the SDD now says `tests/e2e/` holds no driver fetch. `selenium` stays pinned in the `dev` group and locked.

How it is shown: the build command exits 0 with the network on, and `curl --unix-socket /var/run/docker.sock http://d/images/json` then lists both images. The layer-6 test is run against a temporary copy of a definition that carries each kind of forbidden step and against a tree holding no definition: both runs fail, and the committed tree passes. `ls products/tracker18/tests/e2e` lists no driver fetch and `grep -rl fetch_drivers products/tracker18 --include='*.py'` prints nothing. `uv lock --check` exits 0 from `products/tracker18`, and the project card's Test command exits 0.

What must not be weakened: the build is run by the one build command and by no test, so no test builds, pulls or starts an image (QC-87, QC-76). Nothing here starts a browser, adds a browser fixture, or writes a release line. The README's setup text stays as it is. The tracker's own code under `main.py`, `domain`, `application`, `persistence` and `web` is not touched. The fixture that drives the images and Safari, the card's end-to-end line, the README text and the run of the carried end-to-end tests belong to later stations.

Sizing: one capability, setting up the two browser images and the proof that their builds are signed and matched (SDD § 4 RT-4, § 6 `first-board` *Artifact*), with the removal of the fetch they replace kept in the same merge because it is one reversal of the same ruling. It fits one flow. It turns no red case green, because none is red when it opens.

**Category:** nfdr
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's reached-when adds a new build command, new image definitions and a new check whose pass or fail is what QC-87 enforces, which is tooling for the suite (`nfdr`) and a new observable (`changing`); it is full because the base image is left to the design (small-lane clause 2) and it adds new files in an area with no such code yet (clause 4).

**Sealed:** 2026-11-21 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
