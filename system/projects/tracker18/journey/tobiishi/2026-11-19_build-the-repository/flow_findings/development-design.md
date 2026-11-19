# Flow Findings — development-design  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Audited: `change_design.md`, against `change_spec.md`, `docs/nfdr.md` § 9 (as the design quotes it) and the opening commit's `test_fresh_clone.py`.

- **[non-blocking · change-local · coverage]** The design prescribes copy semantics the spec does not state and no case proves. `_clone` is to copy with `follow_symlinks=False` so "the executable bit and links come across as they are on disk". The spec's CP-454 fixes bytes only, and §5 has no row for a link or a mode. Where: `change_design.md §4` (row "`_clone` — build and clone"), `§5`. The behaviour is by construction of the copy call, but nothing could fail if a later edit dropped it. Direction: either add a row, or word the hint as the way the copy is done rather than as a property the clone holds.
- **[non-blocking · change-local · divergence record]** That same copy choice (links and mode preserved, a listed path that is a dangling link kept) is a decision beyond the spec's wording, and `## Architect Review Notes` has no entry for it. The other build choices are recorded: `GIT_QUIETLY`, identity via `-c`, `add --force --all`, the build inside the scratch, and the deadline now covering the build. Where: `change_design.md §4` against `## Architect Review Notes`. Direction: add one line with the reason.

Lenses 2, 3, 5, 6 and 8 found nothing.
- Classification: `nfdr` / `changing` match the spec's header verbatim.
- Altitude: held. Mechanism sits in the design, not in a spec rule.
- Contracts by construction: CP-456, CP-455, CP-461, CP-463 and CP-464 each hold by construction, and the Architect notes say how.
- Handed-down constraint: the one ordering edge in §2 is stated as a property and names no downstream role.

Lens 1 otherwise checks out. Every rule CP-452 to CP-469 and every spec Example (1 to 15) maps to a §5 row or to a stated "covered elsewhere" entry. CP-457 has no row for a stated reason: the spec fixes no outcome. The additions beyond the request (CP-458 red, CP-460 guard, parametrized staged cases) are recorded with reasons.
