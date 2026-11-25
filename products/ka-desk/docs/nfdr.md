# NFDR — ka-desk

**Status:** Settled
**Owner:** Principal Architect
**Version:** 2 — the owner's first round of answers folded in, and the FDR's version 8 with it: ka-desk is installed from a disk image and opened from its icon, finds each instance's KensaiApp core from the instance and runs one journey server per core, looks for the tools KensaiApp needs on the owner's login `PATH`, sets an unreadable settings file aside, writes its log lines to the system log, and leaves a dependency advisory to every change's security step.
**Inputs read:** FDR Settled (version 8) · PRD Settled (version 5) · Finish line no Status line · the owner's answers to the project-setup interview (`trail/prd/cycle-1.md`) no status line · `docs/proposals/2026-11-19_kensaiapp-management-app/` (`brief.md`) Proposed · `docs/proposals/2026-11-19_kensaiapp-management-app/` (`material/`) no status line · fdr_decisions.md no status line · `trail/fdr/cycle-1.md` to `cycle-6.md` no status line · `trail/prd/cycle-2.md` to `cycle-5.md` no status line · `trail/prd/self_answer-1.md` no status line · `trail/architecture/cycle-1.md` no status line (the owner's answers to this document's first round) · architecture_decisions.md no status line (revised by this revision) · project doctrine (`ka-desk_doctrine.md`, `ai_responsibility.md`) no status line, stamped templates with no rule added · `<CORE>/tools/kensaiapp_journey/server.py` module description, read 2026-11-25, no status line · `<CORE>/doctrine/setup/shared_core_instance.md` version 3.11.0 · the host's `.claude/hooks/resolve_core.py`, read 2026-11-25, no status line · `<CORE>/../skills/senior-engineer/.claude/skills/development-security/SKILL.md`, read 2026-11-25, no status line

> The NFDR is the product's **standing obligations, consolidated and verifiable**: every quality
> constraint a change is checked against, derived from the FDR, the PRD and the documents the
> project card's `Source material:` line names, from the ADR records and the doctrine defaults, or
> from an entry of the decisions document, `architecture_decisions.md` — never invented here.
> ka-desk has no SRS and no SDD. It is updated in place with versioning (unlike the ADRs, which
> supersede). The project's finish line sets what the NFDR covers and is never the source of a
> constraint. A decision none of the product's documents states is written into the decisions
> document first, never straight into the NFDR as a rule.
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
  a journey server, made by the `journey_server` adapter in `crates/ka-desk-app`. Only two modules
  start a process: `journey_server`, which starts the servers, and `login_environment`, which runs the
  owner's login shell (QC-43) and the developer-tools check of QC-44. Only `instance_core` reads a file
  inside an instance folder, and only what QC-41 names. — *verified by:* structural check, test
  layer 6: `cargo test -p ka-desk-app --test architecture` asserts that `std::process` and
  `tokio::process` are named only in `src/adapters/journey_server.rs`,
  `src/adapters/login_environment.rs` and their submodules, and that the path of an instance's
  `.env` is built only in `src/adapters/instance_core.rs` *(traces to: ADR-0002; ADR-0003;
  architecture_decisions.md D-9; FDR PD-1, R-70, R-79)*
- **QC-2:** The web surface holds no journey rule. What waits and in what order, the header's words,
  which moves are offered, each started move's mark and each answer's state come from the view the
  core sends, and the surface draws them in the order given, without sorting, filtering or deriving
  them. — *verified by:* named review gate at `development-design`, for every change that touches
  `web/src/view/`. No command can check it: whether a piece of TypeScript is a rule of the journey is
  a judgement about meaning, and a scan for `.sort(` or `.filter(` would flag drawing code as well as
  rules. *(traces to: ADR-0004; FDR PD-1, R-41)*
