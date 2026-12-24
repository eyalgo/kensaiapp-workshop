# Security report

Security: reported

## Why the run stopped

none.

## Left for the PM

- The dependency audit's output could not be read by the bookkeeping tool. Both commands the NFDR names ran from the product root and exited 0; `normalise` refused each output for the reason quoted in `## Dependency audit`. No advisory was answered from either refused output; osv-scanner's normalised list supplied the one advisory answered.
- The existing chrono exception holds under the default window — default window used — raise it into the NFDR; see `## Advisories`. No exception or upkeep row was changed by this run.
- The two audit commands QC-23 names read no exception record, so `cargo audit` still reports the excepted chrono warning on every run — wire the audit to honor the exception record; see `## Exceptions and upkeep rows`.

## Dependency audit

The commands are `cargo audit` and `pnpm --dir web audit --audit-level critical`, named by `products/ka-desk/docs/nfdr.md:326–333` (QC-23); every command there runs from `products/ka-desk/` (`nfdr.md:50`). Both ran in the change's `code_worktree` on branch `2026-12-23_mark-step-and-reading-changes-live`, tip `a064775783539f3ef7f90bd3dcd4dcf65b0d9f8b`, never in the main checkout. Standard output and standard error were captured to their own files in a `mktemp -d` scratch folder outside both worktrees, which was removed in a command of its own once read.

| Command and what it printed | Bookkeeping result |
|---|---|
| `cargo audit --json` (`--json` the one addition the skill allows; `cargo-audit-audit 0.22.2`) → exit 0; `vulnerabilities.found: false`, `count: 0`, over 473 lockfile dependencies; one `warnings.unmaintained` entry, RUSTSEC-2026-0543 against chrono 0.4.45, no patched version; database of 1689 advisories last updated 2026-12-23. | `normalise --from cargo-audit` → exit 1: `security_bookkeeping: the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read.` |
| `pnpm --dir web audit --audit-level critical` → exit 0; `No known vulnerabilities found`, after a warning that the package wants Node 24 and the machine runs v26.10.0 with pnpm 11.25.0. | `normalise` → exit 1: `security_bookkeeping: the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit.` |

Both audits completed; what failed was reading their output into the one list the rules let a run answer from. No list was written by hand. No dependency repair was made, so there is no changed dependency set and no after-repair audit run: the audit's reading after this step is the reading above.

## Scanners

- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner ran from the product root as `osv-scanner scan source --format json --lockfile Cargo.lock --lockfile web/pnpm-lock.yaml` → exit 1, a finished scan, over 473 Cargo packages and 282 pnpm packages. Those two lockfiles are the product's own resolved dependency sets, and no other product shares this repository's `products/ka-desk/` tree. `normalise --from osv-scanner` → exit 0, a one-entry list: RUSTSEC-2026-0543, chrono 0.4.45, severity unscored, `fixed: null`, published 2026-09-14.

Semgrep ran from the instance worktree as `semgrep scan --config p/default --metrics=off --json --output <scratch>/semgrep.json products/ka-desk <the 10 touched files outside it>` → exit 0; 510 rules over 420 git-tracked files, no errors. Both results are `yaml.github-actions.security.github-actions-mutable-action-tag.github-actions-mutable-action-tag`, at `products/ka-desk/.github/workflows/code-quality.yml:9` and `:46`. The change touches no file under `products/ka-desk/.github/` (`git diff --name-only main...HEAD -- products/ka-desk/.github` is empty), the workflow is outside every path the change's code is traced through, and the lens excludes a CI-workflow finding with no untrusted input that triggers it. Score 3; neither is counted.

gitleaks ran as `gitleaks dir <path> --redact --no-banner --report-format json --report-path <scratch>/gitleaks-<n>.json` once for `products/ka-desk` (exit 1, two findings) and once for each of the 10 touched files outside it, the change's own records under `system/projects/ka-desk/journey/tobiishi/2026-12-23_mark-step-and-reading-changes-live/` (every one exit 0, no finding); all 11 reports were readable. The two findings are `products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta`, line 673, and `products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta`, line 1738, both rule `generic-api-key`. Those paths are compiled build output: `git check-ignore -v` matches them to `products/ka-desk/.gitignore:3` (`/target`), and `git ls-files products/ka-desk/target` lists nothing. They are not in the change, not committed, and not the product's source. Score 1; neither is counted. No matched text is quoted here.

## Advisories

| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono 0.4.45 | both | excepted | The existing exception holds: `find-lapsed` on the product's record and osv-scanner's list returns it under `holding`, lapsing 2026-12-30, with empty `lapsed` and `unreported` lists. Rechecked that ka-desk does not reach it: `cargo tree -i chrono --target all -e normal,build,dev --offline` prints `warning: nothing to print.`, and `grep -rn chrono products/ka-desk/crates` finds nothing. The advisory still names no fixed release. | none this run |

"Reported by both" rests on osv-scanner's normalised entry and on `cargo audit`'s raw warning, which names the same id against the same package; only osv-scanner's list was answered from, since the audit's output was refused. The pnpm audit reported nothing.

## Exceptions and upkeep rows

