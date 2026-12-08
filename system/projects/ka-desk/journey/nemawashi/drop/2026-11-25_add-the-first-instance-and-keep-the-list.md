# 根回し Nemawashi seed — add the first instance by its folder and keep the list

## What it is

ka-desk has no list of instances and keeps nothing between runs. An instance is a folder that holds a KensaiApp journey. Its core is the set of KensaiApp's shared tools and rules it reads: a host holds its own, and a satellite names one on the `CORE=` line of its `.env` file. After this seed, the first start shows an empty list, an offer to add an instance by choosing its folder, and a pointer to `https://github.com/eyalgo/kensaiapp` as the place to get KensaiApp. When the owner chooses a folder, ka-desk finds the instance's core from the instance, starts that core's journey server, and lists the instance once the server accepts the folder. The list is kept in one settings file and is back at the next start. The owner can remove an instance. One that is gone, or not accepted, stays listed and marked as missing.

Serves the Way `show-it-real`: the list is the owner's real instances, found as KensaiApp itself finds them.

## Source

Cut from `products/ka-desk/docs/fdr.md` R-4, R-5, R-6, R-9 to R-14, R-79, R-80 and R-89, and `fdr_decisions.md` D-1 ("accepts it as an instance root"). Also `products/ka-desk/docs/nfdr.md` QC-17, QC-21, QC-29, QC-39 and QC-41 ("the first that is there is used"), and `products/ka-desk/docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`. The owner said on 2026-11-25, in conversation, that the first slice ends with adding the first instance.

Checked 2026-11-25 against `<CORE>/tools/kensaiapp_journey/server.py`, its tool entries: no tool lists an instance's projects, so each listed instance carries the note of R-6. I found no tool that answers "is this folder an instance root" by name. D-1 says the server states its own test, so the second station reads which call carries it and names it in its report.

## Stations — dynamic checklist

- [ ] settings-and-first-use — the window opens on first use: empty list, the offer to add by folder chooser, the repository pointer; `settings_file` keeps the list and nothing else, and deleting it returns to first use (R-4, R-89, R-13, R-14, QC-29)
- [ ] core-found-from-instance — `instance_core` finds a core in QC-41's order and reads `CORE=` as KensaiApp does; `journey_server` starts one server per core with the `PATH` of `ka-desk · nemawashi · 2026-11-25_say-what-is-missing-before-anything-else`, parses every answer against its declared shape, and lists only the tools the server listed (R-79, R-80, QC-39, QC-17, QC-21)
- [ ] listed-removed-missing — an accepted instance is listed with the note that its projects cannot be listed yet; removing it changes nothing in its folder; a folder that is gone or not accepted stays listed as missing until removed (R-5, R-6, R-9 to R-12)

## Relation to existing work

`ka-desk · nemawashi · 2026-11-25_say-what-is-missing-before-anything-else` makes `login_environment`; whichever lands first makes it. `ka-desk · nemawashi · 2026-11-25_find-a-core-the-owner-names` and `ka-desk · nemawashi · 2026-11-25_set-an-unreadable-settings-file-aside` both need the settings file this seed makes.

## Out (later / elsewhere)

Asking the owner for a core when none is found, and an unreadable settings file, each have their own seed above. Opening a project, the project list, "open on the last project" and the project view (R-2, R-3, R-7, R-8) are not cut yet.
