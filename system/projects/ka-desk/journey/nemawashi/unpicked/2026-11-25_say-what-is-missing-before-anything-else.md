# 根回し Nemawashi seed — name each missing tool on the screen and point to how to get it

## What it is

Nothing in ka-desk looks for the tools KensaiApp needs. After this seed, ka-desk reads the owner's login-shell `PATH` once when it opens, and looks on it for Claude Code, git and uv. An app opened from its icon does not get the `PATH` the owner's shell files set (`products/ka-desk/docs/architecture_decisions.md` D-9), so the shell is asked. When a tool is not there, the screen names each missing one and points to `https://github.com/eyalgo/kensaiapp` for how to get it. It offers no move and no answer, and installs nothing. A tool that is there at an older version is not named. The screen shows this state, never "the journey server cannot be reached".

Serves the Way `show-it-real`: the screen reports the owner's machine as it is, and stages nothing.

## Source

Cut from `products/ka-desk/docs/fdr.md` R-84 to R-88 and R-98 to R-100 ("The list R-87 names must hold exactly these tools: Claude Code, git and uv"). Also from `products/ka-desk/docs/nfdr.md` QC-43, QC-44, QC-34 and QC-36, and `products/ka-desk/docs/architecture_decisions.md` D-9 and D-10. The owner said on 2026-11-25, in conversation, that the first slice includes finding KensaiApp or naming what is missing.

## Stations — dynamic checklist

- [ ] login-path — `login_environment` runs the owner's login shell once under a time limit, takes only `PATH` between markers, falls back to the inherited `PATH` and writes the one log line of QC-36 where the shell fails; the window opens without waiting (QC-43, QC-34)
- [ ] tool-finder — `tool_finder` looks for `claude`, `git` and `uv` as executable files, runs none and reads no version; `/usr/bin/git` counts only when `xcode-select -p` finds the developer tools (QC-44, R-99, R-100)
- [ ] missing-screen — the screen names each missing tool, points each to the repository, offers no move and no answer, and is not the unreachable-server state (R-84 to R-86, R-88, R-98); tested with fixture `PATH` folders and fake shells, never the real machine

## Relation to existing work

`ka-desk · nemawashi · 2026-11-25_add-the-first-instance-and-keep-the-list` also needs `login_environment`, to start a journey server with the owner's `PATH` (QC-39). Whichever seed lands first makes it.

## Out (later / elsewhere)

R-97, the pointer shown when KensaiApp itself is missing. No document says what makes KensaiApp itself missing, so that rule waits on `ka-desk · nemawashi · 2026-11-25_fdr-says-when-kensaiapp-itself-is-missing`. Whether KensaiApp's own README tells how to get each tool is that README's, and R-85 holds only while it does (`products/ka-desk/docs/fdr.md` RN-23).
