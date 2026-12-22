# Flow Findings — development-plan  (audited 2026-12-09)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read: `tl_instruction.md` against `change_design.md` and `change_spec.md`. The product has ADRs, an NFDR and an FDR; the plan's QC and ADR citations were checked against the design's.

- **[non-blocking · change-local · coverage]** The plan maps no task, gate or stated deferral to CP-100 (`cargo clippy --workspace --all-targets -- -D warnings`), CP-107 (`cargo audit`, `pnpm audit`, secrets scan), CP-108 (the design's review gates) or CP-109 (the card's `Test command:` passes as a whole). Where: `tl_instruction.md` §TL Review Notes (Gate commands, Behave layer). The plan states why Behave (CP-106) is left to the close and why every gate is narrower than the card's command, but it names no owner for the others. Direction: say in the notes which step carries each of these, or add a closing gate. Related: every gate for a `ka-desk-app` task runs `cargo test` or `cargo check` and none runs clippy. CP-100 is a `--workspace` run, and only the `ka-desk-core` gates run clippy.

Lenses 2, 3, 5, 6 and 8 found nothing: the classification header was copied verbatim, and the atomic-landing edge is carried as two landings (Tasks 5 and 9) with the reason recorded. The architecture-assertion rows (CP-99) match the design's §5, so they are covered. Every other CP from 59 to 105 appears in at least one task.
