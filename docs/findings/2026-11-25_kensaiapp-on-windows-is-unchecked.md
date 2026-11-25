# Finding — KensaiApp on Windows is unchecked, 2026-11-25

*Found by the Principal PM while walking ka-desk's PRD open issues with the owner. ka-desk is the app
an owner runs KensaiApp from (`products/ka-desk/docs/PRD.md` § Purpose). The owner first asked for
ka-desk on Windows, then set Windows aside for this version until KensaiApp's gaps there are known
(`products/ka-desk/docs/PRD_open_issues.md` § 3.1). A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## What is asked

The development instance, where KensaiApp's shared core is built, checks what KensaiApp lacks to run
on Windows, and lists each gap. The owner will cut seeds from that list later. Nothing here asks for
the gaps to be closed now.

## What is already known

1. **The launchers are bash scripts.** Every journey move starts a launcher under `core/launchers/`.
   `core/launchers/walk/launcher.sh` opens with `#!/usr/bin/env bash`, checked 2026-11-24.
2. **Seven launchers call a macOS-only command.** `grep -l caffeinate core/launchers/*/launcher.sh`
   matched 7 files on 2026-11-24. `caffeinate` keeps a Mac awake and does not exist on Windows.
3. **Hooks are not supported on Windows.** This is the owner's statement on 2026-11-25. It was not
   checked in this run.

## Where to look

Most likely places, not checked:

- the launchers and the scripts they call, for bash and for macOS commands;
- the journey server and the tools it runs, for paths and for the shell they assume;
- the hooks KensaiApp sets up, in the Claude Code settings and under `core/githooks/`;
- the links an instance's `.claude/` folder holds, since a link behaves differently on Windows.

## Related

`docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md` § *KensaiApp itself
may not run on Windows* records facts 1 and 2 from ka-desk's side.

## Not repaired here

The development instance's owner's call. This project cannot change KensaiApp.