- **QC-3:** In the core, a started move becomes done only when a journey reading shows it done. The
  server's outcome `started` moves a move to *started* and never to *done*. A started move is offered
  again only when a reading says no run for it is going, and only a reading the core asked for after
  it received the move's `started` outcome counts. A reading that was already on its way when the
  outcome arrived never clears the mark. A move a reading shows a run going for is shown started, with
  the role carrying it out, and is not offered. — *verified by:* test layer 1,
  `cargo test -p ka-desk-core`, the move-state tests: they hand the domain a `started` outcome and
  assert the move is not done until a reading shows it, and they deliver a reading begun before the
  outcome that says no run is going, and assert the move is still not offered *(traces to: ADR-0002;
  FDR R-43, R-44, R-90, R-91, R-92, RN-20; `trail/architecture/cycle-1.md` § 1.1)*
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
  `tokio`, any HTTP, process, file-dialog, clipboard or system-log crate, or any adapter.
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
- **QC-12:** In `ka-desk-app`, each kind of machine access has one owner: `journey_server` owns the
  servers' child processes and their standard input and output; `login_environment` owns running the
  owner's login shell and the developer-tools check; `settings_file` owns the one file ka-desk writes
  and the setting aside of an unreadable one; `instance_core` owns reading an instance's folder and a
  chosen core's folder; `tool_finder` owns looking for files on the `PATH`; `system_clock` owns the
  clock; `clipboard` owns the clipboard; `folder_dialog` owns the folder chooser; `logger` owns the
  system log and standard error. No other module of the crate does any of these. — *verified by:*
  structural check, test layer 6, `cargo test -p ka-desk-app --test architecture`, which asserts where
  each of `std::process`, `std::fs`, `std::io::stderr`, `eprintln!`, `SystemTime::now`, the
  system-log binding, the clipboard plugin and the dialog plugin is named *(traces to: ADR-0002;
  ADR-0003; ADR-0008)*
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
- **QC-15:** Swapping where or how the kept things are stored touches the `settings_file` adapter
  only. — *verified by:* named review gate at `development-design`, when a change touches the settings
  store port or its adapter. No command can tell, before a swap is made, which layers it should have
  touched; the settings store's contract suite (§ 9, layer 2) then holds the new adapter to the port
  *(traces to: ADR-0008; FDR R-13)*
- **QC-16:** Replacing the Tauri shell touches `crates/ka-desk-app` and the Tauri adapter in
  `web/src/bridge/` only; `ka-desk-core`, `web/src/view/` and `web/src/motion/` do not change.
  — *verified by:* structural check, test layer 6: QC-5, QC-8 and QC-9 keep those three free of any
  `tauri` import, which is what makes the swap stop at the boundary *(traces to: ADR-0001; ADR-0004)*
- **QC-42:** A change in how KensaiApp lays out an instance's core — where a host holds it, how a
  satellite's `.env` names it, or the server's start line — touches the `instance_core` adapter and the
  start line in the `journey_server` adapter only. The domain's order of QC-41 does not change.
  — *verified by:* named review gate at `development-design`, when a change touches either adapter. No
  command can tell that KensaiApp moved one of its facts; ADR-0003 names where each fact is held, so the
  gate reads them there *(traces to: ADR-0003)*

## 2. Security

The trust boundaries, in the order data crosses them: (a) the journey servers' standard output, which
carries text that runs wrote into journey files; (b) the page in the web view, which draws that text
and sends commands to the core; (c) the folders the owner chooses, as an instance or as a core; (d) an
instance's `.env` file, which may hold secrets beside its `CORE=` line; (e) the output of the owner's
login shell, which the owner's shell files write; (f) the folders on the `PATH`; (g) the settings file
read at start; (h) the two font hosts the page reaches. The threats that matter are an instruction or
markup carried in journey text, drawn by a page that can ask the core for moves, and a secret from an
instance's `.env` or a shell file leaking into what ka-desk shows, logs or keeps.

- **QC-17:** Every answer from a journey server is parsed against the declared output shape of the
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
- **QC-20:** ka-desk opens no path a journey server returns: it shows and copies it (`fdr.md` R-53),
  and never reads, writes or lists it. A folder the owner adds as an instance is handed to a server,
  and ka-desk itself reads in it only what QC-41 names. A folder the owner chooses as a core is checked
  only for the two entries of QC-21. — *verified by:* structural check, test layer 6: QC-12 confines
  `std::fs` to `settings_file`, `instance_core` and `tool_finder`, and
  `cargo test -p ka-desk-app --test architecture` asserts that the settings adapter opens only the path
  it builds from the operating system's per-user config folder *(traces to: FDR R-49, R-54, R-79, PD-3;
  `quality_defaults.md` § *Input at the boundary*, the path bullet)*
- **QC-21:** A folder the owner adds as an instance reaches a server only as an absolute path to a
  directory that exists when it is added. A folder the owner chooses as a core is used only when it is
  an absolute path to a directory that holds `tools/locked_python.sh` and
  `tools/kensaiapp_journey/__main__.py`; any other is refused, and the screen asks again (`fdr.md`
  R-83). Anything else is refused at the boundary and never sent. — *verified by:* test layer 1,
  `cargo test -p ka-desk-core`, the instance-list and core-choice tests, with relative paths, empty
  paths, paths to files and folders missing either entry *(traces to: FDR R-9, R-10, R-83; ADR-0003;
  `quality_defaults.md` § *Input at the boundary*)*
