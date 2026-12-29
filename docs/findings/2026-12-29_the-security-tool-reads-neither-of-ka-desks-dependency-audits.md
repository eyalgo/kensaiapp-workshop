# Finding — the security tool reads neither of ka-desk's dependency audits, 2026-12-29

*Found by the security reviews of ka-desk's changes from 2026-12-08 to 2026-12-26, and written down by the Principal PM
while answering the retired seed `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`. A finding is never the
repair (`<CORE>/doctrine/governance/found_while_walking.md`).*

## What happens

ka-desk's quality requirements name two dependency audits, `cargo audit` and `pnpm --dir web audit --audit-level critical`
(`products/ka-desk/docs/nfdr.md` QC-23). Both run to the end. The shared security tool's `normalise` step
then refuses both results, so each security report says that the audit did not give a readable answer:

- **Cargo:** "the cargo audit report lists warnings in its "warnings" section, and a report with warnings is not read."
- **pnpm:** "the audit output has no summary line "Found ... known vulnerabilities", so it cannot be read as a finished uv audit."

Both are quoted in `security-report.md`, § *Dependency audit*, of
`ka-desk · tobiishi · 2026-12-24_prove-the-mark-ledger-and-rise-rules`. Most of the reports answered advisories from
osv-scanner's list instead.

## Why

Read in the shared core on 2026-12-29:

- `<CORE>/tools/kensai/domain/cargo_audit_reading.py`, `_require_no_warnings`, refuses a report whose `warnings` section
  holds anything. ka-desk's holds one, the unmaintained `chrono` crate (RUSTSEC-2026-0543), which ka-desk never compiles.
- The tool has no reader for pnpm's output, so that output is read as uv's and refused.

So a Rust or pnpm product can run every audit its documents name, and its security review still reports each time that the
audit could not be read.

## What would close it

- The Cargo reader lists warnings as information and still reads the vulnerabilities. KensaiApp's development instance
  already holds a candidate for this half.
- A reader for pnpm's audit. No candidate found there names pnpm (`grep -rl pnpm` over its live seedbeds prints nothing).

## Not repaired here

The tool is in the shared core, which this instance reads and does not change. The report
`system/projects/ka-desk/docs/nemawashi-refine/2026-12-08_open-a-project-and-see-it-live_report.md` names the route to it.
