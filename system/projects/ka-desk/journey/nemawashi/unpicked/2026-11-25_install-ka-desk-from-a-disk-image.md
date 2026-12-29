# 根回し Nemawashi seed — install ka-desk from a disk image and open it from its icon

## What it is

After this seed, the owner downloads a CI-checked macOS disk image from the workshop's GitHub releases, installs it by hand and opens ka-desk from its icon, with no terminal. They see one real project live in the approved look, the workflow `look-and-read` delivers. Continuous integration (CI) checks that workflow and builds the installer from the same revision; a failed required check prevents the image being offered as checked. The first-open warning, manual updates and installing nothing but ka-desk follow the product contract (`products/ka-desk/docs/SDD.md` § 6 S-2; `products/ka-desk/docs/fdr.md` R-71–R-75).

Serves the Way `show-it-real`: the installer sits on the public repository's releases page, so any reader can download the app that was built here.

## Source

Realizes SDD slice `install-and-use`, including §§ 2–4 and its complete acceptance bar (`products/ka-desk/docs/SDD.md` § 6 S-2, RN-14). Installation and CI are the owner's second delivery, immediately after `look-and-read` (`products/ka-desk/docs/trail/sdd/cycle-3.md`; `products/ka-desk/docs/trail/sdd/cycle-4.md`, 2026-12-08). The binding behavior is `products/ka-desk/docs/fdr.md` R-1, R-71–R-75, PD-8–PD-10 and OOS-12; the bundle obligation is `products/ka-desk/docs/nfdr.md` QC-40, with ADR-0001. It advances the installation success bar that the finish line binds (`system/projects/ka-desk/finish_line.md`; `products/ka-desk/docs/PRD.md` § Success Metrics).

## Stations — dynamic checklist

- [ ] checked-release-bundle — the CI workflow at `.github/workflows/ka-desk.yml` runs the applicable NFDR checks, Behave and the `look-and-read` browser check, `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`, on a clean checkout, then builds the universal disk image; retained results and image identify the same revision, and required-check failure excludes the image. Meet the commands and artifacts in SDD S-2 and QC-40; product commands run in `products/ka-desk`. NFDR QC-45 names this browser check.
- [ ] on-the-releases-page — the checked image is attached to a release on the workshop's GitHub releases (R-71, PD-8); that publishes to a public page, so the owner says when
- [ ] opens-from-its-icon — the owner downloads that checked artifact, installs and opens it on a Mac after the first-open warning, then sees one real project read live without a terminal. Repeat with a new installer and retained permitted settings; check login PATH, missing tools, offline fonts and native controls against SDD S-2. Browser tests do not establish native installation.

## Relation to existing work

Refine divergence, 2026-12-14: removed the first station's wait on the CI-check companion, because NFDR QC-45 names `look-and-read.spec.ts` (fold 2276ba34); the delivery bar and order are unchanged.

Refine, 2026-12-29: the seed this one depends on is walked and retired, so its dependency reads as met; the first station no longer names the finished CI-check seed. The delivery bar is unchanged.

Depends on `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, which delivered the app that shows a real project. The owner signed its station off on 2026-12-26 (`ka-desk · shukuba · 2026-12-08_look-and-read`), so that dependency is met. SDD § 7 draws that edge, and no other slice is a prerequisite. This seed does not depend on `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` or on any later action slice.

## Out (later / elsewhere)

Seed picking, launcher control, answers, the remaining role moves, list search and several instances belong to the other expansions named in SDD S-2's fence. Windows and Linux (OOS-14), notarization, an updater (OOS-12), and installing KensaiApp or its tools (OOS-13) remain out. The complete PRD release and its owner-observed acceptance are separate from delivering this installation workflow.
