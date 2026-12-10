# Security report

Security: reported

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run: both commands QC-23 names ran to completion, but `normalise` refused each one's output, so no advisory is answered from either. `cargo audit --json` exited 0 with zero vulnerabilities and one `unmaintained` warning, and the tool refused the report with "the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read." `pnpm --dir web audit --audit-level critical` exited 0 and printed `No known vulnerabilities found`, and the tool refused the output with "the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit." The one advisory the cargo report carries is the same one osv-scanner reported and answered below. Detail in `## Dependency audit` and `## Not checked`.

## Dependency audit
QC-23 (`docs/nfdr.md` § 2, the *QC-23* entry; § 10's QC-23 row): `cargo audit` and `pnpm --dir web audit --audit-level critical`, run from the product path in the change's worktree, over the whole resolved set, at the branch's head.

- `cargo audit --json` (`--json` added, as the skill requires for a Rust product): exit 0. Before repairs: `vulnerabilities.count` 0; `warnings.unmaintained` holds one entry, RUSTSEC-2026-0543 against chrono 0.4.45. `normalise --from cargo-audit` refused the report because it holds a warnings section (quoted above), so no advisory is answered from this run.
- `pnpm --dir web audit --audit-level critical`: exit 0, printed `No known vulnerabilities found` after an engine-version warning (the package wants Node 24 and the machine runs 26). `normalise` refused the output as unreadable (quoted above), so no advisory is answered from this run.
- After repairs: no repair was made, so the dependency set, both commands' output and the exception record are as they were before the run.

## Scanners
- osv-scanner: 2.7.0 — 1 findings, 1 counted, listed in `## Advisories`
- Semgrep CE: 1.182.0 — 2 findings, 0 counted
- gitleaks: 8.30.1 — 3 findings, 0 counted

osv-scanner read `Cargo.lock` (473 packages) and `web/pnpm-lock.yaml` (282 packages), the two files that resolve ka-desk's own dependencies, and exited 1 with one advisory. Semgrep CE read the product path and the nine change records the diff touches outside it (316 paths) with `p/default`, exited 0, and reported two `github-actions-mutable-action-tag` warnings in `.github/workflows/code-quality.yml`, lines 9 and 46. gitleaks read the product path and each of the nine records; it reported `generic-api-key` at `target/debug/deps/libmuda-e1317ae36c3109de.rmeta` line 1739, `target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta` line 673, and `changelog-report.md` line 5. Why none of the five counts is `## Holes in the code`.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| RUSTSEC-2026-0543 (unmaintained, unscored, no fixed release) | chrono 0.4.45 | osv-scanner (also present in the cargo audit report's warnings section, which `normalise` did not read) | existing exception holds | `find-lapsed` against `checks/deps/advisory_exceptions.toml` returns the entry as **holding**, renewed 2026-12-09, lapsing 2026-12-16. Nothing written, nothing bumped. | none |

## Exceptions and upkeep rows
none — the one exception, RUSTSEC-2026-0543 (chrono), holds until 2026-12-16 and its row in `system/upkeep.md` is unchanged.

## Holes in the code
none.

The threats file `docs/threats.md` names both parts, and the review used them: the ten trust boundaries (a journey server's standard output, the page to the core, a chosen folder, an instance's `.env`, the login shell's output, the folders on `PATH`, the settings file, ka-desk's own environment, the two font hosts, and the test build's bridge and variables) and its eight threat classes. ka-desk is code that processes input, so the OWASP Top 10:2025 list was applied over the diff; the product holds no skill, prompt or launcher, so the agentic list did not apply.

What was traced. The change adds one record to the view the core sends (`Scene`, its objects and kinds) and a page layer that draws it.
- Server text → page (threat class *markup or script injected through journey text*; A05). Step and station names from `read_journey` and `read_change_step` cross into `SceneObject.name` in `crates/ka-desk-core/src/domain/scene.rs` and are serialized to the page. `web/src/view/scene.ts` writes the name only through `dataset["sceneFor"]`, a DOM property that stores attribute text and parses nothing; `web/src/style.css` uses `[data-scene-for]` as a presence selector only, with no `attr()`, so the name is never rendered as text or markup. Object keys are `stone-<n>`/`gate-<n>`/`post-<n>`, built in the core from the index, and kinds are the core's own `snake_case` enum, so the class names `scene-<kind>` take no server text. No `innerHTML`, `insertAdjacentHTML`, `outerHTML`, `eval` or `document.write` exists under `web/src`.
- The page's reach (threat class *the page exceeding its reach*; A01). The scene sends no command, takes no input, is `aria-hidden` and `inert`, and `tauri.conf.json`'s CSP is unchanged (`default-src 'none'`, `connect-src 'none'`, `style-src 'self'` plus the one font host). Depth values are set through `CSSStyleDeclaration.setProperty` with numbers the page computes, not through a `style` attribute, so the CSP's style rule is kept.
- Network (threat class *a listening socket or an unexpected connection*). The stylesheet's 240 added lines hold no `url(`, `@import` or `http` reference.
- New entry points (QC-25). None: the Rust change is confined to `domain/` and reads no environment, file or argument; the `ka-desk-app` crate is untouched.
- Dependencies in code (QC-24). `madge` 8.0.0 and the `typescript`/`@typescript/native` alias swap are dev dependencies named with their reason in `change_design.md` § 3 and `tl_instruction.md` § *Dependency added beyond the design*. `web/tests/architecture/cycles.test.ts` runs `node_modules/.bin/madge` with a fixed argument list from the package root; it is test code and is excluded from the lens.

The sceptical pass on the five scanner candidates:
- Semgrep, `code-quality.yml` lines 9 and 46, mutable action tags: a supply-chain hardening gap in a CI workflow the change does not touch, with no concrete attack path from untrusted input — the lens excludes a workflow finding without one, and a missing hardening measure with no concrete attack. Confidence 2. Not counted. (Already on `main`; not on the change's trace.)
- gitleaks, two `.rmeta` files under `target/debug/deps/`: compiled rustc metadata of the third-party `muda` crate, in the git-ignored build output; not ka-desk's, not committed, and a string-constant match inside a dependency's binary metadata. Confidence 1. Not counted.
- gitleaks, `changelog-report.md` line 5: the matched text is the change's own key on the `Change key:` line, a date and a slug, not a credential. Confidence 1. Not counted.

## Not checked
- The two NFDR audit commands' outputs were not read by `normalise`, so their advisory lists were not answered through the tool; the raw cargo report and the raw pnpm output are summarised above as what the commands printed, and no advisory was taken from them.
- No suite was run, by this skill's rule; the close's whole-suite run is the proof of the branch, and this run made no fix for it to prove.
- The Tauri command handlers and window are reached by no automated layer (NFDR § 9); the change does not touch them, and the trace above stops at the serialized view.
