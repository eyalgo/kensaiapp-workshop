# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has no SDD, the Principal
> Architect decided how the product is built inside and recorded those choices without asking you. A
> choice reaches you here only when it sets the product's shape or carries a cost, a risk or a limit
> you would feel. A decision none of those inputs states is written into the decisions document,
> `architecture_decisions.md`. Where the product has an SDD, every such decision is a choice to
> confirm here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-12 and QC-20 say `std::fs` is confined to three owners, but the test build's scripted folder chooser and recorded help service also name it
- **Raised by:** PM — 2026-12-09
- **Which record:** NFDR QC-12 ("`settings_file` owns the one file ka-desk writes") and QC-20's *verified by* ("QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`")
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** nothing fails today; the architecture test asserts the confinement with these two files named as the only exceptions, so QC-12 and QC-20 no longer say what the test checks.
- **Where it shows:** `crates/ka-desk-app/src/adapters/folder_dialog/scripted.rs` line 22 (`std::fs::read_to_string` of the answer file) and `crates/ka-desk-app/src/adapters/help/recorded.rs` line 25 (`std::fs::create_dir_all` for the help record), both compiled only under the `test-bridge` feature (QC-28). Proposed wording: "In a release build, QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`, and `settings_file` writes the one file ka-desk keeps. The test build's scripted folder chooser and recorded help service also name `std::fs`, inside `folder_dialog` and `help`, and only behind `#[cfg(feature = "test-bridge")]` (QC-28)."
- **If a document has to be written:** none. QC-12 and QC-20 change.
- **Answer:**

### 3.2 QC-25 says ka-desk reads nothing from its start, but it reads `PATH` and `HOME` from its own environment, and the test build reads three more variables
- **Raised by:** PM — 2026-12-09
- **Which record:** NFDR QC-25 ("ka-desk reads no argument from its start, and has no other entry point")
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** QC-25's review gate at `development-design` checks a change against a set of entry points that is already incomplete.
- **Where it shows:** `crates/ka-desk-app/src/main.rs` line 76 (`HOME`, for the per-user folder QC-29 names) and line 77 (`PATH`, the fallback QC-43 requires); lines 133, 139 and 143 read `KA_DESK_TEST_LOGIN_SHELL`, `KA_DESK_TEST_FOLDER_CHOICE` and `KA_DESK_TEST_HELP_RECORD` in the test build. Proposed addition to the set: "the `PATH` and `HOME` of ka-desk's own environment, read only in `src/main.rs`; and, in the test build only, the three `KA_DESK_TEST_*` variables naming the fake login shell, the scripted chooser's answer file and the help record".
- **If a document has to be written:** none. QC-25 changes.
- **Answer:**

### 3.3 § 9's layer 5 says the end-to-end run reaches the Tauri command handlers, but the loopback bridge reaches the core's command dispatch instead
- **Raised by:** PM — 2026-12-09
- **Which record:** NFDR § 9, the test-layer table, layer 5's scope ("the test build, its page in Chromium through the bridge's loopback adapter, the Tauri command handlers, the real core")
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** the layer table claims coverage of the handlers that no automated layer gives.
- **Where it shows:** `crates/ka-desk-app/src/adapters/test_bridge.rs` lines 3, 28 and 52: the loopback bridge is an adapter, QC-6 forbids an adapter to import `src/entrypoints/`, so it hands each command to `Desk::handle`, which each Tauri handler only delegates to. Proposed wording: "…through the bridge's loopback adapter, the core's command dispatch that each Tauri command handler delegates to, the real core…; the handlers themselves, like the Tauri adapter, are reached by no automated layer".
- **If a document has to be written:** none. § 9 changes.
- **Answer:**

### 3.4 ADR-0008's closed lists of ports and adapters leave out the help and window-title ports, and QC-12 names no owner for the window's title
- **Raised by:** PM — 2026-12-09
- **Which record:** `adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md` § Decision (lines 24–29), and NFDR QC-12
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** QC-12's one-owner rule has no owner for setting the window's title, and ADR-0008's lists, which are stated as closed, no longer match the crates.
- **Where it shows:** the app crate holds `crates/ka-desk-app/src/adapters/help.rs` and `crates/ka-desk-app/src/adapters/window_title.rs`, behind ports in `crates/ka-desk-core/src/ports/native.rs`; ADR-0008 lists neither port nor either adapter, and QC-12 names `help` but not `window_title`. Proposed: the decision log records both ports and adapters, as a later record does for an Accepted ADR, and QC-12 gains "`window_title` owns setting the window's title".
- **If a document has to be written:** none. A later record beside ADR-0008, and QC-12, change.
- **Answer:**

### 3.5 The NFDR names no window for an advisory exception, so the security step's 7-day default decides it, and it had lapsed by the time the first exception was written
- **Raised by:** PM — 2026-12-09
- **Which record:** NFDR § 2, QC-23 and its *Advisory exception record* line ("This document names no window of its own")
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** each exception is renewed every 7 days by default. The first, RUSTSEC-2026-0543 (chrono, unmaintained, not reached by any ka-desk crate), was published 2026-09-14, so the default window had closed before it was recorded; it was renewed the same day and now lapses 2026-12-16.
- **Where it shows:** `checks/deps/advisory_exceptions.toml`, the RUSTSEC-2026-0543 entry; the instance's upkeep register row for it, every 7 days. The NFDR states on purpose that it names no window; this item asks whether it should, for an advisory with no fix that ka-desk does not reach.
- **If a document has to be written:** none. QC-23 changes, or confirms the default with its reason.
- **Answer:**

### 3.6 The pin that keeps tinypool at a fixed release lives in a file no record names, `web/pnpm-workspace.yaml`
- **Raised by:** PM — 2026-12-09
- **Which record:** NFDR QC-24 (the dependency design gate) and § 2; or SDD § 3, whichever names the web package's files
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** nothing fails; the pin answers two critical advisories (GHSA-5gmw-xhrv-c9v3, GHSA-85c8-ppgw-ccpr) on a dev dependency, and a later change that removes the file would bring them back with no gate noticing, because it adds no package.
- **Where it shows:** `web/pnpm-workspace.yaml` exists and holds the `overrides` entry; pnpm 11 no longer reads `pnpm.overrides` from `package.json`. `grep -n pnpm-workspace docs/*.md` prints nothing.
- **If a document has to be written:** none. A record names the file and why it exists.
- **Answer:**

### 3.7 Several of the app's adapters drop an error with no log line, because the one log takes only a core failure
- **Raised by:** PM — 2026-12-09
- **Which record:** NFDR § 7, QC-36 (each failure the core meets writes one line to the system log); ADR-0008's port for the log
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** the Rust packet's rule that an error is never discarded, and where continuing is correct it is logged at `warn` with why. The adapters have no log to write to, so fixing it needs an interface the records do not give: a new failure kind, a log handed to each adapter, or an adapter log line QC-36 does not list.
- **Where it shows:** `crates/ka-desk-app/src/adapters/settings_file.rs` lines 63, 82 and 98; `crates/ka-desk-app/src/adapters/login_environment.rs` lines 100, 103, 115 and 117; `crates/ka-desk-app/src/adapters/folder_dialog.rs` line 37; `crates/ka-desk-app/src/adapters/test_bridge.rs` line 45 (test build only); `window_title.rs` line 24 and `logger.rs` line 46 drop one each with a comment saying why, and no log line.
- **If a document has to be written:** none. QC-36, or the log port's decision, says how an adapter reports a failure it continues past.
- **Answer:**

**How it closes.** `product-architecture` folds it on its next run like any other item here.
