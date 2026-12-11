# Security report

Security: reported

## Why the run stopped
none.

## Left for the PM
- The dependency audit did not run: cargo audit could not lock its advisory database on a read-only path; pnpm audit failed fetching the registry (ENOTFOUND). See Dependency audit.
- osv-scanner did not run: dependency extraction completed, but querying api.osv.dev failed DNS lookup and exhausted retries (exit 127). See Scanners.
- Semgrep CE did not run: both version and scan exited 2 with "ca-certs: empty trust anchors". See Scanners.
- The existing chrono exception uses the default window — raise it into the NFDR; the NFDR deliberately names no window (products/ka-desk/docs/nfdr.md:306-335). No current advisory results were available to reassess its reachability or renewal. See Exceptions and upkeep rows.

## Dependency audit
NFDR QC-23 names cargo audit and pnpm --dir web audit --audit-level critical (products/ka-desk/docs/nfdr.md:306-312); the root for commands is products/ka-desk (products/ka-desk/docs/nfdr.md:46-47). Both were attempted there in the resolved change worktree at 00bf84ac711356cb94e0c16f00603672c77649c6. These are fresh command attempts for this review, not results carried from a previous invocation.

- cargo audit --json: exit 1, empty stdout; stderr says it could not obtain the advisory database lock because it attempted an exclusive lock on a read-only path. normalise --from cargo-audit refused: "the cargo audit's standard output is empty, so there is no cargo audit report to read."
- pnpm --dir web audit --audit-level critical: exit 1, registry lookup ENOTFOUND followed by fetch failed. normalise refused: "the audit output has no summary line \"Found ... known vulnerabilities\", so it cannot be read as a finished uv audit."

No advisory was answered from these failed commands. No dependency repair was made; there is no after-repair audit. These are execution failures, not permission refusals. No command was retried with changed permissions.

## Scanners
- osv-scanner: 2.7.0 — did not run — querybatch request failed: lookup api.osv.dev: no such host, retries exhausted, exit 127.
- Semgrep CE: did not run — version and scan each exited 2 with "ca-certs: empty trust anchors"; no report produced.
- gitleaks: 8.30.1 — 2 findings, 0 counted

osv-scanner was passed three explicit lockfiles only: products/ka-desk/Cargo.lock (473 packages), products/ka-desk/web/pnpm-lock.yaml (282 packages), products/ka-desk/.behave/uv.lock (16 packages). Extraction succeeded; the advisory query failed. Its partial JSON normalises to [], which is not evidence of a finished scan given exit 127 and the extraction error.

Semgrep scan used p/default, metrics off and JSON output over the product and eleven touched records outside it. gitleaks dir ran separately with redaction on each of those twelve paths. The product scan exited 1; each record scan exited 0 with an empty JSON array. Findings: products/ka-desk/target/debug/deps/libmuda-1e8de5c388a17a5b.rmeta:672 and products/ka-desk/target/debug/deps/libmuda-e1317ae36c3109de.rmeta:1738, rule generic-api-key. Both are third-party compiled metadata outside the change diff, excluded from the scoped code review (confidence 1). No matched text was copied.

## Advisories
none reported by a completed audit or dependency scan in this invocation; coverage is unavailable, not clean.

## Exceptions and upkeep rows
none written, renewed or removed. The existing products/ka-desk/checks/deps/advisory_exceptions.toml entry for RUSTSEC-2026-0543 on chrono and its 2026-12-09 renewal were read. They were not changed on the strength of incomplete scans. No upkeep row was changed. No claim is made here that a current advisory scan validates this exception.

## Holes in the code
none meeting the lens's confidence floor of 8.

The review used the named trust boundaries and threat classes in products/ka-desk/docs/threats.md, read on this branch: server output, page commands, chosen folders, instance environment file, login shell output, executable search path, settings, process environment, font hosts and test bridge. Classes checked: markup injection, malformed server answers, secret disclosure, path access, unchecked code execution, page permissions, unexpected sockets/network and dependency advisories (the latter unverified as above).

Context, comparison and assessment traced typed readings through project_screen, screen/project and the in-memory change_marks ledger into the serialized view and page. The new comparison and placement modules compare strings and assign numeric mark keys; they do not execute the text or open its paths (crates/ka-desk-core/src/domain/change_marks.rs:155-254; change_marks/compare.rs:15-84; change_marks/place.rs:12-69, relative to products/ka-desk).

Markup trace: web/src/view/change-mark.ts:14-26 writes mark text via textContent; header.ts:86-101 and project-view.ts:39-80 use textContent and DOM node operations. Path rendering continues through shared-controls.ts:63-82 as text and a copy control. Searching web/src for innerHTML, insertAdjacentHTML, eval( and document.write returned no matches. Neither mark keys nor copied journey strings become HTML, executable commands or URLs along this trace.

The successful opening serial is used only to dismiss the list layer, not to authorize a command (web/src/view/list-layer.ts:87-104). Copying a shown path still rechecks the published view and sends text to the clipboard; it does not open the path (crates/ka-desk-core/src/domain/desk/requests.rs:45-80).

The session stores the ledger in memory (crates/ka-desk-core/src/domain/session.rs:99-102); desk.rs:124-144 updates it alongside the view under the existing lock. The production diff changes domain values and presentation, with no adapter, manifest, capability or command-handler changes. No new environment read, process execution, socket or file operation was found in that diff. Test harness files are excluded from holes under the lens; their assertions were not executed by this review. The new styles and DOM motion calls add no external destination. The sceptical pass retained no concrete exploit; resource exhaustion and test-only candidates were excluded per the lens.

Language resolution: Rust and TypeScript via the project card's Languages field (step 1); opened the rust and typescript packet routers and their errors/logging guidance under core doctrine. No code fix and no test command were run. The review used the available shell reader because this execution surface supplies no native Read tool.

## Not checked
Published dependency advisory coverage: cargo database locking failure, pnpm registry DNS failure and osv-scanner API DNS failure prevented it. Semgrep rule coverage: startup failed with empty trust anchors. No full-suite run was made; that is the close's responsibility. The existing threats file's test-variable count was read as written; the named test-build boundary still applies, and this review did not edit product records (products/ka-desk/docs/threats.md:16; products/ka-desk/docs/nfdr.md:1066-1073).