- **QC-22:** No secret is committed to the product's tree, and none is written to the system log, to
  standard error, to the screen, to the settings file or to a commit. ka-desk reads no credential.
  From an instance's `.env` it takes the value of the `CORE=` line and nothing else: every other line
  is dropped as it is read, and is never kept, logged, shown or passed on. From the owner's login shell
  it takes `PATH` and nothing else (QC-43). It takes no secret from its own environment.
  — *verified by:* the secrets scan `development-security` runs over the change's diff; test layer 2,
  `cargo test -p ka-desk-app`, the `instance_core` tests, which read a fixture `.env` holding a fake
  token beside its `CORE=` line, and the `login_environment` tests, whose fake shell exports one, and
  assert the token appears in no log line, no view and no settings file; and structural check, test
  layer 6, which asserts `std::env::var` is named only in `src/main.rs` *(traces to: ADR-0003;
  architecture_decisions.md D-9; FDR R-79; `quality_defaults.md` § *Secrets*)*
- **QC-23:** Every change's `development-security` step screens ka-desk's dependencies with
  `cargo audit` and `pnpm --dir web audit --audit-level critical`. A critical advisory that reaches
  ka-desk is fixed. One that ka-desk does not reach is recorded as an exception in the advisory
  exception record below, under the security step's stated default window, with a row in the
  instance's upkeep register, so each exception is scheduled. This document names no window of its
  own. — *verified by:* the `development-security` step of every change, which runs both commands and
  writes its committed security report *(traces to: architecture_decisions.md D-8;
  `trail/architecture/cycle-1.md` § 2.10; `quality_defaults.md` § *Dependencies*)*
- **QC-24:** A dependency is added deliberately: a change that adds a crate to a `Cargo.toml` or a
  package to `web/package.json` names it and why in its design. — *verified by:* named review gate at
  `development-design`. No command in this house checks a manifest's diff against a design today; the
  gate holds until one exists *(traces to: `quality_defaults.md` § *Dependencies*)*
- **QC-25:** The set of points where data or control enters ka-desk is: the settings file; a journey
  server's standard output; the folder chooser's result; the `CORE=` line of an instance's `.env` and
  whether the instance holds a `core/` folder (QC-41); the `PATH` the owner's login shell prints
  (QC-43); the files found on that `PATH` (QC-44); the commands the page sends the core (QC-26); and,
  in the test build only, the loopback bridge (QC-28). ka-desk reads no argument from its start, and
  has no other entry point. — *verified by:* named review gate at `development-design`, triggered by a
  change that adds an entry point. A scanner can find a new socket, it cannot find a new trust
  assumption. *(traces to: `quality_defaults.md` § *The boundary set*)*
- **Advisory exception record:** `checks/deps/advisory_exceptions.toml`, the file `development-security`
  writes when this line names none. An entry stands until the lapse date the security step sets from
  its default window, and it is renewed by re-recording why ka-desk does not reach the advisory.

## 3. Authentication & access control

**Identity is not applicable.** ka-desk serves one owner, on that owner's own computer, with no user
accounts and no remote access (`fdr.md` PD-4, PD-6, OOS-6, OOS-8). The boundary that makes it true is
that a release build listens on no socket (QC-28), so no one but the person at the computer reaches it.
Its installer is public (PD-8), but whoever installs it runs it as themselves, on their own computer.
Any second user, any remote access or any listening port in a release build would make this section
bind. The owner confirmed this reading (`trail/architecture/cycle-1.md` § 2.11).

**The privilege half binds**, because the page and the core have different reach.

- **QC-26:** The page may send the core only ka-desk's own commands: read the view, ask for a move,
  send an answer, add an instance, remove an instance, choose an instance's core folder, open a
  project, choose a folder, copy a path, set motion paused. Its Tauri capability grants no permission
  of the `shell`, `fs`, `http`, `process`, `opener` or `updater` plugins. — *verified by:* test layer
  2, `cargo test -p ka-desk-app`, a test that reads `crates/ka-desk-app/capabilities/` and the
  registered command list and asserts both sets *(traces to: ADR-0004; FDR R-81, R-94;
  `quality_defaults.md` § *Capability*)*
