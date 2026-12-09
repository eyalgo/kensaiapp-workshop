# Self-answer report — adr/ and nfdr.md

## Header

- **Companion:** products/ka-desk/docs/architecture_open_issues.md
- **Document:** products/ka-desk/docs/adr/ and products/ka-desk/docs/nfdr.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-10
- **Sources re-read:** cargo-modules' own README, `https://github.com/regexident/cargo-modules`, read
  2026-12-10. It says the `dependencies` command takes `--acyclic` ("Require graph to be acyclic"),
  which "will search for cycles in the directed graph and return an error for any cycles it found",
  and that the tool is installed with `cargo install cargo-modules`. That agrees with the command the
  Rust packet names. The README states no latest version, and the answer names none.

## Items worked

### 3.1 — No obligation checks that the modules inside `ka-desk-core` form no import cycle, or holds its public items

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** Yes. ka-desk's layer 6 checks the shared doctrine's required architecture test, and the
  NFDR owes the entry now. The item proposed nothing, so I answered it from scratch.

  *Whose it is.* It is this document's. The change lands in the NFDR's § 9 layer-6 row, a new entry
  and § 10. Nothing in the answer commits a person, money or a risk the owner carries. Which tool and
  which test are already decided by the shared doctrine, and the version is a technical choice that
  belongs to the file that pins it. So none of it is the owner's call.

  *Does it widen the document?* Only in form. The cycle rule "binds without being chosen" and "binds
  every product with code" (`<CORE>/doctrine/engineering/arch_defaults.md` § *The modules inside one
  unit form no import cycle*). The test "is required. It is not drawn on" (`testing_doctrine.md`
  § *The required architecture test*). § 9 calls itself the doctrine's copy and says it is wrong where
  the two disagree. So the row is short of the doctrine, and no new requirement enters the product.
  The item also cites an occurrence, so "not until it occurs" would not dispose of it anyway. I
  checked that occurrence in the code: `domain/project_screen.rs` lines 9 to 11 import from its
  three child modules, and `running.rs` line 5, `stands.rs` line 6 and `changed.rs` line 6 import back
  through `super::`. Under the Rust packet's own definition of an import edge, a path through
  `super::` counts, so the cycles are real. `crates/ka-desk-core/` has no `tests/` folder.

  *Is the question the right size?* The item asks about `ka-desk-core` only. The doctrine requires
  the test for every unit of two or more modules. In ka-desk those are `ka-desk-core`, the
  `ka-desk-app` library and the web package (madge, `languages/typescript/testing.md`). The
  `ka-desk-app` binary's `main.rs` declares no module, so it is one module and needs no test. I
  answered at the doctrine's size. If the NFDR named only `ka-desk-core`, its layer-6 row would
  then disagree with the doctrine about the other two. I nearly kept the answer to `ka-desk-core`,
  because the item cites an occurrence only there. What tipped it is that the doctrine already binds
  the other two whether the NFDR names them or not: the next change that touches either one carries
  its test (`testing_doctrine.md`, "Who writes it, and when"). Naming them gives a change no work it
  did not already owe.

  *The version and where the tool is installed.* The NFDR names no version. § 8 already says that
  committed workflow and toolchain files supply tool versions, not this document. The real blocker is
  the one the item names: nothing installs cargo-modules anywhere the `Test command:` runs.
  - The Rust packet installs nothing in a container or in the macOS guest
    (`languages/rust/environment.md`: `**Container install:** none`, `**Guest install:** none`).
  - On the owner's Mac, the gate runs no install and no dependencies command
    (`languages/README.md`, the bullet that begins "Every environment a suite runs in").
  - The tool is not on this computer either: `cargo modules --version` returns "no such command".

  So the project card's two install points have to carry it, pinned. `Setup command:` runs once on the
  host for each new worktree. `Dependencies command:` runs in each gate environment. The CI workflow
  that QC-45 names installs it the same way. The NFDR states the requirement and names those fields
  as where it is met, without copying their commands. That makes the card owe a value it does not
  hold, so `product-card` is in the launcher list below.

  *A defect outside this instance, reported here rather than fixed.* The Rust packet's
  `testing.md` § *The cycle rule (layer 6)* requires cargo-modules in every Rust product's
  `Test command:`. Its own `environment.md` installs it in no environment. Every Rust product will hit
  this, not just ka-desk. The better long-term home for the install is the packet's `Container
  install:` and `Guest install:` lines, in the shared core. That is the host instance's doctrine.
  This run has no companion that reaches it, so it goes no further than this report. The card's
  install is still correct until the packet changes, because the `Dependencies command:` exists for
  exactly this kind of install.

  *Does it contradict anything settled?* No. QC-5 to QC-10 state the forbidden edges between units
  and parts. The new entry adds the inside-a-unit rule beside them and changes none of them. ADR-0008's
  split into two crates rests partly on the fact that crates may not depend on each other in a cycle.
  The in-crate rule follows the same idea, so no ADR moves. QC-45's CI already runs what § 9 and § 10
  list, so the new row joins CI with no change to QC-45.

  *The failure paths.*
  - **Empty:** a unit of one module needs no test (`testing_doctrine.md`), so a new one-module crate
    owes nothing until it grows a second module.
  - **Absent:** if cargo-modules is missing, the test fails and names the error. It must not skip,
    because a skipped check is the silent gap the item describes. So the install has to land on the
    card before, or together with, the change that adds the test, and that is why the card is owed
    now.
  - **Stale:** the version is pinned in the install commands, so a new cargo-modules release changes
    nothing until a deliberate change moves the pin.
  - **Concurrent:** a second worktree's setup meets the version the first one installed. Whether
    `cargo install` then exits 0 was not checked by this run; the card's run settles the command's
    form, and the change that adds the test sees it on its first worktree.
  - **Refused:** if the install fails, for example with no network during setup, the card's
    `Setup command:` exits non-zero and the change halts when its worktree is made, where the failure
    is visible. A gate environment reports itself not ready and does not run the suite.
  - **The cycle that is already there:** adding the test turns the `Test command:` red until the
    `project_screen` cycle is broken. All four modules sit inside the domain, so breaking it is the
    developer's, in the same change (`arch_defaults.md`, the same section).

## Left for the owner

None this run.

## Skipped

None this run. The companion held one open item and no filled answer slot. Its other sections read
"None."

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
- **system/projects/ka-desk/project.md** — `<CORE>/launchers/product-card/launcher.sh ka-desk`
