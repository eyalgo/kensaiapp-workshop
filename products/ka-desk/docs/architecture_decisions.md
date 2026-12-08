# Architecture decisions — ka-desk

This document preserves the architecture derivations that records under `adr/` and entries of
`nfdr.md` cite from the period before ka-desk had an SRS and SDD. The project card owns the
chosen definition; `SRS.md` and `SDD.md` own the current requirements and design, including their
status and version. The introduction's provenance correction follows
`trail/architecture/cycle-2.md` § 2.2 and the pointer correction in cycle 3 § 2.1; the numbered
decisions and their historical basis remain unchanged. Current obligations live in
`nfdr.md`. A record or an entry cites an entry here as
`*(traces to: architecture_decisions.md D-<n>)*`. This is not the FDR's decisions document,
`fdr_decisions.md`, which is the Principal PM's.

Each entry gives the decision, its status and its basis. The basis is the owner's answer where the
choice was put to the owner, and the derivation or the reason where the Principal Architect decided
it. The owner's answers to the first round are kept whole in `trail/architecture/cycle-1.md`. An entry
is never renumbered, removed or reused. An entry revised after the owner's answer says so under
**Revised:**, and the text it replaced is in that trail cycle.

## D-1 — One journey-server process for each KensaiApp core in use, started from that core

**Status:** Accepted

**Decision:** ka-desk starts one journey-server process for each distinct KensaiApp core that the
instances on its list use. It finds an instance's core by `nfdr.md` QC-41, and starts the server from
that core, with the core's own start line. An instance's readings and moves go to the server of its own
core, and every call carries that instance's `instance_root`. Instances that share a core share one
process. ka-desk starts each server with no `--role`, so the server lists every reading tool, every
move tool and every launcher tool. Recorded as ADR-0003.

**Basis:** derived. A move tool runs the skill launcher of the core that holds the server
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description, the paragraph on move tools). The
PRD has ka-desk learn each instance's own core from the instance (PRD § Core Features, *Finding
KensaiApp*; `fdr.md` R-79), so an instance's moves run on that core only when its own core's server
asks for them. One process per instance gives the same behaviour with more processes, so the choice
between the two is how ka-desk is built inside.

