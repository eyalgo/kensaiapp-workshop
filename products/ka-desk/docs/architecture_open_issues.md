# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. Answer inline — fill each **Answer** / **Confirm or override** slot — commit this file, then re-run `product-architecture`. The producing run preserves answered items in `docs/trail/architecture/` before folding them into the records.
>
> This companion carries a downstream environment question raised at the owner's request. It does not select an execution environment.

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 Choose a gate environment for the Rust and TypeScript suite

- **Raised by:** Product — 2026-12-11, at the owner's request to use the product's environment-decision process.
- **Seat:** principal-architect
- **Which record:** `nfdr.md` § 8, Operational constraints.
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`.
- **What it blocks:** Resolving an execution environment for the whole-suite gate. The source-backed, read-only `gate_suite.py check` returned exit 1: `owes a decision — the product's CI runs on Linux, the container version cannot be determined for rust, and the product's decision files record no override`.
- **Where it shows:** `nfdr.md:L497-L509` routes this choice through the gate check. `.github/workflows/code-quality.yml:L1-L7` supplies a Linux runner; `rust-toolchain.toml:L1-L3` names the `stable` channel; `web/package.json:L32-L35` names Node 24 and pnpm. The language defaults name different container images: `<CORE>/doctrine/engineering/languages/rust/environment.md` § Provisioning and `<CORE>/doctrine/engineering/languages/typescript/environment.md` § Provisioning. The resolver also refuses conflicting images (`<CORE>/tools/gate_suite.py:L750-L775`), so supplying a Rust tag alone does not settle the combined suite's environment.
- **Check evidence:** Run on 2026-12-11 using the complete `development_path.py resolve` contract, the product's `git ls-files` inventory, and a fresh `gate_suite.py record` snapshot from local `main`, as `<CORE>/prompts/gate_suite.md` § The check requires. The inventory contained one CI workflow, `.github/workflows/code-quality.yml`; `record` exited 0. Inputs named Rust and TypeScript, the Linux runner above, Node image/tag with quoted sources, the Rust image with its quoted packet source and no determined tag, and no environment override. No suite, container or guest was started by the check.
- **Decision requested:** Establish which environment proves this product's whole suite: the macOS guest, a specified container with both toolchains and the suite's dependencies, or the owner's Mac if explicitly chosen. State the reason and any resulting limits on what the gate proves. The owner's agreement to follow this process is not a selection among those environments. The choice must preserve the separate installer/CI obligations in `nfdr.md` § 8.
- **If a document has to be written:** `product-architecture` records the settled choice in `nfdr.md` § 8 using `<CORE>/prompts/gate_suite.md` § The environment entry. That entry must be committed on the product's `main` branch, then a fresh read-only check must answer `resolves`. An ADR is warranted only if the choice meets the architecture prompt's significance criteria.
- **Answer:** <Choose the environment and state its basis; for a container, specify its image, tag and architecture.>

**How it closes.** The Principal Architect folds the answered item through `product-architecture`; the gate check verifies the recorded environment before the whole-suite gate is attempted again.
