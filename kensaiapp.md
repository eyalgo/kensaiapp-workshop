# kensaiapp-workshop

What is true of **this instance**, and nothing else. The routing every kensaiapp instance shares —
the loader map, the journey paths, the commit format and the doctrine pointers — is `AGENTS.md`,
beside this file.

## What this is about

This is **kensaiapp-workshop**, the public instance where KensaiApp is shown at work and managed
from. It is public as it stands, so every commit is written to be read. It shows KensaiApp's
output: its history, its journeys and its records as they were made, not a tidied demo. It is for
reading, and it does not need to work as an instance for someone who clones it. It may use
KensaiApp features that are not public yet (the owner's call, 2026-11-19). Its public address is
`https://github.com/eyalgo/kensaiapp-workshop`, the one a product's setup instructions name as the
place to clone the product from.

It runs four projects. **tracker18** is tracker17 rebuilt on a new design system: the same task
tracker, with a surface built to show what Claude design can do. The **KensaiApp management app**
is the app an owner runs KensaiApp from. It shows the instances, their projects and the work in
flight in one place. **swe-benchmark-poc** is ten issues from the public benchmark SWE-bench
Verified, each carried by KensaiApp from the issue to a sealed patch in a repository someone else
wrote, given only the repository as it stood before the fix and the issue's text. **ka-watch** is a
local web page that shows every on-call session and its output. It is meant to join the KensaiApp
management app later. tracker17 stays here as a finished record.

Its products look and move like a showcase, with depth, 3D, motion and effects, as far as Claude
design takes them. The words stay plain, written for a stranger who owes the instance nothing. The
showcase is the design, not the wording.

It is a satellite (`<CORE>/doctrine/setup/shared_core_instance.md`), a consumer. It carries no
`core/` of its own and reads the shared core of a private host instance, KensaiApp's development
instance, at its tip. The `CORE=` line in its untracked `.env` names where.

Its own doctrine (`system/doctrine/`) and each role's domain (§ The domain of
`system/loaders/<role>.md`) are as setup stamps them: not declared yet. That is a stated state, not
a gap. Until they are written, the shared core governs alone.

## Prime directives

None beyond the user-global rules.

## Commit trailers

None beyond `<CORE>/doctrine/governance/commit_format.md`.
