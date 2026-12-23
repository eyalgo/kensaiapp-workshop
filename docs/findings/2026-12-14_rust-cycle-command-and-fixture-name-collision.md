# Rust cycle command and moved-test fixture collision

Owns this developer run's evidence about two machinery checks.

## Required Rust cycle command includes non-import cycles

The packet defines an import edge as a path to another module, but prescribes the unfiltered cargo-modules graph command (`<CORE>/doctrine/engineering/languages/rust/testing.md:L193-L198`).

With cargo-modules 0.27.0, installed using its locked graph on rustc 1.98.0, the prescribed command reports type/method cycles: core `Mark`/`Mark::serialize` or `Drawn`/`Drawn::unmarked`, and app `NativeClipboard`/`NativeClipboard::new` (`cargo test --locked -p ka-desk-core --test architecture` → 4 passed, 1 failed, exit 101; `cargo test --locked -p ka-desk-app --test architecture` → 13 passed, 1 failed, exit 101).

An isolated crate with this entire source has one module and no import:

```rust
pub struct Value;
impl Value { pub fn new() -> Self { Self } }
```

`cargo modules dependencies --lib --acyclic --manifest-path <scratch>/Cargo.toml` returns exit 1 and reports `cycle_diagnosis::Value` ↔ `cycle_diagnosis::Value::new`. A diagnostic addition of `--no-owns` on the product also returns a type/method cycle. The product's exact required commands remain failing; no filter or skip replaces them.

The packet's command and the module-import rule need a compatible tool/command decision. Removing a constructor or serialization contract does not repair a module-import edge in the zero-import reproduction above. Product-side ownership of the required command is `products/ka-desk/docs/nfdr.md` QC-47; this run records the blocked checks in `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`.

## Moved-test check confuses a field with a function

A commit moving the private `status` function out of `project_screen.rs` is refused because the aggregate test's fixture builder has a parameter and struct field named `status`, even though that helper constructs `ChangeStep` and never calls the moved function (builder output: `project_screen/tests.rs still names status in line 88, line 91`; the source is the helper `change` in that file at the change base).

Renaming only the parameter leaves the field-triggered refusal. The run co-moved that fixture builder into the new leaf's test module and retained every aggregate assertion; the resulting gate reports 2 leaf, 77 aggregate and 16 scene tests passing (commit `59a87d2e`). The check's domain owner is `<CORE>/tools/kensai/domain/moved_tests.py`, reached through `tools/kensai/entrypoints/check_moved_tests.py`; a field token alone needs to be distinguished from a reference to the moved subject.
