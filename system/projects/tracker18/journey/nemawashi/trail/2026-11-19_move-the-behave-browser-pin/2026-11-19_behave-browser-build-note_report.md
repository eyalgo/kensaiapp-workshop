# 宿場 Shukuba refine — `2026-11-19_behave-browser-build-note`

*Unit `2026-11-19_behave-browser-build-note`, sealed Tobiishi, reviewed 2026-11-19. The key was named
by the caller, and the project's PM context names the same key as `Sealed`. Station `measure-now`
(root). Seed `2026-11-19_move-the-behave-browser-pin`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-19_measure-now` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | the companion item raised (Moves row 2) |
| 3 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh tracker18` | 1, 2 | Moves row 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-19_behave-browser-build-note`, `flow_findings/development-specs.md`, `development-design.md`, `development-plan.md`, `development-implementation.md` | 0 blocking, 9 change-local non-blocking (specs 2, design 1, plan 2, implementation 3 plus one known-not-a-finding), 0 skill-general. None names work that has lost an owner; the implementation audit's known item (the note's "none" rests on no Chrome line naming branch 158 for the 2026-11-11 set) is taken onto `move-the-pin` (Moves row 1) |
| code-integrity report | the unit's `code-integrity-report.md` | `Integrity: pass`; clean pass, one Markdown note added, the note's figures re-checked against the feeds; nothing surfaced unfixed |
| security report | the unit's `security-report.md` | `Security: clean`; § Left for the PM "none"; § Why the run stopped "none"; both `uv audit` commands found nothing; the browser build itself is under § Not checked as the note's own subject |
| developer's closing commit | `2875620` | no divergence from the instruction; 3473 passed, 2 skipped; names the "none" reading as the thing most likely to bite and asks the next station to re-read the feeds on its own day (carried, Moves row 1) |
| deferred decisions | absent — the unit wrote no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | absent — `git log -1 --format=%B 2875620` has no line beginning `Deferred:` | — |
| corrections owed | absent — `tl_instruction.md` has no § Corrections owed while there (`grep -c "Corrections owed"` → 0) | — |
| work handed on | the unit's `change_spec.md` § Out of Scope (lines 124-136) | moving the pin → already `move-the-pin`, now gated on the owner's call (Moves row 1); the QC-40 exception → the owner, now asked through the companion (Moves row 2) and the `owner-call` station; the other three lines only fence |

## Upstream

`git log --since=2026-11-19T09:10:24+01:00 --name-status -- products/tracker18/docs/` (the seed's
first commit) printed nothing: no product document moved since the seed was cut. No live
`*_open_issues.md` sat under `products/tracker18/docs/` before this run; this run opened
`architecture_open_issues.md` (Moves row 2).

## Held

None. `system/logs/chain-tracker18-state.json` has `ended: settled` and no `pending`, so no chain is in
flight. `journey/tobiishi/` holds only `trail/` and `drop/`, so no unit is open. The walk state
`system/logs/chain-walk-tracker18-state.json` is pending `refine` on this key, which is this run.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin` | `move-the-pin`'s bar is "`==` that release", and the note found no release carrying both sets, so it cannot be met where it stands (shape 6); QC-40's remaining paths are the owner's, so a station only the owner walks, `owner-call`, goes before it, and `move-the-pin` is gated on that answer and re-reads the feeds on its own day; divergence logged in the seed | `system/projects/tracker18/docs/2026-11-19_behave-browser-build.md` § The answer; tracker17 `products/tracker17/docs/nfdr.md:490-495`; `2875620` ("The one thing most likely to bite"); `products/tracker18/docs/nfdr.md:304-307` | `027d364` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, on `nfdr.md` QC-40 | the owner's answer under QC-40 is recorded as an NFDR Review Note, which only the NFDR's own run writes, and the companion is how the question reaches that seat and the owner; occurrence: `products/tracker18/.behave/pyproject.toml:8` pins `playwright==1.65.1`, which the note measured as installing Chromium 158.0.8127.18, carrying neither set; due 2026-12-11 | `products/tracker18/.behave/pyproject.toml:8`; the note § What the pin installs today; `grep -n "RN-19" products/tracker18/docs/nfdr.md` → nothing (last is RN-18) | `a1fec7c` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-19_measure-now` | reached: the close is owed to the Scrum Master (Next moves row 1). The note sits directly in the project's `docs/` and carries all four points (the pin's build 158.0.8127.18 with URL and quote; "No Playwright release carries both" with 1.65.2 and 159.0.8154.6; read 2026-11-19; the owner asked for the QC-40 exception); the change added only that note outside its own folder, and `.behave/` is byte-identical | `ls system/projects/tracker18/docs/*_behave-browser-build.md` → one file; `git diff --name-status b1e55c8^1 b1e55c8 -- . ':!system/projects/tracker18/journey/tobiishi'` → `A` the note and `M` the PM context (the seal's own write); `git diff --exit-code b1e55c8^1 b1e55c8 -- products/tracker18/.behave/` → exit 0 |
| `tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin`, the next station after the close, `owner-call` | can be met where it stands: QC-40's exception path (tracker17 `nfdr.md:493-495`, carried by `products/tracker18/docs/nfdr.md:304-307`) is a Review Note the owner's answer lands as, through the companion `product-architecture` folds; no earlier station is needed; it is new, so it has no re-aims | `products/tracker18/docs/nfdr.md:304-307`; tracker17 `products/tracker17/docs/nfdr.md:493-495` |
| the implementation audit's coverage finding (the note's Critical-set counts and CVE ids have no quoted line) | change-local and ends with the unit; the next station re-reads the feeds on its own day, so the figures are read again where they are used | the unit's `flow_findings/development-implementation.md` (third bullet) |
| the seven seeds in `unpicked/` | none names the `.behave/` pin or QC-40's browser build, and nothing upstream moved under them | `grep -rli "playwright" system/projects/tracker18/journey/nemawashi/unpicked` → nothing; § Upstream |
| a security seed | the security report leaves nothing under § Left for the PM | the unit's `security-report.md` lines 5-9 |

## Absent

The unit's `deferred_decisions.md`, its closing commit's `Deferred:` lines, and § Corrections owed
while there in its `tl_instruction.md` — none was produced (§ Read). No halt report: the unit sealed.
