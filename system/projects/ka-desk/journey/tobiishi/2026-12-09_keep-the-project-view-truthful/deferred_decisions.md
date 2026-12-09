# Deferred Decisions — keep-the-project-view-truthful

What this change held back, for `shukuba-refine` to place after the unit lands. Paths are relative to the product's folder, which `system/projects/ka-desk/project.md` `Product path:` names. Downstream stages append their own entries here.

---

## `crates/ka-desk-core` has no required architecture test — packet departure, handed on by development-design (2026-12-09)
**Packet line:** `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*: "The required architecture test checks the rule for every unit of two or more modules", with "The cycle command is `cargo modules dependencies --lib --acyclic -p <crate>` … `cargo-modules` is installed at the version the product pins for it", and "It runs within the `Test command:` through `tests/architecture.rs`". The obligation it refines is `<CORE>/doctrine/engineering/testing_doctrine.md` § *The required architecture test*, which says that a change touching such a unit when the unit has no architecture test carries the test.
**Code:** `crates/ka-desk-core`, a crate of many modules that this change touches in `src/domain/`. No test checks its modules for an import cycle or holds the list of its public items. `crates/ka-desk-app/tests/architecture.rs` checks only QC-5's forbidden edges, over the core's manifest, and nothing in the product runs `cargo modules` (81b7ae11).
**Why not this change:** The test needs `cargo-modules` pinned by the product and installed wherever the card's `Test command:` runs. The product pins none, the card's `Dependencies command:` installs only the web packages, and the tool was not installed where this change was designed. Adding the test here would make the card's command fail in every gate environment, which breaks this change's CP-124. Choosing the tool's pin and its install is a toolchain decision the request does not ask for. This bug fix touches no toolchain file.
**Owner:** none — for shukuba-refine
**Status:** open

## `project_screen` and its child modules import each other — found by development-code-integrity (2026-12-09)
**Rule:** `<CORE>/doctrine/engineering/arch_defaults.md` § *The modules inside one unit form no import cycle*, with one import edge as `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)* defines it (a `use` or a path through `super::` naming an item of another module).
**Code:** `crates/ka-desk-core/src/domain/project_screen.rs` imports `running_part`, `stands_part` and, since this change, `changed_line` from its three child modules, and each child imports `plain` and other helpers back from it (`project_screen/running.rs` line 5, `project_screen/stands.rs` line 6, `project_screen/changed.rs` line 6). The two cycles through `running.rs` and `stands.rs` were on `main` before this change; this change adds the third, through `changed.rs`. All four modules are in the `project-view` part, so the cycle is layout, the developer's to break.
**Why not this change:** The product has no tool that checks the rule: `cargo-modules` is neither pinned nor installed, and the architecture test that would run it is the open entry above. Breaking only this module's cycles, with no check to prove the result, leaves the rule unproven for the crate; the same child-to-parent pattern is used by other modules of the crate. The architecture test, when it lands, names every cycle it finds, and these are expected among them. One way to break them is to move the line helpers and the reading status (`plain`, `old_mark`, `old_since`, `read_at_mark`, `Status`, `status`) into a sibling module of the three children, which changes no behaviour.
**Owner:** none — for shukuba-refine, with the architecture-test entry above
**Status:** open