- **QC-27:** The core's reach is: it starts the owner's login shell once when it opens, the
  developer-tools check of QC-44, and one journey server for each core in use (QC-39), and no other
  program; it writes exactly one file, the settings file, and moves only an unreadable settings file
  aside (QC-29); it opens no network connection; it reads in an instance folder only what QC-41 names.
  — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a run of the test build against
  a fake login shell and scripted servers that record each start they received, and a temporary home
  whose written files are asserted after the run; with QC-1, QC-12 and QC-20 at layer 6 *(traces to:
  ADR-0002; ADR-0003; architecture_decisions.md D-9; FDR PD-1, PD-3, R-49, R-75;
  `quality_defaults.md` § *Capability*)*
- **QC-28:** A release build holds no listening socket. The loopback bridge exists only under the cargo
  feature `test-bridge`, which is not in the crate's `default` features, and the web surface's loopback
  adapter is wired only when that build is made. — *verified by:* structural check, test layer 6,
  `cargo test -p ka-desk-app --test architecture`, which asserts the module sits behind
  `#[cfg(feature = "test-bridge")]` and that `default` in `crates/ka-desk-app/Cargo.toml` does not
  name it *(traces to: ADR-0009)*

## 4. Privacy, data retention & compliance

- **QC-29:** ka-desk keeps between runs one settings file, in the operating system's per-user config
  folder for the app, holding exactly: the list of instance folders, with, for an instance, the core
  folder the owner chose for it where they chose one; and which project was open last. It keeps no core
  it found from an instance, no started-move mark, no log file and nothing else. A core folder the
  owner chooses for an instance replaces the one kept before. When the file is there but cannot be
  read, it is moved aside, with its contents unchanged, to a new name beside it that no file holds yet,
  and ka-desk starts as on first use; it never overwrites that file, nor one set aside before.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the settings adapter's tests, which write
  and read back the file in a temporary folder and assert its keys are exactly those; and which set
  aside a damaged file twice, and assert both set-aside files are byte for byte what they were; with
  QC-27 *(traces to: FDR R-13, R-14, R-76, R-77, R-82, R-90, R-95, PD-4;
  `trail/architecture/cycle-1.md` §§ 1.1 and 1.2)*
- **QC-30:** Nothing about the owner's projects leaves the computer. The only destinations ka-desk
  reaches are the two font hosts of QC-19, reached by the page for the two typefaces; the core reaches
  none, and ka-desk never asks the network for a new version of itself. — *verified by:* test layer 2,
  the policy test of QC-19 and the bundle test of QC-40, and QC-27's layer-5 run, which asserts the
  core made no connection *(traces to: FDR PD-5, R-66, R-74; `quality_defaults.md` § *The boundary
  set*, the destinations bullet)*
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

- **QC-33:** When a journey server's process exits, closes its output or answers with an error the
  transport cannot recover from, the core keeps the last reading of each instance on that core, marks
  it old, offers no move and no answer for those instances, and starts a new server process for that
  core at the next reading. A reading from the new process clears the mark. Instances on another core
  are not touched. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the adapter's tests
  against two scripted servers, one of which exits mid-run; and test layer 1, the domain's tests of
  the old-reading state *(traces to: FDR R-50, R-51; ADR-0002; ADR-0003; ADR-0005)*
- **QC-34:** No call to a journey server, no run of the login shell and no look on the `PATH` runs on
  the window's event loop, so a server that does not answer or a shell that hangs leaves the window
  responsive and the last reading on screen. — *verified by:* test layer 2, `cargo test -p
  ka-desk-app`, a test whose scripted server never answers and which asserts a second command is
  served while the first waits, and one whose fake shell never exits *(traces to: FDR R-50; ADR-0005;
  architecture_decisions.md D-9)*
- **QC-35:** With no network, every part of the screen works, drawn in fallback typefaces: the font
  stylesheet is loaded so that its failure blocks nothing, and every font stack in the tokens ends in a
  typeface on the computer. — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a
  run with both font hosts blocked that makes a move and asserts it is offered and asked *(traces to:
  FDR R-67)*

## 7. Observability & monitoring

ka-desk is opened from its icon, and no step of using it needs a terminal (`fdr.md` R-72, R-73). It
keeps no log file (QC-29). So a failure is made visible on the screen, as the FDR's states set
(R-50, R-78, R-84), and outside the window in the macOS system log, under ka-desk's bundle
identifier, where Console shows it (`architecture_decisions.md` D-10). The same lines also go to
standard error, for a run started from a terminal while ka-desk is being built.