none written, renewed or removed.

The entry and its two renewals, the second dated 2026-12-23 by the security step of the change that started keyboard reading on the leading line, are `products/ka-desk/checks/deps/advisory_exceptions.toml:1–13`; its upkeep row is `system/upkeep.md:7`, next due 2026-12-30. The NFDR names the record and names no window of its own (`nfdr.md:326–333`, `:354–356`; RN-30 at `:1033` records that the default window is the owner's choice), so the exception stands under the security step's default window — default window used.

Neither command QC-23 names reads the record: there is no `.cargo/audit.toml` or `audit.toml` under the product, and no file outside `docs/` names `advisory_exceptions` or `checks/deps`. The bookkeeping tool reads the record on the security step's behalf; the audits themselves do not. No audit wiring was changed, as the rules forbid.

## Holes in the code

none — no candidate in the change's code or the paths traced from it reaches the confidence floor of 8.

The threats applied are the product's own, as the threats file names them on the change's branch: the ten trust boundaries under `products/ka-desk/docs/threats.md:5–16` and the eight threat classes under `:18–27`. Both parts are named, so neither leaves a line for the PM. The classes bearing on this change are markup or script injected through journey text, a malformed or hostile server answer, and the page exceeding its reach; the others (secrets, handed paths, unchecked code, sockets, advisories) touch no code this change edits, and advisories are answered above. The change is Rust in `ka-desk-core`'s domain and TypeScript in the web view; it edits no adapter, no launcher, no prompt and no Tauri configuration, so the agentic list did not apply.

The change's code (`git diff main...HEAD -- products/ka-desk/crates products/ka-desk/web/src`): in the core, `domain/project/reading_changes.rs` (new), `domain/project.rs`, `domain/project_screen/changed.rs` and `running.rs`, `domain/words.rs`, `domain/change_marks.rs` and `change_marks/place.rs`, `domain/scene.rs` and `scene/moves.rs` (new), `domain/screen/project.rs`, `domain/view/project.rs`, `domain/desk.rs`, `desk/following.rs` and `desk/opening.rs`, and `domain.rs`'s re-exports; in the web, `bridge/port.ts`, `motion/move.ts` (new), `motion/index.ts`, `motion/timings.ts` and `view/scene.ts`. Everything else the diff touches is tests (`crates/**/tests*.rs`, `web/tests/`, `tests/architecture/core-public-items.txt`) and Behave features and steps (`.behave/`), which the lens does not count and which were screened for scanner candidates only.

| Trace | What was read, and the result |
|---|---|
| A server's listing → the reading lines | The new lines come from `Offers`, three booleans the `journey_server` adapter already parsed, taken by `ReadingChanges::take` (`reading_changes.rs:93`) and drawn by `reading_change_line` (`changed.rs:43`) from four constant templates (`words.rs:270–273`) with the one slot `{age}` filled from a duration. No server text, name or path reaches a line of either reading; a hostile answer can at most flip a boolean, which draws a fixed sentence. |
| The mark key → the scene → the page | `SceneObject.moves` (`view/project.rs:129`) is set only by `with_moves` (`scene/moves.rs:13`) from `Marked.first_given`, whose keys the core itself formats as `mark-{n}` (`change_marks/place.rs:11`). In the page it is handed to `motion.move` (`view/scene.ts:142`) and used only as a `WeakMap` value compared by `===` (`motion/move.ts:17`); it reaches no selector, attribute, text node or style. The one server-written text the scene draws, a gate's name, still goes through `textContent` and `dataset` (`scene.ts:80–101`), which this change does not touch. |
| The page's reach | The change sends no command to the core and adds no bridge call (the diff holds no `invoke`, `fetch`, `XMLHttpRequest` or `WebSocket`); `connect-src` stays `'none'` and `style-src` `'self'` plus the one font host (`crates/ka-desk-app/tauri.conf.json:18–24`). `move.ts` animates `translate` through the existing `Effects` port with keyframes built from the `MOVE` constants (`timings.ts:31`); no read content reaches a keyframe. |
| New entry points | None. The core's new state (`reading_changes`, `first_given`, `moves`) is derived in the domain from data already inside it; no environment, file, socket or argument read is added (QC-25's layer-6 check stands untouched). `stamp_first_shown` (`desk.rs:156`) reads the session's own clock moment. |

One behaviour note that is not a hole: `publish_if_changed` compares views with the stones' movement stripped (`desk.rs:109–110`), so a view differing only in `moves` wakes no page; a movement is always given beside the mark that tells the views apart, so nothing is hidden. No attacker path.

## Not checked

- The two NFDR audit outputs could not be normalised, for the reasons quoted in `## Dependency audit`. Their raw results are recorded; no list was fabricated from them, and the one advisory answered came from osv-scanner's list.
- Semgrep's run covered the 420 git-tracked files its default ignore patterns left in; it does not read the ignored `target/` and `node_modules/` trees. gitleaks did read `target/`, which is where its two candidates lie.
- This review covers the change against `main` and the paths traced from it, not the whole product. This step makes no run of the card's `Test command:`; the close's whole-suite run after it is the proof of the branch.
