# Finding — journey commits made by a session's agents carry no session link, 2026-11-26

*Found by the owner on 2026-11-26, reading the report of a drop the Principal PM agent made inside an
interactive session. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## What happened

Two journey moves for ka-desk ran on 2026-11-26 as agents started from an interactive Claude Code
session that has a session link. Neither commit carries a `Claude-Session:` line:

- `4f970c51` "pick: 2026-11-25_fdr-says-when-kensaiapp-itself-is-missing", made by the PM agent
  through `seed-pick`;
- `86425f58` "drop: nemawashi/2026-11-25_fdr-says-when-kensaiapp-itself-is-missing → drop/", made by
  the Principal PM agent through `nemawashi-drop`.

The session's own commits from the same day carry one, for example `c6a85494`.

## Why

Two gaps, the second this session's own.

1. **No skill names the flag.** `grep -l -- '--claude-session'` over every skill's `SKILL.md` under
   `skills/*/.claude/skills/` matched none on 2026-11-26. `seed-pick` and `nemawashi-drop` each point
   at `core/doctrine/governance/commit_via_builder.md` for their commit, but name the flags they pass
   themselves, and that list leaves `--claude-session` out. The recipe already warns of exactly this,
   at lines 55-60: "A flag nobody is told about is a flag half the callers omit."
2. **The agent has no link to give.** An agent started from a session does not know that session's
   link unless the brief hands it over. The session that started these two agents did not put its
   link in either brief. That omission was the session's, not the agents'.

## Not checked

Whether launched headless runs have a session link to give. The recipe says a run with none omits
the line correctly. Commits from launched runs on 2026-11-25, such as `25db0927` and `f456ac27`, carry
no line.

## Not repaired here

Two owners. The development instance decides whether the journey skills name `--claude-session` in
their commit steps. A session starting a journey agent can pass its link in the brief, and this
session does so from now on.
