# NFDR — ka-desk

**Status:** Draft
**Owner:** Principal Architect
**Version:** 1 — first authoring: the structure, reach, privacy, live-reading, recovery and failure-visibility obligations of a Rust core and a web surface in a Tauri window that reaches KensaiApp only through the journey server, all proposed with no SRS and no SDD, for the owner to confirm.
**Inputs read:** FDR Settled · PRD Settled · Finish line no Status line · the owner's answers to the project-setup interview (`trail/prd/cycle-1.md`) no status line · `docs/proposals/2026-11-19_kensaiapp-management-app/` (`brief.md`) Proposed · `docs/proposals/2026-11-19_kensaiapp-management-app/` (`material/`) no status line · fdr_decisions.md no status line · `trail/fdr/cycle-1.md` no status line · `trail/fdr/cycle-2.md` no status line · `trail/prd/cycle-2.md` no status line · `trail/prd/self_answer-1.md` no status line · architecture_decisions.md no status line (written by this revision) · project doctrine (`ka-desk_doctrine.md`, `ai_responsibility.md`) no status line, stamped templates with no rule added · `<CORE>/tools/kensaiapp_journey/server.py` module description, read 2026-11-24, no status line

> The NFDR is the product's **standing obligations, consolidated and verifiable**: every quality
> constraint a change is checked against, derived from the FDR, the PRD and the documents the
> project card's `Source material:` line names, from the ADR records and the doctrine defaults, or
> from an entry of the decisions document, `architecture_decisions.md` — never invented here.
> ka-desk has no SRS and no SDD. It is updated in place with versioning (unlike the ADRs, which
> supersede). The project's finish line sets what the NFDR covers and is never the source of a
> constraint. A decision none of the product's documents states is written into the decisions
> document as a choice the owner confirms, never straight into the NFDR as a rule.
> **Every entry carries a stable typed ID** (`QC-n`, never reused or renumbered), **a
> `verified by:` tail** naming the command, test layer, or review gate that fails when the
> obligation is broken, and **an inline trace tag** naming the fact it realizes: an FDR rule, a PRD
> or `Source material:` statement, an ADR record, a doctrine default, or an entry of the decisions
> document (`*(traces to: architecture_decisions.md D-<n>)*`). An entry with no nameable
> verification is not yet an entry. A conditional section that does not bind this product is
> declared not applicable with the reason — never silently omitted.
> **`Inputs read:` names every input this revision read and the status each carried at the time** —
> an obligation derived from a Draft source is still binding, and the line is how a later reader
> knows which ones were.

Every command below runs from `products/ka-desk/`. The Rust commands run over the Cargo workspace
there; the web commands run over the package in `web/`.

---

## 1. Structural integrity

### 1.1 Architectural invariants

- **QC-1:** Every reading of a journey, every move and every launcher start or stop is a tool call to
  the journey server, made by the `journey_server` adapter in `crates/ka-desk-app`. No other module
  starts a process, and no module reads a file inside an instance folder.
  — *verified by:* structural check, test layer 6: `cargo test -p ka-desk-app --test architecture`
  asserts that `std::process` and `tokio::process` are named only in `src/adapters/journey_server.rs`
  and its submodules *(traces to: ADR-0002; FDR PD-1, R-70)*
- **QC-2:** The web surface holds no journey rule. What waits and in what order, the header's words,
  which moves are offered, each started move's mark and each answer's state come from the view the
  core sends, and the surface draws them in the order given, without sorting, filtering or deriving
  them. — *verified by:* named review gate at `development-design`, for every change that touches
  `web/src/view/`. No command can check it: whether a piece of TypeScript is a rule of the journey is
  a judgement about meaning, and a scan for `.sort(` or `.filter(` would flag drawing code as well as
  rules. *(traces to: ADR-0004; FDR PD-1, R-41)*
- **QC-3:** In the core, a started move becomes done only when a journey reading shows it done. The
  server's outcome `started` moves a move to *started* and never to *done*, and nothing else moves a
  started move at all while ka-desk runs. — *verified by:* test layer 1, `cargo test -p ka-desk-core`,
  the move-state tests, which hand the domain a `started` outcome and assert the move is not done
  until a reading shows it *(traces to: ADR-0002; FDR R-43, R-44, OOS-11)*
