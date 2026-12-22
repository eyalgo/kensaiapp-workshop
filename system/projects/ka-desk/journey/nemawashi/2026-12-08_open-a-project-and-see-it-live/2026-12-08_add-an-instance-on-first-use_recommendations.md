# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-12-08_add-an-instance-on-first-use`

*From the review of unit `2026-12-08_add-an-instance-on-first-use`, 2026-12-09. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Cut a security seed: make ka-desk's dependency audits honour its advisory exception record

- **Kind:** a seed to cut
- **Why:** none of `cargo audit`, `pnpm audit` or osv-scanner reads `products/ka-desk/checks/deps/advisory_exceptions.toml`, so every run reports RUSTSEC-2026-0543 again and an exception the NFDR requires to be recorded changes nothing the audit does. `cargo audit` passes today only because it treats this one advisory as an allowed warning. Wiring the record into the audit (`--ignore` from the record) is product work, and no seed or station carries it.
- **Source:** `ka-desk · tobiishi · 2026-12-08_add-an-instance-on-first-use`, `security-report.md` line 11 (§ Left for the PM), uncovered by any acceptance record in the security register read at 032d21e9d925d30605fd9b17fff44ee33f76f242.
- **Why no companion carries it:** it names work in the product, not something a document should state; NFDR QC-23 already requires the exception record.

### 2. Route the shared core's audit bookkeeping to read `cargo audit` and `pnpm audit` output

- **Kind:** a route across projects
- **Why:** the security step's bookkeeping tool (`normalise`) reads only uv's audit and osv-scanner, and refused both audits ka-desk's NFDR names ("no summary line"). The advisories were answered through osv-scanner's list instead. The fix sits in the shared core, which every Rust or pnpm product's security step uses, not in ka-desk.
- **Source:** `ka-desk · tobiishi · 2026-12-08_add-an-instance-on-first-use`, `security-report.md` line 9 and § Dependency audit.
- **Why no companion carries it:** it is work in the shared core, outside this project's documents and route.

### 3. Drop `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation`: what it tracks has landed

- **Kind:** a seed to drop
- **Why:** the seed's reached-when is that the item is folded into the NFDR and the companion is gone. NFDR v5 folded it: QC-45 names `tests/e2e/look-and-read.spec.ts`, and the architecture companion was closed and moved to the trail. Nothing is left for the seed to walk; it sits in `unpicked/` where a pick could still choose it.
- **Source:** `grep -n "look-and-read.spec" products/ka-desk/docs/nfdr.md` → line 630 (QC-45); 2276ba34; `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` (line 11, the refine note).
- **Why no companion carries it:** dropping or retiring a seed is the Principal PM's, not a document's.
