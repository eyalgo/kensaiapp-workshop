# 宿場 Shukuba — the harness's third leg drives headless WebKit, not Safari

*Item 5 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Slug: `webkit-leg`.*

## What it is

On the owner's ruling of 2026-11-23, "Use WebKit.", the end-to-end harness's third leg stops driving Safari through `safaridriver` and drives headless WebKit through the browser-engine library that ADR-0009 names. ADR-0009 supersedes ADR-0008. The Chrome and Firefox legs stay as `browser-harness` built them. The library is pinned in the `dev` group and locked. Its WebKit build is installed by a setup step run with the network on, never during a run. The leg runs on every machine the suite runs on, this Mac included, and starts with no window. It prints one release line naming the WebKit build it drove. When the build is not installed it fails and names the setup step, and it never skips. The folds of the 2026-11-23 companion items on the PRD, SRS, FDR, SDD, ADR and NFDR are on `main` (SDD v8, NFDR v26, ADR-0009), so this station reads them as settled. The leg's seam, its release line and its failure message sit beside the harness's existing ones, and the station stops there. One station, because the leg, its pin, its release line and its failure path only mean something together.

## Reached when

1. **No Safari left.** `grep -rn safaridriver products/tracker18/tests/e2e` (fixed-string off, case-sensitive) prints nothing. Before the work it lists `drivers.py` and `failures.py`.
2. **Pinned and locked.** The library ADR-0009 names is pinned in `products/tracker18/pyproject.toml`'s `dev` group, and `uv lock --check`, run in `products/tracker18`, exits 0. Before the work `grep -n -i playwright products/tracker18/pyproject.toml` prints nothing.
3. **Setup step, not run step.** NFDR QC-76's layer-6 walk is re-aimed to match its folded text. It fails on a call in `tests/e2e/` that runs the library's install, and on a harness that names no refusal to pull for the container legs. It passes on the committed tree.
4. **Where it runs, how it starts.** The WebKit leg is in the run on this Mac and carries the leg id that the folded SDD § 4 TS-1 gives it. A harness test fails when the leg is started with a window. The leg is not keyed to the machine's operating system.
5. **One release line, and a plain failure.** A run prints one release line per leg, and the WebKit line names the build's version as the library reports it, with the library's pinned release. With the WebKit build absent, a harness test run under `pytester` shows the leg FAILED, not skipped. Its message names the setup step, the folder the leg looked in and the setting that chose it (the folded NFDR QC-82). That test and QC-82's walk, which fails on any `skip`, `skipif` or `xfail` keyed to a browser or a leg, pass.
6. **The smoke test passes.** `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`, with the WebKit build installed and both images built, exits 0. Its output shows `test_smoke.py`'s test PASSED under `chrome`, under `firefox` and under the WebKit leg's id, and shows no `SKIPPED`, `XFAIL` or `XPASS` line.
7. **The earlier walks still hold.** The project card's **Test command** exits 0.

## Guardrail

- The Chrome and Firefox legs, their images, the runtime socket and the way across are left as `browser-harness` built them, except where the shared seam must change for a third leg that has no container.
- The tracker's own code (`main.py`, `domain`, `application`, `persistence`, `web`) is not touched. The smoke test's body is not changed.
- No test skips, xfails or branches on a browser's name or on the machine's operating system. A WebKit behaviour that differs is surfaced, not hidden.
- The setup step is a command the owner runs with the network on. No test builds, pulls, installs or fetches (NFDR QC-76).
- **Not here:** the four carried tracker17 end-to-end files are `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`'s `carried-e2e-through-browsers` station, whose earlier parked station holds the prior attempt. The page-requests test and the network-off run are its `network-off-run` station, and the README's setup text is its `setup-text` station.
