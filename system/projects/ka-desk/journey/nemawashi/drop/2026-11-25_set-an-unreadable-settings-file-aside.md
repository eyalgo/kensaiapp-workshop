# 根回し Nemawashi seed — set an unreadable settings file aside and say where it went

## What it is

A settings file that is there but cannot be read would be lost or would stop ka-desk from starting. After this seed, ka-desk starts as on first use. It moves the unreadable file to a new name beside it, with its contents unchanged, and never overwrites that file or one set aside earlier. The first screen says the saved list of instances could not be read. It shows the path where the old file now is, with a control that copies it.

Serves the Way `show-it-real`: when something goes wrong, the owner is told what and where.

## Source

Cut from `products/ka-desk/docs/fdr.md` R-76 to R-78 ("must set that unreadable file aside with its contents unchanged"), R-53, and `products/ka-desk/docs/nfdr.md` QC-29 and QC-36. The owner's answer is in `products/ka-desk/docs/trail/fdr/cycle-3.md` § 3.2.

## Stations — dynamic checklist

- [ ] set-aside — `settings_file` moves an unreadable file to a name no file holds yet; a test sets a damaged file aside twice and asserts both copies are byte for byte what they were (R-76, R-77, QC-29)
- [ ] say-it-on-screen — the screen says the saved list could not be read and shows the new path with a control that copies it; the failure writes its one log line (R-78, R-53, QC-36)

## Relation to existing work

Needs the settings file of `ka-desk · nemawashi · 2026-11-25_add-the-first-instance-and-keep-the-list`.

## Out (later / elsewhere)

A settings file that is simply missing. That is first use, and the seed above holds it.
