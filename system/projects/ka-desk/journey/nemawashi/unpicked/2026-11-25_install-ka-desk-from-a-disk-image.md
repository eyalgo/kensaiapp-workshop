# 根回し Nemawashi seed — install ka-desk from a disk image and open it from its icon

## What it is

ka-desk has documents and no code today: `ls products/ka-desk` lists only `docs` (checked 2026-11-25). After this seed, a release build is one macOS disk image that an owner downloads from the workshop's GitHub releases and installs by hand. The owner then opens it from its icon, in a window of its own, with no terminal at any step. The first time it opens, macOS warns about an app from an unknown developer, and the owner lets it open once. The app never looks for a new version of itself and installs nothing else.

Serves the Way `show-it-real`: the installer sits on the public repository's releases page, so any reader can download the app that was built here.

## Source

Cut from `products/ka-desk/docs/fdr.md` R-1 ("a window of its own rather than in a browser tab"), R-71 to R-75, PD-8 to PD-10 and OOS-12. Also from `products/ka-desk/docs/nfdr.md` QC-40 ("one disk image (`.dmg`)", "universal macOS binary", "signed ad hoc", "no updater"), and `products/ka-desk/docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`. The owner said on 2026-11-25, in conversation, that ka-desk's first slice is the install and first-use path, not the journey view.

## Stations — dynamic checklist

- [ ] release-bundle — a release build makes the disk image with the settings QC-40 lists, and a test in `crates/ka-desk-app/tests/` reads the Tauri configuration and the manifest to assert them
- [ ] opens-from-its-icon — the owner installs the image on a Mac and opens the app from its icon after the one first-open warning, with no terminal (R-71 to R-73, PD-10); no automated layer can check this, so the owner reads it
- [ ] on-the-releases-page — the image is attached to a release on the workshop's GitHub releases (R-71, PD-8); that publishes to a public page, so the owner says when

## Relation to existing work

Needs the product skeleton, which `<CORE>/launchers/product-skeleton/launcher.sh` builds and no seed carries. The skeleton does not exist yet (see the cut's report).

## Out (later / elsewhere)

What the window shows beyond what the skeleton draws, Windows and Linux (OOS-14), notarization, an updater (OOS-12), and installing KensaiApp or its tools (OOS-13).
