# Security report

Security: reported

## Why the run stopped

none.

## Left for the PM

- The dependency audit's output could not be read by the bookkeeping tool. Both commands the NFDR names ran from the product root and exited 0; `normalise` refused each output for the reason quoted in `## Dependency audit`. No advisory was answered from either refused output; osv-scanner's normalised list supplied the one advisory answered.
- The existing chrono exception holds under the default window — default window used — raise it into the NFDR; see `## Advisories`. No exception or upkeep row was changed by this run.
- The two audit commands QC-23 names read no exception record, so `cargo audit` still reports the excepted chrono warning on every run — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`.

## Dependency audit

The commands are `cargo audit` and `pnpm --dir web audit --audit-level critical`, named by `products/ka-desk/docs/nfdr.md:326–333` (QC-23); every command there runs from `products/ka-desk/` (`nfdr.md:50`). Both ran in the change's `code_worktree` on branch `2026-12-23_draw-the-approved-scene`, tip `81289dd1fbf1dcceeecc071b259a1c3b73fc8cf9`, never in the main checkout. Standard output and standard error were captured to their own files in a `mktemp -d` scratch folder outside both worktrees, which was removed in a command of its own once read.

| Command and what it printed | Bookkeeping result |
|---|---|
| `cargo audit --json` (`--json` the one addition the skill allows; `cargo-audit-audit 0.22.2`) → exit 0; `vulnerabilities.found: false`, `count: 0`; one `warnings.unmaintained` entry, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version; database of 1689 advisories last updated 2026-12-23. | `normalise --from cargo-audit` → exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` → exit 0; `No known vulnerabilities found`, after a warning that the package wants Node 24 and the machine runs v26.10.0 with pnpm 11.25.0. | `normalise` → exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both audits completed; what failed was reading their output into the one list the rules let a run answer from. No list was written by hand. No dependency repair was made, so there is no changed dependency set and no after-repair audit run: the audit's reading after this step is the reading above.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 1 findings, 0 counted

osv-scanner ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml` → exit 1, a finished scan, over 473 Cargo packages and 282 pnpm packages. Those two lockfiles are the product's own resolved dependency sets, and no other product shares this repository's `products/ka-desk/` tree. `normalise --from osv-scanner` → exit 0, a one-entry list: RUSTSEC-2026-0543, chrono 0.4.45, severity unscored, `fixed: null`, published 2026-09-14.

Semgrep ran from the instance worktree as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json products/ka-desk <the 9 touched files outside it>` → exit 0; 510 rules over 406 files, no errors. Both results are `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. The change touches no file under `products/ka-desk/.github/` (`git diff --name-only main...HEAD -- products/ka-desk/.github` is empty), the workflow is outside every path the change's code is traced through, and the lens excludes a CI-workflow finding with no untrusted input that triggers it. Score 3; neither is counted.

gitleaks ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json` once for `products/ka-desk` (exit 1, one finding) and once for each of the 9 touched files outside it (every one exit 0, no finding); all 10 reports were readable. The one finding is `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta`, line 1739, rule `generic-api-key`. That path is compiled build output: `git check-ignore -v` matches it to `products/ka-desk/.gitignore:3` (`/target`), and `git ls-files products/ka-desk/target` lists nothing. It is not in the change, not committed, and not the product's source. Score 1; not counted. No matched text is quoted here.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both | excepted | The existing exception holds: `find-lapsed` on the product's record and osv-scanner's list returns it under `holding`, lapsing 2026-12-30, with empty `lapsed` and `unreported` lists. Rechecked that ka-desk does not reach it: `cargo tree -i chrono --target all -e normal,build,dev --offline` prints `warning: nothing to print.`, and `grep -rn chrono products/ka-desk/crates` finds nothing. The advisory still names no fixed release. | none this run |

"Reported by both" rests on osv-scanner's normalised entry and on `cargo audit`'s raw warning, which names the same id against the same package; only osv-scanner's list was answered from, since the audit's output was refused. The pnpm audit reported nothing.

## Exceptions and upkeep rows

none written, renewed or removed.

