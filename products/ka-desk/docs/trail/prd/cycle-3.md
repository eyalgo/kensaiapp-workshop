# PRD open issues — ka-desk

> Companion to `PRD.md`. The CPO authored the PRD non-interactively; this file holds
> what it could not settle from the inputs. **Answer inline** — fill each **Answer** /
> **Confirm-or-override** slot — **commit this file**, then re-run `product-prd`. It folds
> your answers into the PRD and drops the resolved items. When nothing is left unresolved,
> `product-prd` clears this file: no file = the PRD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies
> this file whole to `docs/trail/prd/` — so what you decided, and why, stays readable
> and citable for good.
>
> **§§ 1–3 are the CPO's own questions. § 4 is not.** It holds what a seat downstream of the PRD —
> one that never wrote a line of it — found missing while working from the documents the PRD
> grounds. Same file, same fold, different asker.

> **This companion was opened by a `companion-answer` session on the owner's word, not by a
> `product-prd` run.** The PRD settled on 2026-11-21 and its companion was removed, so this document's
> loop had no other channel. On 2026-11-25, walking `architecture_open_issues.md` with the Principal PM,
> the owner said the PRD's installation and platform are not what they want: ka-desk should be a real
> app that runs on Windows and probably Linux, and installing it must handle KensaiApp being missing.
> The three items below carry that. The owner's words are quoted in each; the answer slots are the
> owner's to fill.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

None.

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 ka-desk is a real app on macOS, Windows and Linux, not a command run in a Mac terminal
- **Raised by:** Principal PM, walking the architecture records with the owner — 2026-11-25
- **Tracked by:** none. No seed watches this item yet.
- **What it blocks:** the first slice. The owner said: "I want an 'real' app, but it should run on
  Windows, and probably Linux." No document states either, so no seed can be cut for it.
- **Where it shows:** PRD § UX Notes, *The path end to end*: "the owner starts the app with one
  command, run from a terminal". PRD § Scope (In) names "the owner's own computer" and no operating
  system. `nfdr.md` QC-38 makes the start one terminal command run from this workshop's code. The
  brief proposed LoopForge's "one command that installs and starts it" (the brief § *The app is the
  place an owner runs KensaiApp from*, item 1), and the PRD kept only the start. What the PRD has to
  say: which operating systems ka-desk runs on; how the owner installs it the first time; and how
  they open it afterwards. "Not published as a package and not sold" (PRD § Out of Scope) may still
  hold for an app built for one owner.
- **If a document has to be written:** none. The PRD changes, by `product-prd`, and the FDR and the
  architecture records follow it.
- **Answer:** B. ka-desk runs on macOS, Windows and, probably, Linux. The owner installs it the first time from a ready installer for their system, attached to the workshop's GitHub releases, and afterwards opens it from its icon, with no terminal. So ka-desk's installers are published; "not published as a package" no longer holds as written. (owner's answer)

### 4.2 An app opened from its icon has to find KensaiApp, and remember where it is
- **Raised by:** Principal PM, walking the architecture records with the owner — 2026-11-25
- **Tracked by:** none. No seed watches this item yet.
- **What it blocks:** 4.1. An app opened from an icon gets no command line.
- **Where it shows:** `nfdr.md` QC-38: the start command names the shared core folder whose journey
  server ka-desk starts, and ka-desk stores no core path. `fdr.md` R-13 lets ka-desk keep exactly two
  things between runs: the list of instances and the project open last. PRD § Data & Privacy states
  the same two. A real app has to find KensaiApp's shared core itself, or ask the owner for it, and
  keep it between runs. That is a third stored thing the PRD does not allow today.
- **If a document has to be written:** none. The PRD changes, by `product-prd`.
- **Answer:** C. When the owner adds an instance, ka-desk learns where its KensaiApp core is from the instance itself: the core inside the instance, or the folder its `.env` names on the `CORE=` line. Nothing new is stored. Only when an instance's core cannot be found does ka-desk ask the owner to choose it. (owner's answer)

### 4.3 Installing and starting ka-desk ignores KensaiApp being missing
- **Raised by:** Principal PM, walking the architecture records with the owner — 2026-11-25
- **Tracked by:** none. No seed watches this item yet.
- **What it blocks:** the first-use path. The owner said: "The installation ignores completely the
  situation of missing KensaiApp."
- **Where it shows:** PRD § UX Notes, *The states the owner lands in*. It covers first use with no
  instance listed and the journey server not answering, but no state for KensaiApp not being on the
  computer at all, or for what the journey server needs to run not being there. PRD § Assumptions
  takes it as given that the journey server is there. What the PRD has to say: what the owner sees
  when KensaiApp, or what it needs, is missing, and whether ka-desk only says so and how to get it,
  or helps install it.
- **If a document has to be written:** none. The PRD changes, by `product-prd`.
- **Answer:** C. Now: when KensaiApp, or anything it needs to run, is not on the computer, the first screen says so, names exactly what is missing, and points to how to get it; ka-desk installs nothing itself. Later: helping install KensaiApp is recorded as a later part of the bigger app. (owner's answer)
