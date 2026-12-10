# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-12-10_draw-the-scene-and-the-turned-columns`

*From the review of unit `2026-12-10_draw-the-scene-and-the-turned-columns`, 2026-12-10. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Route the shared core's audit bookkeeping to read `cargo audit` and `pnpm audit` output

- **Kind:** a route across projects
- **Why:** the security step's `normalise` refused both audits ka-desk's NFDR names, again, as for the units before it: `cargo audit --json` because its report lists warnings, and `pnpm audit` because it prints no uv-style summary. So no advisory is answered from either. The fix belongs in the shared core, which every Rust or pnpm product's security step uses.
- **Source:** `ka-desk · tobiishi · 2026-12-10_draw-the-scene-and-the-turned-columns`, `security-report.md` line 9 (§ Left for the PM) and § Dependency audit, not accepted in the security register read at 87951e521e9a0782d8daa0d43c6de6f5df62b6ec; the earlier refines' recommendation 2.
- **Why no companion carries it:** it is work in the shared core, outside this project's documents and route.

### 2. Drop `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation`: what it tracks has landed

- **Kind:** a seed to drop
- **Why:** unchanged since the three earlier refines recommended it. NFDR QC-45 names `tests/e2e/look-and-read.spec.ts`, and that spec now exists with four tests. The seed still sits in `unpicked/`, where a pick could choose it.
- **Source:** `ls system/projects/ka-desk/journey/nemawashi/unpicked/` (the seed is listed); `grep -c "test(" products/ka-desk/web/tests/e2e/look-and-read.spec.ts` → 4; the earlier refines' recommendation 3.
- **Why no companion carries it:** dropping a seed is the Principal PM's, not a document's.
