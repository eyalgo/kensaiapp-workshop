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

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 Linux is not part of this version
- **Drafted into the PRD:** Scope (In) and Out of Scope: ka-desk is built and measured on macOS and
  Windows. Linux is not in this version.
- **Rationale:** Your answer was "macOS, Windows and, probably, Linux" (`trail/prd/cycle-3.md`
  § 4.1). ka-desk is done when every bar in the PRD's Success Metrics passes (the finish line), so
  putting Linux in the bars makes done wait on a system you have not committed to. I read
  "probably" as not yet. If you want Linux now, say so and the install bar covers all three systems.
- **Confirm or override:** confirm (owner's answer)

### 2.2 The installers are not paid-signed, so the first open shows a system warning
- **Drafted into the PRD:** UX Notes, *The path end to end*, and Assumptions, *What it costs*: the
  installers carry no paid signing identity. The first time you open ka-desk, macOS or Windows warns
  about an app it does not recognise, and you let it open once by hand. After that it opens like
  any other app. Publishing costs nothing.
- **Rationale:** The PRD says ka-desk adds no cost of its own (`trail/prd/cycle-2.md` § 2.8). Signing
  an app so each system recognises it generally means paying for a developer identity each system
  trusts; I have not checked the prices. For an app made for one owner, one warning on first open seemed the
  better trade. I checked that both systems let you pass the warning by hand: Apple's own help page
  on opening an app from an unknown developer, and a PCWorld guide to the Windows warning.
- **Confirm or override:** confirm (owner's answer)

### 2.3 ka-desk does not update itself
- **Drafted into the PRD:** UX Notes and Out of Scope: a new version is installed the same way, from
  its own installer. ka-desk does not update itself or look for a new version.
- **Rationale:** The PRD says the one thing ka-desk fetches from the network is the typefaces
  (Data & Privacy, `trail/prd/cycle-1.md` § 1.8). Checking for updates would be a second thing.
  Nothing you said asks for automatic updates.
- **Confirm or override:** confirm (owner's answer)

### 2.4 A KensaiApp core you choose by hand is not remembered
- **Drafted into the PRD:** Core Features, *Finding KensaiApp*: when ka-desk cannot find an
  instance's core and you choose it, that choice is not kept between runs. ka-desk asks again the
  next time it opens that instance and still cannot find its core.
- **Rationale:** Your answer says "Nothing new is stored" and that ka-desk asks you only when it
  cannot find the core (`trail/prd/cycle-3.md` § 4.2). Those two meet here: remembering your choice
  would be a third stored thing. The cost is being asked again on each run for an instance that
  does not name its core. The other way is to keep the choice with that instance in the list.
- **Confirm or override:** override: keep the chosen core with the instance in the list (owner's answer)

### 2.5 The first-use screen points to how to get KensaiApp
- **Drafted into the PRD:** UX Notes, *First use*: besides offering to add an instance, the first
  screen points an owner who does not have KensaiApp yet to how to get it.
- **Rationale:** Your answer says the first screen names what is missing when KensaiApp is not on
  the computer (`trail/prd/cycle-3.md` § 4.3). On first use no instance is listed, and ka-desk
  finds KensaiApp through an instance (§ 4.2), so with no instance it cannot yet tell "no KensaiApp"
  from "not added yet". Pointing to how to get KensaiApp on that screen covers both.
- **Confirm or override:** confirm (owner's answer)

### 2.6 Three new success bars
- **Drafted into the PRD:** Success Metrics: *Installed and opened as an app* (on macOS and on
  Windows, installed from its installer and opened from its icon, no terminal at any step); *Finds
  KensaiApp by itself* (every instance that holds or names its core opens without asking you where
  KensaiApp is); *Says what is missing* (with each thing KensaiApp needs taken away one at a time,
  the screen names exactly what is missing and how to get it, offers no move, and installs nothing).
- **Rationale:** Each of your three answers in `trail/prd/cycle-3.md` §§ 4.1 to 4.3 is a promise,
  and a promise no bar checks is one the PRD cannot fail. The bars are mine. They matter more than
  usual here, because ka-desk is done when every bar in Success Metrics passes, so these three
  become part of done. They are read when the others are: at the first release and four weeks after.
- **Confirm or override:** confirm (owner's answer)

### 2.7 Three more things the journey server must give
- **Drafted into the PRD:** Gates & External Dependencies: the gate now also lists the list of an
  instance's projects, whether a walk that reads as running still has a live run, and whether a run
  a move started is still going. Starting and stopping a walk is gone from the list.
- **Rationale:** Your rulings on the FDR need all three: the project switcher shows an instance's
  projects, a dead walk is shown as possibly stopped, and a move must not be offered twice after
  ka-desk restarts. I checked the server's own description this run: no tool lists projects, and
  the reading tools do not check that a run is alive. The same check shows the server now starts and
  stops a walk, so that item came off on the check alone. Adding to a gate you confirmed is yours to
  confirm.
- **Confirm or override:** confirm, with two changes. A walk whose run is dead shows as gone and waits on the owner, not as "possibly stopped" (as the FDR states it). And wherever the PRD speaks of where an instance's KensaiApp core is, it uses KensaiApp's own words: a host is an instance that holds the shared core, and a satellite is an instance that reads a host's core, named on its `.env` `CORE=` line (`<CORE>/doctrine/setup/shared_core_instance.md`). (owner's answer)

## 3. Directives — an external action the owner confirms as a gate

### 3.1 KensaiApp has to run on Windows for ka-desk to make moves there
- **Asked for:** Your answer that ka-desk runs on Windows (`trail/prd/cycle-3.md` § 4.1). ka-desk
  makes a move by asking KensaiApp to start a run, and KensaiApp's launchers are bash scripts. I
  checked the walk launcher's first line this run. Whether they and the journey server run on
  Windows has not been shown. The PRD carries this as a risk for now.
- **Who performs it:** You, in KensaiApp's development instance, where the shared core is built.
  This project cannot change KensaiApp.
- **What it gates:** making journey moves from ka-desk on Windows. Until KensaiApp runs there,
  ka-desk on Windows can be installed, open and say what is missing, and offers no move. It is
  reached when KensaiApp's launchers and journey server run on Windows. It does not gate macOS.
- **Confirm or override:** override: Windows is not part of this version, and no gate is recorded. This version is built and measured on macOS only, so the install bar in 2.6 reads macOS alone. Windows, like Linux in 2.1, is a later part: the owner adds it to the PRD when it is wanted, as with the other planned parts of the bigger app. This version focuses on making the app, and KensaiApp easier to use, from what KensaiApp already has. What KensaiApp lacks on Windows is filed as a finding for the development instance (`docs/findings/2026-11-25_kensaiapp-on-windows-is-unchecked.md`). (owner's answer)
- **Performed?** not yet

## 4. Raised from downstream — an item from a seat that did not write the PRD

None.
