# Self-answer report — ka-desk architecture

## Header

- **Companion:** `products/ka-desk/docs/architecture_open_issues.md`
- **Document:** `products/ka-desk/docs/adr/` and `products/ka-desk/docs/nfdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-11
- **Sources re-read:** `<CORE>/prompts/gate_suite.md` §§ The check, The environment entry and Step 3: a committed environment entry supplies the decision, while the check neither probes readiness nor runs a suite. The Rust and TypeScript language packets' `environment.md` files, § In the macOS guest: both describe guest provisioning. [Rustup overrides](https://rust-lang.github.io/rustup/overrides.html): the toolchain file participates in toolchain selection, below explicit overrides. [Playwright browsers](https://playwright.dev/docs/browsers): browser binaries must match the installed Playwright version. [Tauri WebDriver](https://v2.tauri.app/develop/tests/webdriver/): direct `tauri-driver` supports Windows and Linux; the embedded WebdriverIO service also supports macOS.

This report records the stand-in's environment choice for item 3.1, for the architecture producer to fold into the records. The companion assigns that fold to `product-architecture` (`products/ka-desk/docs/architecture_open_issues.md:L21-L30`).

The report's home follows `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling — it is filed under `trail/`; the numbered report is separate from the producer's eventual cycle copy.

## Items worked

### 3.1 — Choose a gate environment for the Rust and TypeScript suite

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** Choose the macOS guest. The product targets macOS and combines Rust with a web surface in Tauri (`products/ka-desk/docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md:L19-L21,L41-L44`). Both language packets define provisioning for that guest (`<CORE>/doctrine/engineering/languages/rust/environment.md` § In the macOS guest; `<CORE>/doctrine/engineering/languages/typescript/environment.md` § In the macOS guest). This is an execution-environment decision within the architecture item's stated scope, with no change to the product's user-facing scope or release obligations (`products/ka-desk/docs/architecture_open_issues.md:L20-L27`).

The occurrence is the failed read-only check already recorded in the item, with exit 1 and `owes a decision`; this run does not claim to have repeated that check (`products/ka-desk/docs/architecture_open_issues.md:L23-L25`). The current NFDR requires that occurrence before an explicit environment entry (`products/ka-desk/docs/nfdr.md:L504-L509`). The answer selects the guest for the combined suite, not a Rust-only image or a separate environment for each command.

Keep the test command on the card, and keep versions and dependencies owned by their committed files (`system/projects/ka-desk/project.md:L10-L14`; `products/ka-desk/rust-toolchain.toml:L1-L3`; `products/ka-desk/web/package.json:L32-L35`). In particular, `stable` is a channel rather than an exact Rust release; this choice does not claim a version-pinned environment (`products/ka-desk/rust-toolchain.toml:L2`; [Rustup toolchains](https://rust-lang.github.io/rustup/overrides.html)). Do not replace the required dependency or browser preparation with an assumption that the guest already has it; Playwright requires matching browser binaries ([Playwright browsers](https://playwright.dev/docs/browsers)). This answer changes no card field and authorizes no provisioning action.

Keep the existing boundary on proof. QC-40 still requires the universal macOS installer; QC-45 and QC-46 still require the applicable checks before building and matching checked-commit/artifact evidence (`products/ka-desk/docs/nfdr.md:L532-L541,L579-L606`). The suite's browser route exercises the real core through the test bridge, while the native handlers, window, release reduced-motion reader and installer retain their separate checks (`products/ka-desk/docs/nfdr.md:L615-L648`). Current Tauri documentation offers embedded WebDriver on macOS, and ADR-0009 already considers that alternative; selecting a guest does not replace the product's chosen Playwright/Behave route (`products/ka-desk/docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md:L18-L45`; [Tauri WebDriver](https://v2.tauri.app/develop/tests/webdriver/)).

The following limits apply to the choice:

- **Absent or unready environment:** require the gate's discovered guest and checkout share. If either is missing, or preparation fails, retain the refusal or not-ready outcome; do not fall back to the host or call the test command by hand (`<CORE>/prompts/gate_suite.md:L29-L38,L128-L138`).
- **Empty or incomplete evidence:** a missing, empty, skipped or failed required installer check remains a failed installer gate; selecting an environment waives none of those cases (`products/ka-desk/docs/nfdr.md:L579-L590`).
- **Stale or concurrent work:** after the producer's fold lands on `main`, obtain fresh paths, tracked-file evidence and a fresh decision record for the next check; a prior snapshot cannot establish the new decision (`<CORE>/prompts/gate_suite.md:L106,L273-L300`). A guest occupied by another run is not covered by this answer; a later gate's actual refusal or result decides what ran, with no permission here to interrupt that run or change environments (`<CORE>/prompts/gate_suite.md:L29-L38`).
- **Refused execution:** honor a denied gate invocation and stop that invocation; the environment choice is no claim of execution approval or of a successful run (`<CORE>/prompts/gate_suite.md:L213-L218`).

The producer is owed the single § 8 entry containing `environment: macos-guest`, committed on `main`; its verification is a fresh check answering `resolves` (`<CORE>/prompts/gate_suite.md:L106,L260-L337`). Resolution proves the evidence selects an environment, not that the guest is ready or that tests passed (`<CORE>/prompts/gate_suite.md:L262-L265,L302-L323`). No gate was invoked in this answer run.

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot was skipped; the companion had only item 3.1's placeholder (`products/ka-desk/docs/architecture_open_issues.md:L7-L28`, before this run's answer).

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
