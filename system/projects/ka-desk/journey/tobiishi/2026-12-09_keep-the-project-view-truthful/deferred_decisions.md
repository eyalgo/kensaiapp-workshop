# Deferred Decisions — keep-the-project-view-truthful

What this change held back, for `shukuba-refine` to place after the unit lands. Paths are relative to the product's folder, which `system/projects/ka-desk/project.md` `Product path:` names. Downstream stages append their own entries here.

---

## `crates/ka-desk-core` has no required architecture test — packet departure, handed on by development-design (2026-12-09)
**Packet line:** `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*: "The required architecture test checks the rule for every unit of two or more modules", with "The cycle command is `cargo modules dependencies --lib --acyclic -p <crate>` … `cargo-modules` is installed at the version the product pins for it", and "It runs within the `Test command:` through `tests/architecture.rs`". The obligation it refines is `<CORE>/doctrine/engineering/testing_doctrine.md` § *The required architecture test*, which says that a change touching such a unit when the unit has no architecture test carries the test.
**Code:** `crates/ka-desk-core`, a crate of many modules that this change touches in `src/domain/`. No test checks its modules for an import cycle or holds the list of its public items. `crates/ka-desk-app/tests/architecture.rs` checks only QC-5's forbidden edges, over the core's manifest, and nothing in the product runs `cargo modules` (81b7ae11).
**Why not this change:** The test needs `cargo-modules` pinned by the product and installed wherever the card's `Test command:` runs. The product pins none, the card's `Dependencies command:` installs only the web packages, and the tool was not installed where this change was designed. Adding the test here would make the card's command fail in every gate environment, which breaks this change's CP-124. Choosing the tool's pin and its install is a toolchain decision the request does not ask for. This bug fix touches no toolchain file.
**Owner:** none — for shukuba-refine
**Status:** open
