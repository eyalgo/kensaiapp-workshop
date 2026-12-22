# Finding — KensaiApp names its tools in two lists that disagree, 2026-11-25

*Found by the Principal PM while walking ka-desk's FDR open issues with the owner. ka-desk is the app
an owner runs KensaiApp from. When a tool KensaiApp needs is missing, ka-desk points the owner to the
public KensaiApp repository, `https://github.com/eyalgo/kensaiapp`, as the source for how to get it
(`products/ka-desk/docs/fdr_open_issues.md` § 2.1, the owner's answer). A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## What is asked

The development instance makes the public KensaiApp the one source for the tools KensaiApp needs, and
for how to get each one. The owner said: "the public kensaiapp should be the source of tools for
kensaiapp. I will update the README."

## What disagrees

Two lists name what KensaiApp needs on the machine, and they name different tools.

1. **The doctor.** `core/tools/doctor.sh` checks six tools, each at a minimum version: uv, git,
   podman, tart, gh and Claude Code. It also checks the Chromium its suite opens. It gives a way to
   get Chromium only (read 2026-11-25).
2. **The public README.** § *Get started* in `https://github.com/eyalgo/kensaiapp` says "You need
   Claude Code, git and uv". Its § *Installation* installs uv, and also osv-scanner, semgrep and
   gitleaks for the security step (read 2026-11-25 through `gh api repos/eyalgo/kensaiapp/readme`).

So:

- podman, tart and gh are in the doctor and not in the README;
- osv-scanner, semgrep and gitleaks are in the README and not in the doctor;
- only uv, and the three scanners, have an install command in the README.

## Why ka-desk cares

ka-desk names what is missing, and sends the owner to the public repository to get it. A tool the
README does not name sends the owner to a page that does not say how to get it.

## Not checked

Whether every tool in either list is still needed. Whether the public repository's version of the
doctor matches the development instance's.

## Not repaired here

The owner's, in the development instance and the public repository. This project cannot change
either.
