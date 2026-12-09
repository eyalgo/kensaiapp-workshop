# Tech Lead instruction — add-an-instance-on-first-use: ka-desk opens its window and keeps one KensaiApp instance on its list from first use

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened, with every concern file it routes (toolchain, layout, quality gates, conventions, errors and logging, testing, environment); TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened, with every concern file it routes
**Product root:** `products/ka-desk` — every path below is relative to it.
**Scope:** the core's session service and view contract, the app crate's adapters, handlers and composition root with the Tauri and test-build configuration, the web package's bridge, renderer and composition root, and every check the NFDR requires of the parts added (CP-45 to CP-52).

Commands below run from the change worktree's root, the folder the card's `Test command:` runs in.

---

## Project layout

```
products/ka-desk/
  Cargo.lock                                  ← modified
  .gitignore                                  ← modified (ignores web/dist, web/dist-test-bridge)
  crates/
    ka-desk-core/
      Cargo.toml                              ← modified
      clippy.toml                             ← new
      src/
        lib.rs                                ← modified
        ports.rs                              ← new
        ports/{settings,environment,native}.rs ← new
        domain.rs                             ← new
        domain/
          setting.rs, core_order.rs, tools.rs, failure.rs   ← new
          session.rs, screen.rs, words.rs, view.rs, command.rs ← new
          desk.rs                             ← new
          desk/{environment,instances,requests}.rs ← new
          <module>/tests.rs                   ← new, one per module above that has layer-1 tests
    ka-desk-app/
      Cargo.toml                              ← modified
      build.rs, tauri.conf.json               ← new
      capabilities/default.json, icons/       ← new
      src/
        lib.rs                                ← new
        main.rs                               ← modified
        adapters.rs                           ← new
        adapters/
          settings_file.rs + settings_file/{format,disk}.rs
          instance_core.rs, tool_finder.rs, logger.rs
          login_environment.rs + login_environment/developer_tools.rs
          help.rs + help/recorded.rs          (recorded.rs under feature test-bridge)
          folder_dialog.rs + folder_dialog/scripted.rs
          clipboard.rs + clipboard/held.rs
          window_title.rs
          test_bridge.rs                      (under feature test-bridge)
        entrypoints.rs, entrypoints/{commands,window_events}.rs
      tests/
        architecture.rs, configuration.rs, settings_file.rs, instance_core.rs,
        login_environment.rs, tool_finder.rs, logger.rs, help.rs,
        responsiveness.rs, entrypoints.rs, native_fakes.rs   ← all new
  web/
    package.json, pnpm-lock.yaml, tsconfig.json, index.html, playwright.config.ts ← modified
    src/
      style.css, font-stylesheet.ts           ← new
      main.ts                                 ← modified
      bridge/{index,port,view-feed,tauri,loopback}.ts   ← new
      view/{index,renderer,setup-screens,project-list,removal,shared-controls,announcer}.ts ← new
    tests/
      unit/view-feed.test.ts, loopback.test.ts, tauri.test.ts   ← new
      unit/the-harness-runs.test.ts           ← deleted (Task 41)
      ui/shared-controls.test.ts, removal.test.ts, setup-screens.test.ts, project-list.test.ts,
         renderer.test.ts, text-only.test.ts, styles.test.ts, reduced-motion.test.ts,
         reflow-and-contrast.test.ts, font-stylesheet.test.ts       ← new
      architecture/imports.test.ts, surface-reach.test.ts            ← new
      e2e/first-use.spec.ts, no-network.spec.ts, support/test-build.ts ← new
```

`web/src/motion/` and `web/src/logger.ts` are not touched. `.behave/` is QA's and is never touched by the developer. A Rust unit test is a `<module>/tests.rs` child file declared from its module as `#[cfg(test)] mod tests;` (Rust packet, `testing.md`).

Placement follows `docs/SDD.md` § 3: every rule in `ka-desk-core` (`instance-session`, `project-view`); every platform touch in `ka-desk-app` (`local-settings`, `local-environment`, `native-services`, `app-entry`); the page draws only (`surface-bridge`, `view-renderer`).

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Behaviour locked — a folder already listed is not added twice.** The spec and the design are silent. `settings_file` calls a folder listed twice unreadable (design §4), so a second entry would make the next start discard the whole setting. Task 9 and Task 13 pin it: adding a listed folder leaves the list as it was, saves nothing, and replies `done`.
- **Behaviour locked — an `ask` on `read_view` always publishes.** The design's reply "returned once the view's revision is past `after`" would never return for `close_notice` when nothing changed. Task 14 pins that carrying out an `ask` always advances the revision, so the call returns.
- **Behaviour locked — the window coming to the front does nothing before the first look ends, and nothing while no tool is missing.** The first look is already running; a second run of the shell is forbidden (QC-27). Task 12.
- **Behaviour locked — `SearchPath::from_path_value` splits on `:`, keeps order and drops empty entries.** The design says only "made from a colon-separated `PATH` value". Task 2 adds it as its own unit because the login-shell adapter and `main.rs` both need it.
- **Task split:** sub-job A (one crate, ~20 files) is Tasks 1 to 14, one per module or cohesive responsibility; sub-job B is Tasks 15 to 23, one per adapter; sub-job F is Tasks 32 to 36 by file group. Nothing is merged across modules, except where an atomic-landing edge binds (Tasks 25 and 26).
- **Task split — `Failure` is declared in Task 1 and given `what()` / `fields()` in Task 3.** The `Log` port names `Failure`, so the enum must exist before the ports compile; its logic is separate and has behaviours of its own.
- **Spec coverage — the architecture, configuration and wiring files are tasks of their own.** Design §2 lists them; `tests/architecture.rs` (T16) and `web/tests/architecture/` (T25) are placed after every module they assert over (Tasks 27 and 40) and written in the already-green shape, because each asserts the finished layout and no test of it can fail first against code that already holds.
- **Shape chosen — review-verified:** Task 6 (`words.rs`, text verbatim from `change_text.md`: a test would copy the strings and prove nothing), Task 22 (the three Tauri-bound native adapters, which no automated layer reaches, NFDR § 9), Task 39 (`main.ts` wiring, covered by layer 5 only through the finished pipeline) and Task 44 (the Behave run). Task 41 (deleting the scaffold test) is review-verified because a test cannot assert its own file's absence.
- **Hints carried for exact-marker tasks.** Where a task's `#### Implement` marker is fixed text (no-spec and review-verified shapes), the design's §4 hint rides in `**What to build:**` as "Approach", since the marker admits no `# Hint:` block.
- **Behaviour added — web adapters take `fetch` and `invoke` handed in.** `LoopbackBridge` takes a `fetch`-shaped function and `TauriBridge` takes an `invoke`-shaped function, with the real ones as defaults wired in `main.ts`, so each is unit-tested without a network or a webview (TypeScript packet, `conventions.md`: a unit is given its collaborators). QC-10 stays true: only `bridge/tauri.ts` imports `@tauri-apps/api`. Tasks 30 and 31 add unit tests the design did not list.
- **Behaviour added — `web/tests/ui/removal.test.ts`, `shared-controls.test.ts`, `renderer.test.ts`, `styles.test.ts`, `font-stylesheet.test.ts`.** The design's T19 to T24 are grouped by screen, but the checks need the module that draws them to exist first. They are regrouped by task so every task is independently testable: confirmation behaviour with `removal` (T20), the notice, copy and address controls with `shared-controls` (T21), focus and title with the renderer (T19, T20), and every check that reads computed styles (44 by 44 targets, 560px panel, no waiting colour, contrast, reflow, reduced motion; T19, T20, T23, T24) with `style.css`, Task 37, because no earlier task can make them pass. No behaviour is dropped.
- **Behaviour added — the window-title adapter, scripted chooser, held clipboard and recorded help have behaviours of their own** (Task 23; T15 covers two of the four). The held clipboard and the absent title are added from the design's description of the test build.
- **Gate reading — QC-5 is read as its forbidden list.** QC-5 says the core "may import only itself … plus `serde`", yet the base core already depends on `thiserror` (ADR-0008, Accepted, keeps one error type per library crate). The manifest check of T16 asserts the named forbidden list. `mockall` (optional, behind `testing`) and `serde_json` (dev only) are on no list.
- **Packet departure not taken.** The Rust packet's `errors_logging.md` has a library log through a facade; the Accepted ADR-0008 and NFDR § 7 give the core a `Log` port instead, and an Accepted record sets a packet line aside (`languages/README.md` § Precedence). Kept as designed; no `deferred_decisions.md` entry.
- **Hint added — poisoned lock (Task 11).** The design's lock hint reads `std::sync::Mutex`; the Rust packet treats `unwrap` as a claim in product code, so the hint adds that a poisoned lock is recovered rather than unwrapped.
- **Hint added — `clippy.toml` module paths (Task 1).** CP-46 lists `std::fs`, `std::process`, `std::net` as entries; clippy resolves each entry as a path and rejects one it cannot resolve. The hint tells the developer to confirm each entry takes effect, as a deliberate use of each in a scratch edit shows, and to record any entry clippy cannot take.
- **Unsafe code stays forbidden.** `unsafe_code = "forbid"` is the workspace lint. If NSWorkspace's open-URL binding is `unsafe`, Task 21 defers the adapter; only an ADR relaxes the lint (design §4).
- **Gates name narrowed commands.** The card names no unit-tier command (`gate_suite.py unit-tier` exits 1), so each gate runs its task's own tests by file or filter. The whole `Test command:` runs once, at the close. Layers 5 to 7 run as the close's Behave and layer-5 runs, and in Tasks 42 to 44.
- **Dependencies of the plan's own tasks name what is used, never an order.** Where a later task only follows an earlier one, it says `None`.

## Corrections owed while there

