# ka-desk

ka-desk is the app a KensaiApp owner runs their projects from. It opens one project at a time and
shows, live, what waits on you, what is running, where the project stands and what comes next. You
make every journey move from that screen, and the role that owns each move carries it out.

It is a macOS app in a window of its own, installed from an installer and opened from its icon. It
reaches KensaiApp only through KensaiApp's journey server, and it never writes inside a journey
folder.

## Status

ka-desk is defined, and it is being built one workflow at a time. Its definition and foundation
documents are settled. The first workflow is under way: it shows the approved look, with one real
project read live. Asking the PM to pick a seed and seeing what was picked comes after it, once the
app is installed from a checked disk image. ka-desk is not ready to use yet.

ka-desk is done when every bar in the product requirements document's § Success Metrics passes. Until
KensaiApp's journey server gives everything that document's § Gates & External Dependencies names,
some parts of the screen and some moves are not offered.

## How it is built

- **A Rust core** — `crates/ka-desk-core` holds every rule the screen follows, and reaches nothing on
  the computer itself.
- **A Rust app** — `crates/ka-desk-app` runs the Tauri window and the journey servers, and owns the
  settings file and everything else that reaches the computer.
- **A TypeScript surface** — `web/` draws the view the core sends, with no component framework, and
  runs every animation in CSS.

The Rust crates are one Cargo workspace at this folder's root.

## The documents

Everything ka-desk is and does is written down in `docs/`:

| Document | What it says |
|---|---|
| `docs/PRD.md` | What ka-desk is for, and when it is done |
| `docs/SRS.md` | What it must do, requirement by requirement |
| `docs/UXD.md`, `docs/DESIGN.md`, `docs/CONTENT.md` | How it works for you, how it looks, and how it speaks |
| `docs/SDD.md` | How it is built, and the order the work is cut in |
| `docs/fdr.md` | Its behaviour, rule by rule |
| `docs/adr/` | The architecture decisions |
| `docs/nfdr.md` | The quality obligations every change is checked against |
