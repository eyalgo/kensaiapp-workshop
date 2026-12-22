# Change request — 2026-12-08_add-an-instance-on-first-use

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain
(`core/launchers/change/launcher.sh <project>` → `core/tools/chain_development.py`) carries
through the pipeline. Lives at `system/projects/<name>/journey/tobiishi/<key>/change_request.md` (`<key>` =
`<YYYY-MM-DD>_<slug>`). The PM writes this when opening the Tobiishi, through `tobiishi-open`; `development-specs`
reads it as the pipeline's first input — it does **not** coin the key or scan a queue. **No `Project:`
field** — the project is implied by which project's `journey/tobiishi/` this sits in.*

---

**Request:** Today ka-desk is a skeleton: the app's `main` returns at once, no Tauri window opens, and the web package draws nothing. This change makes ka-desk open a real window and lets the owner get one KensaiApp instance onto its list, and keep it there, on first use. It is the first change toward the open station `look-and-read` (SDD § 6 S-1), and it builds the first-use part of that slice end to end through the parts SDD § 3 names: `app-entry` (the Tauri window and typed handlers), `instance-session`, `local-environment`, `local-settings`, `native-services` (the folder chooser, system logging, window title), `surface-bridge` and a first `view-renderer`.

What the owner sees after it, as S-1 and UXD UX-F6 steps 3–6 and 8 word it:

- ka-desk checks that the tools KensaiApp needs are on the Mac, through the login PATH. When one is missing, the missing-tools screen (UX-S12) names each one and how to get it, checks again on "Check again" and each time the window comes to the front.
- With no instance listed, the first-use screen (UX-S10) offers "Choose an instance folder…", which opens macOS's ordinary folder chooser, and points an owner with no KensaiApp to `https://github.com/eyalgo/kensaiapp`.
- The chosen folder joins the list at once, before any reading. ka-desk finds that instance's core as a host (it holds one) or a satellite (it names one), without asking. When none is found, the core-choosing screen asks the owner to choose KensaiApp's folder for that instance, and the chosen core is kept with the instance.
- The listed instance offers "Remove from the list", which asks first and touches no folder.
- The one setting holds only the instance folder entries, the optional chosen cores and the last-open selection, validated whole and replaced atomically. On reopening, the listed instance is back. A damaged setting is set aside unchanged, and the screen says where it was put (UX-S13).
- Failures go to the OS log with readable fields; the app opens no listening socket in a production build and uses no network beyond the font service (SDD § 4).

What must not be weakened, from the station's guardrail: nothing on the screen asks for a move or sends an answer, and the app writes no journey file; no project list is ever worked out from folders, and no state is judged from a folder's files (whether a folder is an instance is the server's to say, so the folder is listed as chosen); what ka-desk cannot know is never shown as empty or as a guess; the NFDR's Behave layer is not added, since the project card has not made that call.

Not in this change, and left for the next units on the same station: the "Project name" field, opening a project on `read_journey`, the journey server connection and its three readings, the project view in the approved look with its scene, panels and trail band, live updates and the timing proof, motion and its pause, reopening on the last-open project, the `look-and-read.spec.ts` browser check, and the owner's sign-off. The setting may already hold the last-open selection's shape; restoring a project from it is the next unit's.

**Sizing decision.** The acceptance boundary is S-1's *Reached when* (`products/ka-desk/docs/SDD.md` § 6), read whole, and it is too large for one flow: it spans eleven parts across both Rust crates and the web package, and the app has no window yet. The concrete obstacle is that delivery size, not that S-1 holds several capabilities. So this change takes the smallest complete increment that leaves the product better: the owner's first-use operation, getting an instance onto ka-desk's list and keeping it there (UX-F6 steps 3–6 and 8, UX-S10, UX-S12, UX-S13), with its error paths, its setting and its proof kept together. Opening a named project and showing it live is the next increment, and rests on this one. No case is red when this change opens, and it leaves none red: every check in the project card's test command passes today and must pass after it.

**Category:** feature
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's reached-when items 1, 4 and 9 add screens, controls and a saved setting the app does not have today ("an instance is added through the folder chooser and joins the list before any reading", "Remove from the list asks first", "a damaged setting is set aside and the screen says where"), which adds to the FDR-level contract; it is full because the request leaves the design of the ports, the core-discovery rule's code and the screen layout to the spec and design (small-lane clause 2).

**Sealed:** 2026-12-09 — accepted; merged to `main` via `--no-ff`.