- Owed outside this change's reach: `docs/nfdr.md` QC-20, its *verified by*, "QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`" and QC-12, "`settings_file` owns the one file ka-desk writes" — both go false for the test build: its scripted folder chooser reads the answer file and its recorded help service appends to the help record, through `std::fs`, in `folder_dialog/scripted.rs` and `help/recorded.rs`, compiled only under `test-bridge` → "In a release build, QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`, and `settings_file` writes the one file ka-desk keeps. The test build's scripted folder chooser and recorded help service … also name `std::fs`, inside `folder_dialog` and `help`, and only behind `#[cfg(feature = "test-bridge")]` (QC-28)."
- Owed outside this change's reach: `docs/nfdr.md` QC-25, "ka-desk reads no argument from its start, and has no other entry point" — false once ka-desk reads `PATH` and `HOME` in `src/main.rs`, and the test build reads `KA_DESK_TEST_LOGIN_SHELL`, `KA_DESK_TEST_FOLDER_CHOICE` and `KA_DESK_TEST_HELP_RECORD` → add them to the set: "the `PATH` and `HOME` of ka-desk's own environment, read only in `src/main.rs`; and, in the test build only, the three `KA_DESK_TEST_*` variables".
- Owed outside this change's reach: `docs/nfdr.md` § 9, layer 5's scope, "the test build, its page in Chromium through the bridge's loopback adapter, the Tauri command handlers, the real core" — false: the loopback bridge is an adapter, QC-6 forbids an adapter to import `src/entrypoints/`, so the test build carries the page's commands to the core's `Desk::handle`, which each Tauri handler only delegates to → "…through the bridge's loopback adapter, the core's command dispatch that each Tauri command handler delegates to, the real core…; the handlers themselves, like the Tauri adapter, are reached by no automated layer".
- Owed outside this change's reach: `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md` § Decision, its closed lists of ports and adapters — false: this change adds the help port with its `help` adapter and the window-title port with its `window_title` adapter → the decision log records both, and `docs/nfdr.md` QC-12 gains "`window_title` owns setting the window's title".
- Owed outside this change's reach: `system/projects/ka-desk/journey/shukuba/2026-12-08_look-and-read.md` § Guardrail, "the NFDR's Behave layer is not added" — false: the project card reads `Behave: behave` and this change runs every Behave scenario (CP-52) → the guardrail line says the Behave layer is in, through the test build.

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files filtered for .github, .circleci, .gitlab-ci.yml, Jenkinsfile, azure-pipelines, bitbucket-pipelines, .travis, buildkite, .drone and appveyor paths, then for ka-desk, listed no file; the repository root holds no such folder either"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [
    {
      "language": "rust",
      "image": "docker.io/library/rust",
      "image_source": {
        "root": "core",
        "file": "doctrine/engineering/languages/rust/environment.md",
        "anchor": "`docker.io/library/rust`"
      }
    },
    {
      "language": "typescript",
      "image": "docker.io/library/node",
      "tag": "24",
      "image_source": {
        "root": "core",
        "file": "doctrine/engineering/languages/typescript/environment.md",
        "anchor": "`docker.io/library/node`"
      },
      "tag_source": {"file": "web/.nvmrc", "anchor": "24"}
    }
  ],
  "guest": null
}
```

The Rust candidate carries no tag: `rust-toolchain.toml` names `channel = "stable"`, which is not a version. The product has no CI, so the gates run on the owner's Mac (Tauri builds against the system's WebKit).

---

## Rust — `ka-desk-core`

### Task 1: Core scaffold — manifest, lint config, ports, value types (`crates/ka-desk-core/Cargo.toml`, `crates/ka-desk-core/clippy.toml`, `crates/ka-desk-core/src/lib.rs`, `crates/ka-desk-core/src/ports.rs`, `crates/ka-desk-core/src/ports/settings.rs`, `crates/ka-desk-core/src/ports/environment.rs`, `crates/ka-desk-core/src/ports/native.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/src/domain/setting.rs`, `crates/ka-desk-core/src/domain/failure.rs`)

**Dependencies:** None

**What to build:** the crate's declarations and no logic. In the manifest: `serde` with `derive`; `mockall` optional behind a new `testing` feature, the crate naming itself under `[dev-dependencies]` with `testing`; `serde_json` as a dev-dependency. In `clippy.toml`: `std::fs`, `std::process`, `std::net`, `std::env::var`, `std::env::vars`, `std::thread::sleep`, `SystemTime::now` and `Instant::now` under both `disallowed-methods` and `disallowed-types` (CP-46). In the ports: each trait `Send + Sync`, with `#[cfg_attr(any(test, feature = "testing"), mockall::automock)]`:
- `SettingsStore` (`read`, `save`), `SettingRead` (`Absent`, `Loaded`, `SetAside`, `NotSetAside`), `Unreadable` (`NotReadable`, `NotParseable`, `UnknownKey`, `MissingValue`, `WrongKind`), `SaveFailure`.
- `InstanceCores` (`instance_present`, `core_line`, `own_core_folder`, `check_core`), `CoreLine` (`Absent`, `Names`), `CoreCheck` (`Usable`, `Gone`, `NotAFolder`, `LacksEntries`, `Relative`).
- `LoginEnvironment` (`login_path`, `developer_tools`), `LoginPath` (`Taken`, `Failed`), `LoginFailure` (`CouldNotStart`, `Exited`, `PrintedNoPath`, `TimedOut`), `DeveloperTools` (`Present`, `Absent`), `ToolFinder` (`executables_named`), `SearchPath` (an ordered list of folders, built from a list, read back as a list).
- `FolderChooser`, `Clipboard`, `KensaiAppHelp` (takes no destination), `WindowTitle`, `Log`, `NativeFailure`, and the constant `KENSAIAPP_ADDRESS` = `https://github.com/eyalgo/kensaiapp`.
In `domain/setting.rs`: `Setting { instances, last_open }`, `InstanceEntry { folder, chosen_core }`, `LastOpen { instance, project }`. In `domain/failure.rs`: the `Failure` enum, one variant per CP-39 failure (login shell failed, a tool missing, an instance's core not found, a chosen core refused, the setting unreadable with where it was set aside, setting it aside failed, a save failed, a copy failed, the help handoff failed), with fields only and no methods yet. An instance's identity everywhere is its folder path. A closed value set is an enum.

Approach: clippy resolves each `clippy.toml` entry as a path and rejects one it cannot resolve, so confirm each of the eight takes effect (a deliberate use of it in a scratch edit is flagged) and record any entry clippy cannot take in Developer Review Notes. `lib.rs` declares modules and re-exports only; `ports.rs` and `domain.rs` declare their children with re-exports. No `Failure` variant carries a `.env` value other than the `CORE=` value, or shell output other than `PATH`.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core` and `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`, then `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib error` (the base's one test).

Pass criteria: the build and clippy exit 0, with `clippy.toml` holding the eight entries; the base test still passes.

### Task 2: `SearchPath::from_path_value` (`crates/ka-desk-core/src/ports/environment.rs`)

**Dependencies:** Task 1

**What to build:** the constructor that makes a `SearchPath` from a colon-separated `PATH` value, used by the login-shell adapter and `main.rs`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/ports/environment/tests.rs`)

- `search_path_keeps_folders_in_the_order_given` — layer 1 Unit — fakes: none — `a:b:c` reads back as a, b, c.
- `search_path_drops_empty_entries` — layer 1 Unit — fakes: none — `a::b:` reads back as a, b.
- `search_path_of_an_empty_value_is_empty` — layer 1 Unit — fakes: none — `""` reads back as no folders.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib ports::environment`.

Pass criteria: this task's tests pass.

### Task 3: `Failure::what` and `Failure::fields` (`crates/ka-desk-core/src/domain/failure.rs`)

**Dependencies:** Task 1

**What to build:** `what() -> &'static str` and `fields() -> Vec<(&'static str, String)>` on `Failure`, giving each CP-39 failure its stable name and only safe identifying context: an instance's folder path, a tool's name, a set-aside path, an error category.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/failure/tests.rs`)

- `every_failure_has_its_own_stable_name` — layer 1 Unit — fakes: none — the nine variants give nine distinct `what()` strings.
- `a_missing_tool_names_the_tool` — layer 1 Unit — fakes: none — `fields()` holds the tool's name.
- `a_set_aside_failure_names_the_file_and_the_error_category` — layer 1 Unit — fakes: none — `fields()` holds the path and the kind, in a stable order.
- `the_login_failure_names_its_kind_and_nothing_of_the_shell_output` — layer 1 Unit — fakes: none — each `LoginFailure` variant gives a category and no shell text.
- `fields_name_only_declared_safe_keys` — layer 1 Unit — fakes: none — for every variant the keys come from one allowed list (folder, tool, path, set_aside_to, category), so no variant can carry a `.env` value or shell output (CP-39, CP-40).

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::failure`.

Pass criteria: this task's tests pass.

### Task 4: KensaiApp's core order (`crates/ka-desk-core/src/domain/core_order.rs`)

**Dependencies:** Task 1

**What to build:** the pure decision of an instance's core (CP-16, CP-17, CP-20) over an `InstanceCores` port and the instance's kept core folder. Result: the core folder found (and which step found it), or not found, with a flag that a kept folder existed but failed its check.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/core_order/tests.rs`)

- `a_usable_core_line_decides` — layer 1 Unit — fakes: `MockInstanceCores` handed in — the named folder is the core, and `core/` is never asked.
- `a_core_line_naming_a_gone_folder_is_not_found_and_never_falls_back_to_core_dir` — layer 1 Unit — fakes: `MockInstanceCores` — with `core/` present, the line fails, the kept folder decides, else not found; `own_core_folder` is not consulted for a fallback.
- `an_empty_or_commented_line_gives_the_core_dir` — layer 1 Unit — fakes: `MockInstanceCores` — `CoreLine::Absent` with `core/` usable gives `core/`.
- `a_core_dir_lacking_an_entry_gives_the_kept_folder_else_not_found` — layer 1 Unit — fakes: `MockInstanceCores`.
- `a_found_core_is_used_while_a_kept_one_exists_and_the_kept_one_is_unchanged` — layer 1 Unit — fakes: `MockInstanceCores` — CP-17.
- `a_kept_folder_that_fails_gives_not_found_marked_unusable` — layer 1 Unit — fakes: `MockInstanceCores` — each `CoreCheck` failure (`Gone`, `NotAFolder`, `LacksEntries`, `Relative`) sets the mark (CP-20).
- `no_line_no_core_dir_no_kept_folder_is_not_found_unmarked` — layer 1 Unit — fakes: `MockInstanceCores`.

#### Implement

Infer from failing tests.

# Hint: a pure function over what the port reported and the kept folder: the line if present, else `core/` if present, else the kept folder; the deciding folder is used only when `check_core` reads `Usable`. When the line or `core/` decides and fails, step 3 still applies, and `core/` is never tried after a failed line.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::core_order`.

Pass criteria: this task's tests pass.

### Task 5: Needed tools (`crates/ka-desk-core/src/domain/tools.rs`)

**Dependencies:** Task 1

**What to build:** the needed-tools rule (CP-8): the list is exactly `claude`, `git`, `uv`, shown as "Claude Code", "git", "uv"; the function works out which are missing from a `SearchPath` through `ToolFinder` and `LoginEnvironment`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/tools/tests.rs`)

- `each_tool_missing_in_turn_is_named_alone` — layer 1 Unit — fakes: `MockToolFinder`, `MockLoginEnvironment` — one tool at a time.
- `all_tools_present_names_none` — layer 1 Unit — fakes: both mocks.
- `only_the_stub_git_with_developer_tools_absent_names_git` — layer 1 Unit — fakes: both mocks — `developer_tools()` reads `Absent`.
- `only_the_stub_git_with_developer_tools_present_names_none` — layer 1 Unit — fakes: both mocks.
- `the_stub_git_with_a_second_git_never_asks_for_developer_tools` — layer 1 Unit — fakes: both mocks — `developer_tools()` is never called.
- `only_claude_git_and_uv_are_asked_for` — layer 1 Unit — fakes: `MockToolFinder` — no other program name reaches the finder.

#### Implement

Infer from failing tests.

# Hint: ask the finder for every match of each program. `git` counts when any match is not `/usr/bin/git`; when the only matches are `/usr/bin/git`, it counts only when `developer_tools()` reads `Present`, so the check runs only then.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::tools`.

Pass criteria: this task's tests pass.

### Task 6: Published words (`crates/ka-desk-core/src/domain/words.rs`)

**Dependencies:** None

**What to build:** one `const` per published string, every one filled verbatim from the change's `change_text.md` in the change folder: titles, header, checking body, missing-tools, first-use, looking, core-choosing (refusal, kept-unusable, checking), project list ("Missing", projects, no-core), removal confirmation and announcement, both forms of the unreadable-setting notice with its close control, the could-not-be-saved and will-not-be-kept lines, "Copy path", "Copied", the address's copy control, the copy announcements, the two folder-chooser titles, and the page's title before the first view arrives. The labels the UXD fixes are exact: "Choose an instance folder…", "Choose KensaiApp's folder…", "Check again", "Remove from the list", "Copy path", "Copied", "Missing", "Add a KensaiApp instance", "Claude Code", "git", "uv".

Approach (design §4): every string the page draws, the chooser titles included, travels in the view; the page holds none of its own. A string that cannot be placed as written is recorded in Developer Review Notes, never reworded. If the file would pass its 400-line budget, the developer defers and raises it; splitting is the design's.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `crates/ka-desk-core/src/domain/words.rs` holds a constant for every string `change_text.md` lists — checked by listing each string of `change_text.md` and finding it once in the file, character for character.
- The file holds no string `change_text.md` lacks — checked by reading the diff.
- The pinned labels above read exactly as written — checked by `git grep -nF` for each label in the file.

#### Implement

Verified by review — no test.

#### Verification gate

Run `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core` and `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: every criterion above is met on reading the diff; the build and clippy have no new failures.

### Task 7: The page's commands (`crates/ka-desk-core/src/domain/command.rs`)

**Dependencies:** Task 1

**What to build:** the page's command shapes and replies (QC-26, CP-38): `Command` tagged on `"command"`, `snake_case`, `deny_unknown_fields`: `read_view { after: Option<revision>, ask: Option<ViewAsk> }` (`check_tools_again`, `close_notice`), `add_instance`, `choose_instance_core { instance }`, `remove_instance { instance }`, `copy_path { target }` (`notice_path`, `kensaiapp_address`, or `{ instance_path: folder }`), `open_kensaiapp_help`; `Reply` carrying `{ view }` or `{ outcome }`; `Outcome` = `done`, `cancelled`, `refused`, `busy`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/command/tests.rs`)

