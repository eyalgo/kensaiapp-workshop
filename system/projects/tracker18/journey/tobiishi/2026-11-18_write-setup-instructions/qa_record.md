# QA record — 2026-11-18_write-setup-instructions

Change: 2026-11-18_write-setup-instructions

Way in: browser

Base commit: cb89f253d168b53cd041a6c33e5d559fe5e7d6bc

Red commit: 08ba694dc9702b7e7aa2748a6292cf78fdc96645

Scenario: features/the_readme_runs_tracker17_beside_tracker18.feature:7 — new or changed — CP-46 — failed

Scenario: features/the_readme_takes_a_fresh_copy_to_the_tracker.feature:11 — new or changed — CP-40 — failed

Scenario: features/the_readmes_kept_sections_still_work.feature:8 — kept — CP-44 — passed

Scenario: features/the_readmes_kept_sections_still_work.feature:16 — kept — CP-44 — passed

Review notes: (1) CP-40 and CP-41 are shown in one scenario, the README's fresh-copy commands and then its address in the browser, with CP-53's first-run state as what the browser sees — the spec states that state for the pytest test, and it is the same behaviour seen from the reader's side. (2) The README's part 3 is found as its one command block that begins with `git clone`, and part 9 as the command block of its last level-two section, because both headings are per-change copy (CP-32) and no fixed heading names them. (3) The scenarios' own clone of the repository under test stands for the README's `git clone`, in the directory that command would make, so nothing is fetched, as CP-51 has the pytest test do; whether the clone address is the public one, and whether part 3 holds exactly three commands, is left to CP-49's test. (4) The commands run with standard input closed, an empty home directory of their own, a `python3` of 3.11 or later first on `PATH` and no virtual-environment variable; CP-52's narrower `PATH` is the pytest test's and is not repeated here. (5) Kept behaviour added: CP-44's two sections each get a scenario that types their commands in a copy, because the change rewrites the README around them and they must keep working. (6) CP-46's scenario also shows that a project made in tracker18 is not listed by tracker17 (FDR R-134), because part 9 is to say each keeps its own saved data; it starts tracker18 first, in the README's order, and does not show "whichever starts first". (7) No scenario for what the browser cannot reach: CP-32 to CP-39, CP-42, CP-43, CP-45 and CP-47 are README text no page shows, and CP-48 to CP-59 are properties of the pytest suite and its new test, which the spec's own tests hold. No question for the Product Owner.