The entry and its two renewals, the second dated today by the security step of the previous change, are `products/ka-desk/checks/deps/advisory_exceptions.toml:1–13`; its upkeep row is `system/upkeep.md:7`, next due 2026-12-30. The NFDR names the record and names no window of its own (`nfdr.md:326–333`, `:354–356`; RN-30 at `:1033–1042` records that the default window is the owner's choice), so the exception stands under the security step's default window — default window used.

Neither command QC-23 names reads the record: there is no `.cargo/audit.toml` or `audit.toml` under the product, and no file outside `docs/` names `advisory_exceptions` or `checks/deps`. The bookkeeping tool reads the record on the security step's behalf; the audits themselves do not. No audit wiring was changed, as the rules forbid.

## Holes in the code

none — no candidate in the change's code or the paths traced from it reaches the confidence floor of 8.

The threats applied are the product's own, as the threats file names them on the change's branch: the ten trust boundaries under `products/ka-desk/docs/threats.md:5–16` and the eight threat classes under `:18–27`. Both parts are named, so neither leaves a line for the PM. The classes bearing on this change are markup or script injected through journey text, the page exceeding its reach, and a connection to any destination but the two font hosts; the others (server answers, secrets, handed paths, unchecked code, sockets, advisories) touch no code this change edits, and advisories are answered above. The change is TypeScript and CSS in the web view only; it edits no Rust, no launcher, no prompt and no Tauri configuration, so the agentic list did not apply.

The change's code (`git diff main...HEAD -- products/ka-desk/web/src`): `web/src/view/scene.ts` (rewritten draw), `web/src/view/scene-place.ts` (new, pure placement arithmetic), `web/src/motion/ambient.ts` and `timings.ts` (sun, rays and ring motions in place of the clouds), `web/src/motion/index.ts` (a comment) and `web/src/style.css`. Everything else the diff touches is tests (`web/tests/`) and Behave features and steps (`.behave/`), which the lens does not count and which were screened for scanner candidates only.

| Trace | What was read, and the result |
|---|---|
| Journey text → a gate's plate → the page | `SceneObject.name` is the server's text (`web/src/bridge/port.ts:109–117`). The one place this change shows it is the plate, set through `textContent` (`web/src/view/scene.ts:88`), and its other uses are `dataset["sceneFor"]` writes (`scene.ts:80`, `:87`, `:101`), which land as attribute text. No `innerHTML`, `insertAdjacentHTML`, `eval` or `new Function` in the change, and the shared element builder sets text only through `textContent` (`web/src/view/element.ts:1–12`). Markup in a name is drawn as its characters. |
| A scene object's `kind` → class names, CSS variables, placement | `kind` is the core's `SceneKind` enum, serialised from `crates/ka-desk-core/src/domain/view/project.rs:99–103`, three fixed values; the web type mirrors it (`port.ts:106`). It reaches a class name (`scene.ts:17–21`) and `placeOf` (`scene-place.ts:84–92`), which indexes a fixed table. No server text reaches a selector, a class or a style. |
| Placement → inline style | Places are numbers from fixed tables and arithmetic (`scene-place.ts:10–82`), written as CSS custom properties through `style.setProperty` (`scene.ts:105–106`), never a `style` attribute string; the CSP's `style-src` admits `'self'` and the Google Fonts host only (`crates/ka-desk-app/tauri.conf.json:18–24`). |
| The page's reach | The change sends no command to the core and adds no bridge call (`grep` of the diff for `invoke`, `bridge`, `fetch`, `XMLHttpRequest`, `WebSocket` finds none); `connect-src` stays `'none'`. The scene stays `aria-hidden` and `inert` (`scene.ts:147–148`). |
| Motion | `ambient.ts` builds keyframes from constants in `timings.ts` and starts them through the `Effects` port on elements the view marked; the `data-motion` values it queries are a fixed list (`ambient.ts:17`). No read content reaches a selector. |

One robustness note that is not a hole: `placeOf` with a `kind` outside the three values would throw where it indexes the table, but the only producer of `kind` is the core's enum, and the lens excludes a crash with no attacker path.

## Not checked

- The two NFDR audit outputs could not be normalised, for the reasons quoted in `## Dependency audit`. Their raw results are recorded; no list was fabricated from them, and the one advisory answered came from osv-scanner's list.
- Semgrep's run covered the 406 files its default ignore patterns left in; it does not read the ignored `target/` and `node_modules/` trees. gitleaks did read `target/`, which is where its one candidate lies.
- This review covers the change against `main` and the paths traced from it, not the whole product. This step makes no run of the card's `Test command:`; the close's whole-suite run after it is the proof of the branch.