- `each_command_json_parses_to_its_variant` — layer 1 Unit — fakes: none — all six.
- `open_kensaiapp_help_with_an_address_field_is_refused` — layer 1 Unit — fakes: none — the parse fails (CP-5, CP-38).
- `copy_path_with_a_raw_path_is_refused` — layer 1 Unit — fakes: none — only the three targets parse.
- `an_unknown_command_or_field_is_refused` — layer 1 Unit — fakes: none.
- `an_outcome_serializes_to_its_snake_case_word` — layer 1 Unit — fakes: none.

#### Implement

Infer from failing tests.

# Hint: `serde` internally tagged on `"command"` with `deny_unknown_fields`, so a page that names an address or a path the command does not take is refused at the boundary.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::command`.

Pass criteria: this task's tests pass.

### Task 8: The view records (`crates/ka-desk-core/src/domain/view.rs`)

**Dependencies:** None

**What to build:** the view the page draws, as `serde` shapes with `rename_all = "snake_case"`: `View { revision, title, header, notice?, list_status?, body, controls, kensaiapp_address }`; `notice { message, path }`; `controls` (words of "Copy path", "Copied", the address's copy control, the notice's close control, the two copy announcements); `body` tagged `"screen"`: `checking_tools { message }`, `missing_tools { message, tools: [{ name, how_to_get }], check_again, looking? }`, `first_use { heading, explanation, choose, no_kensaiapp }`, `looking_for_core { instance_name, message }`, `core_choosing { instance: { id, name }, message, kept_unusable?, refusal?, checking?, choose, removal }`, `project_list { instances: [{ id, name, path, missing?, projects_line, no_core?, removal }] }`; `removal { label, confirmation, keep, remove, removed_announcement }`. Field order in a list is the order to draw.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/view/tests.rs`)

- `a_view_serializes_to_the_contract_field_names` — layer 1 Unit — fakes: none — checked against a committed JSON literal in the test.
- `each_body_carries_its_screen_tag` — layer 1 Unit — fakes: none — six tags.
- `optional_fields_are_absent_not_null_when_unset` — layer 1 Unit — fakes: none — a body that is not "Missing" carries no `missing`, so the page never has to guess.
- `a_view_round_trips` — layer 1 Unit — fakes: none.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::view`.

Pass criteria: this task's tests pass.

### Task 9: The session (`crates/ka-desk-core/src/domain/session.rs`)

**Dependencies:** Task 1, Task 4

**What to build:** the value that holds the listed instances with their transient state: entries (folder, kept core), the last-open selection exactly as read, each instance's present-or-"Missing" mark and found core (never kept), whether the first look has ended, the notice, the save mode (normal, or refusing every save), the list status line. It builds the `Setting` to save: folders and kept cores and `last_open` as read, and nothing transient (CP-28, CP-34).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/session/tests.rs`)

- `adding_a_folder_appends_an_entry_with_no_core` — layer 1 Unit — fakes: none.
- `adding_a_folder_already_listed_leaves_the_list_as_it_was` — layer 1 Unit — fakes: none — no second entry.
- `removing_an_instance_drops_its_entry_with_its_kept_core` — layer 1 Unit — fakes: none.
- `the_setting_built_holds_only_folders_kept_cores_and_the_last_open_as_read` — layer 1 Unit — fakes: none — a found core and a "Missing" mark are in no saved `Setting` (CP-17, CP-28).
- `the_last_open_selection_is_written_back_as_read_even_when_it_names_a_removed_instance` — layer 1 Unit — fakes: none — CP-34.
- `the_session_never_sets_the_last_open_selection` — layer 1 Unit — fakes: none — none read gives none saved.
- `a_session_in_refusing_mode_reports_it` — layer 1 Unit — fakes: none.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::session`.

Pass criteria: this task's tests pass.

### Task 10: Building the view from the session (`crates/ka-desk-core/src/domain/screen.rs`)

**Dependencies:** Task 5, Task 6, Task 8, Task 9

**What to build:** `screen`, the view built from a session. One ordered match decides the body (CP-2): the checking body until the first look ends; the missing-tools screen while a tool is missing; the first-use screen with no instance; the looking body while a just-added instance's core is being looked for; the core-choosing screen when exactly one instance is listed, present, and its core not found; otherwise the project list. The title comes from the body alone, so two bodies never share one (CP-4). Every word comes from `words.rs`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/screen/tests.rs`)

- `the_checking_body_shows_until_the_first_look_ends` — layer 1 Unit — fakes: none — CP-12, no first-use or list control.
- `missing_tools_come_first_and_name_each_missing_tool_only` — layer 1 Unit — fakes: none — CP-2, CP-10.
- `no_instance_gives_first_use_with_the_address_in_full` — layer 1 Unit — fakes: none — CP-13, CP-5.
- `one_present_instance_with_no_core_gives_core_choosing` — layer 1 Unit — fakes: none — CP-19.
- `one_missing_instance_gives_the_list` — layer 1 Unit — fakes: none — CP-2.
- `two_instances_one_without_a_core_give_the_list_with_the_no_core_line` — layer 1 Unit — fakes: none — CP-2, CP-25.
- `a_just_added_instance_shows_the_looking_body` — layer 1 Unit — fakes: none — CP-18.
- `core_choosing_while_a_chosen_folder_is_checked_says_so` — layer 1 Unit — fakes: none — CP-56.
- `a_kept_core_that_can_no_longer_be_used_says_so_on_core_choosing` — layer 1 Unit — fakes: none — CP-20.
- `a_refused_chosen_folder_says_it_cannot_serve_and_asks_again` — layer 1 Unit — fakes: none — CP-21.
- `the_notice_leads_every_body_the_missing_tools_and_checking_bodies_included` — layer 1 Unit — fakes: none — CP-32.
- `the_failed_save_and_blocked_save_lines_show` — layer 1 Unit — fakes: none — CP-30, CP-33.
- `the_six_bodies_have_six_titles_and_none_names_a_project_or_state_word` — layer 1 Unit — fakes: none — CP-4; the header is "KensaiApp".
- `a_row_is_named_by_the_folders_last_component_with_the_whole_path_below` — layer 1 Unit — fakes: none — CP-25.
- `a_missing_instance_is_marked_in_words_and_offers_removal` — layer 1 Unit — fakes: none — CP-26, CP-43.
- `no_view_holds_a_move_control_or_an_answer_field` — layer 1 Unit — fakes: none — CP-3.

#### Implement

Infer from failing tests.

# Hint: a single ordered match decides the body: the checking body until the first look ends; the missing-tools screen while a tool is missing; the first-use screen with no instance; the looking body while a just-added instance's core is being looked for; the core-choosing screen when exactly one instance is listed, it is present, and its core is not found; otherwise the project list. The title comes from the body alone. Split the function that builds each body so none passes 50 lines, and keep the file within 400 (estimate ≈320).

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::screen`.

Pass criteria: this task's tests pass.

### Task 11: `Desk` — open, publish, wait (`crates/ka-desk-core/src/domain/desk.rs`)

**Dependencies:** Task 1, Task 3, Task 9, Task 10

**What to build:** `Desk` and `DeskPorts` (a struct of the nine ports as `Box<dyn Port>`). `Desk::open(ports, start_path)` reads the setting once, settles the notice and the save mode, and publishes revision 1 with the checking body. A publish bumps the revision, rebuilds the view with `screen`, sets the window title through its port when the title changed, and wakes waiters. A wait method returns the view once its revision is past a given one. `Desk` is `Send + Sync`; a slow port call never holds the session lock. Later tasks add the submodules `environment`, `instances`, `requests` and their `mod` lines to this file.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/tests.rs`)

- `an_absent_setting_opens_as_first_use_with_no_notice` — layer 1 Unit — fakes: all nine ports as `mockall` mocks — CP-31.
- `a_set_aside_setting_opens_with_the_notice_and_its_path_and_one_failure_logged` — layer 1 Unit — fakes: all nine mocks — CP-32, CP-39.
- `a_setting_that_could_not_be_set_aside_opens_with_the_files_own_path_and_blocks_saves` — layer 1 Unit — fakes: all nine mocks — CP-33; `save` is never called later.
- `a_loaded_setting_lists_its_instances_and_keeps_the_last_open_as_read` — layer 1 Unit — fakes: all nine mocks.
- `open_publishes_revision_one_with_the_checking_body` — layer 1 Unit — fakes: all nine mocks.
- `the_window_title_is_set_when_it_changes_and_not_otherwise` — layer 1 Unit — fakes: `MockWindowTitle` — one `set_title` per distinct title.
- `waiting_for_a_view_returns_only_after_a_publish` — layer 1 Unit — fakes: all nine mocks — the call blocks on the test's thread until a publish (QC-34, domain half).
- `a_wait_for_an_older_revision_returns_at_once` — layer 1 Unit — fakes: all nine mocks.

#### Implement

Infer from failing tests.

# Hint: the session is one value behind a `std::sync::Mutex`, with a `Condvar` signalled on each publish. Each intent takes the lock to read what it needs, drops it for every port call that can wait on the owner, a process or the disk (the chooser, the login shell, the tool look, the save), then takes it again to record the result and publish. Publishing increments the revision, rebuilds the view with `screen`, sets the window title through its port when the title changed, and notifies all. A wait for a revision blocks on the `Condvar` until the revision passes it; there is no timeout, so the core needs no clock. A poisoned lock is recovered rather than unwrapped, since `unwrap` in product code is a claim. One chooser at a time: a flag set under the lock makes a second chooser request reply `busy` (Task 13).

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::desk::tests`.

Pass criteria: this task's tests pass.

### Task 12: `Desk` — looking for the tools (`crates/ka-desk-core/src/domain/desk/environment.rs`, `crates/ka-desk-core/src/domain/desk.rs`)

**Dependencies:** Task 4, Task 5, Task 11

**What to build:** `Desk::first_look`, `Desk::window_came_to_front`, and `Desk::check_tools_again`. `first_look` marks each listed instance present or "Missing" through `instance_present`, finds the core of each present one (never of a "Missing" one), takes the login `PATH` (falling back to `start_path` on any failure, logging one failure), runs the developer-tools check only when it is owed, looks for the tools, ends the first look and publishes. It blocks as long as the login shell runs and holds no lock while a port runs. `window_came_to_front` looks for the tools again only while a tool is missing, and does nothing before the first look ends. `check_tools_again` looks again on the same `PATH`, shows the checking line while it looks, and never runs the login shell. Task 12 adds `mod environment;` to `desk.rs`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/tests.rs`)

- `a_failed_login_shell_looks_on_the_start_path_and_logs_one_line` — layer 1 Unit — fakes: all nine mocks, `login_path` returns `Failed` — CP-9, CP-39.
- `a_timed_out_login_shell_does_the_same` — layer 1 Unit — fakes: all nine mocks, `Failed(TimedOut)` — CP-9.
- `a_missing_instance_gets_no_core_lookup` — layer 1 Unit — fakes: `MockInstanceCores` — `own_core_folder` and `core_line` are never called for it (CP-26).
- `the_first_look_ends_with_the_body_that_cp_2_gives` — layer 1 Unit — fakes: all nine mocks.
- `a_missing_tool_is_logged_once_and_named` — layer 1 Unit — fakes: all nine mocks — CP-39.
- `check_again_never_calls_login_path_again` — layer 1 Unit — fakes: `MockLoginEnvironment` — `login_path` is called once overall (CP-11).
- `check_again_shows_the_checking_line_while_it_looks_then_follows_cp_2` — layer 1 Unit — fakes: all nine mocks — two publishes.
- `coming_to_the_front_looks_again_only_while_a_tool_is_missing` — layer 1 Unit — fakes: `MockToolFinder` — no call with nothing missing.
- `coming_to_the_front_before_the_first_look_ends_does_nothing` — layer 1 Unit — fakes: `MockToolFinder`.
- `while_the_first_look_waits_in_the_login_port_other_commands_are_served` — layer 1 Unit — fakes: `MockLoginEnvironment` whose `login_path` waits on a channel the test holds — `read_view` and `copy_path` through `Desk` return on another thread (QC-34, T5).

