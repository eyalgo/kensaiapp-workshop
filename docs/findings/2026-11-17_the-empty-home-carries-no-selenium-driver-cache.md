# Finding — the gate tool's empty home carries Playwright's browsers across and not Selenium's driver cache, 2026-11-17

*Found while writing tracker18's decision log and constraint set, by the Principal Architect's
`product-architecture` run. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/empty_home.py`, version 1.1.0, `toolchain_dirs`, at `da7d9b4` (the last commit to touch
  it as read on 2026-11-17, with the instance at `e06ea24`).
- `core/tools/gate_suite.py`, which gives a product's suite on the owner's Mac the environment
  `empty_home.changes` answers.
- `core/doctrine/engineering/testing_doctrine.md` § *A test reads nothing of the machine it runs on*.
- The product that meets it: tracker18, `products/tracker18/docs/SDD.md` § 4 RT-4 and TS-1, recorded
  in `products/tracker18/docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`.

## What is wrong

1. **The empty home carries one browser toolchain across and not the other.** `toolchain_dirs`
   pins `UV_CACHE_DIR`, `UV_PYTHON_INSTALL_DIR`, `CARGO_HOME`, `RUSTUP_HOME`, `npm_config_cache` and
   `PLAYWRIGHT_BROWSERS_PATH` to where each already resolves, so those tools find what they have. Its
   opening says why: without it, Playwright "does not fetch a browser it cannot find, so an
   end-to-end suite errors on every case for a reason that has nothing to do with the test".
   Selenium's driver manager keeps its drivers under `~/.cache/selenium`, and its cache setting,
   `SE_CACHE_PATH`, is not in the list.
2. **A product that drives browsers through Selenium meets exactly the failure the file guards
   Playwright against.** tracker18's SDD fetches the Chrome, Edge and Firefox drivers once per
   machine into that cache and runs every end-to-end test with `SE_OFFLINE` set, so a driver missing
   from the cache fails its leg (SDD § 4 RT-4). Under the gate tool's empty home the cache resolves
   inside the empty folder, so on the reading of the two files, every gate on a tracker18 change
   would fail three of its four browser legs whatever the change did. This was read from the files
   and not run: tracker18 has no code yet.
3. **The rule the empty home serves does not say whether driving the machine's installed browsers is
   allowed.** The section forbids a test to read a cache under the home folder, and to depend on
   "the system's own tools". It enforces neither for browsers, and carries Playwright's browser
   folder across on purpose. tracker18's SRS NFR-11 requires the released browsers installed on the
   machine, which are the system's own tools in the section's words. So the house holds one
   end-to-end toolchain as a working exception, and has no statement of the exception that would
   tell a second one whether it qualifies.

## Why it matters

The empty home exists so that a suite on the owner's Mac proves the same thing a container proves.
Here it would make a correct change look broken, and the first change to land on tracker18 would
meet it in its first gate.

## Not repaired here

Whether the end-to-end layer may drive the machine's installed browsers at all is the owner's call,
and it decides which repair is right: adding Selenium's cache to `toolchain_dirs` with the exception
written into the testing doctrine, or a change to tracker18's design or its SRS. It was asked as
§ 1.1 of tracker18's architecture companion, kept now at
`products/tracker18/docs/trail/architecture/cycle-2.md`.

**The owner's answer, 2026-11-17: option (a).** The gate tool's empty home carries Selenium's driver
cache across, and the testing doctrine states the end-to-end exception for released installed
browsers. The corrected tool line is `products/tracker18/docs/trail/architecture/self_answer-3.md`
§ 1.1. That repair is still owed in `core/`; this finding stays open until it lands.