- **QC-36:** Each failure the core meets writes one line to the system log and to standard error,
  naming what failed and the input it failed on: a journey server not starting, an answer of the wrong
  shape, the settings file unreadable and the path it was set aside to, the login shell failing or
  running past its limit, an instance's core not found, a chosen core refused. No stack trace reaches
  the window, and no line holds a value QC-22 keeps out. — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the logger's tests and the adapters' error-path tests, which read what
  was written to a fake sink *(traces to: architecture_decisions.md D-10; `quality_defaults.md`
  § *Failure visibility*; FDR R-13, R-72, R-73)*
- **QC-37:** Each move ka-desk asks for, and each answer it sends, writes one line to the system log
  and to standard error: the time, the instance, the project, the move or the question, the seat the
  server named, and the outcome. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, a test
  with a fake clock and a scripted server that asserts the line for a started and for a refused move
  *(traces to: architecture_decisions.md D-10; FDR R-42, R-47;
  `<CORE>/templates/product-templates/nfdr_template.md` § 7, the events that prove an action)*

## 8. Operational constraints

The execution context — headless, the test command, parallelism — is the project card's
(`system/projects/ka-desk/project.md`). This section holds only what goes beyond it. The product has no
CI (an inventory of the instance's tracked files found no CI configuration), so by the packet defaults
its gates run on the owner's Mac; no environment entry is recorded here.

- **QC-38:** Withdrawn in version 2, and its ID is not reused. It had ka-desk started by one command
  from a terminal that named the core whose server ka-desk ran. ka-desk is now opened from its icon
  (`fdr.md` R-72, R-73), reads no argument from its start (QC-25), and finds each instance's core by
  QC-41.
- **QC-39:** Each journey server is started from its core by the core's own start line,
  `<core>/tools/locked_python.sh <core>/tools/kensaiapp_journey`, with the `PATH` of QC-43, with no
  `--role`, and with no `KENSAIAPP_SEAT` set or removed by ka-desk. The `journey_server` adapter speaks
  its stdio transport, one JSON-RPC 2.0 message per line, and every call carries `instance_root`. It
  calls only the tools that server listed when it started, and a tool the listing lacks makes the part
  or the move that needs it not offered, never an error on screen. — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the adapter's tests against a scripted server whose listing leaves tools
  out, and a test that records the command, the arguments and the environment each start received
  *(traces to: ADR-0002; ADR-0003; FDR R-68)*
- **QC-40:** A release is one disk image (`.dmg`) made by Tauri's bundler from a release build, with
  only the crate's `default` features. The app in it is a universal macOS binary, for Apple silicon and
  Intel, signed ad hoc (`signingIdentity` `-`), with no notarization, and with no updater: no
  `tauri-plugin-updater` in any manifest and no `updater` section in the Tauri configuration.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, a test that reads
  `crates/ka-desk-app/tauri.conf.json` and `crates/ka-desk-app/Cargo.toml` and asserts the bundle
  target, the signing identity, the absence of an updater and that `default` names no `test-bridge`.
  That an installed app opens is read by the owner at each release, because no automated layer here
  installs a disk image *(traces to: architecture_decisions.md D-11; ADR-0001; FDR R-71, R-74, PD-9,
  PD-10, OOS-12)*
- **QC-41:** The domain takes an instance's core in this order, and the first that is there is used:
  the `core/` folder the instance holds; else the folder its `.env` names on the `CORE=` line; else the
  core folder the owner chose for it (QC-29). The `instance_core` adapter reads the `CORE=` line as
  KensaiApp reads it: the first line, not blank and not a comment, whose key is `CORE`, its value
  trimmed of spaces and quotes, and a relative value resolved from the instance root. A found folder is
  used only when it holds the two entries of QC-21. — *verified by:* test layer 1,
  `cargo test -p ka-desk-core`, the core-finding tests of the order; and test layer 2,
  `cargo test -p ka-desk-app`, the `instance_core` tests over fixture instances: a host, a satellite
  with a quoted value, one with a relative value, one with a commented-out line, one with no `.env`,
  and one whose named core is gone *(traces to: ADR-0003; FDR R-79 to R-83, R-94, R-96)*
- **QC-43:** When ka-desk opens, `login_environment` runs the owner's login shell, the one named in
  the owner's account record, once, as a login and interactive shell, under a time limit, and takes
  from its output only `PATH`, read between markers ka-desk prints around it, so anything else the
  shell files print is ignored. Where the shell fails, prints no `PATH` or runs past its limit, ka-desk
  uses the `PATH` it was opened with and writes the line of QC-36. The limit's value is a change's
  design; the window opens without waiting for it (QC-34). — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the `login_environment` tests against fake shells: one that prints
  noise around the markers, one that exits with an error, and one that never exits *(traces to:
  architecture_decisions.md D-9; FDR R-72, R-84)*
- **QC-44:** `tool_finder` looks for each tool on the list of `fdr.md` R-99 by the name of its program
  (Claude Code as `claude`, git as `git`, uv as `uv`), as an executable file in a folder of the `PATH`
  of QC-43. It runs none of them, and reads no version (R-100). On macOS, `/usr/bin/git` is a stub that
  offers to install Apple's developer tools when they are missing, so it counts as git only when the
  developer-tools check finds them: `login_environment` runs `xcode-select -p`, which installs nothing,
  and the check passes when it exits 0 and the folder it prints holds `usr/bin/git`. ka-desk never runs
  the stub. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the `tool_finder` tests over a
  fixture `PATH` of temporary folders, with each tool taken away in turn and a file that is not
  executable, and the `login_environment` tests with a fake `xcode-select` that fails; and structural
  check, test layer 6, which asserts that no module starts `git`, `claude` or `uv` *(traces to:
  architecture_decisions.md D-9; FDR R-75, R-84, R-87, R-99, R-100)*

## 9. Test strategy

The layer set is **not defined here** — it is `<CORE>/doctrine/engineering/testing_doctrine.md`, and
this table is one project's realization of it. Tooling and paths come from the Rust and TypeScript
packets (`languages/rust/testing.md`, `languages/typescript/testing.md`). If this table and the
doctrine disagree on the layers, this table is the copy and is wrong.

| Level | Scope | Tool | Where it lives |
|---|---|---|---|
| 1 — Unit | `ka-desk-core`: every rule of the screen — waiting order, header words, move offers and marks, answer states, the instance list, the order of finding a core, the missing state, the old-reading state — with `mockall`'s checked mocks for the ports; `web/src/motion/`'s state; `web/src/logger.ts` | `cargo test -p ka-desk-core`; Vitest | `crates/ka-desk-core/src/` unit modules; `web/tests/unit/` |
| 2 — Integration | `ka-desk-app`'s adapters: `journey_server` against scripted MCP stdio servers the tests commit; `settings_file` in a temporary folder; `instance_core` over fixture instances; `tool_finder` over a fixture `PATH`; `login_environment` against fake shells; the logger; the Tauri configuration, bundle, policy and capability tests; contract suites for the hand-written fakes of the clock, the settings store and the journey server's process | `cargo test -p ka-desk-app` | `crates/ka-desk-app/tests/` |
| 3 — Application | omitted | — | — |
| 4 — UI | `web/src/view/` draws a given view truthfully; `web/src/motion/` stops all motion | Vitest Browser Mode | `web/tests/ui/` |
| 5 — End-to-End | the test build, its page in Chromium through the bridge's loopback adapter, the Tauri command handlers, the real core, a fake login shell and scripted journey servers: golden path, the waiting, running and resting states, a refused move, the server gone, first use, a missing tool, a core asked for, no network, the 2-second timing | Playwright | `web/tests/e2e/` |
| 6 — Architecture | the import graph of § 1.2, the isolation of § 1.3, QC-1, QC-4, QC-18, QC-20, QC-22, QC-28, QC-44 | `cargo test`, Vitest | `crates/ka-desk-app/tests/architecture.rs`; `web/tests/architecture/` |
| 7 — Specification | the FDR's rules as Behave scenarios | Behave | `features/` |

- **Layer 3 is omitted.** The command handlers carry no logic (QC-7), so a layer that enters inside the
  boundary would run the same use cases layer 1 runs with mocks and layer 5 runs through the page. It
  adds no door the other two lack.
- **Layer 4 applies**, because ka-desk has a screen.
- **The bridge's Tauri adapter, the window and the installer are reached by no automated layer.** On
  macOS nothing drives the Tauri window (ADR-0009), and nothing here installs a disk image. So the
  adapter is kept to a thin mapping of the bridge port onto Tauri's command call, and the owner checks
  three things by their own use at each release: that the installer installs, that the app opens from
  its icon after the one first-open warning (`fdr.md` R-71 to R-73, PD-10), and that the window draws.
- **Layers 6 and 7 are QA-role ATDD work.** QA is fork-invoked on this instance and not a step of the
  chain (`system/CROSS_ROLE.md` § *Hand-off spine*), so they are recorded as QA-owned. Until QA writes
  them for a change, the Tech Lead's structural verification at `development-plan` reads § 1.2 and
  § 1.3, and the layer-7 scenarios are the change's red where QA is forked.
- **A test reads nothing of the machine.** No test starts the core's real journey server, runs the
  owner's real login shell, looks on the real `PATH` or reads an instance on the owner's computer. The
  scripted servers, the fake shells, the fixture instances and the fixture `PATH` are committed beside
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
| QC-1 | only two adapters start a process; only one reads an instance | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-3 | `started` never becomes done; a stale reading clears no mark | `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation` |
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
| QC-20 | no returned path opened; instance folders read only by `instance_core` | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-21 | added instance and chosen core validated | `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation` |
| QC-22 | no secret committed, shown, logged or kept | the `development-security` secrets scan; `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-app --test architecture` (layer 6) | the change; the tree | `development-security`; `development-implementation` |
| QC-23 | critical advisories fixed or excepted | `cargo audit`; `pnpm --dir web audit --audit-level critical` | the tree | `development-security` |
| QC-26 | the page's commands and grants | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-27 | the core's start, write and connection sets | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-28 | no bridge in a release build | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |
| QC-29 | exactly the kept things; an unreadable file set aside untouched | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-30 | no destination but the font hosts; no update check | `cargo test -p ka-desk-app` (layer 2); `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-32 | 2 seconds, at both sizes | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-33 | a server gone, then back, for its own instances only | `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation` |
| QC-34 | no server call, shell run or `PATH` look on the event loop | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-35 | usable with no network | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation` |
| QC-36 | one log line per failure, no stack trace | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-37 | one log line per move and answer | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-39 | each server's start line, the stdio transport and the listed tools | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-40 | the release bundle: universal, ad hoc, no updater | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-41 | the order of finding a core; the `CORE=` line read as KensaiApp reads it | `cargo test -p ka-desk-core` (layer 1); `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-43 | only `PATH` taken from the login shell; fallback on failure | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation` |
| QC-44 | tools looked for, never run; the git stub not counted alone | `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation` |

---

## NFDR Review Notes

- **RN-1:** *(changed)* ka-desk has no SRS and no SDD (`project.md`, `Definition:
  prd-and-finish-line`), so the Principal Architect decides how it is built inside, and puts to the
  owner only the choices that are theirs. The first round put all eleven choices to the owner; the
  owner confirmed ten and overrode one (`trail/architecture/cycle-1.md` § 2). Every decision this
  revision added is how ka-desk is built inside, or is derived from the owner's own answers in the PRD
  and the FDR, so none is put to the owner. — *because* the owner's answers left the technical choices
  to the architect, in their words, "the architect's call" (same file, §§ 2.5, 2.7, 2.8, 2.9 and
  2.11) *(re: all entries; source: `trail/architecture/cycle-1.md`; `architecture_decisions.md`)*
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
  tracked files found no CI configuration, and with no CI the gate tool runs the gates on the owner's
  Mac, so the defaults resolve and no decision is owed. That also fits a product built for macOS only
  (`fdr.md` PD-9). The gate tool's own check was not run: it needs a change's worktree and key, and no
  change exists yet. *(re: § 8; source: `<CORE>/prompts/gate_suite.md` § *Step 3*, § *The check*,
  § *The environment entry*; `languages/README.md` § *Gate environment defaults*)*
- **RN-5:** The Behave call is `behave`: ka-desk is a product this house owns, with code, that a person
  uses (the owner's criteria of 2026-11-10, rule 1). The way in is `browser`, and it reaches ka-desk
  only through the test build of ADR-0009, which the owner left to the architect
  (`trail/architecture/cycle-1.md` § 2.9). — *because* on macOS the Tauri window cannot be driven by
  Playwright or by Tauri's own WebDriver, a command reaches no screen and a server reaches no page
  *(re: § 9; source: ADR-0009)*
- **RN-6:** The project card's `Test command:` still reads `pytest tests/` and its `Languages:` line is
  blank, as stamped. Neither is right for a Rust and TypeScript product, and neither is this
  document's to change. — *because* the `product-card` step writes those fields after this run
  *(source: `system/projects/ka-desk/project.md`)*
- **RN-7:** *(changed)* QC-3 and QC-29 fold the owner's answer on a move started before a restart: the
  journey server says whether a run for the move is still going, and ka-desk keeps no memory of its own
  (`trail/architecture/cycle-1.md` § 1.1; `fdr.md` R-90 to R-92). QC-3 adds the ordering the FDR leaves
  to the architecture: only a reading asked for after the move's `started` outcome may clear its mark,
  so a reading already on its way cannot re-offer a move whose run has just begun. ADR-0002 names the
  server's share of the same promise. *(re: QC-3, QC-29; source: `fdr.md` R-44, RN-20;
  `trail/architecture/cycle-1.md` § 1.1)*
- **RN-8:** *(changed)* The PRD's version 5 now names what the journey server gives, starting and
  stopping a walk among it (PRD § Dependencies / Integrations), so the staleness this note raised in
  version 1 is gone. This document still records ka-desk's reach to the server as the server describes
  itself, and changes no rule about which parts wait on the gate. *(re: QC-39; source: PRD
  § Dependencies / Integrations; `<CORE>/tools/kensaiapp_journey/server.py`, its module description)*
- **RN-9:** *(added)* QC-29 and QC-36 fold the owner's answer on a settings file that is there but
  cannot be read: ka-desk starts as on first use, sets the file aside untouched, and says on the screen
  where it is (`trail/architecture/cycle-1.md` § 1.2; `fdr.md` R-76 to R-78). Setting it aside is a
  move to a new name, never a copy over an older one, so every file set aside stays as it was.
  *(re: QC-29, QC-36; source: `trail/architecture/cycle-1.md` § 1.2)*
- **RN-10:** *(added)* QC-23 follows the owner's override of the proposed release audit
  (`trail/architecture/cycle-1.md` § 2.10, the owner's answer). The advisory exception record's line no
  longer says an entry stands until the next release, because there is no release gate now: an entry
  stands until its lapse date. With no window named here, the security step uses its own default, and
  its report flags each such exception as "default window used — raise it into the NFDR", with a
  `reported` verdict for the PM. That is the security step's own wording for the case the owner chose,
  and naming a window here is what would end it. *(re: QC-23; source: `architecture_decisions.md` D-8;
  `development-security`'s `SKILL.md`, the report's top line and its verdict table)*
- **RN-11:** *(added)* QC-38 is withdrawn, and QC-39, QC-41 and QC-42 replace what it held, because the
  PRD's version 3 removed the start command and had ka-desk find each instance's core (`fdr.md` R-72,
  R-73, R-79; RN-13). Those answers came from the Principal PM walking the architecture records with
  the owner (`trail/prd/cycle-3.md` §§ 4.1 and 4.2). The owner's confirmation of one server from the
  start command's core (`trail/architecture/cycle-1.md` § 2.3) is overtaken by them, and ADR-0003 now
  records one server per core. *(re: QC-27, QC-38, QC-39, QC-41, QC-42; source: ADR-0003;
  `architecture_decisions.md` D-1)*
- **RN-12:** *(added)* QC-41 reads an instance's `CORE=` line by KensaiApp's own reading of it, in the
  host's `.claude/hooks/resolve_core.py`, and not by a reading of ka-desk's own. — *because* a satellite
  is named by that reading, and two readings of one line would disagree the first time a satellite
  quotes its value or comments a line out *(re: QC-41; source: ADR-0003, its platform facts)*
- **RN-13:** *(added)* QC-43 and QC-44 exist because ka-desk is opened from its icon. An app opened
  that way does not get the `PATH` the owner's shell files set, so the tools R-99 names would read as
  missing where the owner's terminal finds them, and no journey server would start
  (`architecture_decisions.md` D-9). QC-44's rule on `/usr/bin/git` keeps R-100 true on a Mac, where a
  stub sits at that path whether or not git is there, and keeps R-75 true, because running the stub
  can offer to install Apple's tools. *(re: QC-43, QC-44; source: `architecture_decisions.md` D-9;
  `fdr.md` R-75, R-99, R-100)*
- **RN-14:** *(added)* § 7 now writes to the macOS system log. — *because* QC-36 and QC-37 wrote to
  standard error, which reached the owner only while ka-desk was started from a terminal, and it no
  longer is (`architecture_decisions.md` D-10). *(re: § 7, QC-36, QC-37; source:
  `architecture_decisions.md` D-10)*
- **RN-15:** *(added)* QC-40 states the release's form from the PRD's version 5: a free installer on
  the workshop's GitHub releases, with no paid signing identity, that never updates itself
  (`fdr.md` R-71, R-74, PD-8 to PD-10). How a release is cut and attached to the releases page is not
  a constraint here, because a change could not break it silently; it is the release's own work.
  *(re: QC-40; source: `architecture_decisions.md` D-11)*
