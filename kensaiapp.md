# kensaiapp-workshop

What is true of **this instance**, and nothing else. The routing every kensaiapp instance shares —
the loader map, the journey paths, the commit format and the doctrine pointers — is `AGENTS.md`,
beside this file.

## What this is about

This is **kensaiapp-workshop**, the public instance where KensaiApp is shown at work and managed
from. It is public as it stands, so every commit is written to be read. A stranger who clones it
gets a real instance, with its history, its journeys and its records as they were made, not a
tidied demo.

It runs two projects. **tracker18** is tracker17 rebuilt on a new design system: the same task
tracker, with a surface built to show what Claude design can do. The **KensaiApp management app**
is the app an owner runs KensaiApp from. It shows the instances, their projects and the work in
flight in one place. tracker17 stays here as a finished record.

Its products look and move like a showcase. kensaiapp-opensource keeps to the platform's own look
and the fewest elements. This instance goes the other way, with depth, 3D, motion and effects, as
far as Claude design takes them. The words stay plain. The voice comes from kensaiapp-opensource
and is written for a stranger who owes the instance nothing. The showcase is the design, not the
wording.

It stands on its own. It carries its own copy of the shared rules in `core/`, cloned from the
public KensaiApp, and reads no other instance.

Its own doctrine (`system/doctrine/`) and each role's domain (§ The domain of
`system/loaders/<role>.md`) are as setup stamps them: not declared yet. That is a stated state, not
a gap. Until they are written, the shared core governs alone.

## Prime directives

None beyond the user-global rules.

## Commit trailers

None beyond `<CORE>/doctrine/governance/commit_format.md`.
