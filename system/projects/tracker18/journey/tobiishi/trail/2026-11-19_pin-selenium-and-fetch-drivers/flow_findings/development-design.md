# Flow Findings — development-design  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

- **[non-blocking · change-local · contract realized, not coincidental]** The design binds the lookup to three manager options (`--offline`, `--avoid-browser-download`, `--skip-driver-in-path`) and to the claim that an online ask about a missing browser downloads one. The Review Notes say the downloaded manager was not run, and that the report fields marking *not installed* and *not cached* in 4.53.0 are "not settled here". Where: `change_design.md §4 Code Strategy (C — the lookup)`, `§ Architect Review Notes (Not installed means not fetched for)`. The "by construction" realization of CP-475, CP-478 and CP-479 rests on manager behaviour no step has observed. It is recorded, with its reason and where it will be shown (the by-hand run). The design could say who confirms the options exist and what the implementer does if they do not.
- **[non-blocking · change-local · coverage]** Every script behaviour (CP-474 to CP-482) is shown only by a by-hand run on the owner's Mac, or by review. No test covers it, by design (QC-76), and the reason is logged. The all-three-installed, none-installed, network-off and updated-browser rows have no run at all. Where: `change_design.md §5 Every Example, and how it is shown`. The design does not name which artifact the by-hand run's stdout, stderr, exit status and cache listing are recorded in, so the implementation step has no place to put the evidence. Direction: name the recording place, or state that the QA record owns it.

Lenses 2, 3, 4, 6 and 8 found nothing:
- Category `nfdr` and Behaviour `changing` match the spec verbatim.
- Every divergence from the spec's wording is logged with its reason: the `.behave/` walk, loads and runs counted as imports, the one-path allowed set, `.gitkeep`, and `Publishes text: no`.
- The `Publishes text:` line is present, with a reason.
- The atomic-landing edge is stated as a property and enacts no downstream decision.
- The "Records this change makes false" and outside-the-code sections are present.
- The JavaScript packet's unread concern files are logged with their reason.
- Lenses 7, 9 and 10 do not apply to this step.
