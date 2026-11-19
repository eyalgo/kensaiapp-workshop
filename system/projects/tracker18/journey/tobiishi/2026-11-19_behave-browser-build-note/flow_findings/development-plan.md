# Flow Findings — development-plan  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

- **[non-blocking · change-local · coverage]** The no-machine criterion names three things the note must not carry (home folder, login name, repository `<owner>/<name>` address), but its one check command greps only `/Users/` and `/home/`. Where: `tl_instruction.md` Task 1 § Deliverables verified by review. Two of the three spec-named exclusions have no check, and a quoted vendor URL on a code host may itself read as an `<owner>/<name>` address. Direction: the review reads the note for all three and states how a vendor URL is told from a repository address.
- **[non-blocking · change-local · contract-realized]** The "main checkout left as it was" check compares `git status --porcelain` before and after a measurement. Where: `tl_instruction.md` Task 1 § Deliverables verified by review. It can only be run by the run that measures, so a reviewer reading the finished diff cannot repeat it. Direction: say the run records both readings in the note or its change record, so the check leaves evidence.

Checked and held: classification copied verbatim (`nfdr` / `preserving`); every spec point (1–4) and every Invariant maps to a section or a check; the divergences (review-verified task shape, §4 hint carried in `What to build`, merge-base in place of a pinned SHA, QC-40 audits left to `development-security`) are recorded in `## TL Review Notes` with reasons; no constraint is enacted for a downstream role. Lenses 7, 9 and 10 do not apply to this step.
