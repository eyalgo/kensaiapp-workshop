# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-12-10_set-the-scene-moving-and-let-it-stop`

*From the review of unit `2026-12-10_set-the-scene-moving-and-let-it-stop`, 2026-12-10. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Route the shared core's audit bookkeeping to read `cargo audit` and `pnpm audit` output

- **Kind:** a route across projects
- **Why:** the security step's `normalise` refused both audits ka-desk's NFDR names, for the fifth unit running: `cargo audit --json` because its report lists warnings, and `pnpm audit` because it prints no uv-style summary. No advisory is answered from either. The fix is in the shared core, which every Rust or pnpm product's security step uses.
- **Source:** `ka-desk · tobiishi · 2026-12-10_set-the-scene-moving-and-let-it-stop`, `security-report.md` line 11 and § Dependency audit, not accepted in the security register read at efe791422fe0eb44ba706cb09cc3fd77d464d9b3; the earlier refines' same recommendation.
- **Why no companion carries it:** it is work in the shared core, outside this project's documents and route.

### 2. Cut a security seed: make ka-desk's dependency audits honour its advisory exception record

- **Kind:** a seed to cut
- **Why:** no audit reads `checks/deps/advisory_exceptions.toml`, so RUSTSEC-2026-0543 (chrono) is reported again on every run, and `cargo audit` passes only because it treats the advisory as an allowed warning. The exception lapses 2026-12-16. Nothing on the route carries this.
- **Source:** `ka-desk · tobiishi · 2026-12-10_set-the-scene-moving-and-let-it-stop`, `security-report.md` line 13 and § Exceptions and upkeep rows, not accepted in the security register read at efe791422fe0eb44ba706cb09cc3fd77d464d9b3; the 2026-12-08 and 2026-12-09 refines' recommendation 1.
- **Why no companion carries it:** it names work in the product, not what a document should state.

### 3. Drop `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation`: what it tracks has landed

- **Kind:** a seed to drop
- **Why:** unchanged since the four earlier refines recommended it. NFDR QC-45 names `tests/e2e/look-and-read.spec.ts`, and that spec exists with tests. The seed still sits in `unpicked/`, where a pick could choose it.
- **Source:** `ls system/projects/ka-desk/journey/nemawashi/unpicked/` (the seed is listed); `products/ka-desk/web/tests/e2e/look-and-read.spec.ts` exists; the earlier refines' same recommendation.
- **Why no companion carries it:** dropping a seed is the Principal PM's, not a document's.