#### Implement

Infer from failing tests.

# Hint: every slow port call runs with the session lock released; the test holds a channel to keep `login_path` open on one thread while another thread calls the `Desk`.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::desk::tests`.

Pass criteria: this task's tests pass.

### Task 13: `Desk` — add, choose a core, remove (`crates/ka-desk-core/src/domain/desk/instances.rs`, `crates/ka-desk-core/src/domain/desk.rs`)

**Dependencies:** Task 4, Task 11

**What to build:** the three instance intents and the save they share. Task 13 adds `mod instances;` to `desk.rs`.
- Add: the chooser opens (`busy` if one is already open); a cancel saves nothing and replies `cancelled`; otherwise append the entry, save, publish the looking body, find the core, publish. A folder already listed is left as it was and replies `done`. Adding closes the notice.
- Choose a core: the chosen folder is checked with `check_core`; refused leaves the saved setting untouched and shows the refusal, a usable one is saved in place of any kept before; a cancel changes nothing. The checking line shows while it is checked.
- Remove: drops the entry with its kept core, saves; an unlisted id replies `refused`.
- Save: every save carries `last_open` as read; a failed save shows CP-30's line, logs once and keeps the change for the session; in refusing mode a save calls nothing and the screen says changes will not be kept (CP-33).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/tests.rs`)

- `cancelling_the_instance_chooser_saves_nothing_and_replies_cancelled` — layer 1 Unit — fakes: all nine mocks — CP-14.
- `the_save_comes_before_every_core_lookup` — layer 1 Unit — fakes: `MockSettingsStore`, `MockInstanceCores` ordered by a `mockall` `Sequence` — CP-15.
- `a_found_core_is_never_in_a_saved_setting` — layer 1 Unit — fakes: all nine mocks — CP-17.
- `adding_an_instance_closes_the_notice` — layer 1 Unit — fakes: all nine mocks — CP-32.
- `adding_a_folder_already_listed_saves_nothing_and_replies_done` — layer 1 Unit — fakes: all nine mocks.
- `a_folder_that_is_not_an_instance_is_listed_and_not_refused` — layer 1 Unit — fakes: all nine mocks — CP-15, CP-19.
- `a_refused_chosen_core_leaves_the_saved_setting_untouched_and_shows_the_refusal` — layer 1 Unit — fakes: all nine mocks — CP-21, CP-39.
- `a_relative_chosen_core_is_refused` — layer 1 Unit — fakes: `MockInstanceCores` returning `Relative`.
- `a_usable_chosen_core_is_saved_in_place_of_the_kept_one` — layer 1 Unit — fakes: all nine mocks — CP-22.
- `cancelling_the_core_chooser_changes_nothing` — layer 1 Unit — fakes: all nine mocks — CP-24.
- `removing_drops_the_entry_with_its_chosen_core_and_saves` — layer 1 Unit — fakes: all nine mocks — CP-27.
- `removing_an_unlisted_id_replies_refused` — layer 1 Unit — fakes: all nine mocks.
- `a_failed_save_shows_the_line_logs_once_and_keeps_the_change_for_the_session` — layer 1 Unit — fakes: `MockSettingsStore` failing `save` — CP-30, CP-39.
- `a_removal_whose_save_fails_still_removes_the_instance_for_the_session` — layer 1 Unit — fakes: `MockSettingsStore` failing `save`.
- `in_refusing_mode_no_save_reaches_the_store_and_the_screen_says_changes_will_not_be_kept` — layer 1 Unit — fakes: `MockSettingsStore` — CP-33.
- `every_save_carries_the_last_open_selection_as_read` — layer 1 Unit — fakes: `MockSettingsStore` — CP-34.
- `a_second_chooser_request_while_one_is_open_replies_busy` — layer 1 Unit — fakes: `MockFolderChooser` waiting on a channel.

#### Implement

Infer from failing tests.

# Hint: order is the contract: append the entry, save, publish the looking body, then find the core, then publish. A `mockall` `Sequence` across the store and the core port is what proves the save comes first. `SetAside` and `NotSetAside` settle the save mode at open (Task 11); a refused or failed save never undoes the session's change.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::desk::tests`.

Pass criteria: this task's tests pass.

### Task 14: `Desk` — dispatch of the page's commands (`crates/ka-desk-core/src/domain/desk/requests.rs`, `crates/ka-desk-core/src/domain/desk.rs`)

**Dependencies:** Task 7, Task 11, Task 12, Task 13

**What to build:** `Desk::handle(&self, Command) -> Reply`, sending each command to its intent. `read_view` carries out its `ask` first (`check_tools_again`, `close_notice`), always publishes when it carried one out, then returns the first view whose revision is past `after`. `copy_path` copies the notice's path, KensaiApp's address, or a listed instance's folder, through the `Clipboard` port; `open_kensaiapp_help` calls the help port with no destination. Task 14 adds `mod requests;` to `desk.rs`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/tests.rs`)

- `each_command_reaches_its_intent_and_nothing_else` — layer 1 Unit — fakes: all nine mocks — six commands.
- `read_view_with_check_tools_again_looks_again` — layer 1 Unit — fakes: all nine mocks — CP-11.
- `read_view_with_close_notice_closes_it_and_returns_with_a_new_revision` — layer 1 Unit — fakes: all nine mocks — an ask always advances the revision, even with no notice shown.
- `read_view_returns_only_after_the_asked_revision` — layer 1 Unit — fakes: all nine mocks.
- `copy_path_of_the_notice_copies_its_path` — layer 1 Unit — fakes: `MockClipboard`.
- `copy_path_of_the_address_copies_the_fixed_address` — layer 1 Unit — fakes: `MockClipboard`.
- `copy_path_of_an_unlisted_instance_replies_refused_and_copies_nothing` — layer 1 Unit — fakes: `MockClipboard`.
- `a_failed_copy_logs_one_line_and_replies_refused` — layer 1 Unit — fakes: `MockClipboard`, `MockLog` — CP-39.
- `open_help_calls_the_help_port_once_with_no_destination` — layer 1 Unit — fakes: `MockKensaiAppHelp` — CP-5, CP-38.
- `a_failed_help_handoff_logs_one_line` — layer 1 Unit — fakes: `MockKensaiAppHelp`, `MockLog` — CP-39.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib domain::desk::tests`, then `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --all-targets -- -D warnings`.

Pass criteria: this task's tests pass and the crate's clippy exits 0.

---

## Rust — `ka-desk-app`

### Task 15: App library root (`crates/ka-desk-app/Cargo.toml`, `crates/ka-desk-app/src/lib.rs`, `crates/ka-desk-app/src/adapters.rs`)

**Dependencies:** None

**What to build:** the crate gains a library target so layer-2 and layer-6 tests reach the adapters: `src/lib.rs` declares `adapters` (and, once Task 24 lands, `entrypoints`); `src/adapters.rs` declares the adapter modules, the test build's under `#[cfg(feature = "test-bridge")]`. In the manifest: `[features] default = []`, `test-bridge = []` (the two optional dependencies join in Task 26), and `ka-desk-core` as a dependency. Each later adapter task adds its own `pub mod` line to `adapters.rs` and its own dependency to the manifest. `src/main.rs` is unchanged here.

Approach: `lib.rs` declares modules with re-exports and holds no logic (`layout.md` § *Logic lives in a library crate, and the binary is thin*).

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app` and `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --all-targets -- -D warnings`.

Pass criteria: both exit 0; `default` features name no `test-bridge`.

### Task 16: `settings_file` adapter (`crates/ka-desk-app/src/adapters/settings_file.rs`, `crates/ka-desk-app/src/adapters/settings_file/format.rs`, `crates/ka-desk-app/src/adapters/settings_file/disk.rs`)

**Dependencies:** Task 1, Task 15

**What to build:** `SettingsFile::new(folder, Box<dyn Disk>)` implementing `SettingsStore`; `Disk`, the adapter's filesystem seam, with `StdDisk`; `format.rs` validating the whole file; the file is `<folder>/settings.json`. Adds `serde` and `serde_json` to the app manifest. The file holds exactly `instances` (each `folder` and optional `core`) and optional `last_open` (`instance`, `project`), and no other key (CP-28). Read: absent gives `Absent`; unreadable (non-JSON, an unknown key at any level, a missing value, a wrong kind, a relative path, an empty project name, a folder listed twice) is set aside unchanged to a new name and gives `SetAside`, or `NotSetAside` when that fails. Save replaces the whole file atomically; a failed save leaves the file as it was.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/settings_file.rs`)

- `a_saved_setting_reads_back_with_exactly_the_cp_28_keys` — layer 2 Integration — fakes: `StdDisk` in a folder the test makes under the temp folder.
- `an_absent_file_reads_absent` — layer 2 Integration — fakes: `StdDisk`, temp folder.
- `each_damaged_file_is_set_aside_and_reads_set_aside` — layer 2 Integration — fakes: `StdDisk`, temp folder — non-JSON, an empty file, an unknown key, a key beyond the list at a nested level, a missing value, a wrong kind, a relative path, an empty project name, a folder listed twice; each yields `SetAside` with its own `Unreadable`.
- `a_damaged_file_set_aside_twice_leaves_both_set_aside_files_byte_for_byte` — layer 2 Integration — fakes: `StdDisk`, temp folder — CP-32; the second takes a name no file holds.
- `a_set_aside_never_overwrites_a_file_set_aside_before` — layer 2 Integration — fakes: `StdDisk`, temp folder.
- `a_failed_set_aside_reads_not_set_aside_and_leaves_the_original_bytes` — layer 2 Integration — fakes: a `Disk` that fails the link call, handed to `SettingsFile::new` — CP-33.
- `a_failed_removal_after_the_link_removes_the_link_and_reports_not_set_aside` — layer 2 Integration — fakes: a `Disk` that fails the removal.
- `a_pre_existing_set_aside_file_is_untouched_when_a_set_aside_fails` — layer 2 Integration — fakes: a failing `Disk`.
- `a_failed_write_sync_or_rename_leaves_the_original_bytes_and_no_temp_file` — layer 2 Integration — fakes: a `Disk` that fails the chosen call, once per call — CP-30.
- `the_first_save_creates_the_folder` — layer 2 Integration — fakes: `StdDisk`, a folder that does not exist.
- `the_loaded_setting_is_never_partial` — layer 2 Integration — fakes: `StdDisk` — a file with one bad entry among good ones loads nothing (CP-29).
- `the_setting_holds_no_window_size_no_mark_and_no_found_core` — layer 2 Integration — fakes: `StdDisk` — the saved JSON's keys are exactly CP-28's.

#### Implement

Infer from failing tests.

# Hint: whole-file validation by deserializing into a private shape with `deny_unknown_fields` at every level, then checking that each path is absolute, the project name is not empty and no folder is listed twice; anything else is unreadable, and nothing of it is mapped. Set aside with a hard link to the first free `settings.unreadable-<n>.json` beside the file, which fails rather than overwrite, then remove the original; if the removal fails, remove the link and report the set-aside as failed. Save by writing a new temporary file in the same folder, created exclusively, syncing it, then renaming it over `settings.json`; on any failure remove the temporary file. Create the folder on the first save. Every disk call goes through the `Disk` seam, so a layer-2 test can fail any one of them.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test settings_file`.

Pass criteria: this task's tests pass.

### Task 17: `instance_core` adapter (`crates/ka-desk-app/src/adapters/instance_core.rs`)

**Dependencies:** Task 1, Task 15

