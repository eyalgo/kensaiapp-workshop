# Change Design — ka-desk opens its window and keeps one KensaiApp instance on its list from first use

**Date:** 2026-12-09
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the window's title on each screen; the header; the checking body; the missing-tools screen; the first-use screen; the looking-for-its-KensaiApp body; the core-choosing screen with its refusal, kept-folder and checking lines; the project list with its "Missing", projects and no-core lines; the removal confirmation and what is announced after a removal; the unreadable-setting notice in both its forms with its close control; the lines saying a change could not be saved or will not be kept; "Copy path", "Copied", the address's copy control and what is announced after a copy; the title of macOS's folder chooser on each of its two uses; the page's title before the first view arrives
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** yes — the build is ordered across both Rust crates, the web package and the build configuration that ties them, through interface contracts that one sub-job exposes and others consume.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened, with every concern file it routes; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened, with every concern file it routes

Every path below is relative to the product's folder, which `system/projects/ka-desk/project.md` `Product path:` names, unless it says otherwise.

---

## 1. Change Summary

ka-desk goes from a skeleton to a program that opens a Tauri window and draws four screens, plus the checking body and the looking body: the owner adds one instance by choosing its folder, its KensaiApp core is found in KensaiApp's own order or chosen and kept, it can be removed, and it is listed again on the next start, all through ka-desk's one setting. Every rule lives in `ka-desk-core` (ADR-0004): a session service, `Desk`, holds the session and nine ports, decides which body shows, builds a revisioned view carrying every word on the screen, and publishes it. `ka-desk-app` gets its first adapters (`settings_file`, `instance_core`, `login_environment`, `tool_finder`, `folder_dialog`, `clipboard`, `help`, `window_title`, `logger`, and the test build's `test_bridge`), its Tauri command handlers, and a composition root that runs the window in a release build and the loopback bridge in the test build (ADR-0009). The web package gets its bridge port with a Tauri adapter and a loopback adapter, an ordered view feed, and a renderer that draws the core's view as given. The change also brings the checks the NFDR requires of each part it adds (CP-45 to CP-52).

---

## 2. Blast Radius

Each module of `docs/nfdr.md` § 1.2. New logic is placed by `docs/SDD.md` § 3; the part that owns it is named in each cell.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` (`domain`, `ports`) | Modified | **instance-session:** the ports for the settings store, the instance's core, the login environment, the tool finder and the five native services; the `Desk` session service with its intents (add an instance, choose its core, remove it, copy, open help, look for the tools, close the notice) and its revisioned view feed; KensaiApp's core order (CP-16, CP-17); the needed-tools rule (CP-8); the session's instance list with its transient "Missing" marks and found cores; the save-refused mode of CP-33; the last-open selection kept as read (CP-34); the failure events of CP-39. **project-view:** the view record shapes, the body choice of CP-2, the window titles of CP-4, and every published word. The page's command and reply shapes. `clippy.toml` (CP-46). |
| `crates/ka-desk-app/src/adapters/` | New | **local-settings:** `settings_file` (whole-file validation, atomic replacement, unchanged set-aside). **local-environment:** `instance_core`, `login_environment`, `tool_finder`. **native-services:** `folder_dialog`, `clipboard`, `help`, `window_title`, `logger`, and, in the test build only, a scripted folder chooser, a held clipboard, a recorded help service and an absent window title. **app-entry's test way in:** `test_bridge`, under the `test-bridge` feature. |
| `crates/ka-desk-app/src/entrypoints/` | New | **app-entry:** the six typed Tauri command handlers, each a delegation to `Desk::handle`; the window-came-to-the-front delegation. |
| `crates/ka-desk-app/src/main.rs` | Modified | **app-entry:** the composition root: reads `HOME` and `PATH`, and in the test build the three `KA_DESK_TEST_*` variables; builds the adapters and the `Desk`; starts the first look off the event loop; runs the Tauri window in a release build or the loopback bridge in the test build. Gains `src/lib.rs`, so layer 2 and layer 6 can reach the adapters (`languages/rust/layout.md` § *Logic lives in a library crate, and the binary is thin*). |
| `web/src/bridge/` | New | **surface-bridge:** the `DeskBridge` port and the view and command types; the Tauri adapter; the loopback adapter; the ordered view feed. |
| `web/src/view/` | New | **view-renderer:** draws each body from the given view, keyed; the removal confirmation in place; "Copy path" and "Copied"; focus on body change and after removal; announcements; the document title. |
| `web/src/main.ts` | Modified | The web composition root: picks the bridge adapter by build mode, starts the feed and the renderer, loads the font stylesheet so its failure blocks nothing. |
| `web/src/motion/` | Unchanged | Not created: nothing on a screen of this change moves (CP-41). |
| `web/src/logger.ts` | Unchanged | — |

Transitive radius: nothing imports from the changed modules today, so no module beyond the table is affected. The import graph the new code adds stays inside § 1.2: the adapters and the entrypoints import `ka-desk-core` only, the test bridge reaches the core's `Desk` and not the entrypoints, and the view imports only the bridge's type declarations.

Files outside the module set that change: `Cargo.lock`; `crates/ka-desk-core/Cargo.toml`; `crates/ka-desk-core/clippy.toml` (new); `crates/ka-desk-app/Cargo.toml`; `crates/ka-desk-app/build.rs` (new); `crates/ka-desk-app/tauri.conf.json` (new); `crates/ka-desk-app/capabilities/default.json` (new); `crates/ka-desk-app/icons/` (new); `web/package.json`; `web/pnpm-lock.yaml`; `web/index.html`; `web/src/style.css` (new); `web/tsconfig.json`; `web/playwright.config.ts`; `.gitignore`. The developer does not touch `.behave/`.

**Dependencies this change adds (NFDR QC-24)**

| Manifest | Dependency | Why |
|---|---|---|
| `crates/ka-desk-core/Cargo.toml` | `serde` with `derive` | The view's shapes and the page's command shapes cross the bridge as JSON; QC-5 allows `serde` in the core for these. |
| `crates/ka-desk-core/Cargo.toml` | `mockall`, optional, behind a new `testing` feature; the crate names itself under `[dev-dependencies]` with `testing` | The ports' checked mocks for layer 1 and for layer 2's composed tests (`languages/rust/testing.md`, the `mockall` rule). |
| `crates/ka-desk-core/Cargo.toml` | `serde_json`, dev-dependency only | Layer 1's tests of the command and view JSON shapes. |
| `crates/ka-desk-app/Cargo.toml` | `tauri` 2, and `tauri-build` 2 as a build dependency | The window (ADR-0001). |
| `crates/ka-desk-app/Cargo.toml` | `tauri-plugin-dialog` 2 | macOS's folder chooser, called from Rust only; no permission of it is granted to the page. |
| `crates/ka-desk-app/Cargo.toml` | `tauri-plugin-clipboard-manager` 2 | Writing a path or the address to the clipboard, from Rust only. |
| `crates/ka-desk-app/Cargo.toml` | `objc2`, `objc2-foundation`, `objc2-app-kit` | The help handoff through NSWorkspace's open-URL call, which starts no process (QC-27 allows no `open` subprocess). |
| `crates/ka-desk-app/Cargo.toml` | `oslog` | Writing failure lines to the macOS system log under the bundle identifier (NFDR § 7, QC-36). |
| `crates/ka-desk-app/Cargo.toml` | `nix` with `user` and `signal` | The login shell from the account record (CP-9), and ending the shell's process group at its limit. |
| `crates/ka-desk-app/Cargo.toml` | `serde`, `serde_json` | The settings file's format, the test bridge's JSON, and layer 2's reads of `tauri.conf.json` and the capability file. |
| `crates/ka-desk-app/Cargo.toml` | `tiny_http`, `include_dir`, both optional, enabled only by `test-bridge` | The test build's loopback server, and the test build's page embedded in the program, so the bridge reads no file at run time. |
| `web/package.json` | `@tauri-apps/api` 2, a dependency | The Tauri bridge adapter's `invoke`; QC-10 names it the one module that imports it. |

**Files inside each part**

Budgets are `conventions.md` § *File and function budget* of each language: 400 counted lines per production file, 50 per function. Every file below is new unless marked, and each is within budget once the change has landed; the estimate is the expected size. A file of no registered language carries no budget.

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| core surface | `crates/ka-desk-core/src/lib.rs` (modified) | Declares the crate's modules with their public re-exports. | within (≈20) |
| instance-session | `crates/ka-desk-core/src/ports.rs` | Declares the three port modules with their re-exports. | within (≈15) |
| local-settings seam (core side) | `crates/ka-desk-core/src/ports/settings.rs` | States the settings store port with its read outcomes. | within (≈80) |
| local-environment seam (core side) | `crates/ka-desk-core/src/ports/environment.rs` | States the three local-environment ports with their result types. | within (≈120) |
| native-services seam (core side) | `crates/ka-desk-core/src/ports/native.rs` | States the five native-service ports. | within (≈80) |
| instance-session | `crates/ka-desk-core/src/domain.rs` | Declares the domain's modules with their re-exports. | within (≈20) |
| instance-session | `crates/ka-desk-core/src/domain/setting.rs` | Holds the kept setting's value types. | within (≈60) |
| instance-session | `crates/ka-desk-core/src/domain/core_order.rs` | Decides an instance's core in KensaiApp's order. | within (≈120) |
| instance-session | `crates/ka-desk-core/src/domain/tools.rs` | Works out which needed tools are missing from a search path. | within (≈130) |
| instance-session | `crates/ka-desk-core/src/domain/failure.rs` | Names each failure the core logs, with its safe fields. | within (≈140) |
| instance-session | `crates/ka-desk-core/src/domain/session.rs` | Holds the listed instances with their transient marks. | within (≈220) |
| instance-session | `crates/ka-desk-core/src/domain/desk.rs` | Holds the ports with the session behind one lock, publishing each revised view. | within (≈200) |
| instance-session | `crates/ka-desk-core/src/domain/desk/environment.rs` | Runs each look for the tools outside the session lock. | within (≈150) |
| instance-session | `crates/ka-desk-core/src/domain/desk/instances.rs` | Carries out the three instance intents. | within (≈260) |
| instance-session | `crates/ka-desk-core/src/domain/desk/requests.rs` | Dispatches each page command to its intent. | within (≈120) |
| instance-session | `crates/ka-desk-core/src/domain/command.rs` | Declares the page's command shapes with their replies. | within (≈90) |
| project-view | `crates/ka-desk-core/src/domain/view.rs` | Declares the view record shapes the page draws. | within (≈200) |
| project-view | `crates/ka-desk-core/src/domain/screen.rs` | Builds the view from the session. | within (≈320) |
| project-view | `crates/ka-desk-core/src/domain/words.rs` | Holds every published string ka-desk shows. | within (≈120) |
| — | `crates/ka-desk-core/Cargo.toml` (modified), `crates/ka-desk-core/clippy.toml` | Manifest; the eight disallowed entries of CP-46. | no budget |
| app-entry | `crates/ka-desk-app/src/lib.rs` | Declares the adapters with the entrypoints for the binary to wire. | within (≈10) |
| app-entry | `crates/ka-desk-app/src/main.rs` (modified) | Wires every concrete adapter into the `Desk` for the build being made. | within (≈180) |
| app-entry | `crates/ka-desk-app/src/entrypoints.rs` | Declares the entrypoint modules. | within (≈10) |
| app-entry | `crates/ka-desk-app/src/entrypoints/commands.rs` | Registers the six typed Tauri commands as delegations to the `Desk`. | within (≈110) |
| app-entry | `crates/ka-desk-app/src/entrypoints/window_events.rs` | Hands the window's coming to the front to the `Desk`. | within (≈30) |
| app-entry (test way in) | `crates/ka-desk-app/src/adapters/test_bridge.rs` | Serves the test build's page with its command endpoint on the loopback address. | within (≈200) |
| — | `crates/ka-desk-app/src/adapters.rs` | Declares the adapter modules, the test build's under its feature. | within (≈25) |
| local-settings | `crates/ka-desk-app/src/adapters/settings_file.rs` | Reads, sets aside or atomically replaces the one settings file. | within (≈220) |
| local-settings | `crates/ka-desk-app/src/adapters/settings_file/format.rs` | Validates the whole file against its allowlisted shape. | within (≈160) |
| local-settings | `crates/ka-desk-app/src/adapters/settings_file/disk.rs` | States the adapter's filesystem seam with its standard-library implementation. | within (≈90) |
| local-environment | `crates/ka-desk-app/src/adapters/instance_core.rs` | Reads an instance's `CORE=` line, its `core/` folder, a candidate core's two entries. | within (≈180) |
| local-environment | `crates/ka-desk-app/src/adapters/login_environment.rs` | Runs the login shell under its limit, taking only `PATH` from it. | within (≈200) |
| local-environment | `crates/ka-desk-app/src/adapters/login_environment/developer_tools.rs` | Runs the developer-tools check of CP-8. | within (≈70) |
| local-environment | `crates/ka-desk-app/src/adapters/tool_finder.rs` | Finds every executable file of one name on a search path. | within (≈70) |
| native-services | `crates/ka-desk-app/src/adapters/folder_dialog.rs` | Opens macOS's folder chooser through the dialog plugin. | within (≈50) |
| native-services | `crates/ka-desk-app/src/adapters/folder_dialog/scripted.rs` | Answers the test build's chooser from the scripted answer file. | within (≈50) |
| native-services | `crates/ka-desk-app/src/adapters/clipboard.rs` | Writes text to the clipboard through the clipboard plugin. | within (≈40) |
| native-services | `crates/ka-desk-app/src/adapters/clipboard/held.rs` | Holds the test build's copied text in memory. | within (≈30) |
| native-services | `crates/ka-desk-app/src/adapters/help.rs` | Hands KensaiApp's fixed address to the browser service. | within (≈90) |
| native-services | `crates/ka-desk-app/src/adapters/help/recorded.rs` | Records each address the test build's help service is handed. | within (≈50) |
| native-services | `crates/ka-desk-app/src/adapters/window_title.rs` | Sets the window's title, or nothing in the test build. | within (≈50) |
| native-services | `crates/ka-desk-app/src/adapters/logger.rs` | Writes each failure line to the system log, mirrored to standard error. | within (≈150) |
| — | `crates/ka-desk-app/Cargo.toml` (modified), `build.rs`, `tauri.conf.json`, `capabilities/default.json`, `icons/` | Manifest with features; the Tauri build plus the web build; the window with its policy, its bundle; the page's grants; the bundle icon. | `build.rs` within (≈80); the rest no budget |
| surface-bridge | `web/src/bridge/index.ts` | Re-exports the bridge's port with its types. | within (≈10) |
| surface-bridge | `web/src/bridge/port.ts` | Declares the `DeskBridge` port, the view types, the command types. | within (≈180) |
| surface-bridge | `web/src/bridge/view-feed.ts` | Delivers the core's views to the renderer in revision order. | within (≈80) |
| surface-bridge | `web/src/bridge/tauri.ts` | Maps the port onto Tauri's `invoke`. | within (≈60) |
| surface-bridge | `web/src/bridge/loopback.ts` | Maps the port onto the test build's command endpoint. | within (≈60) |
| view-renderer | `web/src/view/index.ts` | Re-exports the renderer's entry. | within (≈5) |
| view-renderer | `web/src/view/renderer.ts` | Applies each view to the document, keeping focus by key. | within (≈220) |
| view-renderer | `web/src/view/setup-screens.ts` | Draws the setup panels from their view records. | within (≈260) |
| view-renderer | `web/src/view/project-list.ts` | Draws the project list rows from their view records. | within (≈160) |
| view-renderer | `web/src/view/removal.ts` | Draws the removal confirmation in place. | within (≈140) |
| view-renderer | `web/src/view/shared-controls.ts` | Draws the path line with its copy control, the address link with its copy control, the notice. | within (≈200) |
| view-renderer | `web/src/view/announcer.ts` | Announces a copy or a removal without moving focus. | within (≈40) |
| web composition root | `web/src/main.ts` (modified) | Wires the bridge adapter of the build into the feed with the renderer. | within (≈60) |
| web composition root | `web/src/font-stylesheet.ts` | Adds the font stylesheet so its failure blocks nothing. | within (≈30) |
| — | `web/src/style.css`, `web/index.html` (modified), `web/package.json` (modified), `web/tsconfig.json` (modified), `web/playwright.config.ts` (modified), `.gitignore` (modified) | Styles from `docs/DESIGN.md`; the HTML entry; the manifest; the type gate's config; layer 5's config; the ignored build output. | no budget |

No file the design names is over budget at the change's base, so no split is owed.

---

## 3. Sub-jobs

Seven sub-jobs, one per module of § 1.2 that the change touches; the crate and web configuration files ride with the composition root of their unit.

### Sub-job A — `crates/ka-desk-core` (domain, ports)

**Scope:** every rule of this change, the ports, the `Desk` session service, the view and command shapes, `clippy.toml`, and the manifest's `serde`, `mockall` and `testing` feature.

**Exposes:**

*Ports* (each trait `Send + Sync`, carrying `#[cfg_attr(any(test, feature = "testing"), mockall::automock)]`):

- `SettingsStore` — `read(&self) -> SettingRead`; `save(&self, setting: &Setting) -> Result<(), SaveFailure>`. `SettingRead` is `Absent`, `Loaded(Setting)`, `SetAside { set_aside_to: PathBuf, why: Unreadable }`, or `NotSetAside { path: PathBuf, why: Unreadable, failure: std::io::ErrorKind }`. `Unreadable` is `NotReadable`, `NotParseable`, `UnknownKey`, `MissingValue` or `WrongKind`. `SaveFailure { path: PathBuf, failure: std::io::ErrorKind }`.
- `Setting { instances: Vec<InstanceEntry>, last_open: Option<LastOpen> }`; `InstanceEntry { folder: PathBuf, chosen_core: Option<PathBuf> }`; `LastOpen { instance: PathBuf, project: String }`. An instance's identity everywhere is its folder path.
- `InstanceCores` — `instance_present(&self, folder: &Path) -> bool`; `core_line(&self, instance: &Path) -> CoreLine` (`Absent` or `Names(PathBuf)`, already resolved from the instance's folder; an empty value is `Absent`); `own_core_folder(&self, instance: &Path) -> Option<PathBuf>` (the instance's `core/`, when it is a folder); `check_core(&self, folder: &Path) -> CoreCheck` (`Usable`, `Gone`, `NotAFolder`, `LacksEntries`, `Relative`).
- `LoginEnvironment` — `login_path(&self) -> LoginPath` (`Taken(SearchPath)` or `Failed(LoginFailure)`, where `LoginFailure` is `CouldNotStart(ErrorKind)`, `Exited(Option<i32>)`, `PrintedNoPath` or `TimedOut`); `developer_tools(&self) -> DeveloperTools` (`Present` or `Absent`).
- `ToolFinder` — `executables_named(&self, path: &SearchPath, program: &str) -> Vec<PathBuf>`, every match in search order.
- `FolderChooser` — `choose_folder(&self, title: &str) -> Option<PathBuf>`; `None` is a cancel.
- `Clipboard` — `copy_text(&self, text: &str) -> Result<(), NativeFailure>`.
- `KensaiAppHelp` — `hand_address_to_browser(&self) -> Result<(), NativeFailure>`; it takes no destination.
- `WindowTitle` — `set_title(&self, title: &str)`.
- `Log` — `failure(&self, failure: &Failure)`.

*Values:* `SearchPath` (an ordered list of folders, made from a colon-separated `PATH` value); `KENSAIAPP_ADDRESS`, the one constant `https://github.com/eyalgo/kensaiapp`, which the view shows and the help adapter hands; `Failure`, one variant per failure of CP-39 (login shell failed, a tool missing, an instance's core not found, a chosen core refused, the setting unreadable with where it was set aside, setting it aside failed, a save failed, a copy failed, the help handoff failed), each giving `what() -> &'static str` and `fields() -> Vec<(&'static str, String)>` with only safe identifying context: an instance's folder path, a tool's name, a set-aside path, an error category. No `Failure` carries a `.env` value other than the `CORE=` value, or any shell output but `PATH`.

*The session service:*

- `Desk::open(ports: DeskPorts, start_path: SearchPath) -> Desk` reads the setting once, settles the notice and the save mode, and publishes revision 1 with the checking body. `DeskPorts` is a struct of the nine ports as `Box<dyn Port>`.
- `Desk::first_look(&self)` marks each listed instance present or "Missing", finds the core of each present one, takes the login `PATH` (falling back to `start_path`), runs the developer-tools check when it is owed, looks for the tools, and publishes. It blocks for as long as the login shell runs, and it holds no lock while a port runs.
- `Desk::window_came_to_front(&self)` looks for the tools again only while a needed tool is missing.
- `Desk::handle(&self, command: Command) -> Reply`.
- `Desk` is `Send + Sync`. Every method may be called from any thread at the same time as any other, and a slow port call never holds the session lock.

*The command and view contract* (JSON, `serde`, `rename_all = "snake_case"`; every command refuses a field it does not name):

| Command (`"command"` tag) | Fields | Reply |
|---|---|---|
| `read_view` | `after`: revision or `null`; `ask`: `"check_tools_again"`, `"close_notice"` or `null` | `{ "view": View }`, returned once the view's revision is past `after` |
| `add_instance` | none | `{ "outcome": … }` |
| `choose_instance_core` | `instance`: folder path | `{ "outcome": … }` |
| `remove_instance` | `instance`: folder path | `{ "outcome": … }` |
| `copy_path` | `target`: `"notice_path"`, `"kensaiapp_address"` or `{ "instance_path": folder }` | `{ "outcome": … }` |
| `open_kensaiapp_help` | none | `{ "outcome": … }` |

`outcome` is `"done"`, `"cancelled"`, `"refused"` (an instance not listed, a refused chosen core) or `"busy"` (a chooser is already open). `View` is `{ revision, title, header, notice?, list_status?, body, controls, kensaiapp_address }`. `notice` is `{ message, path }`. `list_status` is the CP-30 or CP-33 line. `controls` holds the words of "Copy path", "Copied", the address's copy control, the notice's close control and the two announcements of a copy. `body` is tagged `"screen"`, one of:

- `checking_tools` `{ message }`
- `missing_tools` `{ message, tools: [{ name, how_to_get }], check_again, looking? }`
- `first_use` `{ heading, explanation, choose, no_kensaiapp }`
- `looking_for_core` `{ instance_name, message }`
- `core_choosing` `{ instance: { id, name }, message, kept_unusable?, refusal?, checking?, choose, removal }`
- `project_list` `{ instances: [{ id, name, path, missing?, projects_line, no_core?, removal }] }`

`removal` is `{ label, confirmation, keep, remove, removed_announcement }`. Field order in a list is the order to draw.

**Depends on:** none.

### Sub-job B — `crates/ka-desk-app/src/adapters/`

**Scope:** every adapter of § 2's table, each implementing its port from A.

**Exposes** (to D, which alone names them, and to the layer-2 tests):

- `SettingsFile::new(folder: PathBuf, disk: Box<dyn Disk>)` with `StdDisk`; the settings file is `<folder>/settings.json`.
- `InstanceCoreFiles` (no state); the two entries it checks are its own constants, `tools/locked_python.sh` and `mcp/kensaiapp_server.py` (QC-42).
- `LoginShell::new(shell: PathBuf, xcode_select: PathBuf, limit: Duration)`, with `LoginShell::account_shell() -> Option<PathBuf>`, `XCODE_SELECT` (`/usr/bin/xcode-select`) and `LOGIN_SHELL_LIMIT` (10 seconds).
- `PathToolFinder` (no state).
- `NativeFolderDialog::new(AppHandle)`, `NativeClipboard::new(AppHandle)`, `TauriWindowTitle::new(AppHandle)`.
- `Help::new(Box<dyn BrowserService>)`, with `WorkspaceBrowser` as the native service.
- `Logger::new(system: Box<dyn LogSink>, standard_error: Box<dyn LogSink>)`, with `SystemLogSink::new(BUNDLE_IDENTIFIER)` and `StandardErrorSink`; `BUNDLE_IDENTIFIER` is `app.kensaiapp.ka-desk`.
- Under `#[cfg(feature = "test-bridge")]` only: `ScriptedFolderChooser::new(answer_file: PathBuf)`, `HeldClipboard`, `RecordedHelp::new(record_file: PathBuf)`, `AbsentWindowTitle`, and `test_bridge::serve(desk: Arc<Desk>) -> std::io::Result<()>`, which binds `127.0.0.1:0`, prints `ka-desk test bridge: http://127.0.0.1:<port>/` on standard output once it serves, serves the embedded test page, and answers `POST /command` with the JSON of A's contract.

**Depends on:** Sub-job A (every port trait and value; `Desk` and `Command` for `test_bridge`).

### Sub-job C — `crates/ka-desk-app/src/entrypoints/`

**Scope:** the Tauri command handlers and the window-event delegation.

**Exposes:** `commands::{read_view, add_instance, choose_instance_core, remove_instance, copy_path, open_kensaiapp_help}`, each a `#[tauri::command]` taking `State<'_, Arc<Desk>>` with its typed arguments, running `Desk::handle` on a blocking worker, and returning A's reply; `commands::REGISTERED`, the six command names; `window_events::on_window_event`, which hands a window that came to the front to `Desk::window_came_to_front` on a blocking worker.

**Depends on:** Sub-job A (`Desk`, `Command`, `Reply`).

### Sub-job D — `crates/ka-desk-app/src/main.rs`, with the crate's configuration

**Scope:** `src/main.rs`, `src/lib.rs`, `Cargo.toml` (dependencies; `default = []`; `test-bridge` enabling `tiny_http` and `include_dir`), `build.rs`, `tauri.conf.json`, `capabilities/default.json`, `icons/`, and `tests/architecture.rs`.

**Exposes:** the release program (the Tauri window, `maximized`, `resizable`, never full-screen, with QC-19's policy, bundle target `dmg`, `signingIdentity` `-`, no updater, identifier `app.kensaiapp.ka-desk`) and the test program `cargo build -p ka-desk-app --features test-bridge` makes, which opens no window, reads `HOME`, `PATH`, `KA_DESK_TEST_LOGIN_SHELL`, `KA_DESK_TEST_FOLDER_CHOICE` and `KA_DESK_TEST_HELP_RECORD`, and keeps the contract in `.behave/features/ka_desk.py` (its address line, its quit on SIGTERM to its process group). In both, the settings folder is `$HOME/Library/Application Support/app.kensaiapp.ka-desk`.

**Depends on:** Sub-job A (`Desk::open`, `DeskPorts`, `SearchPath`), Sub-job B (every adapter's constructor), Sub-job C (the handlers, `REGISTERED`, `on_window_event`).

### Sub-job E — `web/src/bridge/`

**Scope:** the port, its two adapters, the view feed.

**Exposes:** `DeskBridge`, a `type` of six function-typed members (`readView(after, ask)`, `addInstance()`, `chooseInstanceCore(instance)`, `removeInstance(instance)`, `copyPath(target)`, `openKensaiAppHelp()`), each returning a promise of A's reply; the `View`, `Body`, `Outcome`, `CopyTarget` and `ViewAsk` types mirroring A's JSON; `startViewFeed(bridge, onView, pause)`; `TauriBridge`; `LoopbackBridge`.

**Depends on:** none in code; it mirrors A's JSON contract as § 3 states it, so it may start in parallel with A.

### Sub-job F — `web/src/view/`

**Scope:** drawing every body, the notice, the list status, the confirmation, the copy controls, focus, announcements and `document.title`.

**Exposes:** `createRenderer(root: HTMLElement, bridge: DeskBridge) -> { draw(view: View): void }`.

**Depends on:** Sub-job E (the `DeskBridge`, `View` and reply types, imported with `import type`).

### Sub-job G — `web/src/main.ts`, with the web package's configuration

**Scope:** `main.ts`, `font-stylesheet.ts`, `style.css`, `index.html`, `package.json` with its lockfile, `tsconfig.json`, `playwright.config.ts`, `.gitignore`, and the layer-5 specs.

**Exposes:** the built page in two modes: `vite build` into `web/dist` (the release page, wired to `TauriBridge`) and `vite build --mode test-bridge --outDir dist-test-bridge` (the test page, wired to `LoopbackBridge`).

**Depends on:** Sub-job E (the adapters, `startViewFeed`), Sub-job F (`createRenderer`).

**Build sequence:**

```
Parallel start: Sub-job A, Sub-job E
After A: Sub-job B, Sub-job C   [parallel]
After E: Sub-job F
After F: Sub-job G
After B + C: Sub-job D
After D + G: the layer-5 runs and the Behave scenarios can pass
```

Atomic-landing edges:

- `tauri` and `tauri-build` in the manifest + `build.rs` + `tauri.conf.json` + `icons/` + the Tauri context in `main.rs` — no green point between them: `tauri-build` refuses to build without the configuration, and the context refuses to compile without the configured page folder and the icon.
- `test-bridge` in the manifest + `test_bridge` + the test-bridge branch of `main.rs` + `build.rs`'s test-page build — no green point between them: the embedded test page is read at compile time from the folder `build.rs` makes, so the feature does not compile without it.
- The `DeskBridge` JSON types of E + A's command and view shapes — no green point at layers 5 and 7: the two sides are tied by JSON alone, so a field renamed on one side compiles on both and fails only when the page draws.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `Desk`, the lock and the feed | The session is one value behind a `std::sync::Mutex`, with a `Condvar` signalled on each publish. Each intent takes the lock to read what it needs, drops it for every port call that can wait on the owner, a process or the disk (the chooser, the login shell, the tool look, the save), then takes it again to record the result and publish. Publishing increments the revision, rebuilds the view with `screen`, sets the window title through its port when the title changed, and notifies all. `read_view` with an `after` waits on the `Condvar` until the revision passes it; there is no timeout, so the core needs no clock. One chooser at a time: a flag set under the lock makes a second `add_instance` or `choose_instance_core` reply `busy`. |
| A — adding an instance (CP-15, CP-18) | Order is the contract: append the entry, save, publish the looking body, then find the core, then publish. A `mockall` `Sequence` across the store and the core port is what proves the save comes first. |
| A — `core_order` (CP-16, CP-17, CP-20) | A pure function over what the port reported and the kept folder: the line if present, else `core/` if present, else the kept folder; the deciding folder is used only when `check_core` reads `Usable`. When the line or `core/` decides and fails, step 3 still applies, and `core/` is never tried after a failed line. Its result says whether a kept folder existed but failed, for CP-20's line. |
| A — `tools` (CP-8) | Ask the finder for every match of each program. `git` counts when any match is not `/usr/bin/git`; when the only matches are `/usr/bin/git`, it counts only when `developer_tools()` reads `Present`, so the check runs only then. |
| A — the save mode (CP-32, CP-33) | `SetAside` opens the notice with the set-aside path and starts empty; `NotSetAside` opens the notice with the file's own path, starts empty, and switches the session to refuse every save without calling the store, with CP-33's standing line. A refused or failed save never undoes the session's change. Every save writes `last_open` exactly as read. |
| A — `screen` (CP-2, CP-4) | A single ordered match decides the body: the checking body until the first look ends; the missing-tools screen while a tool is missing; the first-use screen with no instance; the looking body while a just-added instance's core is being looked for; the core-choosing screen when exactly one instance is listed, it is present, and its core is not found; otherwise the project list. The title comes from the body alone, so two bodies never share one. |
| A — `words` | One `const` per published string, filled verbatim from `change_text.md`. Every string the page draws, the chooser titles included, travels in the view; the page holds none of its own. |
| A — `command` | `serde` internally tagged on `"command"` with `deny_unknown_fields`, so a page that names an address or a path the command does not take is refused at the boundary. |
| B — `settings_file` (CP-28 to CP-33) | Whole-file validation by deserializing into a private shape with `deny_unknown_fields` at every level, then checking that each path is absolute, the project name is not empty and no folder is listed twice; anything else is unreadable, and nothing of it is mapped. Set aside with a hard link to the first free `settings.unreadable-<n>.json` beside the file, which fails rather than overwrite, then remove the original; if the removal fails, remove the link and report the set-aside as failed. Save by writing a new temporary file in the same folder, created exclusively, syncing it, then renaming it over `settings.json`; on any failure remove the temporary file. Create the folder on the first save. Every disk call goes through the `Disk` seam, so a layer-2 test can fail any one of them. |
| B — `instance_core` (CP-16, QC-22) | Read the `.env` line by line, and keep nothing but the first line that is not blank, not a comment, holds `=`, and whose key is `CORE`; trim its value of spaces, then of quotes; an empty value is `Absent`, and no later `CORE` line is read. Every other line is dropped as it is read. Use the file's metadata, following links, for `NotAFolder` and for the two entries being files. |
| B — `login_environment` (CP-9, QC-43) | Start the shell with `-l`, `-i`, `-c` and a script that prints a begin marker, `$PATH` and an end marker, with standard input closed and the child in a process group of its own; read its output on a separate thread into a bounded buffer, wait on a channel for at most the limit, and on the limit end the whole group. `PATH` is the text between the first begin marker and the end marker after it; no markers or an empty value is `PrintedNoPath`. |
| B — `help` (QC-26, QC-27) | NSWorkspace's open-URL call, on the fixed constant from the core; it starts no process. If the binding's call is `unsafe`, the developer raises it rather than adding `unsafe`, since `unsafe_code` is `forbid` and only an ADR relaxes it (`languages/rust/quality_gates.md`). |
| B — `logger` (QC-36) | One line per failure, `what` followed by `key=value` fields in a stable order, to both sinks. The system-log sink must pass the line as a public string, because the unified log hides a dynamic string as `<private>` unless it is marked public; check what the `oslog` crate passes before relying on it. |
| B — `folder_dialog`, `clipboard`, `window_title` | The plugins' blocking calls are made from the worker thread `Desk` runs on, never the main thread, where a blocking chooser would wait on itself. The window adapters take the `AppHandle` the Tauri setup hook gives. |
| B — `test_bridge` | `tiny_http` on one thread per request, since a `read_view` with an `after` is held until the view changes. Static files come from the test page `include_dir` embedded at compile time; an unknown path answers the index. The address line is printed and flushed only after the listener is bound. |
| C — handlers | None |
| D — `main.rs` | The release branch builds the adapters that need an `AppHandle` inside Tauri's setup hook, then `Desk::open`, manages the `Arc<Desk>`, and starts `first_look` on a thread of its own. The test-build branch (`#[cfg(feature = "test-bridge")]`) builds the scripted services from the three variables, then `Desk::open`, starts `first_look` on a thread of its own, and calls `test_bridge::serve`. `HOME` and `PATH` are read here only (QC-22). |
| D — `build.rs` | Runs `tauri_build` with an app manifest naming exactly the six commands, so the capability can grant those and nothing else. Before it, runs the web build through `pnpm --dir <product>/web exec vite build`, and, when `CARGO_FEATURE_TEST_BRIDGE` is set, the test-mode build into `web/dist-test-bridge`; it declares `rerun-if-changed` on `web/src`, `web/index.html` and the Vite config, and fails with pnpm's own words. |
| D — `tauri.conf.json` | QC-19's policy names only its own sources; Tauri adds its IPC sources and its script hashes when it builds, so the committed policy names none of them, and QC-19's test reads the committed file. |
| D — `icons/` | Tauri's context refuses to compile without an icon. The design of ka-desk's icon is `docs/DESIGN.md`'s owner's, so this change commits a plain placeholder set, named as one in its commit, and makes no aesthetic call. |
| E — `view-feed` | A loop: ask `readView(lastRevision, null)`, hand a view whose revision is past the last one to the renderer, and ask again at once. On a failed call, log once through `logger.ts` and wait through the injected `pause` before asking again, so the feed itself names no timer. |
| E — `loopback` | Same-origin `fetch` of `POST /command`; it is the test page's only request besides the font hosts. |
| F — `renderer` | Rebuild a body only when its screen changes; otherwise update the nodes keyed by instance id, so focus, an open confirmation and a "Copied" label survive a new view of the same screen. On a screen change, focus the body's first control. After a removal, focus the next row, else the previous row, else the new body's first control. Text goes in with `textContent` only. `document.title` is the view's `title`. |
| F — `removal` | The confirmation is the renderer's own open state, keyed by instance id: it opens in place with focus on the keep choice; Escape or keep closes it with no bridge call; remove calls `removeInstance`. |
| F — "Copy path" | After a `done` outcome the label reads the view's "Copied" word until `blur` or `pointerleave`, and the view's copy announcement goes to the live region; focus does not move. |
| G — `main.ts` | Branch on `import.meta.env.MODE === "test-bridge"`, each branch a dynamic `import()` of its adapter, so the release bundle carries no loopback adapter. `tsconfig.json` gains `vite/client` types for `import.meta.env`. |
| G — `font-stylesheet.ts` | Create the stylesheet's `link` element from script after the first draw, rather than in `index.html`, since the policy allows no inline handler; every font stack in `style.css` ends in a typeface on the computer. |
| G — `style.css` | None — the tokens are `docs/DESIGN.md`'s, with no animation or transition, no waiting colour, 44 by 44 targets, setup panels at most 560px wide and centred, and reflow at 320px. |
| G — layer-5 specs | A helper builds the test program once (`cargo build -p ka-desk-app --features test-bridge`), starts it per test with a temporary home, a fake login shell, a scripted chooser answer and a help record, reads its address line, and ends its process group. Playwright's `timeout` is the suite's one hang limit (`languages/typescript/testing.md`). |

---

## 5. Test Additions

| # | Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|---|
| T1 | A | `crates/ka-desk-core/src/domain/core_order/tests.rs` | 1 — Unit | `MockInstanceCores` | CP-16's order: a usable line decides; a gone or unusable line, with `core/` present, gives not found, then the kept folder, else ask, never `core/`; an empty or commented line (`Absent`) gives `core/`; `core/` lacking an entry gives the kept folder, else ask; a found core is used while a kept one exists, and the kept one is unchanged (CP-17); a kept folder that fails gives not found with CP-20's mark (QC-21, QC-41 layer 1). |
| T2 | A | `crates/ka-desk-core/src/domain/tools/tests.rs` | 1 — Unit | `MockToolFinder`, `MockLoginEnvironment` | Each tool missing in turn is named alone; all present names none; only `/usr/bin/git` with developer tools absent names git; with them present names none; `/usr/bin/git` with a second git never calls `developer_tools()`; only `claude`, `git` and `uv` are asked for (CP-8, CP-10). |
| T3 | A | `crates/ka-desk-core/src/domain/screen/tests.rs` | 1 — Unit | none | CP-2's order over sessions built in the test: checking before the first look ends; missing tools first; no instance gives first use; one present instance with no core gives core choosing; one "Missing" instance gives the list; two instances, one with no core, give the list with CP-25's no-core line; the looking body (CP-18); CP-56's checking line; the notice leads every body, the missing-tools screen and the checking body included (CP-32); CP-30 and CP-33's lines; CP-4: the six bodies have six titles, none holds a project state word, the header is "KensaiApp"; the address in full (CP-5); a row's name is the folder's last component and its path is the whole path (CP-25). |
| T4 | A | `crates/ka-desk-core/src/domain/desk/tests.rs` | 1 — Unit | `mockall` mocks of all nine ports | Open: `Absent` gives first use with no notice (CP-31); `SetAside` gives the notice with its path and one failure logged (CP-32, CP-39); `NotSetAside` gives the notice with the file's own path, no later `save` call, and CP-33's line. First look: `Failed` and `TimedOut` look on the start `PATH` and log one line (CP-9); a "Missing" instance gets no core lookup (CP-26). Add: a cancel saves nothing and replies `cancelled` (CP-14); the save precedes every core lookup, by a `Sequence` (CP-15); adding closes the notice (CP-32); a found core is never in a saved `Setting` (CP-17). Choose core: refused leaves the saved setting untouched and shows the refusal (CP-21); usable is saved in place of the kept one (CP-22); cancel changes nothing (CP-24). Remove drops the entry with its chosen core and saves (CP-27); an unlisted id replies `refused`. A failed save shows CP-30's line, logs once, and keeps the change for the session. Every save carries `last_open` as read (CP-34). "Check again" never calls `login_path` again (CP-11). Coming to the front looks only while a tool is missing. A second chooser request replies `busy`. Each CP-39 failure reaches the `Log` mock once. |
| T5 | A | `crates/ka-desk-core/src/domain/desk/tests.rs` | 1 — Unit | `MockLoginEnvironment` whose `login_path` waits on a channel the test holds | `read_view` with an `after` returns only after a publish; while `first_look` waits in the login port, `handle(read_view)` and `handle(copy_path)` return (QC-34, the domain's half). |
| T6 | A | `crates/ka-desk-core/src/domain/command/tests.rs` | 1 — Unit | none | Each command's JSON parses to its variant; `open_kensaiapp_help` with an address field, and `copy_path` with a raw path, are refused (QC-26, CP-38); a `View` serializes to § 3's field names and screen tags. |
| T7 | B | `crates/ka-desk-app/tests/settings_file.rs` | 2 — Integration | a `Disk` that fails a chosen call, handed to `SettingsFile::new`; otherwise `StdDisk` in a folder the test makes under the temp folder | Write and read back with exactly CP-28's keys; absent gives `Absent`; non-JSON, an unknown key, a missing value, a wrong kind, a relative path and a folder listed twice each give `SetAside`; a damaged file set aside twice leaves both set-aside files byte for byte (CP-32); failing the link gives `NotSetAside` with the original's bytes unchanged and a pre-existing set-aside file untouched (CP-33); failing the write, the sync or the rename leaves the original bytes and no temporary file (CP-30); the loaded setting is never partial (CP-29; QC-29). |
| T8 | B | `crates/ka-desk-app/tests/instance_core.rs` | 2 — Integration | none — fixture instances in the test's temp folder | QC-41's nine fixtures; QC-21's checks (an entry missing, a file in place of a folder, a former-layout-only core, the supported pair, a relative chosen core); a fake token beside the `CORE=` line appears in no returned value (QC-22). |
| T9 | B | `crates/ka-desk-app/tests/login_environment.rs` | 2 — Integration | fake shells and fake `xcode-select` programs the test writes into its temp folder | Noise around the markers gives only `PATH`; an exit with an error gives `Exited`; a shell that never exits gives `TimedOut` within the limit and a margin, and its group is ended; an exported token is in no result; a failing `xcode-select` gives `Absent`; one printing a folder without `usr/bin/git` gives `Absent`; one printing a folder with it gives `Present` (QC-43, QC-44, QC-22). |
| T10 | B | `crates/ka-desk-app/tests/tool_finder.rs` | 2 — Integration | none — a fixture `PATH` of temp folders | Each tool taken away in turn; a file that is not executable; a folder named `uv`; every match returned in order (QC-44). |
| T11 | B | `crates/ka-desk-app/tests/logger.rs` | 2 — Integration | two recording `LogSink`s handed to `Logger::new` | Each `Failure` variant writes one line to each sink with its fields readable as `key=value`; fake secrets put in the context are in neither (QC-36, QC-22, CP-39, CP-40). |
| T12 | B | `crates/ka-desk-app/tests/help.rs` | 2 — Integration | a recording `BrowserService` handed to `Help::new` | Exactly the fixed address is handed, once per call (QC-26). |
| T13 | D | `crates/ka-desk-app/tests/configuration.rs` | 2 — Integration | none — reads the committed files | QC-19's directives in `tauri.conf.json`; bundle target `dmg`, `signingIdentity` `-`, no `updater` section, no `tauri-plugin-updater` in any `Cargo.toml` or `web/package.json`, `default` features without `test-bridge` (QC-40, CP-37); the capability grants no permission of `shell`, `fs`, `http`, `process`, `opener` or `updater`, and `commands::REGISTERED` is within QC-26's list (QC-26, CP-38); the window is `maximized`, `resizable` and not `fullscreen` (CP-1); together these are QC-30's policy and bundle tests. |
| T14 | B + A | `crates/ka-desk-app/tests/responsiveness.rs` | 2 — Integration | the real `LoginShell` over a never-exiting fake shell; `ka-desk-core`'s mocks for the other ports | While `first_look` waits on the shell on one thread, `handle(read_view)` and `handle(copy_path)` are served on another (QC-34). |
| T15 | B | `crates/ka-desk-app/tests/native_fakes.rs` (`#![cfg(feature = "test-bridge")]`) | 2 — Integration | none | The scripted chooser answers the answer file's first line, and cancels when the file is absent or empty; the recorded help appends exactly the address it is handed. Run by `cargo test -p ka-desk-app --features test-bridge --test native_fakes`. |
| T16 | D | `crates/ka-desk-app/tests/architecture.rs` | 6 — Architecture | none | QC-1 (`std::process` named only in `login_environment` and its submodules; an instance's `.env` path built only in `instance_core`); QC-5 (the core manifest's dependency list); QC-6; QC-7 (`src/lib.rs`'s module declarations are not imports); QC-12 and QC-20 over every module, with `folder_dialog/scripted.rs` and `help/recorded.rs` the two places outside the three owners that name `std::fs`, each behind `#[cfg(feature = "test-bridge")]`; QC-22 (`std::env::var` and `var_os` named only in `src/main.rs`); QC-28 (`test_bridge` and the scripted services behind the feature; `default` lacks it); QC-44 (no module starts `git`, `claude` or `uv`) (CP-45). |
| T17 | A | `crates/ka-desk-core/clippy.toml` | gate | — | The eight entries; `cargo clippy --workspace --all-targets -- -D warnings` passes (CP-46). |
| T18 | E | `web/tests/unit/view-feed.test.ts` | 1 — Unit | a `vi.fn` `DeskBridge`, `satisfies DeskBridge`; a `vi.fn` pause | Views delivered in revision order; an older or equal revision never delivered; each ask carries the last revision; a failure is logged once, then paused, then asked again. |
| T19 | F | `web/tests/ui/setup-screens.test.ts` | 4 — UI | a `vi.fn` `DeskBridge` | Draws the checking, missing-tools, first-use, looking and core-choosing bodies from given views, with the pinned labels and the address in full as a link with its copy control (CP-5, CP-10, CP-13, CP-19 to CP-21, CP-56); "Check again" sends `read_view` with `check_tools_again`; a body change focuses its first control (CP-42); a `cancelled` reply leaves focus on "Choose an instance folder…" (CP-14); targets are at least 44 by 44 (CP-44); setup panels are at most 560px and centred (CP-57); no waiting colour (CP-58); the document title is the view's (CP-4). |
| T20 | F | `web/tests/ui/project-list.test.ts` | 4 — UI | a `vi.fn` `DeskBridge` | Rows with name, path and "Copy path", "Missing" in words, the no-core line (CP-25, CP-26); "Remove from the list" opens the confirmation in place with focus on keep, Escape keeps with no bridge call, confirming calls `removeInstance` with the id; focus goes to the next row, else the previous, else the new body's first control; the removal is announced (CP-27); the confirmation's buttons use no waiting colour (CP-58). |
| T21 | F | `web/tests/ui/notice-and-copy.test.ts` | 4 — UI | a `vi.fn` `DeskBridge` | The notice leads the body with its path and "Copy path" (CP-32, CP-33); "Copy path" sends the target, reads "Copied" until `blur` or `pointerleave`, and announces without moving focus (CP-6); closing sends `read_view` with `close_notice`; the list status line shows (CP-30, CP-33). |
| T22 | F | `web/tests/ui/text-only.test.ts` | 4 — UI | a `vi.fn` `DeskBridge` | A folder named `<img src=x onerror=alert(1)>` shows those characters and adds no element (CP-7, QC-18's view test). |
| T23 | F | `web/tests/ui/reduced-motion.test.ts` | 4 — UI | a `vi.fn` `DeskBridge` | With reduced motion emulated, no element has a running CSS animation and `document.getAnimations()` holds none running, on each body (CP-41, CP-51). |
| T24 | F | `web/tests/ui/reflow-and-contrast.test.ts` | 4 — UI | a `vi.fn` `DeskBridge` | At 320 CSS pixels wide and at 200% text, each body has no horizontal scroll and every control and line is visible and uncut (CP-44); text contrast at least 4.5 to 1, large text and controls and focus at least 3 to 1, measured from computed colours (CP-43). |
| T25 | G | `web/tests/architecture/imports.test.ts`, `web/tests/architecture/surface-reach.test.ts` | 6 — Architecture | none | QC-8, QC-9, QC-10 (only `bridge/tauri.ts` imports `@tauri-apps/api`; only `main.ts` imports an adapter); QC-4; `animate(` and `console.` only in `motion/` and `logger.ts` (QC-13's structural half); none of the five markup sinks in `web/src/` (QC-18) (CP-47). |
| T26 | G + D | `web/tests/e2e/first-use.spec.ts` | 5 — End-to-End | the test build, with a fake login shell, a scripted chooser answer, a help record and a temporary home | QC-27's run: add an instance, choose its core, remove it, open help; the shell record shows one run and no tool ran; the page reached only the loopback address and the font hosts; the temporary home holds only the settings file and a set-aside copy (CP-50, CP-35, CP-3). |
| T27 | G + D | `web/tests/e2e/no-network.spec.ts` | 5 — End-to-End | as T26, with both font hosts refused, then left unanswered | QC-35's run: the missing-tools, first-use, core-choosing and list screens and CP-32's notice each drawn in a typeface on the computer, each control used; no move is offered, so none is made (CP-36, CP-50). |
| T28 | — | `web/tests/unit/the-harness-runs.test.ts` | — | — | Deleted, as its own comment asks once the product has a real test. Its one clause, that the harness runs and imports the product, is re-proven by every test of T18 to T25. |
| T29 | — | `.behave/features/*.feature` (QA's, unchanged) | 7 — Specification | the test build | Every scenario passes through the browser way in (CP-52). |

**Examples → rows.** Every Example of `change_spec.md` maps to at least one row:

| Example | Rows |
|---|---|
| Opens with every tool, no settings file | T3, T4, T19, T29 (`adds_an_instance_on_first_use`) |
| Resized, quit, opened again | T13 (window configuration), T7 (no size key); the window itself is the owner's release check (NFDR § 9) |
| Login `PATH` lacks `uv` | T2, T3, T19, T29 (`checks_for_the_tools`) |
| `uv` only on the login shell's `PATH` | T9, T29 (`takes_its_path_from_the_login_shell`) |
| Only `/usr/bin/git`, `xcode-select` fails | T2, T9 |
| `uv` old, podman absent | T2, T10 |
| The login shell never exits | T4, T5, T9, T14, T29 |
| `uv` added, "Check again" | T4, T19, T29 |
| `uv` added, window to the front | T4; the native focus event is reached by no automated layer (NFDR § 9) |
| A tool missing, the setting damaged | T3, T21, T29 (`sets_aside_an_unreadable_setting`) |
| Chooser cancelled | T4, T19, T29 |
| Host chosen | T1, T4, T7, T29 (`finds_an_instances_kensaiapp_core`) |
| Satellite with a quoted relative line | T1, T8, T29 |
| Commented line, no `core/`, no kept core | T1, T8, T29 |
| `core/` with a line naming a gone folder | T1, T8, T29 |
| `core/` with an empty line | T1, T8, T29 |
| A folder that is not an instance | T4, T19, T29 |
| Chosen core lacks `mcp/kensaiapp_server.py` | T4, T8, T29 (`asks_for_and_keeps_an_instances_core`) |
| Core chooser cancelled | T4, T29 |
| Usable core chosen, quit, opened | T4, T7, T29 |
| Kept core deleted, no line | T1, T3, T29 |
| A kept core, then a usable line | T1, T4 |
| Quit while the core-choosing screen asks | T7, T29 |
| A valid setting of two instances, one with no core | T3, T20 |
| Checking a chosen core folder | T3, T19 |
| The titles across the five bodies | T3, T19, T29 (`names_each_screen_in_its_title`) |
| The instance's folder deleted | T4, T3, T20, T29 (`lists_and_removes_an_instance`) |
| "Remove from the list" pressed | T20, T29 |
| Escape in the confirmation | T20, T29 |
| The only instance removed | T4, T20, T29 |
| Two instances, the first removed | T20 |
| A key beyond CP-28's | T7, T4 |
| A second unreadable file | T7, T29 |
| "Copy path" pressed | T21, T29 |
| An instance added while the notice shows | T4, T29 |
| Setting it aside fails | T7, T4, T29 |
| A save fails while adding | T7, T4, T11, T29 |
| A kept last-open selection, a core added | T4, T7 |
| The settings file deleted between runs | T4, T29 |
| A folder named as markup | T22, T29 |
| The address activated | T6, T12, T29 |
| Both font hosts down | T27, T29 (`needs_no_network`) |
| A session that adds and removes an instance | T26, T29 |
| The release configuration read | T13 |
| Reduced motion on | T23, T29 |
| Each screen by keyboard alone | T19, T20, T29 (`screens_work_for_every_owner`) |
| "Missing" beside any colour, contrast | T24, T20 |
| 200% text or 320 pixels wide | T24, T29 |
| Each control measured | T19, T29 |
| Each setup screen's panel | T19 |
| No waiting colour | T19, T20, T29 |
| The NFDR's Rust architecture checks | T16 |
| The clippy gate | T17 |
| The adapters' tests | T7 to T15 |
| The core's tests | T1 to T6 |
| The end-to-end tests | T26, T27 |
| The UI tests | T19 to T24 |
| Behave | T29 |
| The security step | `development-security`'s own run (CP-53) |
| The design reviewed | § *Architect Review Notes*, the gates of CP-54 |
| The card's `Test command:` | the gate run (CP-55) |

**Rule-implied edges, beyond the Examples:** an empty settings file is unreadable (T7, covered by its non-JSON case); a folder listed twice is unreadable (T7); a relative core chosen is refused (T8, T4); a command naming an unlisted instance is refused (T4); a second chooser request while one is open replies `busy` (T4); a `.env` that cannot be read counts as no line (T8); a shell that prints the begin marker with no end marker is `PrintedNoPath` (T9); a removal whose save fails still removes the instance for the session (T4, covered by the failed-save case); the notice leads the checking body too (T3).

**What this change stops proving:** the web scaffold test's clause, re-proven as T28 says. The core's scaffold test in `src/error.rs` stays.

---

## Testing the change from outside the code

The NFDR's § 9 reads `**Behave:** behave` and `**Behave way in:** browser`. Every behaviour below is reached through the browser way in: the test build of Sub-job D, started with a temporary home, a fake login shell, a scripted chooser answer file and a help record, and its page read in headless Chromium.

- The tool check (CP-8 to CP-12) — reached through the browser: the fake login shell's `PATH` holds or lacks a tool, and the scenario reads which tool the page names, presses "Check again", and reads the shell's run record.
- First use, the chosen folder and its core (CP-13 to CP-24, CP-56) — reached through the browser: the scenario writes the chooser's answer, presses the control, and reads the page and the settings file under the temporary home.
- The list, "Missing" and removal (CP-25 to CP-27) — reached through the browser: the scenario deletes or keeps folders between runs, presses "Remove from the list", Escape or the remove choice, and reads the page, the focus, the settings file and the folders.
- The one setting (CP-28 to CP-34) — reached through the browser: the scenario damages, deletes or write-protects the settings file or its folder between runs, and reads the notice, "Copy path" and the file's bytes.
- The address and help handoff (CP-5, CP-38) — reached through the browser: the scenario activates the link and reads the help record.
- The title, network, motion, keyboard, size and colour rules (CP-4, CP-35, CP-36, CP-41 to CP-44, CP-57, CP-58) — reached through the browser: the scenario reads `page.title()`, blocks the font hosts, emulates reduced motion, tabs, sets a 320-pixel viewport, and reads computed styles and boxes.

---

## Records this change makes false

- `docs/nfdr.md` QC-20, its *verified by*, "QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`"; and QC-12, "`settings_file` owns the one file ka-desk writes" — false for the test build: its scripted folder chooser reads the answer file, and its recorded help service appends to the help record, both through `std::fs`, in `folder_dialog/scripted.rs` and `help/recorded.rs`, compiled only under `test-bridge` → "In a release build, QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`, and `settings_file` writes the one file ka-desk keeps. The test build's scripted folder chooser and recorded help service, which QC-27's run and the Behave scenarios hand their answers through, also name `std::fs`, inside `folder_dialog` and `help`, and only behind `#[cfg(feature = "test-bridge")]` (QC-28)."
- `docs/nfdr.md` QC-25, "ka-desk reads no argument from its start, and has no other entry point" — false: ka-desk reads `PATH` from its own environment, as the fallback QC-43 requires, and `HOME`, for the per-user folder QC-29 names; the test build also reads `KA_DESK_TEST_LOGIN_SHELL`, `KA_DESK_TEST_FOLDER_CHOICE` and `KA_DESK_TEST_HELP_RECORD` → add to the set: "the `PATH` and `HOME` of ka-desk's own environment, read only in `src/main.rs`; and, in the test build only, the three `KA_DESK_TEST_*` variables naming the fake login shell, the scripted chooser's answer file and the help record".
- `docs/nfdr.md` § 9, layer 5's scope, "the test build, its page in Chromium through the bridge's loopback adapter, the Tauri command handlers, the real core" — false: the loopback bridge is an adapter (ADR-0008), and QC-6 forbids an adapter to import `src/entrypoints/`, so the test build carries the page's commands to the core's `Desk::handle`, which each Tauri handler only delegates to → "…through the bridge's loopback adapter, the core's command dispatch that each Tauri command handler delegates to, the real core…; the handlers themselves, like the Tauri adapter, are reached by no automated layer".
- `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md` § Decision, the closed lists of ports ("one trait each for the journey servers, the settings store, the instance's core, the tool finder, the login environment, the clock, the clipboard, the folder chooser and the log") and of adapters — false: this change adds the help port with its `help` adapter, which QC-12 already names, and the window-title port with its `window_title` adapter, which nothing names → the decision log records both, as a later record does for an Accepted one, and `docs/nfdr.md` QC-12 gains "`window_title` owns setting the window's title".

---

## Architect Review Notes

- **Pre-flight review gates (CP-54).** QC-2: passes — `web/src/view/` draws the bodies, rows, tools and words in the order the view gives, and decides no screen, no "Missing", no tool and no word; the open confirmation, "Copied" and focus are interaction states the SDD gives `view-renderer`. QC-14: not triggered — no `journey_server` adapter or port. QC-15: passes — the file's name, format, validation, set-aside and atomic replacement are all in `settings_file`; the domain sees only `Setting` and `SettingRead`. QC-24: passes — § 2's table names each dependency with why. QC-25: passes with the QC-25 entry above; the chooser's result, the `CORE=` line and `core/`, the login `PATH`, the files on it, the settings file, the page's commands and the test build's loopback bridge are already in the set. QC-31: passes — the settings file holds the folders and the optional project name FDR R-13 requires, as `change_spec.md` Gap 15 found; the view adds a folder's name and path, the owner's own. QC-42: passes — the `.env` reading, `core/` and the two entries live in `instance_core`; the domain holds only the order, which ADR-0010 makes KensaiApp's.
- **(e) The tool rule is placed in `instance-session`.** No part's *Owns* names the needed tools. The SDD § 3 seam "`instance-session` ↔ `local-environment`" gives `instance-session` the discovery port that carries "tool availability and diagnostic result", so the list and the `/usr/bin/git` rule sit there.
- **(e) The session service `Desk` is `instance-session`'s; building the view is `project-view`'s.** `project-view` owns "renderable view records"; the body choice and the titles are how a view is rendered, so `screen.rs` is there, fed by the session.
- **(b) How "the window opens without waiting" and QC-34 are realized by construction.** Every slow port call runs with the session lock released, and the page follows the core through `read_view` with an `after`, which returns as soon as the revision passes it. So a hanging login shell holds no other command, and no state needs a clock in the core.
- **(b) "Check again" and closing the notice are carried as `read_view`'s `ask`; copying the address is carried by `copy_path`.** `change_spec.md` Gap 7 leaves the carriage to the design, and QC-26's list holds "read the view" and "copy a path". The address is copied through the core because the page reaches no platform service.
- **(b) The window coming to the front looks for the tools again only while a tool is missing.** CP-11 sits under the missing-tools screen, and UXD UX-F6 step 3 reads "If any is missing, the missing-tools screen names each one… It checks again when the owner presses 'Check again', and each time the window comes to the front". A look on every window switch would put the checking state over the project list and move focus each time (CP-42).
- **(b) The login shell's limit is 10 seconds.** QC-43 leaves the value to a change's design; it is long enough for heavy shell files and short enough that the checking body does not outstay a hung shell for long.
- **(b) The developer-tools check runs only when `/usr/bin/git` is the only `git` found.** CP-8's meaning is unchanged, and the check then never runs where the stub is not in question, so no test of this change runs the machine's own `xcode-select`.
- **(b) When `core/` decides and fails CP-16's check, step 3 still applies.** CP-16 says so for a failed `CORE=` line and is silent on `core/`; QA's scenario "A core/ folder that lacks mcp/kensaiapp_server.py is no core, and ka-desk asks" agrees.
- **(b) The first `CORE` line decides, and an empty one is no line without reading further.** ADR-0010 states KensaiApp's reader this way: "takes the first line… whose key is `CORE`… uses `core/` only when there is no such line or the value is empty".
- **(b) The looking-for-its-KensaiApp state of CP-18 is a body of its own, with a title of its own.** The instance is listed but its core is not yet known, so neither the core-choosing screen nor the list applies, and QA's record reads this state as shown "by the controls they withhold and by their own window title". CP-56's checking state stays inside the core-choosing screen, under its title, as CP-56 words it.
- **(b) The settings file's format.** JSON at `$HOME/Library/Application Support/app.kensaiapp.ka-desk/settings.json`, with `instances` (each `folder` and optional `core`) and optional `last_open` (`instance`, `project`) and no other key, CP-28's list read literally, so no version key; a relative path, an empty project name or a folder listed twice is unreadable, since an instance's identity is its folder; a set-aside file is `settings.unreadable-<n>.json`. QA's record left the format to the design.
- **(b) The bundle identifier is `app.kensaiapp.ka-desk`.** No record names one, and the system log (NFDR § 7), the settings folder and the bundle all need it.
- **(b) The settings folder is built from `HOME` in `src/main.rs`.** On macOS the per-user config folder is `~/Library/Application Support`, and the test build's temporary home must move it, as the Behave contract requires; QC-22 allows `std::env::var` only in `src/main.rs`.
- **(b) The test build opens no window and runs no Tauri app.** ADR-0009 drives the page in Chromium; a window would open on the owner's screen during every scenario. It serves a page built in the `test-bridge` mode and embedded at compile time.
- **(b) `build.rs` builds the web page.** The Behave contract makes `cargo build -p ka-desk-app --features test-bridge` alone yield a program that serves the page, and Tauri's context needs the release page at compile time. `build.rs` starts `pnpm` at build time; QC-1 and QC-27 are about the program's modules and reach, and a build script is neither.
- **(b) Every published string lives in `ka-desk-core`'s `words.rs` and travels in the view.** ADR-0004's consequence, "Every new thing on the screen needs a field in the view the core sends", read for words too; the Content Editor's `change_text.md` fills it verbatim.
- **(d) The test build's native fakes sit inside the adapters that own their kind.** QC-12 gives the folder chooser to `folder_dialog` and the help handoff to `help`, so the scripted chooser and the recorded help sit there, behind the feature, rather than in `test_bridge`, which would then own two more kinds. This is the reading set aside in `deferred_decisions.md`, with the QC-12 and QC-20 entry above. Readings not taken: placing the fakes in `test_bridge`, which breaks QC-12's one owner per kind as well; and asking QA to hand the scripted answers through the loopback bridge instead of files, which the behaviour does not need, since the test build can serve QA's red as committed.
- **(d) The test bridge reaches `Desk::handle`, not the Tauri handlers.** QC-6 forbids an adapter to import an entrypoint; the handlers hold nothing but the delegation (QC-7), so what layer 5 skips is that one call. See the § 9 entry above.
- **The language packet.** The Rust packet's `errors_logging.md` has a library crate log through the `log` or `tracing` facade; ADR-0008 (Accepted) and NFDR § 7 instead give the core a log port and the system log to the `logger` adapter, so the core uses no facade. Every port is handed in through the `Desk`'s constructor, and every adapter that wraps a machine seam (`settings_file`'s disk, `logger`'s sinks, `help`'s browser service) takes it as a parameter, so no unit builds its own collaborator.
- **Contract suites.** NFDR § 9 asks for contract suites over hand-written fakes. Layer 1 uses `mockall`'s checked mocks, not hand-written fakes. The test build's scripted chooser, held clipboard and recorded help are hand-written, but the real chooser and clipboard need the native window, which no automated layer reaches, so no pair can be run; T15 tests the scripted services' own behaviour. The card's `Test command:` does not enable `test-bridge`, so T15 runs only by its own command, and layers 5 and 7 exercise the same services through the test build.
- **The gate environment.** The product has no committed CI, so the gates run on the owner's Mac (`<CORE>/prompts/gate_suite.md`), where Tauri builds against the system's WebKit; a Linux container would lack the webview libraries Tauri compiles against.
