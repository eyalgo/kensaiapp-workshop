# Finding — the Rust cycle gate rejects a struct and its own method

This finding records the close failure and a standalone reproduction for the shared Rust cycle gate.

## What stopped

The keyboard-reading walk halted at close with `close-suite-red` at `e6d5269b`. The app's Rust suite exited 101 with 13 architecture tests passed and one failed. (Journey server `read_walk_states` for `ka-desk`, December 14.)

| Local rerun at `e6d5269b` | Result |
|---|---|
| `cargo test -p ka-desk-core -p ka-desk-app` | Exit 101. `app_library_modules_form_no_import_cycle` reported `NativeClipboard` ↔ `NativeClipboard::new`. 13 app architecture tests passed and one failed. |
| `cargo test -p ka-desk-core --test architecture` | Exit 101. `core_modules_form_no_import_cycle` reported `Drawn` ↔ `Drawn::unmarked`. Four core architecture tests passed and one failed. |

## Small reproduction

Create a scratch Cargo library named `cycle_proof` with this entire `src/lib.rs`.

```rust
pub struct Value;

impl Value {
    pub fn new() -> Self {
        Self
    }
}
```

From that library, `cargo modules dependencies --lib --acyclic` with `cargo-modules 0.27.0` exited 1 and reported a circular dependency between `cycle_proof::Value` and `cycle_proof::Value::new`. The fixture has one module and no imports. Adding `--no-owns` produced the same error.

## Where to fix it

The shared Rust packet defines the edge as a reference to an item in another module, then prescribes an acyclicity check over the raw graph. In `cargo-modules 0.27.0`, the cycle check runs before the output filters, so `--no-owns` arrives too late to change the verdict. (`<CORE>/doctrine/engineering/languages/rust/testing.md:L193-L200`, `cargo-modules-0.27.0/src/command/dependencies/command.rs:L48-L69`.) ka-desk inherits the shared check through [NFDR QC-47](../../products/ka-desk/docs/nfdr.md#12-forbidden-imports) (`products/ka-desk/docs/nfdr.md:L138-L146`).

Make the shared check detect cycles between modules. Add a regression that passes the single-module constructor fixture above and fails a genuine two-module import cycle. Then verify both ka-desk architecture suites with the revised check.

The earlier implementation run recorded the first reproduction and a separate moved-test issue in `432be632`. This record adds the later close failure and its independent reruns.