**What to build:** `InstanceCoreFiles` (no state) implementing `InstanceCores`. `core_line` reads the instance's `.env` and keeps only the first line that is not blank, not a comment, holds `=` and whose key is `CORE` (QC-41). Its value is trimmed of spaces, then quotes; an empty value is `Absent`; a relative value is resolved from the instance's folder. `own_core_folder` is the instance's `core/` when it is a folder. `check_core` is `Usable` only when the folder is absolute, exists, is a folder and holds both `tools/locked_python.sh` and `mcp/kensaiapp_server.py` as files; the two entries are this adapter's own constants (QC-42). A `.env` that cannot be read counts as no line.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/instance_core.rs`)

- `a_host_instance_reports_its_core_dir` — layer 2 Integration — fakes: none (fixture instances in the test's temp folder).
- `a_satellite_with_a_quoted_value_names_its_core` — layer 2 Integration — fakes: none.
- `a_relative_value_is_resolved_from_the_instances_folder` — layer 2 Integration — fakes: none.
- `a_commented_out_line_is_no_line` — layer 2 Integration — fakes: none.
- `an_instance_with_no_env_has_no_line` — layer 2 Integration — fakes: none.
- `a_line_naming_a_gone_core_still_reports_the_name` — layer 2 Integration — fakes: none — the adapter reports; the order decides.
- `an_empty_value_is_no_line` — layer 2 Integration — fakes: none.
- `only_the_first_core_line_is_read` — layer 2 Integration — fakes: none.
- `an_unreadable_env_counts_as_no_line` — layer 2 Integration — fakes: none.
- `check_core_names_each_failure` — layer 2 Integration — fakes: none — an entry missing, a file in place of a folder, a core in KensaiApp's former layout only, a gone folder, a relative path, and the supported pair gives `Usable`.
- `a_fake_token_beside_the_core_line_appears_in_no_returned_value` — layer 2 Integration — fakes: none — QC-22, CP-40.

#### Implement

Infer from failing tests.

# Hint: read the `.env` line by line and keep nothing but the first line that is not blank, not a comment, holds `=`, and whose key is `CORE`; trim its value of spaces, then of quotes; an empty value is `Absent`, and no later `CORE` line is read. Every other line is dropped as it is read. Use the file's metadata, following links, for `NotAFolder` and for the two entries being files.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test instance_core`.

Pass criteria: this task's tests pass.

### Task 18: `tool_finder` adapter (`crates/ka-desk-app/src/adapters/tool_finder.rs`)

**Dependencies:** Task 1, Task 15

**What to build:** `PathToolFinder` implementing `ToolFinder`: every executable file of one program name on a `SearchPath`, in search order. It runs nothing and reads no version.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/tool_finder.rs`)

- `each_tool_taken_away_in_turn_is_not_found` — layer 2 Integration — fakes: none (a fixture `PATH` of temp folders).
- `a_file_that_is_not_executable_is_not_a_match` — layer 2 Integration — fakes: none.
- `a_folder_named_like_a_tool_is_not_a_match` — layer 2 Integration — fakes: none.
- `every_match_is_returned_in_search_order` — layer 2 Integration — fakes: none.
- `a_search_path_folder_that_is_gone_is_skipped` — layer 2 Integration — fakes: none.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test tool_finder`.

Pass criteria: this task's tests pass.

### Task 19: `login_environment` adapter (`crates/ka-desk-app/src/adapters/login_environment.rs`, `crates/ka-desk-app/src/adapters/login_environment/developer_tools.rs`)

**Dependencies:** Task 1, Task 12, Task 15