**Revised:** the first round proposed one process for the whole run, from the core a start command
named, and the owner confirmed it (`trail/architecture/cycle-1.md` § 2.3, the owner's answer). The
PRD's version 3 then removed the start command, since ka-desk opens from its icon with no terminal, and
had ka-desk find each instance's core from the instance (`fdr.md` R-72, R-73, R-79; RN-13). Both
premises of that proposal are gone, so this entry states the decision those later answers leave.

## D-2 — The Rust core holds every rule; the web surface draws what it is given

**Status:** Accepted

**Decision:** every rule about what ka-desk shows lives in the Rust core: what waits and in what
order, the header's words, which moves are offered, a started move's mark, the state of an answer. The
web surface draws the view the core hands it, in the order given, and sends the owner's presses back
as named commands. The surface reaches nothing but the core. Recorded as ADR-0004.

**Basis:** the brief puts the journey server behind the Rust core (the brief § *The app is a Rust core
with a web surface in a Tauri shell*), but it does not say where the rules of the screen live. Putting
them in the surface is a defensible other answer. Confirmed by the owner,
`trail/architecture/cycle-1.md` § 2.4.

## D-3 — The core follows the journey by asking the journey server again, on a short fixed interval

**Status:** Accepted

**Decision:** the core follows the journey by calling the journey server's reading tools for the open
project again and again, on a fixed interval short enough to meet the PRD's 2-second bar. It watches
no journey file and no journey folder itself. Recorded as ADR-0005.

**Basis:** the server offers tools, not a way to be told of a change
(`<CORE>/tools/kensaiapp_journey/server.py`, its module description: "Each call reads the files as
they stand when it is made"). Watching the journey's files and then asking the server is a defensible
other answer. The interval itself is a change's design, held to the bar in `nfdr.md` QC-32. Confirmed
by the owner, who left how ka-desk notices a change to the architect and asked only that the journey
move live within 2 seconds (`trail/architecture/cycle-1.md` § 2.5).

## D-4 — The scene and its motion are drawn in the page, with CSS and the Web Animations API

**Status:** Accepted

**Decision:** the web surface draws the scene, its depth and its motion as page elements, with CSS 3D
transforms, CSS animations and the Web Animations API. It uses no WebGL canvas and no 3D engine.
Recorded as ADR-0006.

**Basis:** the approved look's reference screens are plain HTML and CSS
(`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md` § *What is in this folder*),
but they are pictures, "not code to ship" (same file). A WebGL scene is a defensible other answer for
an app the owner wants to look "the craziest". Confirmed by the owner, `trail/architecture/cycle-1.md`
§ 2.6.

## D-5 — The web surface is TypeScript with no component framework

**Status:** Accepted

**Decision:** the web surface is written in TypeScript, built with the TypeScript packet's toolchain,
and uses no component framework. Recorded as ADR-0007.

**Basis:** the brief says "a web surface" and names no language or framework (the brief § *The app is
a Rust core with a web surface in a Tauri shell*). React and Svelte are defensible other answers. The
owner left the choice to the architect (`trail/architecture/cycle-1.md` § 2.7).

## D-6 — Two Rust crates and one web package

**Status:** Accepted

**Decision:** the code is a Cargo workspace of two crates, `ka-desk-core` and `ka-desk-app`, under
`products/ka-desk/crates/`, and one web package under `products/ka-desk/web/`. Recorded as ADR-0008.

**Basis:** ka-desk has no SDD whose parts would yield modules. The split follows the four layers
`<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers* offers, in the Rust packet's form
(`<CORE>/doctrine/engineering/languages/rust/conventions.md`, the bullet on the four layers;
`languages/rust/layout.md` § *A multi-crate product*). One crate, or one crate per layer, are
defensible other answers. The owner left the choice to the architect (`trail/architecture/cycle-1.md`
§ 2.8).

**Revised:** the split is unchanged. ADR-0008 now names three more adapters, for the three new kinds of
machine access the FDR's version 8 brings: finding an instance's core, looking for the tools KensaiApp
needs, and reading the owner's login shell's `PATH` (D-9).

## D-7 — End-to-end tests and Behave scenarios reach the real core through a bridge built only for tests

**Status:** Accepted

**Decision:** a test build of ka-desk serves the built web surface to a browser on the loopback
address, with a bridge that carries the surface's commands to the real core. The end-to-end tests and
the Behave scenarios drive that page in a browser. The bridge is compiled only into the test build,
and a release build holds no listening socket. Recorded as ADR-0009.

**Basis:** on macOS, Tauri's own WebDriver route does not reach the app's window, because Apple ships
no WebDriver for the system web view (`https://v2.tauri.app/develop/tests/webdriver/`, read
2026-11-24). The Behave starter's browser way in drives a page in headless Chromium
(`<CORE>/templates/behave-starter/README.md` § *The three ways in*). Driving the real window through
a WebDriver server embedded in the app is a defensible other answer. The owner left the choice to the
architect (`trail/architecture/cycle-1.md` § 2.9).

## D-8 — A critical dependency advisory is answered by the security step of every change

**Status:** Accepted

**Decision:** the security step that every change runs screens ka-desk's dependencies. A critical
advisory that reaches ka-desk is fixed. One that ka-desk does not reach is recorded as an exception
in the advisory exception record, under the security step's stated default window, with a row in the
instance's upkeep register, so each exception is scheduled. The NFDR names no window of its own.
Realized as `nfdr.md` QC-23.

**Basis:** the owner's answer, in their words: "the security step on every change screens the
dependencies. A critical advisory is fixed, or, where ka-desk does not reach it, recorded as an
exception with the security step's stated default deadline and a row in the upkeep register, so each
exception is scheduled. The NFDR names no deadline of its own." (`trail/architecture/cycle-1.md`
§ 2.10, the owner's answer.)

**Revised:** the first round proposed a release audit that blocks the next release, with no window in
days. The owner overrode it with the answer above.

## D-9 — ka-desk takes the `PATH` of the owner's login shell, once, when it opens

**Status:** Accepted

**Decision:** when ka-desk opens, the `login_environment` adapter runs the owner's login shell once, as
a login and interactive shell, with a time limit, and takes only `PATH` from it. ka-desk looks for the
tools KensaiApp needs on that `PATH` (`nfdr.md` QC-44), and starts each journey server with it. Where
the shell fails or runs past its limit, ka-desk uses the `PATH` it was opened with, and writes one log
line. Realized as `nfdr.md` QC-43.

**Basis:** decided by the Principal Architect. ka-desk now opens from its icon (`fdr.md` R-72), and an
app opened from Finder or the Dock does not get the `PATH` the owner's shell files set
(`https://v1.tauri.app/v1/guides/building/macos`, read 2026-11-25). The journey server's start line
needs uv (`<CORE>/tools/locked_python.sh`, its usage section), and uv, Claude Code and often git sit in
folders only the shell files add. With the inherited `PATH`, ka-desk would name a tool as missing that
the owner's terminal finds, and no journey server would start. Searching a fixed list of folders
was the other answer, and it fails for any tool installed elsewhere. Asking the owner for the
`PATH` would put a technical question to them that the shell already answers. Taking only `PATH`, and
none of the shell's other variables, keeps any secret a shell file exports out of ka-desk.

## D-10 — Failures and actions are written to the macOS system log

**Status:** Accepted

**Decision:** the `logger` adapter writes each failure line and each action line to the macOS unified
system log, under ka-desk's bundle identifier, where Console shows it. It also writes the same line
to standard error, for a run started from a terminal while ka-desk is being built. ka-desk writes no
log file of its own. Realized as `nfdr.md` QC-36 and QC-37.

**Basis:** decided by the Principal Architect. The first round sent these lines to standard error,
because ka-desk was started from a terminal. ka-desk now opens from its icon and no step of using it
uses a terminal (`fdr.md` R-72, R-73), so standard error reaches no one. `fdr.md` R-13 lets ka-desk
keep only its list of instances and the project open last, so a log file of its own is ruled out. The
system log is kept and pruned by macOS, not by ka-desk, and is where a Mac app's failures are read.

## D-11 — The installer is a universal disk image, signed ad hoc, with no updater

**Status:** Accepted

**Decision:** a release of ka-desk is one disk image (`.dmg`) made by Tauri's bundler from a release
build. The app inside is a universal macOS binary, for Apple silicon and Intel Macs. It is signed ad
hoc, with no signing identity and no notarization. No updater is built in. Realized as `nfdr.md`
QC-40.

**Basis:** decided by the Principal Architect, within the owner's answers. The installer carries no
paid signing identity (`fdr.md` PD-10), and ka-desk never looks for a new version of itself (R-74;
OOS-12). macOS runs native code for Apple silicon only when it carries a signature, and an ad-hoc
signature costs nothing and needs no account. A disk image is the form a Mac app is installed from,
and Tauri's bundler makes it. A universal binary costs only build time and download size, and it
lets the installer run on any Mac the owner has. Building for Apple silicon alone was the other
answer, and it would leave an Intel Mac with an installer that does not open.
