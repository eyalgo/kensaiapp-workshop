# 根回し Nemawashi seed — install ka-desk from a disk image and open it from its icon

## What it is

After this seed, the owner downloads a CI-checked macOS disk image from the workshop's GitHub releases, installs it by hand and opens ka-desk from its icon, with no terminal. They complete the first seed-pick-and-observe workflow in the installed app. Continuous integration (CI) checks that useful workflow and builds the installer from the same revision; a failed required check prevents the image being offered as checked. The first-open warning, manual updates and installing nothing but ka-desk follow the product contract (`products/ka-desk/docs/SDD.md:L331-L340`; `products/ka-desk/docs/fdr.md:L59-L63`).

Serves the Way `show-it-real`: the installer sits on the public repository's releases page, so any reader can download the app that was built here.

## Source

Realizes SDD slice `install-and-use`, including §§ 2–4 and its complete acceptance bar (`products/ka-desk/docs/SDD.md:L331-L340`). Installation and CI are the owner's second delivery, immediately after `pick-and-see` (`products/ka-desk/docs/trail/sdd/cycle-3.md:L17-L25`). The binding behavior is `products/ka-desk/docs/fdr.md` R-1, R-71–R-75, PD-8–PD-10 and OOS-12; the bundle obligation is `products/ka-desk/docs/nfdr.md` QC-40, with ADR-0001. It advances the installation success bar that the finish line binds (`system/projects/ka-desk/finish_line.md:L12-L21`; `products/ka-desk/docs/PRD.md:L155-L158`).

## Stations — dynamic checklist

- [ ] checked-release-bundle — the CI workflow at `.github/workflows/ka-desk.yml` runs the applicable NFDR checks, Behave and the `pick-and-see` browser check on a clean checkout, then builds the universal disk image; retained results and image identify the same revision, and required-check failure excludes the image. Meet the commands and artifacts in SDD S-2 and QC-40; product commands run in `products/ka-desk` (`products/ka-desk/docs/SDD.md:L335-L340,513-L513`).
- [ ] on-the-releases-page — the checked image is attached to a release on the workshop's GitHub releases (R-71, PD-8); that publishes to a public page, so the owner says when
- [ ] opens-from-its-icon — the owner downloads that checked artifact, installs and opens it on a Mac after the first-open warning, then completes the real pick/observe workflow without a terminal. Repeat with a new installer and retained permitted settings; check login PATH, missing tools, offline fonts and native controls against SDD S-2. Browser tests do not establish native installation (`products/ka-desk/docs/SDD.md:L335-L339`).

## Relation to existing work

Needs the useful app and request/reading boundary delivered by SDD slice `pick-and-see`, rather than a window alone (`products/ka-desk/docs/SDD.md:L336-L340,399-L409`). The next `seeds-from-product-docs` cut supplies that workflow's seed; this run names no uncreated journey artifact. The remaining five expansions are outside this seed and are not technical prerequisites for it (`products/ka-desk/docs/SDD.md:L339-L340,399-L408`).

## Out (later / elsewhere)

New launcher, answer, role-move, list-search and multiple-instance workflows belong to the five expansions named in SDD S-2's fence (`products/ka-desk/docs/SDD.md:L339-L340`). Windows and Linux (OOS-14), notarization, an updater (OOS-12), and installing KensaiApp or its tools (OOS-13) remain out. The complete PRD release and its owner-observed acceptance are separate from delivering this installation workflow (`products/ka-desk/docs/SDD.md:L336-L339`).