- **QC-4:** The web package depends on no component framework and no 3D engine, and no module asks a
  canvas for a `webgl` or `webgl2` context. — *verified by:* structural check, test layer 6:
  `pnpm --dir web exec vitest run tests/architecture`, which reads `web/package.json` and `web/src/`
  *(traces to: ADR-0006; ADR-0007)*

### 1.2 Forbidden imports

The one graph. Each module's allowed and forbidden imports are stated together here and nowhere
else.

- **QC-5:** `crates/ka-desk-core` (the `domain` and `ports` layers) may import only itself and the
  standard library's `core`, `alloc` and the parts of `std` that reach no machine, plus `serde` for
  the shapes of the view. It must not import from: `ka-desk-app`, `tauri` or any `tauri-*` crate,
  `tokio`, any HTTP, process, file-dialog or clipboard crate, or any adapter.
  — *verified by:* the build: `crates/ka-desk-core/Cargo.toml` names none of them, so an import fails
  `cargo build --workspace`; and structural check, test layer 6,
  `cargo test -p ka-desk-app --test architecture`, which reads that manifest's dependency list
  *(traces to: ADR-0008; `<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers*)*
- **QC-6:** `crates/ka-desk-app/src/adapters/` may import `ka-desk-core`'s `domain` types and `ports`,
  and the libraries that reach the machine. It must not import from `src/entrypoints/` or from
  `src/main.rs`, and no adapter imports another adapter.
  — *verified by:* structural check, test layer 6, `cargo test -p ka-desk-app --test architecture`
  *(traces to: ADR-0008)*
- **QC-7:** `crates/ka-desk-app/src/entrypoints/` (the Tauri command handlers) may import
  `ka-desk-core` and `tauri`. It must not import from `src/adapters/`; a handler is handed what it
  calls and holds no branching beyond delegation. Only `src/main.rs` imports an adapter.
  — *verified by:* structural check, test layer 6, `cargo test -p ka-desk-app --test architecture`
  *(traces to: ADR-0004; ADR-0008; `arch_defaults.md` § *Application Layer*, § *Composition Root*)*
- **QC-8:** `web/src/view/` may import `web/src/motion/` and the `type` declarations of
  `web/src/bridge/`. It must not import from `@tauri-apps/api` or any `@tauri-apps/*` package, from
  `web/src/bridge/`'s adapters, or from `web/src/main.ts`.
  — *verified by:* structural check, test layer 6, `pnpm --dir web exec vitest run tests/architecture`
  *(traces to: ADR-0004; ADR-0008)*
- **QC-9:** `web/src/motion/` may import nothing of the product but `web/src/logger.ts`. It must not
  import from `web/src/view/`, `web/src/bridge/` or `@tauri-apps/*`.
  — *verified by:* structural check, test layer 6, `pnpm --dir web exec vitest run tests/architecture`
  *(traces to: ADR-0006; ADR-0008)*
- **QC-10:** `web/src/bridge/` declares the port the surface reaches the core through, and holds its
  two adapters: the Tauri adapter, the only module in `web/src/` that imports `@tauri-apps/api`, and
  the loopback adapter, which only the test build's composition root wires. `web/src/bridge/` must not
  import from `web/src/view/` or `web/src/motion/`. Only `web/src/main.ts` imports an adapter.
  — *verified by:* structural check, test layer 6, `pnpm --dir web exec vitest run tests/architecture`
  *(traces to: ADR-0008; ADR-0009)*

### 1.3 Layer isolation

- **QC-11:** `ka-desk-core` reaches no process, network, file, environment variable or clock, by
  import or by call: `std::fs`, `std::process`, `std::net`, `std::env::var`, `std::env::vars`,
  `std::thread::sleep`, `SystemTime::now` and `Instant::now` are listed under `disallowed-methods` and
  `disallowed-types` in `crates/ka-desk-core/clippy.toml`. — *verified by:*
  `cargo clippy --workspace --all-targets -- -D warnings` *(traces to: ADR-0008;
  `languages/rust/conventions.md`, the bullet on the four layers)*
- **QC-12:** In `ka-desk-app`, each kind of machine access has one owner: the `journey_server` adapter
  owns the server's child process and its standard input and output; `settings_file` owns the one
  file ka-desk writes; `system_clock` owns the clock; `clipboard` owns the clipboard; `folder_dialog`
  owns the folder chooser; `logger` owns standard error. No other module of the crate does any of
  these. — *verified by:* structural check, test layer 6,
  `cargo test -p ka-desk-app --test architecture`, which asserts where each of `std::process`,
  `std::fs`, `std::io::stderr`, `eprintln!`, `SystemTime::now`, the clipboard plugin and the dialog
  plugin is named *(traces to: ADR-0002; ADR-0008)*
- **QC-13:** In the web surface, every animation is started through `web/src/motion/`, which owns the
  pause control's state and the reduced-motion setting. With either on, no animation runs: no element
  has a running CSS animation and `document.getAnimations()` holds none in the running state. With
  motion stopped, a change of state is still marked by its word. `web/src/logger.ts` owns the console.
  — *verified by:* test layer 4, `pnpm --dir web exec vitest run tests/ui`, the motion tests, which turn
  each on in turn and assert no animation runs; and structural check, test layer 6, which asserts that
  `animate(` and `console.` appear only in `web/src/motion/` and `web/src/logger.ts`
  *(traces to: ADR-0006; FDR R-59, R-60, R-61)*

### 1.4 Replaceability

The FDR promises no replacement for the journey server (`fdr.md` PD-2), so the first entry is about
the server changing, not about swapping it.

- **QC-14:** A change to the journey server's tools, their schemas or its transport touches the
  `journey_server` adapter in `crates/ka-desk-app` only, and the port it implements only where the
  server gains or loses something ka-desk shows. No other layer changes.
  — *verified by:* named review gate at `development-design`, when a change touches the adapter or the
  port. No command can tell a change caused by the server from one made for another reason.
  *(traces to: ADR-0002; FDR PD-2)*
- **QC-15:** Swapping where or how the two kept things are stored touches the `settings_file` adapter
  only. — *verified by:* named review gate at `development-design`, when a change touches the settings
  store port or its adapter. No command can tell, before a swap is made, which layers it should have
  touched; the settings store's contract suite (§ 9, layer 2) then holds the new adapter to the port
  *(traces to: ADR-0008; FDR R-13)*
- **QC-16:** Replacing the Tauri shell touches `crates/ka-desk-app` and the Tauri adapter in
  `web/src/bridge/` only; `ka-desk-core`, `web/src/view/` and `web/src/motion/` do not change.
  — *verified by:* structural check, test layer 6: QC-5, QC-8 and QC-9 keep those three free of any
  `tauri` import, which is what makes the swap stop at the boundary *(traces to: ADR-0001; ADR-0004)*

## 2. Security

The trust boundaries, in the order data crosses them: (a) the journey server's standard output, which
carries text that runs wrote into journey files; (b) the page in the web view, which draws that text
and sends commands to the core; (c) the folder the owner chooses; (d) the settings file read at start;
(e) the two font hosts the page reaches. The threat that matters is an instruction or markup carried
in journey text, drawn by a page that can ask the core for moves.

- **QC-17:** Every answer from the journey server is parsed against the declared output shape of the
  tool that gave it, in the `journey_server` adapter, before any of it reaches the domain. An answer of
  any other shape is a typed error, and the reading is not used. — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the adapter's tests against a scripted server that answers with missing
  fields, wrong types and lines that are not JSON *(traces to: ADR-0002;
  `<CORE>/doctrine/engineering/quality_defaults.md` § *Input at the boundary*)*
- **QC-18:** Text that comes from the journey — names, questions, reasons, paths, a launcher's output —
  reaches the page as text only. No module in `web/src/` uses `innerHTML`, `outerHTML`,
  `insertAdjacentHTML`, `document.write` or `eval`. — *verified by:* structural check, test layer 6,
  `pnpm --dir web exec vitest run tests/architecture`; and test layer 4, a view test that draws a seed
  named `<img src=x onerror=alert(1)>` and asserts it shows as those characters and adds no element
  *(traces to: ADR-0004; `quality_defaults.md` § *Outside content*)*
- **QC-19:** The page runs under a content security policy, set in the Tauri configuration, that
  allows scripts only from the app itself, with no inline script and no `eval`; styles from the app
  and `https://fonts.googleapis.com`; fonts from the app and `https://fonts.gstatic.com`; and no other
  connection. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, a test that reads the policy
  from `crates/ka-desk-app/tauri.conf.json` and asserts each directive *(traces to: ADR-0004; FDR R-66;
  `quality_defaults.md` § *The boundary set*)*
- **QC-20:** ka-desk opens no path it is given. A path the journey server returns is shown and copied
  (`fdr.md` R-53), and the folder the owner chooses is handed to the server; neither is ever read,
  written or listed by ka-desk. — *verified by:* structural check, test layer 6: QC-12 confines
  `std::fs` to `settings_file`, and `cargo test -p ka-desk-app --test architecture` asserts that the
  settings adapter opens only the path it builds from the operating system's per-user config folder
  *(traces to: FDR R-49, R-54, PD-3; `quality_defaults.md` § *Input at the boundary*, the path bullet)*
- **QC-21:** A folder the owner adds reaches the server only as an absolute path to a directory that
  exists when it is added. Anything else is refused at the boundary and never sent.
  — *verified by:* test layer 1, `cargo test -p ka-desk-core`, the instance-list tests, with relative
  paths, empty paths and paths to files *(traces to: FDR R-9, R-10; `quality_defaults.md` § *Input at
  the boundary*)*
- **QC-22:** No secret is committed to the product's tree, and none is written to standard error, to
  the screen or to a commit. ka-desk reads no credential: it reads no `.env` file and takes no secret
  from the environment. — *verified by:* the secrets scan `development-security` runs
  over the change's diff; and structural check, test layer 6, which asserts `std::env::var` is named
  only in `src/main.rs` *(traces to: `quality_defaults.md` § *Secrets*)*
- **QC-23:** A dependency with a known critical advisory that reaches ka-desk blocks the next release:
  it is fixed, or recorded as not reached in the advisory exception record, before a release is built.
  — *verified by:* `cargo audit` and `pnpm --dir web audit --audit-level critical`, run as the release
  gate; the window has no command, because ka-desk has no release schedule, so the gate itself is the
  moment the owner sees the advisory *(traces to: architecture_decisions.md D-8; `quality_defaults.md`
  § *Dependencies*)*
- **QC-24:** A dependency is added deliberately: a change that adds a crate to a `Cargo.toml` or a
  package to `web/package.json` names it and why in its design. — *verified by:* named review gate at
  `development-design`. No command in this house checks a manifest's diff against a design today; the
  gate holds until one exists *(traces to: `quality_defaults.md` § *Dependencies*)*
- **QC-25:** The set of points where data or control enters ka-desk is: the start command's arguments
  (QC-38); the settings file; the journey server's standard output; the folder
  chooser's result; the commands the page sends the core (QC-26); and, in the test build only, the
  loopback bridge (QC-28). ka-desk has no other. — *verified by:* named review gate at
  `development-design`, triggered by a change that adds an entry point. A scanner can find a new
  socket, it cannot find a new trust assumption. *(traces to: `quality_defaults.md` § *The boundary
  set*)*
- **Advisory exception record:** `checks/deps/advisory_exceptions.toml`, the file `development-security`
  writes when this line names none. An entry stands until the next release gate, where it is read
  again; it is renewed by re-recording why ka-desk does not reach the advisory.

## 3. Authentication & access control

**Identity is not applicable.** ka-desk serves one owner, on that owner's own computer, with no user
accounts and no remote access (`fdr.md` PD-4, PD-6, OOS-6, OOS-8). The boundary that makes it true is
that a release build listens on no socket (QC-28), so no one but the person at the computer reaches it.
Any second user, any remote access or any listening port in a release build would make this section
bind.

**The privilege half binds**, because the page and the core have different reach.

- **QC-26:** The page may send the core only ka-desk's own commands: read the view, ask for a move,
  send an answer, add an instance, remove an instance, open a project, choose a folder, copy a path,
  set motion paused. Its Tauri capability grants no permission of the `shell`, `fs`, `http`, `process`
  or `opener` plugins. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, a test that reads
  `crates/ka-desk-app/capabilities/` and the registered command list and asserts both sets
  *(traces to: ADR-0004; `quality_defaults.md` § *Capability*)*
- **QC-27:** The core's reach is: it starts exactly one program, the journey server QC-38 names; it
  writes exactly one file, the settings file; it opens no network connection; it reads no file in any
  instance folder. — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a run of the
  test build against a scripted server that records the spawn it received and a temporary home whose
  only written file is asserted after the run; with QC-12 and QC-20 at layer 6 *(traces to: ADR-0002;
  ADR-0003; FDR PD-1, PD-3, R-49; `quality_defaults.md` § *Capability*)*
- **QC-28:** A release build holds no listening socket. The loopback bridge exists only under the cargo
  feature `test-bridge`, which is not in the crate's `default` features, and the web surface's loopback
  adapter is wired only when that build is made. — *verified by:* structural check, test layer 6,
  `cargo test -p ka-desk-app --test architecture`, which asserts the module sits behind
  `#[cfg(feature = "test-bridge")]` and that `default` in `crates/ka-desk-app/Cargo.toml` does not
  name it *(traces to: ADR-0009)*

## 4. Privacy, data retention & compliance

- **QC-29:** ka-desk keeps exactly two things between runs, in one settings file in the operating
  system's per-user config folder for the app: the list of instance folders and which project was open
  last. It writes no other file anywhere, keeps no log file and keeps no started-move mark.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the settings adapter's tests, which write
  and read back the file in a temporary folder and assert its keys are exactly those two; with QC-27
  *(traces to: FDR R-13, R-14, PD-4)*
- **QC-30:** Nothing about the owner's projects leaves the computer. The only destinations ka-desk
  reaches are the two font hosts of QC-19, reached by the page for the two typefaces; the core reaches
  none. — *verified by:* test layer 2, the policy test of QC-19, and QC-27's layer-5 run, which asserts
  the core made no connection *(traces to: FDR PD-5, R-66; `quality_defaults.md` § *The boundary set*,
  the destinations bullet)*
- **QC-31:** ka-desk holds no personal data. — *verified by:* named review gate at `development-specs`
  and `development-design`, re-reviewed whenever a change adds a field to the settings file or to the
  view; there is no machine check for a reason to hold a field *(traces to: PRD § Data & Privacy;
  `quality_defaults.md` § *Data*)*

## 5. Performance & capacity

- **QC-32:** A change to a journey file appears on the screen within 2 seconds of the file changing,
  with no reload, on a project of 28 seeds not yet picked and 79 stations in its trail as well as on
  one of tracker18's size. — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a
  timing test of the test build against a scripted journey server that serves each size and changes
  its answer at a known moment; the test asserts the page shows the change within 2 seconds of that
  moment. That measures ka-desk's own share. The real server's reading time on the largest project is
  not in it, because a test may not run the core's server against the owner's instances, so the full
  bar is also read by the owner at release, as the PRD reads it *(traces to: PRD § Success Metrics,
  *Live*; FDR RN-4; ADR-0005)*

## 6. Availability & reliability

- **QC-33:** When the journey server's process exits, closes its output or answers with an error the
  transport cannot recover from, the core keeps the last reading, marks it old, offers no move and no
  answer, and starts a new server process at the next reading. A reading from the new process clears
  the mark. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the adapter's tests against a
  scripted server that exits mid-run; and test layer 1, the domain's tests of the old-reading state
  *(traces to: FDR R-50, R-51; ADR-0002; ADR-0005)*
- **QC-34:** No call to the journey server runs on the window's event loop, so a server that does not
  answer leaves the window responsive and the last reading on screen. — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, a test whose scripted server never answers and which asserts a second
  command is served while the first waits *(traces to: FDR R-50; ADR-0005)*
- **QC-35:** With no network, every part of the screen works, drawn in fallback typefaces: the font
  stylesheet is loaded so that its failure blocks nothing, and every font stack in the tokens ends in a
  typeface on the computer. — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a
  run with both font hosts blocked that makes a move and asserts it is offered and asked *(traces to:
  FDR R-67)*

## 7. Observability & monitoring

ka-desk is a window started from a terminal (`fdr.md` R-1), and it keeps no log file (QC-29), so the
terminal's standard error is where a failure is made visible outside the window.

- **QC-36:** Each failure the core meets — the server not starting, an answer of the wrong shape, the
  settings file unreadable — writes one line to standard error, naming what failed and the input it
  failed on. No stack trace reaches the window. — *verified by:* test layer 2, `cargo test -p
  ka-desk-app`, the logger's tests and the adapters' error-path tests, which read what was written to
  a fake sink *(traces to: `quality_defaults.md` § *Failure visibility*; FDR R-1, R-13)*
- **QC-37:** Each move ka-desk asks for, and each answer it sends, writes one line to standard error:
  the time, the instance, the project, the move or the question, the seat the server named, and the
  outcome. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, a test with a fake clock and a
  scripted server that asserts the line for a started and for a refused move *(traces to: FDR R-42,
  R-47; `<CORE>/templates/product-templates/nfdr_template.md` § 7, the events that prove an action)*

## 8. Operational constraints

The execution context — headless, the test command, parallelism — is the project card's
(`system/projects/ka-desk/project.md`). This section holds only what goes beyond it. The product has no
CI (an inventory of the instance's tracked files found no CI configuration), so by the packet defaults
its gates run on the owner's Mac; no environment entry is recorded here.

- **QC-38:** ka-desk is started by one command from a terminal, run from this workshop's code. The
  command names, in its arguments, the shared core folder whose journey server ka-desk starts; ka-desk
  stores no core path. With none named, or a folder that
  holds no journey server, the screen shows that the server cannot be reached. — *verified by:* test
  layer 2, `cargo test -p ka-desk-app`, the composition root's argument tests; and QC-29's test, which
  asserts no core path is kept *(traces to: ADR-0003; FDR R-1, R-13, R-50, PD-8)*
- **QC-39:** The journey-server adapter speaks the server's stdio transport: one JSON-RPC 2.0 message
  per line, the server started with no `--role`, and every call carrying `instance_root`. It calls only
  the tools the server listed when it started, and a tool the listing lacks makes the part or the move
  that needs it not offered, never an error on screen. — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the adapter's tests against a scripted server whose listing leaves tools
  out *(traces to: ADR-0002; ADR-0003; FDR R-68)*

## 9. Test strategy

The layer set is **not defined here** — it is `<CORE>/doctrine/engineering/testing_doctrine.md`, and
this table is one project's realization of it. Tooling and paths come from the Rust and TypeScript
packets (`languages/rust/testing.md`, `languages/typescript/testing.md`). If this table and the
doctrine disagree on the layers, this table is the copy and is wrong.

| Level | Scope | Tool | Where it lives |
|---|---|---|---|
| 1 — Unit | `ka-desk-core`: every rule of the screen — waiting order, header words, move offers and marks, answer states, the instance list, the old-reading state — with `mockall`'s checked mocks for the ports; `web/src/motion/`'s state; `web/src/logger.ts` | `cargo test -p ka-desk-core`; Vitest | `crates/ka-desk-core/src/` unit modules; `web/tests/unit/` |
| 2 — Integration | `ka-desk-app`'s adapters: `journey_server` against a scripted MCP stdio server the tests commit; `settings_file` in a temporary folder; the logger; the composition root's argument handling; the Tauri configuration, policy and capability tests; contract suites for the hand-written fakes of the clock, the settings store and the journey server's process | `cargo test -p ka-desk-app` | `crates/ka-desk-app/tests/` |
| 3 — Application | omitted | — | — |
| 4 — UI | `web/src/view/` draws a given view truthfully; `web/src/motion/` stops all motion | Vitest Browser Mode | `web/tests/ui/` |
| 5 — End-to-End | the test build, its page in Chromium through the bridge's loopback adapter, the Tauri command handlers, the real core, a scripted journey server: golden path, the waiting, running and resting states, a refused move, the server gone, no network, the 2-second timing | Playwright | `web/tests/e2e/` |
| 6 — Architecture | the import graph of § 1.2, the isolation of § 1.3, QC-1, QC-4, QC-18, QC-20, QC-22, QC-28 | `cargo test`, Vitest | `crates/ka-desk-app/tests/architecture.rs`; `web/tests/architecture/` |
| 7 — Specification | the FDR's rules as Behave scenarios | Behave | `features/` |

- **Layer 3 is omitted.** The command handlers carry no logic (QC-7), so a layer that enters inside the
  boundary would run the same use cases layer 1 runs with mocks and layer 5 runs through the page. It
  adds no door the other two lack.
- **Layer 4 applies**, because ka-desk has a screen.
- **The bridge's Tauri adapter is reached by no automated layer.** On macOS nothing drives the Tauri
  window (ADR-0009), so the adapter is kept to a thin mapping of the bridge port onto Tauri's command
  call, and the window opening and that mapping are checked by the owner's own use at each release.
- **Layers 6 and 7 are QA-role ATDD work.** QA is fork-invoked on this instance and not a step of the
  chain (`system/CROSS_ROLE.md` § *Hand-off spine*), so they are recorded as QA-owned. Until QA writes
  them for a change, the Tech Lead's structural verification at `development-plan` reads § 1.2 and
  § 1.3, and the layer-7 scenarios are the change's red where QA is forked.
- **A test reads nothing of the machine.** No test starts the core's real journey server or reads an
  instance on the owner's computer; the scripted server and every fixture journey are committed beside
  the tests (`testing_doctrine.md` § *A test reads nothing of the machine it runs on*).

The Behave line below records whether this product needs its behaviour tested with Behave. `behave`
means it does. `none — <reason>` means it does not, and the reason says why. Behave is one tool for
every product, whatever languages the product is written in, so the line names no language.

**Behave:** behave

The way-in line below records how Behave reaches this product, one of the three ways in the Behave
starter ships (`<CORE>/templates/behave-starter/README.md` § *The three ways in*).

**Behave way in:** browser

## 10. Verification map

| QC | Check | Command / layer | Runs over | Gated at |
|---|---|---|---|---|
| QC-1 | only the journey-server adapter starts a process | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-3 | `started` never becomes done | `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation` |
| QC-4 | no component framework, no 3D engine, no WebGL context | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation` |
| QC-5 | `ka-desk-core` manifest and imports | `cargo build --workspace`; `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-6 | adapters' imports | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-7 | entrypoints import no adapter | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-8 | view's imports | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation` |
| QC-9 | motion's imports | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation` |
| QC-10 | bridge's imports; only `main.ts` imports an adapter | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation` |
| QC-11 | the core reaches no machine | `cargo clippy --workspace --all-targets -- -D warnings` | the tree | `development-implementation` |
| QC-12 | one owner per kind of machine access | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-13 | motion stops under pause and reduced motion; animations only in motion | `pnpm --dir web exec vitest run tests/ui` (layer 4); `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation` |
| QC-16 | the swap stops at the shell | covered by QC-5, QC-8, QC-9 (layer 6) | the tree | `development-implementation` |
| QC-17 | server answers parsed at the adapter | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-18 | journey text drawn as text | `pnpm --dir web exec vitest run tests/architecture` (layer 6); `pnpm --dir web exec vitest run tests/ui` (layer 4) | the tree | `development-implementation` |
| QC-19 | content security policy | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-20 | no given path is opened | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-21 | added folder validated | `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation` |
| QC-22 | no secret committed; env read only in `main.rs` | the `development-security` secrets scan; `cargo test -p ka-desk-app --test architecture` (layer 6) | the change; the tree | `development-security`; `development-implementation` |
| QC-23 | no critical advisory reached | `cargo audit`; `pnpm --dir web audit --audit-level critical` | the tree | release |
| QC-26 | the page's commands and grants | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-27 | the core's spawn, write and connection sets | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-28 | no bridge in a release build | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-29 | exactly two things kept | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-30 | no destination but the font hosts | `cargo test -p ka-desk-app` (layer 2); `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-32 | 2 seconds, at both sizes | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-33 | server gone, then back | `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation` |
| QC-34 | no server call on the event loop | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-35 | usable with no network | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-36 | one stderr line per failure, no stack trace | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-37 | one stderr line per move and answer | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-38 | the start command names the core | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-39 | the stdio transport and the listed tools | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |

---

## NFDR Review Notes

- **RN-1:** Every obligation here is proposed, not recorded from a design. ka-desk has no SRS and no
  SDD (`project.md`, `Definition: prd-and-finish-line`), and the owner confirmed on 2026-11-19 that the
  Principal Architect proposes the architecture and the owner confirms it (the brief § *What the app
  needs from the shared core*, item 1, "exactly"). — *because* there is no design document to record
  from *(re: all entries; source: the brief; `architecture_decisions.md`)*
- **RN-2:** The brief's table places three rows in the decision log and three in this document (the
  brief § *Only the PRD and the finish line are written first*). Its rows land as: the Rust core, web
  surface and Tauri shell, ADR-0001; never writing in a journey folder and sending intents, ADR-0002
  with QC-1 and QC-27; only through the MCP server, ADR-0002; how soon a change appears, QC-32; motion
  paused and reduced motion honoured, QC-13; the owner's machine with no account and no database,
  § 3's not-applicable statement, QC-29 and QC-30. — *because* the brief is Proposed, so each row is
  placed here as a reading of it, not as a ruling *(source: the brief)*
- **RN-3:** The 2-second bar of QC-32 is verified in two parts, ka-desk's share by a test and the
  server's share by the owner at release. — *because* a test that ran the real journey server against
  the owner's instances would read the machine it runs on, which the testing doctrine forbids
  *(re: QC-32; source: `testing_doctrine.md` § *A test reads nothing of the machine it runs on*)*
- **RN-4:** No gate-environment entry is recorded in § 8. — *because* the inventory of the instance's
  tracked files found no CI configuration, and with no CI the packet defaults run the gates on the
  owner's Mac, so the defaults resolve and no decision is owed. The gate tool's own check was not run:
  it needs a change's worktree and key, and no change exists yet. *(re: § 8; source:
  `<CORE>/prompts/gate_suite.md` § *Step 2*, § *The check*; `languages/README.md` § *Gate environment
  defaults*)*
- **RN-5:** The Behave call is `behave`: ka-desk is a product this house owns, with code, that a person
  uses (the owner's criteria of 2026-11-10, rule 1). The way in is `browser`, and it reaches ka-desk
  only through the test build of ADR-0009. — *because* on macOS the Tauri window cannot be driven by
  Playwright or by Tauri's own WebDriver, a command reaches no screen and a server reaches no page. If
  ADR-0009 is not confirmed, the way in goes back to unpicked *(re: § 9; source: ADR-0009)*
- **RN-6:** The project card's `Test command:` still reads `pytest tests/` and its `Languages:` line is
  blank, as stamped. Neither is right for a Rust and TypeScript product, and neither is this
  document's to change. — *because* the `product-card` step writes those fields after this run
  *(source: `system/projects/ka-desk/project.md`)*
- **RN-7:** QC-29 keeps no started-move mark between runs, which follows from FDR R-13. Two FDR rules
  leave a case open here, and it is raised with the Principal PM rather than settled in this document:
  what a started move shows after ka-desk restarts while its run still goes. *(re: QC-3, QC-29; source:
  FDR R-13, R-44; `architecture_open_issues.md` § 1.1)*
- **RN-8:** The journey server now gives more than the PRD's gate says: it can start and stop a walk.
  This document records ka-desk's reach to the server as the server describes itself, and changes no
  rule about which parts wait on the gate. — *because* the gate is the PRD's, and its staleness has
  already been raised with the CPO and the server's owner *(re: QC-39; source:
  `<CORE>/tools/kensaiapp_journey/server.py`, its module description)*
