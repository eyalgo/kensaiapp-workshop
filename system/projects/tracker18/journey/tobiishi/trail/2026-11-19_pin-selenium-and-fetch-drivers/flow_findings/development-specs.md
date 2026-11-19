# Flow Findings — development-specs  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

- **[non-blocking · change-local · evidence-that-could-have-failed]** The rules that say what the driver manager decides were never run. CP-475 (installed or not installed), CP-478 (matching driver, fetched or cached), CP-479 (a browser that is not installed stays not installed, and nothing downloads it) and CP-482 (a second run says cached) all rest on Selenium Manager's behaviour. Where: `change_spec.md §Verified Claims`. The section is present and the dependency, lock, audit, collection and ruff claims were run. None of the rows exercises the driver manager itself, for example by running its binary on the disposable post-change tree. Selenium Manager is known to be able to download a missing browser, which would cut against CP-479. The claim is open, not wrong. Direction: run it, or record in the section that these are unverified readings and name where they get verified.
- **[non-blocking · change-local · altitude / handed-down constraint enacted]** CP-486 prescribes how the test is reworked: the test keeps its name and docstring pattern, and "Its name and docstring change to say so". CP-483 fixes where the new walk test lives, "under `tests/architecture/`". Where: `change_spec.md §Rules` CP-483, CP-486. The spec needs to state the property (the dev group is a closed set that now includes `selenium`, and no test imports `fetch_drivers.py`). Naming, docstring and file placement belong to design and plan. Direction: restate these as properties and leave the shape to the successors.

Lenses with nothing to report:
- Coverage: every rule CP-470 to CP-486 has an Examples row, and the deferred cases are recorded in Out of Scope.
- Classification propagation: `nfdr` / `changing` match the request verbatim.
- Divergence record: Gaps 1–12 each carry a reason.
- Contract realized: no coincidental contracts found.
- Words the product can keep (lens 10): does not apply to this step.
- `docs/fdr.md`: not required, and not raised.
