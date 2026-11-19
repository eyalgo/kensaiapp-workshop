# Flow Findings — development-specs  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read cold against `change_request.md` and the station `measure-now`. The header (`nfdr` / `preserving`) is copied verbatim, every request point (1–4) and guardrail maps to a rule, `## Verified Claims` is present with run-not-read evidence for the suite and both audits, and each divergence (Gaps 1 and 2) is recorded with its reason.

- **[non-blocking · change-local · altitude]** The Invariants name mechanisms where the rule is an observable outcome: `git diff --exit-code <base> -- products/tracker18/.behave/` and `uv run --locked playwright install chromium`. Where: `change_spec.md §Invariants` ("The pin and its lock are byte-identical", "The main checkout and the machine's browsers…"). The outcomes (the two files unchanged, nothing left in the main checkout) already carry the rule, so the commands could be left to the design and the plan. Direction: state the outcome, and leave the verifying command to design.
- **[non-blocking · change-local · coverage]** The spec's load-bearing premise, that the vendors' feeds name each Playwright release's Chromium build and each Chrome Stable release's fixes in a form that can be read and quoted, is asserted without a Verified Claim. The spec also has no row for the feed being unreachable or unreadable at run time, which would stop the note being written. Where: `change_spec.md §Structural Goal` ("Where its facts come from"), `§Verified Claims`. Direction: add a claim that a feed was reached, or a stated outcome (the note is not written, and the run reports why) for when it cannot be read.
