# Self-answer report — SDD

## Header

- **Companion:** products/tracker18/docs/SDD_open_issues.md
- **Document:** products/tracker18/docs/SDD.md, version 2
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - `https://www.selenium.dev/documentation/selenium_manager/` — Selenium Manager is "compiled for Windows, Linux, and macOS"; on Linux it supports x64 and, since Selenium 4.49.0, arm64; it manages drivers for Chrome, Firefox and Edge; "Edge is not supported, because Microsoft does not publish Edge or msedgedriver for Linux arm64"; offline mode is `SE_OFFLINE=true` and the cache is `~/.cache/selenium`.
  - `https://support.google.com/chrome/a/answer/7100626` — Chrome's Linux requirement is "64-bit Ubuntu 18.04+, Debian 10+, openSUSE 15.5+, or Fedora Linux 39+".
  - `https://learn.microsoft.com/en-us/deployedge/microsoft-edge-supported-operating-systems` — Edge is supported on 64-bit "Ubuntu 18.04 or later, Debian 10 or later, openSUSE 15.5 or later, Fedora Linux 39 or later"; "Other Linux distributions might be able to run Microsoft Edge but aren't officially supported".
  - `https://explore.microsoft.com/en-us/edge/download` — the Linux download offered is a `.deb` package; the page names no distribution.
  - `https://www.firefox.com/en-US/firefox/system-requirements/` — Firefox names libraries, not systems: glibc 2.17 or higher, GTK+ 3.14 or higher, libglib 2.42 or higher, libstdc++ 4.8.1 or higher, X.Org 1.0 or higher; "GNU/Linux distributors may provide packages for your distribution".
  - `https://www.selenium.dev/documentation/webdriver/browsers/safari/` — "the safaridriver is installed with the Operating System", enabled with `safaridriver --enable`; the page names no Linux, and its examples guard on macOS.

## Items worked

### 2.1 — Say where on Linux the end-to-end suite runs, now that it drives the machine's own browsers

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** answered
- **Why:** The item sits in the choices-to-confirm section but carries no draft: its *Drafted into
  the SDD* field reads "nothing yet" and it offers two branches for the CTO to pick between. So it is
  answered from scratch, as the prompt says to do when a bucket-2 item's draft is a restatement of the
  question. The slot takes the `override:` form, because that is the one form of this slot that
  carries an instruction, and "confirm" would confirm nothing.
  Check 1. The edit lands in this document, § 4 RT-3 and RT-4, which are the runtime lane and the
  CTO's by § Who decides what. The answer binds the setup instructions and, through them, the FDR,
  and no person, outside party or risk the owner carries. No ground is named that this run cannot
  see. So the item is this seat's, in the owner's seat, and the Seat field agrees.
  Check 2. The question is the right one and it is one question: what RT-3 and RT-4 say about the
  suite on Linux. The two branches resolve to the first. The suite does run on fewer Linux systems
  than the tracker. The tracker runs on any Linux with Python 3.11 or later (tracker17's RT-3,
  carried). The suite needs Chrome, Edge and Firefox installed, because a missing browser fails its
  leg rather than skipping it (SDD § 4 TS-1), and the Safari leg runs only where the machine is a Mac
  (SRS NFR-11). Where those three browsers are published for Linux is the vendors' call. Chrome's
  and Edge's requirement pages give the same four families, 64-bit: Ubuntu 18.04 or later, Debian 10
  or later, openSUSE 15.5 or later, Fedora Linux 39 or later. Firefox names libraries each of those
  systems meets. Selenium's driver manager runs on Linux x64 and arm64, but Microsoft publishes no
  Edge for Linux arm64, so the Edge leg fails there and the suite does not run. All read
  2026-11-17. What changes from tracker17 is the source of the bound, not its existence. tracker17's
  bound was a pinned library's list, and moved only with the pin. tracker18's bound is the vendors',
  and moves with them, because SRS NFR-11 asks for the release current on the day. So RT-4 states the
  rule and the list as read, dated, and the instructions carry both with the vendors' pages.
  Check 2 also found one more thing the restatement has to fix. The carried RT-3 says "(§ 11 R-9)",
  and in tracker17 that is the risk that Linux is named and the suite has not passed there. In this
  document § 11 R-9 is the design-tokens risk, and § 11 has no Linux risk at all. The carry rule
  (§ 4, "A review note or trail path inside a carried condition names tracker17's own") does not
  plainly cover a section pointer, so a reader of this document lands on the wrong risk. The answer
  has the fold add the Linux risk and point the restated RT-3 at it. That is part of restating RT-3,
  not a second item.
  Check 3. SRS NFR-11 and FR-44 hold: four released browsers, the Safari leg on a Mac, and the
  instructions say what each browser needs on the machine. SRS C-8 is untouched, because the browsers
  are the operator's installs and not declared dependencies, as the system libraries were not in
  tracker17's RT-4. SRS C-7's bound on the tracker's setup is untouched, because everything here is
  the suite's. PRD § Where people use it, which names the four browsers and a desktop, is met. SDD
  § 9 TO-3 and RN-4 already say the browsers are installed releases, and this answer adds no fetch
  step. The FDR's PD-8 and R-138 stay true but become incomplete once this is folded: the FDR then
  needs a rule in the shape of tracker17's R-120, which its own § 2.3 answer anticipated. That change
  is raised on the FDR's companion as § 2.4, under `## Companions opened`. SDD § 6 S-1's artifact line
  cites tracker17's RT-3 for the prerequisites and will cite this document's instead; the fold
  handles it.
  Check 4. *Empty*: a Linux with none of the three browsers fails all three legs with the browser
  named, and the instructions say what to install (FDR R-138). *Absent*: a vendor's page that cannot
  be read on a later day leaves the instructions' dated list standing, with the rule beside it, so a
  reader knows what to check. *Stale*: a vendor drops or adds a system, and the rule stays true
  because it is written by reference; the dated list is marked as read on its date. *Concurrent*: two
  copies on one machine share the driver cache, which RT-4 already covers. *Refused*: the package
  manager asks for administrator rights to install a browser, and the instructions say so and say the
  tracker needs none of it, as tracker17's R-119 did for its browser step.
  It was close to the second branch, "the suite runs wherever the tracker runs and the browsers
  install", which would drop the "fewer Linux systems" sentence. What tipped it is that the vendors'
  lists are real and narrower than "any Linux with Python 3.11": Edge is absent on arm64, and both
  Chrome and Edge name four families. A sentence saying the suite runs wherever the browsers install
  is true and tells a Linux reader nothing they can act on.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/fdr_open_issues.md** — **appended** — companion to `fdr.md`, landed in commit `9b7605529f6e2a85d9025cd25d75601f6e6f999b`

## Notes for the producing skill and the template

- **This companion's `Raised by:` field.** The prior report on the FDR's companion recorded that the
  SDD companion template fixes §§ 1–3's `Raised by:` to the three lane seats, and that an item a
  self-answer run raises fits none of them. Item 2.1 names its real raiser and the header says why.
  This run changed neither the template nor the skill, which are core's to change. The note stands.
- **The order the owed runs should take.** The FDR's § 2.4 asks for a rule that follows from this
  SDD answer. The chain runs the owed bullets without an order, so the FDR's answer run may read the
  SDD before `product-sdd` has folded § 2.1. The FDR item carries the bound and its sources itself,
  so that run can decide from the item and this report. This is why the item was appended rather
  than left to the FDR's next fold to notice.

## Launchers owed

- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd tracker18`
- **products/tracker18/docs/fdr.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 FDR`
