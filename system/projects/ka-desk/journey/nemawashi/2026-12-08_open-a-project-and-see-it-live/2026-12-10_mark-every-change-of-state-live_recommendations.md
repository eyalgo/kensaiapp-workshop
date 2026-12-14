# 宿場 Shukuba refine — recommendations to the Principal PM — `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`

*Reviewed 2026-12-14. The report beside this file records the route moves; these recommendations name work no companion can carry.*

## To the Principal PM

### 1. Route the shared core's dependency-audit bookkeeping work across projects

- **Kind:** a route across projects
- **Why:** The completed Cargo and pnpm audits were refused by bookkeeping, leaving no accepted normalized advisory list. The current reader set still has no pnpm reader, and the Cargo reader refuses a nonempty warnings section. This is shared-core work rather than a change to this product's obligations.
- **Source:** `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`, `security-report.md` (lines 9, 18–21); `<CORE>/tools/kensai/domain/bookkeeping_shared.py:42-48`, `cargo_audit_reading.py:107-120`, `uv_audit_reading.py:65-69`. The starting commit holds no acceptance record (`git ls-tree -r --name-only 05fc64f2 -- system/acceptances/` → no output).
- **Why no companion carries it:** It names executable bookkeeping work in shared core, outside the product's documents and this project's route.

### 2. Cut a security seed for exception-aware dependency screening and the outstanding scan coverage

- **Kind:** a seed to cut
- **Why:** QC-23's audits name no reader of the product's advisory exception record. The security report also records that OSV did not execute because automatic approval review denied the lockfile scan's possible transfer to the external advisory service. Neither is a clean scan result, and neither is carried by a live seed. Keep the denied operation stopped; any future execution needs the required approval, not a different invocation or environment.
- **Source:** `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`, `security-report.md` (lines 10, 12, § Scanners, § Exceptions and upkeep rows); `products/ka-desk/docs/nfdr.md:308-314`; `products/ka-desk/checks/deps/advisory_exceptions.toml:1-9`; the active seed and all three candidate seeds read in this review contain no dependency-screening station. No committed acceptance record exists at 05fc64f2.
- **Why no companion carries it:** These are security execution and integration tasks, with an approval prerequisite for the denied scan, not missing wording in the NFDR. The exception's existing default window is already deliberate under NFDR RN-30.

### 3. Drop the candidate whose CI-check alignment has already landed

- **Kind:** a seed to drop
- **Why:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` asks only for the alignment already made by 2276ba34. QC-45 names the first slice's browser check and its former companion is closed; leaving this candidate available invites a pick of completed document work.
- **Source:** `products/ka-desk/docs/nfdr.md:591-607`; `products/ka-desk/web/tests/e2e/look-and-read.spec.ts:1-20`; 2276ba34; `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` (its dated fold note). This review corrected the stale wait but did not remove the seed (61bca0d0).
- **Why no companion carries it:** Removing a killed or superseded candidate is the Principal PM's journey move, not a document fold.
