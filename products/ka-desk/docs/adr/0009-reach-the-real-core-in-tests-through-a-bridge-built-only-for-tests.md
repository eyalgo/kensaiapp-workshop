# ADR-0009: Reach the real core in end-to-end tests through a loopback bridge built only for tests

**Status:** Accepted
**Date:** 2026-11-24

## Context

ka-desk is a product the owner uses, with code, so its behaviour is tested with Behave (`nfdr.md` § 9,
the owner's criteria of 2026-11-10 in the authoring prompt), and its end-to-end tests drive it through
its real entry point (`<CORE>/doctrine/engineering/testing_doctrine.md`, layer 5). Behave reaches a
product through a command, a server or a browser; the browser way in opens a page in headless Chromium
through Playwright (`<CORE>/templates/behave-starter/README.md` § *The three ways in*). The TypeScript
packet's layer 5 is Playwright too. But on macOS the Tauri window's web view cannot be driven that
way: Tauri's own WebDriver route supports Windows and Linux on the desktop, because Apple ships no
WebDriver for WKWebView (`https://v2.tauri.app/develop/tests/webdriver/`, read 2026-11-24). A command
reaches no screen, and a server reaches no page.

## Decision

A test build of ka-desk, made with a cargo feature that is off by default, serves the built web surface
on the loopback address and carries the surface's commands to the real core through a loopback bridge.
In that build the surface's composition root wires the loopback bridge adapter in place of the Tauri
one. The end-to-end tests and the Behave scenarios drive that page in a browser, and the core behind it
is the real core, talking to a scripted journey server the tests commit. A release build holds no
bridge and no listening socket.

## Alternatives ruled out

- **A WebDriver server embedded in the app, such as Tauri's embedded provider** — drives the real
  window on macOS, but the Behave starter's browser way in is Playwright on Chromium, not WebDriver, so
  it needs a way in the starter does not ship, and the release app would carry a WebDriver server
  unless it too is test-only.
- **A paid WebDriver for macOS** — a cost and an account for one owner's tool.
- **No end-to-end test through the surface; test the core alone** — leaves the draw-to-press path
  untested at layers 5 and 7, which the testing doctrine does not allow a product with a screen.

## Consequences

- The end-to-end tests and the Behave scenarios run the real core and the real surface, in Chromium,
  not in the system web view the owner sees. What differs between the two engines, and the window
  itself opening, are checked by the owner's own use at release, not by these tests.
- The tests exercise a build that differs from the release by one feature, and that feature's absence
  from a release build is its own constraint (`nfdr.md` QC-28).
- The surface reaches the core through a port with two adapters, so the bridge is one seam, not a
  second app.
- Undoing this means choosing another way to drive the window, which touches the bridge adapters and
  the test tree only.

## Traces to

- `architecture_decisions.md` D-7 (this decision, not stated by any document read).
- `<CORE>/templates/behave-starter/README.md` § *The three ways in*;
  `<CORE>/doctrine/engineering/languages/typescript/testing.md`, layer 5.
- `https://v2.tauri.app/develop/tests/webdriver/`, read 2026-11-24.
- The owner left this choice to the architect (`trail/architecture/cycle-1.md` § 2.9, the owner's answer).

## Binds

QC-10, QC-28
