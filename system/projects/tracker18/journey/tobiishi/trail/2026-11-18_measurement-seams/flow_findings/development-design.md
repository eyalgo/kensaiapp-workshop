# Flow Findings — development-design  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read against `change_spec.md` (CP-439 to CP-451) and the product's records. `docs/adr/`, `docs/nfdr.md`, `docs/fdr.md` and `docs/SDD.md` § 3 are present. Lens 9 and lens 10 do not apply to this step.

- **[non-blocking · change-local · coverage]** The `main()` form of CP-440, the one call shape this design rewrites, has no named check. Where: `change_design.md §5 Covered by existing tests / Checks outside the suite`. CP-440 names `main()` with no arguments. The design changes exactly that branch, which no longer calls `main` again, and says "no test runs `main()` with a stand-in". Its CP-440 line cites only `main(tmp_path)` forms. The one thing that runs the no-directory branch is the operator's `python3 tests/timed_run.py`, which ends in `sys.exit(main())`, held only by the CP-442 row. Direction: have the CP-442 row say it is also what holds CP-440's `main()` form, so the branch is not covered by coincidence.

No other finding.

- Lens 2 (altitude): clean. The design is the layer that names mechanism, and its inputs and call contract are stated as observable properties.
- Lens 3 (classification): clean. `nfdr` / `changing` are copied verbatim from the spec.
- Lens 4 (divergence record): clean. The input names, the `_local_today` choice, the keyword-only runners and the no-directory branch each carry a reason in the Architect Review Notes.
- Lens 5 (contract realized, not coincidental): clean. The no-directory branch is built so nothing can be left out of a forwarding list, and the defaults are bound in the signature.
- Lens 6 (step-specific contract): clean. The parts table is read and "no part owns it" is stated with a reason. The blast radius is walked. The records this change makes false are named as none. The delegated gates are swept.
- Lens 8 (handed-down constraint): clean. The atomic-landing edge between A and B is a stated property, and no downstream role is named or its decision taken.
- Claims checked against the code at the base: the four real measurements with positional parameters take `site`, `saved_data` and `timer` as named parameters, and `measure_project_summary` is keyword-only with `today`. No test calls a `_run_*` runner. `_run_readings` supports `creates=()`.
