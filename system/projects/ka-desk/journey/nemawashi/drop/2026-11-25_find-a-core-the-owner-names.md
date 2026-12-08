# 根回し Nemawashi seed — ask the owner for an instance's core only when none is found

## What it is

Without this seed, an instance whose core ka-desk cannot find is stuck. After it, the screen asks the owner to choose the folder of that instance's core, only when the instance holds none, names none that is there, and has no chosen folder kept. A folder is used only when it is an absolute path to a directory holding `tools/locked_python.sh` and `tools/kensaiapp_journey/__main__.py`. Any other folder is refused, and the screen says so and asks again. A chosen folder is kept with its instance and used on later runs without asking. A core found from the instance always wins over a kept folder. A kept folder that is gone or unusable makes the screen ask again, and the new choice replaces the old.

Serves the Way `show-it-real`: ka-desk asks only what it cannot read from the machine.

## Source

Cut from `products/ka-desk/docs/fdr.md` R-81 to R-83 and R-94 to R-96, and `fdr_decisions.md` D-11, D-14 and D-15. Also `products/ka-desk/docs/nfdr.md` QC-21, QC-26, QC-29 and QC-41 ("else the core folder the owner chose for it").

## Stations — dynamic checklist

- [ ] ask-and-check — the page's command to choose an instance's core folder, the folder check of QC-21, and the refusal with ask-again (R-81, R-83, QC-26)
- [ ] keep-and-reuse — the chosen folder kept with its instance in the settings file and used without asking; a core found by R-79 wins; a gone or unusable kept folder asks again, and the new choice replaces it (R-82, R-94 to R-96, QC-29)

## Relation to existing work

Needs the settings file, the instance list and `instance_core` of `ka-desk · nemawashi · 2026-11-25_add-the-first-instance-and-keep-the-list`.

## Out (later / elsewhere)

Finding a core from the instance (the seed above), and an unreadable settings file, which also carries a kept core folder away (`products/ka-desk/docs/fdr.md` RN-16).