**What to build:** `LoginShell::new(shell, xcode_select, limit)` implementing `LoginEnvironment`, with `LoginShell::account_shell() -> Option<PathBuf>` (the shell in the owner's account record), `XCODE_SELECT` (`/usr/bin/xcode-select`) and `LOGIN_SHELL_LIMIT` (10 seconds). `login_path` runs the shell as a login and interactive shell under the limit and takes only `PATH`, read between markers. `developer_tools` runs `xcode-select -p` and is `Present` only when it exits 0 and the folder it prints holds `usr/bin/git`. Adds `nix` (`user`, `signal` features) to the app manifest, and `ka-desk-core` with its `testing` feature as a dev-dependency.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/login_environment.rs` and `crates/ka-desk-app/tests/responsiveness.rs`)

- `noise_around_the_markers_gives_only_path` — layer 2 Integration — fakes: a fake shell the test writes into its temp folder — CP-9.
- `an_exit_with_an_error_gives_exited` — layer 2 Integration — fakes: fake shell.
- `a_shell_printing_no_markers_gives_printed_no_path` — layer 2 Integration — fakes: fake shell.
- `a_shell_printing_the_begin_marker_only_gives_printed_no_path` — layer 2 Integration — fakes: fake shell.
- `a_shell_that_never_exits_gives_timed_out_within_the_limit_and_a_margin_and_its_group_is_ended` — layer 2 Integration — fakes: fake shell that never exits, a short limit.
- `a_shell_that_cannot_start_gives_could_not_start` — layer 2 Integration — fakes: a path that is not a program.
- `an_exported_token_is_in_no_result` — layer 2 Integration — fakes: fake shell exporting a fake token — QC-22, CP-40.
- `a_failing_xcode_select_gives_absent` — layer 2 Integration — fakes: fake `xcode-select` that fails.
- `xcode_select_printing_a_folder_without_usr_bin_git_gives_absent` — layer 2 Integration — fakes: fake `xcode-select`.
- `xcode_select_printing_a_folder_with_usr_bin_git_gives_present` — layer 2 Integration — fakes: fake `xcode-select` and a fixture folder.
- `while_first_look_waits_on_the_real_shell_other_commands_are_served` — layer 2 Integration — fakes: the real `LoginShell` over a never-exiting fake shell and `ka-desk-core`'s mocks for the other ports (`tests/responsiveness.rs`) — `handle(read_view)` and `handle(copy_path)` return on another thread while `first_look` waits (QC-34).

#### Implement

Infer from failing tests.

# Hint: start the shell with `-l`, `-i`, `-c` and a script that prints a begin marker, `$PATH` and an end marker, with standard input closed and the child in a process group of its own; read its output on a separate thread into a bounded buffer, wait on a channel for at most the limit, and on the limit end the whole group. `PATH` is the text between the first begin marker and the end marker after it; no markers or an empty value is `PrintedNoPath`.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test login_environment --test responsiveness`.

Pass criteria: this task's tests pass.

### Task 20: `logger` adapter (`crates/ka-desk-app/src/adapters/logger.rs`)

**Dependencies:** Task 1, Task 3, Task 15

**What to build:** `Logger::new(Box<dyn LogSink>, Box<dyn LogSink>)` implementing `Log`, with `LogSink`, `SystemLogSink::new(BUNDLE_IDENTIFIER)` and `StandardErrorSink`; `BUNDLE_IDENTIFIER` is `app.kensaiapp.ka-desk`. One line per failure to both sinks: `what` followed by `key=value` fields in a stable order (CP-39). Adds `oslog` to the app manifest.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/logger.rs`)

- `each_failure_writes_one_line_to_each_sink` — layer 2 Integration — fakes: two recording `LogSink`s handed to `Logger::new` — nine variants.
- `the_line_names_what_failed_and_its_fields_as_key_value` — layer 2 Integration — fakes: two recording sinks.
- `fields_come_in_a_stable_order` — layer 2 Integration — fakes: two recording sinks.
- `fake_secrets_put_in_the_context_are_in_neither_sink` — layer 2 Integration — fakes: two recording sinks — QC-36, QC-22, CP-40.
- `no_stack_trace_or_debug_dump_is_written` — layer 2 Integration — fakes: two recording sinks.

#### Implement

Infer from failing tests.

# Hint: one line per failure, `what` followed by `key=value` fields in a stable order, to both sinks. The system-log sink must pass the line as a public string, because the unified log hides a dynamic string as `<private>` unless it is marked public; check what the `oslog` crate passes before relying on it.

#### Held by review

- `SystemLogSink` writes to the macOS system log under the bundle identifier — no layer reaches the system log; the observable is a line that shows readable (not `<private>`) in the Console app on a real Mac, which belongs to the owner's release check.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test logger`.

Pass criteria: this task's tests pass.

### Task 21: `help` adapter (`crates/ka-desk-app/src/adapters/help.rs`)

**Dependencies:** Task 1, Task 15

**What to build:** `Help::new(Box<dyn BrowserService>)` implementing `KensaiAppHelp`, with `BrowserService` the narrow seam and `WorkspaceBrowser` the native service that opens the address through NSWorkspace's open-URL call, which starts no process (QC-27). `Help` hands the core's constant `KENSAIAPP_ADDRESS` and takes no destination. Adds `objc2`, `objc2-foundation`, `objc2-app-kit` to the app manifest.

If NSWorkspace's binding call is `unsafe`, the developer raises it by deferring this task rather than adding `unsafe`: `unsafe_code` is `forbid`, and only an ADR relaxes it (`languages/rust/quality_gates.md`).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/help.rs`)

- `help_hands_exactly_the_fixed_address_once_per_call` — layer 2 Integration — fakes: a recording `BrowserService` handed to `Help::new` — QC-26.
- `help_hands_the_address_again_on_each_call` — layer 2 Integration — fakes: a recording `BrowserService`.
- `a_failing_service_gives_a_native_failure` — layer 2 Integration — fakes: a failing `BrowserService`.

#### Implement

Infer from failing tests.

# Hint: NSWorkspace's open-URL call, on the fixed constant from the core; it starts no process.

#### Held by review

- `WorkspaceBrowser` opens the address through NSWorkspace and starts no process — no automated layer reaches the native service; review reads the diff for `std::process` and `open` and finds neither.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test help`.

Pass criteria: this task's tests pass.

### Task 22: Tauri-bound native adapters (`crates/ka-desk-app/src/adapters/folder_dialog.rs`, `crates/ka-desk-app/src/adapters/clipboard.rs`, `crates/ka-desk-app/src/adapters/window_title.rs`, `crates/ka-desk-app/Cargo.toml`)

**Dependencies:** Task 1, Task 15

**What to build:** `NativeFolderDialog::new(AppHandle)` implementing `FolderChooser` through `tauri-plugin-dialog`; `NativeClipboard::new(AppHandle)` implementing `Clipboard` through `tauri-plugin-clipboard-manager`; `TauriWindowTitle::new(AppHandle)` implementing `WindowTitle`. Adds `tauri` 2, `tauri-plugin-dialog` 2 and `tauri-plugin-clipboard-manager` 2 to the manifest. The plugins are called from Rust only; no permission of either is granted to the page.

Approach (design §4): the plugins' blocking calls are made from the worker thread `Desk` runs on, never the main thread, where a blocking chooser would wait on itself. The window adapters take the `AppHandle` the Tauri setup hook gives. These adapters need no `tauri-build` configuration to compile; `build.rs`, the configuration and the context land together in Task 25.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `folder_dialog.rs` implements `FolderChooser`, opens the system folder chooser with the title it is given, returns `None` on a cancel — checked by reading the call and its result mapping.
- `clipboard.rs` implements `Clipboard` and returns a `NativeFailure` on an error rather than discarding it — checked by reading the error path.
- `window_title.rs` implements `WindowTitle` and calls the window's title setter only — checked by reading the diff.
- The three files import `ka-desk-core` and `tauri` only and no other adapter — checked by `git grep -n "adapters::" -- crates/ka-desk-app/src/adapters/folder_dialog.rs crates/ka-desk-app/src/adapters/clipboard.rs crates/ka-desk-app/src/adapters/window_title.rs` returning nothing.
- The manifest adds no `shell`, `fs`, `http`, `process`, `opener` or `updater` plugin — checked by reading the manifest diff.

#### Implement

Verified by review — no test.

#### Verification gate

Run `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app` and `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --all-targets -- -D warnings`.

Pass criteria: every criterion above is met on reading the diff; build and clippy have no new failures.

### Task 23: The test build's native fakes (`crates/ka-desk-app/src/adapters/folder_dialog/scripted.rs`, `crates/ka-desk-app/src/adapters/clipboard/held.rs`, `crates/ka-desk-app/src/adapters/help/recorded.rs`, `crates/ka-desk-app/src/adapters/window_title.rs`, `crates/ka-desk-app/src/adapters.rs`)

**Dependencies:** Task 21, Task 22

**What to build:** under `#[cfg(feature = "test-bridge")]` only: `ScriptedFolderChooser::new(answer_file)` answering the answer file's first line, re-read each time the chooser opens, and cancelling when the file is absent or empty; `HeldClipboard`, which holds the copied text in memory; `RecordedHelp::new(record_file)`, a `BrowserService` that appends exactly the address it is handed to the record file; `AbsentWindowTitle`, a `WindowTitle` that sets nothing. These are the only places besides the three owners that name `std::fs` (the design's reading, set aside in `deferred_decisions.md`).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/native_fakes.rs`, `#![cfg(feature = "test-bridge")]`)

- `the_scripted_chooser_answers_the_answer_files_first_line` — layer 2 Integration — fakes: none (a temp answer file).
- `the_scripted_chooser_re_reads_the_file_each_time` — layer 2 Integration — fakes: none.
- `the_scripted_chooser_cancels_when_the_file_is_absent_or_empty` — layer 2 Integration — fakes: none.
- `the_recorded_help_appends_exactly_the_address_it_is_handed` — layer 2 Integration — fakes: none (a temp record file).
- `the_held_clipboard_holds_the_last_copied_text` — layer 2 Integration — fakes: none.
- `the_absent_window_title_sets_nothing` — layer 2 Integration — fakes: none.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge --test native_fakes`.

Pass criteria: this task's tests pass.

### Task 24: Tauri command handlers (`crates/ka-desk-app/src/entrypoints.rs`, `crates/ka-desk-app/src/entrypoints/commands.rs`, `crates/ka-desk-app/src/entrypoints/window_events.rs`, `crates/ka-desk-app/src/lib.rs`)

**Dependencies:** Task 7, Task 14, Task 22

**What to build:** `commands::{read_view, add_instance, choose_instance_core, remove_instance, copy_path, open_kensaiapp_help}`, each a `#[tauri::command]` taking `State<'_, Arc<Desk>>` with its typed arguments, running `Desk::handle` on a blocking worker, and returning the core's reply; `commands::REGISTERED`, the six command names; `window_events::on_window_event`, which hands a window that came to the front to `Desk::window_came_to_front` on a blocking worker. A handler holds nothing beyond the delegation (QC-7) and imports `ka-desk-core` and `tauri` only. Adds `pub mod entrypoints;` to `lib.rs`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/entrypoints.rs`)

- `registered_commands_are_exactly_the_six_named` — layer 2 Integration — fakes: none — `REGISTERED` holds `read_view`, `add_instance`, `choose_instance_core`, `remove_instance`, `copy_path`, `open_kensaiapp_help` and nothing else.
- `every_registered_name_is_a_command_tag_the_core_parses` — layer 2 Integration — fakes: none — each name parses as a `Command` tag from `ka-desk-core`.

#### Held by review

- Each handler only delegates to `Desk::handle` on a blocking worker, with no branching — no automated layer reaches the Tauri handlers (NFDR § 9); review reads the diff for any `if`, `match` or loop in a handler body.

#### Implement

Infer from failing tests.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test entrypoints`.

Pass criteria: this task's tests pass.

### Task 25: Tauri shell and release configuration (`crates/ka-desk-app/Cargo.toml`, `crates/ka-desk-app/build.rs`, `crates/ka-desk-app/tauri.conf.json`, `crates/ka-desk-app/capabilities/default.json`, `crates/ka-desk-app/icons/`, `crates/ka-desk-app/src/main.rs`, `.gitignore`)

**Dependencies:** Task 16, Task 17, Task 19, Task 20, Task 21, Task 22, Task 24

**What to build:** `tauri-build` 2 as a build dependency, `build.rs`, `tauri.conf.json`, the capability file, the icon set and the Tauri context in `main.rs`, as one unit: none of these builds without the others (atomic landing). The release program is the Tauri window — `maximized`, `resizable`, never full-screen (CP-1) — with QC-19's policy, bundle target `dmg`, `signingIdentity` `-`, no updater, identifier `app.kensaiapp.ka-desk`. `build.rs` runs the web build, then `tauri_build` with an app manifest naming exactly the six commands. The capability grants the six commands and no permission of `shell`, `fs`, `http`, `process`, `opener` or `updater`. `main.rs` is the composition root: reads `HOME` and `PATH`, builds every adapter and the `Desk` (settings folder `$HOME/Library/Application Support/app.kensaiapp.ka-desk`), manages the `Arc<Desk>`, starts `first_look` on a thread of its own, registers the window-event delegation, and runs the window. `.gitignore` ignores `web/dist` and `web/dist-test-bridge`. `HOME` and `PATH` are read here only (QC-22).

#### Behaviours to verify (developer adds tests to `crates/ka-desk-app/tests/configuration.rs`)

- `the_policy_holds_qc_19s_directives_and_names_no_tauri_added_source` — layer 2 Integration — fakes: none (reads the committed `tauri.conf.json`) — QC-19, CP-35.
- `the_bundle_target_is_a_disk_image_and_the_signing_identity_is_a_dash` — layer 2 Integration — fakes: none — CP-37.
- `there_is_no_updater_section_and_no_updater_dependency_anywhere` — layer 2 Integration — fakes: none — no `updater` in the config; no `tauri-plugin-updater` in any `Cargo.toml` or `web/package.json`.
- `default_features_name_no_test_bridge` — layer 2 Integration — fakes: none — CP-37.
- `the_capability_grants_none_of_the_forbidden_plugins` — layer 2 Integration — fakes: none — `shell`, `fs`, `http`, `process`, `opener`, `updater` (CP-38).
- `the_registered_commands_are_within_qc_26s_list` — layer 2 Integration — fakes: none — CP-38.
- `the_window_is_maximized_resizable_and_not_fullscreen` — layer 2 Integration — fakes: none — CP-1.

#### Held by review

- `main.rs` wires each adapter into the `Desk` and starts the window — no automated layer builds the real window (NFDR § 9); review reads that `HOME` and `PATH` are the only environment reads, that `first_look` starts off the event loop, and that the window opens without waiting for the login shell.
- The placeholder icon set is a plain placeholder named as one in its commit — `docs/DESIGN.md` owns ka-desk's icon, and this change makes no aesthetic call.

#### Implement

Infer from failing tests.

# Hint: `build.rs` runs the web build before `tauri_build`, declares `rerun-if-changed` on `web/src`, `web/index.html` and the Vite config, and fails with pnpm's own words. QC-19's policy names only its own sources; Tauri adds its IPC sources and script hashes when it builds, so the committed policy names none of them, and the test reads the committed file. The release branch builds the adapters that need an `AppHandle` inside Tauri's setup hook, then `Desk::open`.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test configuration`, then `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app`.

Pass criteria: this task's tests pass and the build exits 0.

### Task 26: The test build and its loopback bridge (`crates/ka-desk-app/src/adapters/test_bridge.rs`, `crates/ka-desk-app/src/main.rs`, `crates/ka-desk-app/build.rs`, `crates/ka-desk-app/Cargo.toml`)

**Dependencies:** Task 14, Task 23, Task 25

**What to build:** under the cargo feature `test-bridge` (enabling `tiny_http` and `include_dir`, both optional): `test_bridge::serve(desk: Arc<Desk>) -> std::io::Result<()>`, which binds `127.0.0.1:0`, prints `ka-desk test bridge: http://127.0.0.1:<port>/` on standard output once it serves, serves the embedded test page, and answers `POST /command` with the JSON of the core's contract through `Desk::handle`. The test-build branch of `main.rs` opens no window, reads `HOME`, `PATH`, `KA_DESK_TEST_LOGIN_SHELL`, `KA_DESK_TEST_FOLDER_CHOICE` and `KA_DESK_TEST_HELP_RECORD`, builds the scripted services from them, runs `Desk::open`, starts `first_look` on a thread of its own and calls `serve`, and ends on SIGTERM to its process group (the contract in `.behave/features/ka_desk.py`). `build.rs` builds the test page into `web/dist-test-bridge` when `CARGO_FEATURE_TEST_BRIDGE` is set. These land together because the embedded page is read at compile time from the folder `build.rs` makes.

Approach (design §4): `tiny_http` on one thread per request, since a `read_view` with an `after` is held until the view changes. Static files come from the test page `include_dir` embeds at compile time; an unknown path answers the index. The address line is printed and flushed only after the listener is bound. `test_bridge` reaches `Desk::handle`, never the Tauri handlers (QC-6).

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `test_bridge.rs` binds `127.0.0.1` only — checked by reading the bind address.
- The address line is flushed after the listener is bound — checked by reading the order of the two calls.
- Every item named above is behind `#[cfg(feature = "test-bridge")]` and the default build holds none — checked by `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app` and `cargo tree --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app -e normal` naming neither `tiny_http` nor `include_dir`.
- `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge` yields a program — checked by running it with a temp home and a fake login shell and reading the address line, then ending its process group.

#### Implement

Verified by review — no test.

#### Verification gate

Run `cargo build --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge`, `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --features test-bridge --test native_fakes`, and `cargo clippy --locked --manifest-path products/ka-desk/Cargo.toml --workspace --all-targets --features test-bridge -- -D warnings`.

Pass criteria: every criterion above is met on reading the diff; the three commands exit 0.

### Task 27: Rust architecture checks (`crates/ka-desk-app/tests/architecture.rs`)

**Dependencies:** Task 26

**What to build:** layer-6 checks over the finished crates (CP-45), each as its NFDR entry states it:
- QC-1: `std::process` named only in `login_environment` and its submodules; an instance's `.env` path built only in `instance_core`.
- QC-5: the core manifest names none of the forbidden crates (`ka-desk-app`, `tauri`, `tauri-*`, `tokio`, any HTTP, process, file-dialog, clipboard or system-log crate).
- QC-6: no adapter imports `src/entrypoints/` or `src/main.rs`, and no adapter imports another adapter.
- QC-7: `src/lib.rs`'s module declarations are not imports; entrypoints import `ka-desk-core` and `tauri` only; only `src/main.rs` imports an adapter.
- QC-12 and QC-20: `std::fs` confined to `settings_file`, `instance_core` and `tool_finder`, with `folder_dialog/scripted.rs` and `help/recorded.rs` the two other places that name it, each behind `#[cfg(feature = "test-bridge")]`.
- QC-22: `std::env::var` and `var_os` named only in `src/main.rs`.
- QC-28: `test_bridge` and the scripted services behind the feature; `default` lacks it.
- QC-44: no module starts `git`, `claude` or `uv`.

#### Behaviours to verify (existing code already satisfies them)

- `process_is_named_only_in_login_environment_and_the_env_path_only_in_instance_core` — layer 6 Architecture — fakes: none — QC-1.
- `the_core_manifest_names_none_of_the_forbidden_crates` — layer 6 Architecture — fakes: none — QC-5.
- `no_adapter_imports_an_entrypoint_main_or_another_adapter` — layer 6 Architecture — fakes: none — QC-6.
- `entrypoints_import_only_the_core_and_tauri_and_only_main_imports_an_adapter` — layer 6 Architecture — fakes: none — QC-7.
- `fs_is_confined_and_the_two_test_build_exceptions_sit_behind_the_feature` — layer 6 Architecture — fakes: none — QC-12, QC-20.
- `env_var_is_named_only_in_main` — layer 6 Architecture — fakes: none — QC-22.
- `the_test_build_is_behind_its_feature_and_default_lacks_it` — layer 6 Architecture — fakes: none — QC-28.
- `no_module_starts_git_claude_or_uv` — layer 6 Architecture — fakes: none — QC-44.

#### Implement

Tests cannot go red.

Reason: Tasks 1 to 26 build every module these checks read, so the checks hold on the tree as it stands. Each asserts the finished layout, and none can be made to fail before the code exists.

#### Verification gate

Run `cargo test --locked --manifest-path products/ka-desk/Cargo.toml -p ka-desk-app --test architecture`.

Pass criteria: the test target collects at least one test and every test passes.

---

## Web — `web`

### Task 28: The bridge port and its types (`web/src/bridge/port.ts`, `web/src/bridge/index.ts`)

**Dependencies:** None

**What to build:** `DeskBridge`, a `type` of six function-typed members (`readView(after, ask)`, `addInstance()`, `chooseInstanceCore(instance)`, `removeInstance(instance)`, `copyPath(target)`, `openKensaiAppHelp()`), each returning a promise of the core's reply; the `View`, `Body`, `Outcome`, `CopyTarget`, `ViewAsk` types mirroring the core's JSON contract (Task 7 and Task 8). A closed value set is a union of string literals, never an `enum`. `index.ts` re-exports the port and its types.

Approach: the port mirrors the core's JSON by field name, so Tasks 7, 8 and this one are one contract tied by JSON alone (atomic landing at layers 5 and 7: a field renamed on one side compiles on both).

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec tsc --noEmit` and `pnpm --dir products/ka-desk/web exec oxlint --type-aware --deny-warnings`.

Pass criteria: both exit 0.

### Task 29: View feed (`web/src/bridge/view-feed.ts`)

**Dependencies:** Task 28

**What to build:** `startViewFeed(bridge, onView, pause)`: ask `readView(lastRevision, null)`, hand a view whose revision is past the last one to the renderer, and ask again at once. The page names no timer itself; the injected `pause` waits between failed calls.

#### Behaviours to verify (developer adds tests to `web/tests/unit/view-feed.test.ts`)

- `views_are_delivered_in_revision_order` — layer 1 Unit — fakes: a `vi.fn` `DeskBridge`, `satisfies DeskBridge`; a `vi.fn` pause.
- `an_older_or_equal_revision_is_never_delivered` — layer 1 Unit — fakes: the same.
- `each_ask_carries_the_last_revision` — layer 1 Unit — fakes: the same.
- `a_failure_is_logged_once_then_paused_then_asked_again` — layer 1 Unit — fakes: the same, the logger handed in or spied.

#### Implement

Infer from failing tests.

# Hint: a loop: ask `readView(lastRevision, null)`, hand a view whose revision is past the last one to the renderer, and ask again at once. On a failed call, log once through `logger.ts` and wait through the injected `pause` before asking again, so the feed itself names no timer.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/unit/view-feed.test.ts`.

Pass criteria: this task's tests pass.

### Task 30: Loopback adapter (`web/src/bridge/loopback.ts`)

**Dependencies:** Task 28

**What to build:** `LoopbackBridge`, the `DeskBridge` mapped onto the test build's command endpoint: a same-origin `POST /command` with the command's JSON. It takes a `fetch`-shaped function handed in, the real `fetch` being wired in `main.ts`.

#### Behaviours to verify (developer adds tests to `web/tests/unit/loopback.test.ts`)

- `each_member_posts_its_command_tag_and_fields_to_command` — layer 1 Unit — fakes: a `vi.fn` fetch handed in — six members.
- `the_reply_json_is_returned_typed` — layer 1 Unit — fakes: a `vi.fn` fetch.
- `a_non_ok_reply_rejects_with_an_error` — layer 1 Unit — fakes: a `vi.fn` fetch answering 500 — only an `Error` is thrown.
- `a_network_failure_rejects` — layer 1 Unit — fakes: a `vi.fn` fetch that rejects.

#### Implement

Infer from failing tests.

# Hint: same-origin `fetch` of `POST /command`; it is the test page's only request besides the font hosts.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/unit/loopback.test.ts`.

Pass criteria: this task's tests pass.

### Task 31: Tauri adapter (`web/src/bridge/tauri.ts`, `web/package.json`, `web/pnpm-lock.yaml`)

**Dependencies:** Task 28

**What to build:** `TauriBridge`, the `DeskBridge` mapped onto Tauri's `invoke`, taking an `invoke`-shaped function handed in with the real one from `@tauri-apps/api` as the default. It is the one module in `web/src/` that imports `@tauri-apps/api` (QC-10). Adds `@tauri-apps/api` 2 as a dependency in `package.json` and the lockfile.

#### Behaviours to verify (developer adds tests to `web/tests/unit/tauri.test.ts`)

- `each_member_invokes_its_command_name_with_its_typed_arguments` — layer 1 Unit — fakes: a `vi.fn` invoke handed in — six members.
- `the_reply_is_returned_typed` — layer 1 Unit — fakes: a `vi.fn` invoke.
- `a_rejected_invoke_rejects_with_an_error` — layer 1 Unit — fakes: a `vi.fn` invoke that rejects with a string — the adapter throws an `Error`, never a string.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/unit/tauri.test.ts`.

Pass criteria: this task's tests pass and the lockfile is current (`pnpm --dir products/ka-desk/web install --frozen-lockfile` exits 0).

### Task 32: Shared controls and the announcer (`web/src/view/shared-controls.ts`, `web/src/view/announcer.ts`)

**Dependencies:** Task 28

**What to build:** the path line (monospaced) with its "Copy path" control and the "Copied" state; the address link with its copy control; the notice with its close control; the announcer, a live region that announces a copy or a removal without moving focus. All text goes in with `textContent` only. The address link activates `openKensaiAppHelp`; the copy controls send `copyPath` with the target the view gives. After a `done` outcome the label reads the view's "Copied" word until `blur` or `pointerleave`.

#### Behaviours to verify (developer adds tests to `web/tests/ui/shared-controls.test.ts`)

- `the_notice_leads_with_its_message_its_path_and_copy_path` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-32, CP-33.
- `copy_path_sends_the_target_and_reads_copied_until_blur_or_pointerleave` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-6.
- `a_copy_is_announced_in_the_live_region_without_moving_focus` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-6.
- `closing_the_notice_sends_read_view_with_close_notice` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `the_address_is_a_link_shown_in_full_with_its_own_copy_control` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-5.
- `activating_the_address_calls_open_kensaiapp_help_and_navigates_nowhere` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — the link's default action is prevented; no other address is opened.
- `a_refused_copy_leaves_the_label_unchanged` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` replying `refused`.
- `the_list_status_line_shows_when_the_view_carries_one` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-30, CP-33.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/shared-controls.test.ts`.

Pass criteria: this task's tests pass.

### Task 33: The removal confirmation (`web/src/view/removal.ts`)

**Dependencies:** Task 28, Task 32

**What to build:** the confirmation in place for "Remove from the list", the renderer's own open state keyed by instance id: it opens with focus on the keep choice; Escape or keep closes it with no bridge call; remove calls `removeInstance` with the id and announces the view's removed announcement. It says the folder is not touched, that a kept KensaiApp folder is forgotten with it, and that a walk or run keeps going (the words come in the view).

#### Behaviours to verify (developer adds tests to `web/tests/ui/removal.test.ts`)

- `pressing_remove_from_the_list_opens_the_confirmation_in_place` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-27.
- `focus_is_on_the_choice_that_keeps_the_instance` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `escape_keeps_the_instance_and_makes_no_bridge_call` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `keep_closes_it_with_no_bridge_call` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `confirming_calls_remove_instance_with_the_id_and_announces_the_removal` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `the_confirmation_is_keyed_by_instance_so_another_instance_is_unaffected` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `the_confirmation_opens_on_the_core_choosing_screen_too` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-23.

#### Implement

Infer from failing tests.

# Hint: the confirmation is the renderer's own open state, keyed by instance id: it opens in place with focus on the keep choice; Escape or keep closes it with no bridge call; remove calls `removeInstance`.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/removal.test.ts`.

Pass criteria: this task's tests pass.

### Task 34: The setup screens (`web/src/view/setup-screens.ts`)

**Dependencies:** Task 28, Task 32, Task 33

**What to build:** the panels for the checking, missing-tools, first-use, looking and core-choosing bodies, drawn from their view records with the pinned labels; the address as a link with its copy control wherever a screen points to KensaiApp. "Check again" sends `readView` with `check_tools_again`. "Choose an instance folder…" sends `addInstance`; a `cancelled` reply puts focus back on it. "Choose KensaiApp's folder…" sends `chooseInstanceCore`. The core-choosing screen draws its refusal, kept-unusable and checking lines and "Remove from the list" with the confirmation.

#### Behaviours to verify (developer adds tests to `web/tests/ui/setup-screens.test.ts`)

- `the_checking_body_offers_no_first_use_or_core_control` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-12.
- `missing_tools_names_each_tool_and_points_each_to_the_address` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-10.
- `check_again_sends_read_view_with_check_tools_again` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `the_missing_tools_screen_offers_no_move_and_no_answer` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-3.
- `first_use_has_its_heading_choose_control_and_address_in_full` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-13.
- `choose_instance_folder_sends_add_instance_and_a_cancel_returns_focus_to_it` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` replying `cancelled` — CP-14.
- `the_looking_body_names_that_ka_desk_is_looking_for_the_instances_kensaiapp` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-18.
- `core_choosing_names_the_instance_by_folder_offers_choose_and_removal_and_the_address` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-19, CP-23.
- `core_choosing_shows_the_refusal_kept_unusable_and_checking_lines_when_the_view_has_them` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-20, CP-21, CP-56.
- `choose_kensaiapps_folder_sends_choose_instance_core_with_the_instance_id` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `a_cancelled_core_chooser_leaves_the_screen_and_focus_as_they_were` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-24.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/setup-screens.test.ts`.

Pass criteria: this task's tests pass.

### Task 35: The project list (`web/src/view/project-list.ts`)

**Dependencies:** Task 28, Task 32, Task 33

**What to build:** the project list rows from their view records, in the order given: the folder's name, its full path in a monospaced line with "Copy path", "Missing" in words when the view says so, the projects line, the no-core line when present, and "Remove from the list" with its confirmation. It decides nothing about "Missing" or about cores.

#### Behaviours to verify (developer adds tests to `web/tests/ui/project-list.test.ts`)

- `each_row_shows_name_path_copy_path_and_the_projects_line` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-25.
- `missing_is_drawn_in_words_when_the_view_says_so_and_not_otherwise` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-26, CP-43.
- `the_no_core_line_shows_only_on_the_row_that_carries_it` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-25.
- `every_row_offers_remove_from_the_list` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `rows_follow_the_view_order` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `the_row_decides_nothing_a_row_without_missing_is_not_marked` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — the page never guesses.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/project-list.test.ts`.

Pass criteria: this task's tests pass.

### Task 36: The renderer (`web/src/view/renderer.ts`, `web/src/view/index.ts`)

**Dependencies:** Task 32, Task 33, Task 34, Task 35

**What to build:** `createRenderer(root, bridge) -> { draw(view) }`. It rebuilds a body only when its screen changes; otherwise it updates the nodes keyed by instance id, so focus, an open confirmation and a "Copied" label survive a new view of the same screen. On a screen change, focus goes to the body's first control. After a removal focus goes to the next row, else the previous row, else the new body's first control. `document.title` is the view's `title`. Text goes in with `textContent` only. `index.ts` re-exports the entry.

#### Behaviours to verify (developer adds tests to `web/tests/ui/renderer.test.ts` and `web/tests/ui/text-only.test.ts`)

- `the_document_title_is_the_views_title_and_changes_with_the_body` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-4.
- `a_body_change_focuses_the_first_control_of_the_new_body` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-42.
- `a_new_view_of_the_same_screen_keeps_focus_an_open_confirmation_and_a_copied_label` — layer 4 UI — fakes: a `vi.fn` `DeskBridge`.
- `after_a_removal_focus_goes_to_the_next_row_else_the_previous_else_the_new_bodys_first_control` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-27.
- `removing_the_only_instance_lands_focus_on_choose_an_instance_folder` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-27, CP-42.
- `a_notice_leads_whichever_body_shows` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-32.
- `no_view_makes_the_page_offer_a_move_or_an_answer_field` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-3.
- `a_folder_named_as_markup_shows_those_characters_and_adds_no_element` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — the folder `<img src=x onerror=alert(1)>` (CP-7, QC-18's view test, `text-only.test.ts`).

#### Implement

Infer from failing tests.

# Hint: rebuild a body only when its screen changes; otherwise update the nodes keyed by instance id, so focus, an open confirmation and a "Copied" label survive a new view of the same screen. On a screen change, focus the body's first control. After a removal, focus the next row, else the previous row, else the new body's first control. Text goes in with `textContent` only. `document.title` is the view's `title`.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/renderer.test.ts tests/ui/text-only.test.ts`.

Pass criteria: this task's tests pass.

### Task 37: Styles and the HTML entry (`web/src/style.css`, `web/index.html`)

**Dependencies:** Task 36

**What to build:** `style.css` from `docs/DESIGN.md`'s tokens: no animation or transition, no waiting colour (`#D2330F`, `#B32A0C`) anywhere, targets at least 44 by 44 CSS pixels with long labels wrapping and growing the target, setup panels one column at most 560px wide and centred below the header, reflow at 320px with vertical scrolling only, every font stack ending in a typeface on the computer, focus always visible, text contrast at least 4.5 to 1 (large text and controls 3 to 1). `index.html` loads the stylesheet, and its title reads a plain placeholder until the first view arrives (the words from `change_text.md`); it holds no inline handler and no inline script.

#### Behaviours to verify (developer adds tests to `web/tests/ui/styles.test.ts`, `web/tests/ui/reduced-motion.test.ts` and `web/tests/ui/reflow-and-contrast.test.ts`)

- `every_actionable_target_is_at_least_44_by_44_css_pixels_on_every_body` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-44, "Copy path" included.
- `a_long_label_wraps_and_makes_its_target_taller` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-44.
- `each_setup_panel_is_at_most_560px_wide_and_centred_below_the_header` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-57.
- `no_screen_draws_in_either_waiting_colour_including_the_removal_confirmation_buttons` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-58.
- `with_reduced_motion_emulated_no_css_animation_runs_and_get_animations_holds_none_running_on_each_body` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-41, CP-51.
- `at_320px_wide_no_body_scrolls_horizontally_and_every_control_and_line_is_visible_and_uncut` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-44.
- `at_200_percent_text_the_same_holds` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-44.
- `text_contrast_is_at_least_4_5_to_1_and_large_text_and_controls_3_to_1_from_computed_colours` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — CP-43.
- `every_font_stack_ends_in_a_typeface_on_the_computer` — layer 4 UI — fakes: none — CP-36.
- `missing_is_never_conveyed_by_colour_alone` — layer 4 UI — fakes: a `vi.fn` `DeskBridge` — the word is beside the colour (CP-43).

#### Implement

Infer from failing tests.

# Hint: the tokens are `docs/DESIGN.md`'s, with no animation or transition, no waiting colour, 44 by 44 targets, setup panels at most 560px wide and centred, and reflow at 320px. Every font stack in `style.css` ends in a typeface on the computer.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/styles.test.ts tests/ui/reduced-motion.test.ts tests/ui/reflow-and-contrast.test.ts`.

Pass criteria: this task's tests pass.

### Task 38: The font stylesheet (`web/src/font-stylesheet.ts`)

**Dependencies:** None

**What to build:** adds the web font service's stylesheet from script after the first draw, so its failure blocks nothing (CP-36); it is not in `index.html`, since the policy allows no inline handler.

#### Behaviours to verify (developer adds tests to `web/tests/ui/font-stylesheet.test.ts`)

- `the_stylesheet_link_is_added_from_script_with_the_font_services_address` — layer 4 UI — fakes: none (the document under test).
- `adding_it_blocks_no_draw_and_a_failed_load_changes_nothing` — layer 4 UI — fakes: none — an error event on the link throws nothing and removes nothing.
- `it_is_added_once_however_many_times_it_is_called` — layer 4 UI — fakes: none.
- `it_names_no_other_host` — layer 4 UI — fakes: none — CP-35.

#### Implement

Infer from failing tests.

# Hint: create the stylesheet's `link` element from script after the first draw, rather than in `index.html`, since the policy allows no inline handler.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/font-stylesheet.test.ts`.

Pass criteria: this task's tests pass.

### Task 39: The web composition root (`web/src/main.ts`, `web/tsconfig.json`)

**Dependencies:** Task 30, Task 31, Task 29, Task 36, Task 38

**What to build:** `main.ts` branches on `import.meta.env.MODE === "test-bridge"`, each branch a dynamic `import()` of its adapter, so the release bundle carries no loopback adapter; it starts the feed with the renderer and calls the font stylesheet after the first draw. `tsconfig.json` gains `vite/client` types for `import.meta.env`. `main.ts` is the only module that imports an adapter (QC-10).

Approach: the real `fetch` and `invoke` are the defaults the adapters take; the feed's `pause` is a timer made here, since the feed names none.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `main.ts` imports each adapter only through a dynamic `import()` behind the mode test — checked by reading the diff.
- The release bundle holds no loopback adapter — checked by `pnpm --dir products/ka-desk/web exec vite build`, then `grep -rl "/command" products/ka-desk/web/dist` listing no file.
- The test-mode page builds — checked by `pnpm --dir products/ka-desk/web exec vite build --mode test-bridge --outDir dist-test-bridge` exiting 0.
- `tsc` accepts `import.meta.env` — checked by `pnpm --dir products/ka-desk/web exec tsc --noEmit` exiting 0.

#### Implement

Verified by review — no test.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec tsc --noEmit`, `pnpm --dir products/ka-desk/web exec oxlint --type-aware --deny-warnings`, and the two `vite build` commands above.

Pass criteria: every criterion above is met on reading the diff; the task's gate has no new failures.

### Task 40: Web architecture checks (`web/tests/architecture/imports.test.ts`, `web/tests/architecture/surface-reach.test.ts`)

**Dependencies:** Task 39

**What to build:** layer-6 checks over `web/src/` (CP-47):
- QC-8: `web/src/view/` imports only `web/src/motion/` and the `type` declarations of `web/src/bridge/`, and no `@tauri-apps/*`, no bridge adapter, no `main.ts`.
- QC-9: `web/src/motion/` imports nothing of the product but `logger.ts` (the folder is absent, so the check holds vacuously and must still collect a test).
- QC-10: only `bridge/tauri.ts` imports `@tauri-apps/api`; `web/src/bridge/` imports neither `view/` nor `motion/`; only `main.ts` imports an adapter.
- QC-4: no component framework, no 3D engine, no `webgl` or `webgl2` context.
- QC-13 structural half: `animate(` and `console.` named only in `web/src/motion/` and `web/src/logger.ts`.
- QC-18: none of `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` in `web/src/`.

#### Behaviours to verify (existing code already satisfies them)

- `view_imports_only_motion_and_bridge_types` — layer 6 Architecture — fakes: none — QC-8.
- `motion_imports_only_the_logger` — layer 6 Architecture — fakes: none — QC-9.
- `only_the_tauri_adapter_imports_the_tauri_api_and_only_main_imports_an_adapter` — layer 6 Architecture — fakes: none — QC-10.
- `bridge_imports_neither_view_nor_motion` — layer 6 Architecture — fakes: none — QC-10.
- `no_component_framework_no_3d_engine_no_webgl_context` — layer 6 Architecture — fakes: none — QC-4.
- `animate_and_console_are_named_only_in_motion_and_the_logger` — layer 6 Architecture — fakes: none — QC-13.
- `no_markup_sink_appears_in_web_src` — layer 6 Architecture — fakes: none — QC-18.

#### Implement

Tests cannot go red.

Reason: Tasks 28 to 39 build every module these checks read, so the checks hold on the tree as it stands; each asserts the finished layout.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/architecture`.

Pass criteria: the run collects at least one test and every test passes.

### Task 41: Retire the scaffold test (`web/tests/unit/the-harness-runs.test.ts`)

**Dependencies:** Task 40

**What to build:** delete the scaffold test, as its own comment asks once the product has a real test. Its one clause, that the harness runs and imports the product, is re-proven by every test of Tasks 29 to 40. The core's scaffold test in `src/error.rs` stays.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `web/tests/unit/the-harness-runs.test.ts` is absent — checked by `git diff "$(git merge-base main HEAD)" --name-status -- products/ka-desk/web/tests/unit/the-harness-runs.test.ts` showing `D`.
- Real tests exist under `web/tests/unit/`, `web/tests/ui/` and `web/tests/architecture/` — checked by the listing.
- `crates/ka-desk-core/src/error.rs` still holds its scaffold test — checked by `git diff "$(git merge-base main HEAD)" --stat -- products/ka-desk/crates/ka-desk-core/src/error.rs` showing no deletion.

#### Implement

Verified by review — no test.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/unit`.

Pass criteria: every criterion above is met on reading the diff; the unit folder's tests pass.

### Task 42: Layer-5 run — first use (`web/tests/e2e/first-use.spec.ts`, `web/tests/e2e/support/test-build.ts`, `web/playwright.config.ts`)

**Dependencies:** Task 26, Task 39

**What to build:** the helper that builds the test program once (`cargo build -p ka-desk-app --features test-bridge`), starts it per test with a temporary home, a fake login shell, a scripted chooser answer file and a help record, reads its address line, and ends its process group; `playwright.config.ts` gains the suite's one hang limit (`timeout`) and Chromium. `first-use.spec.ts` is NFDR QC-27's run: add an instance, choose its core, remove it, open help.

#### Behaviours to verify (developer adds tests to `web/tests/e2e/first-use.spec.ts`)

- `adding_an_instance_on_first_use_lists_it_and_asks_nothing_when_a_core_is_found` — layer 5 End-to-End — fakes: the test build with a fake login shell, a scripted chooser answer, a help record and a temporary home — CP-13 to CP-17, CP-25.
- `a_folder_with_no_core_gets_the_core_choosing_screen_and_a_chosen_core_is_kept_after_a_restart` — layer 5 End-to-End — fakes: the test build — CP-19 to CP-22.
- `removing_the_instance_leaves_its_folder_byte_for_byte_and_the_setting_without_it` — layer 5 End-to-End — fakes: the test build — CP-27, CP-3.
- `opening_help_hands_the_fixed_address_to_the_fake_help_service` — layer 5 End-to-End — fakes: the test build's help record — CP-5, CP-38.
- `the_shell_record_shows_one_run_and_no_tool_ran_and_no_network_beyond_loopback_and_the_font_hosts` — layer 5 End-to-End — fakes: the test build — the core started only the login shell and the developer-tools check (QC-27, CP-50).
- `the_temporary_home_holds_only_the_settings_file_and_a_set_aside_copy_of_it` — layer 5 End-to-End — fakes: the test build — CP-50, CP-3.
- `a_damaged_settings_file_shows_the_notice_with_the_set_aside_path` — layer 5 End-to-End — fakes: the test build — CP-32.

#### Implement

Infer from failing tests.

# Hint: a helper builds the test program once, starts it per test with a temporary home, a fake login shell, a scripted chooser answer and a help record, reads its address line, and ends its process group. Playwright's `timeout` is the suite's one hang limit (`languages/typescript/testing.md`).

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/first-use.spec.ts`.

Pass criteria: this task's tests pass.

### Task 43: Layer-5 run — no network (`web/tests/e2e/no-network.spec.ts`)

**Dependencies:** Task 42

**What to build:** NFDR QC-35's run: with both font hosts blocked, once refusing their requests and once leaving them unanswered, every screen of this change is drawn and every control works.

#### Behaviours to verify (developer adds tests to `web/tests/e2e/no-network.spec.ts`)

- `with_the_font_hosts_refusing_every_screen_draws_in_a_computer_typeface_and_every_control_works` — layer 5 End-to-End — fakes: the test build with the hosts blocked by refusal — missing-tools, first-use, core-choosing, project list, the notice of CP-32 (CP-36).
- `with_the_font_hosts_unanswered_the_same_holds` — layer 5 End-to-End — fakes: the test build with the hosts left unanswered.
- `no_network_notice_is_ever_shown` — layer 5 End-to-End — fakes: the test build — CP-36.
- `no_screen_offers_a_move_so_none_is_made` — layer 5 End-to-End — fakes: the test build — QC-35.

#### Implement

Infer from failing tests.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/no-network.spec.ts`.

Pass criteria: this task's tests pass.

### Task 44: Behave scenarios pass (`.behave/` — QA's, read only)

**Dependencies:** Task 26, Task 39

**What to build:** nothing new under `.behave/`, which is QA's and which the developer never edits. The deliverable is the product code making every scenario QA committed pass through the browser way in, the test build of Task 26 (CP-52). A failing scenario is fixed in the code it exercises, in the task that owns it; the developer raises it if the fix belongs to no task.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- Every scenario under `products/ka-desk/.behave/features` passes — checked by `uv run --locked behave` run in `products/ka-desk/.behave`.
- No file under `products/ka-desk/.behave` differs from the change's base — checked by `git diff "$(git merge-base main HEAD)" --name-only -- products/ka-desk/.behave` listing nothing.

#### Implement

Verified by review — no test.

#### Verification gate

Run `( cd products/ka-desk/.behave && uv run --locked behave )`.

Pass criteria: every criterion above is met on reading the diff and the run; the Behave run exits 0.
