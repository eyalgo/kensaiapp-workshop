# tracker18

This is tracker18, tracker17 rebuilt with a new look. It is the same small task tracker you run on your own machine and use in your browser, with the same features and the same rules. What changes is the surface: it is built on the tracker18 design system, with depth, 3D, motion and effects, so a developer can see what Claude design does with a whole working product. The words stay plain.

tracker18 is defined and not built yet. Its product definition is settled. None of the tracker's code has been written yet: the folder holds only the empty frame that code will be built in. It is done when you can use it on your own machine, easily, by yourself, and it passes the four bars its finish line names: it works, it is simple to set up, it is simple to read, and it shows the design. The finish line is `system/projects/tracker18/finish_line.md`.

The setup instructions are not here yet. They arrive in this file with the change that first lets the tracker start.

## What it is made of

- **Python** holds the tracker itself: the rules, the actions, the saved data, the pages it builds for the browser, and the start. It sits at the top of this directory, as tracker17's code does. tracker18 copies tracker17's code and imports nothing from it.
- **`web/surface/`** holds what the browser draws and moves: the design system's tokens, one stylesheet, one **JavaScript** file, and the three type families, shipped with their licences. The browser reads these files as they stand; nothing is built from them.

The tests use pytest, with Selenium driving the installed releases of Chrome, Edge, Firefox and, on a Mac, Safari. Behave scenarios describe the tracker's behaviour through the browser.

## Where the documents are

The product definition is in `docs/`:

- `docs/PRD.md` — what tracker18 is, who it is for, and what counts as done.
- `docs/SRS.md` — what it must do.
- `docs/UXD.md`, `docs/DESIGN.md` and `docs/CONTENT.md` — how it is used, how it looks and moves, and the words it shows.
- `docs/SDD.md` — how it is built.
- `docs/fdr.md` — its behaviour, which every change is built against.
- `docs/adr/` and `docs/nfdr.md` — the architecture decisions and the quality rules.

The record of how each change is made is in `system/projects/tracker18`.
