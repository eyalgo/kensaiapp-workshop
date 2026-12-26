# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-12-09_keep-the-project-view-truthful`

*From the review of unit `2026-12-09_keep-the-project-view-truthful`, 2026-12-10. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Cut a security seed: make ka-desk's dependency audits honour its advisory exception record

- **Kind:** a seed to cut
- **Why:** none of `cargo audit`, `pnpm audit` or osv-scanner reads `products/ka-desk/checks/deps/advisory_exceptions.toml`, so each run reports RUSTSEC-2026-0543 again. This is the third unit in a row to leave the same line, and no seed carries it yet. The exception lapses on 2026-12-16.
- **Source:** `ka-desk · tobiishi · 2026-12-09_keep-the-project-view-truthful`, `security-report.md` line 12 (§ Left for the PM), not accepted in the security register read at c1068e180ca303ae53d3383d2c0f756cc6bdb8f0; the same report, § Exceptions and upkeep rows (lapse date 2026-12-16); `ls system/projects/ka-desk/journey/nemawashi/unpicked/` (no such seed).
- **Why no companion carries it:** it names work in the product. NFDR QC-23 already requires the exception record.

### 2. Route the shared core's audit bookkeeping to read `cargo audit` and `pnpm audit` output

- **Kind:** a route across projects
- **Why:** the security step's `normalise` refused both audits ka-desk's NFDR names, again: `cargo audit --json` because its report lists warnings, and `pnpm audit` because it prints no uv-style summary. The fix belongs in the shared core, which every Rust or pnpm product's security step uses.
- **Source:** `ka-desk · tobiishi · 2026-12-09_keep-the-project-view-truthful`, `security-report.md` line 9 and § Dependency audit (lines 15–21).
- **Why no companion carries it:** it is work in the shared core, outside this project's documents and route.

### 3. Drop `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation`: what it tracks has landed

- **Kind:** a seed to drop
- **Why:** unchanged since the two earlier refines recommended it. NFDR QC-45 names `tests/e2e/look-and-read.spec.ts`, and its companion closed. The seed still sits in `unpicked/`, where a pick could choose it.
- **Source:** `ls system/projects/ka-desk/journey/nemawashi/unpicked/` (the seed is listed); `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, the earlier refines' recommendation 3.
- **Why no companion carries it:** dropping a seed is the Principal PM's, not a document's.
