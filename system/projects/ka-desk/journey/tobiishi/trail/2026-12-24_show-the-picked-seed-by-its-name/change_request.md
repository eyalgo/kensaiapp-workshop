# Change request — 2026-12-24_show-the-picked-seed-by-its-name

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain
(`core/launchers/change/launcher.sh <project>` → `core/tools/chain_development.py`) carries
through the pipeline. Lives at `system/projects/<name>/journey/tobiishi/<key>/change_request.md` (`<key>` =
`<YYYY-MM-DD>_<slug>`). The PM writes this when opening the Tobiishi, through `tobiishi-open`; `development-specs`
reads it as the pipeline's first input — it does **not** coin the key or scan a queue. **No `Project:`
field** — the project is implied by which project's `journey/tobiishi/` this sits in.*

---

**Request:** Show the picked seed by its name in *Where the project stands*, not by its file name. The open station says the owner's remarks on the panels are still to be built, and that each one is read against S-1's approved look and `products/ka-desk/docs/DESIGN.md` before a unit takes it (`ka-desk · shukuba · 2026-12-08_look-and-read`, its 2026-12-24 notes). The owner's screenshot review (`system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md` lines 143 and 223–224) found the picked seed shown as `seed.md`. That breaks the product's documents: UXD UX-F3 and UX-S5 ask for "the seed's name" and "the seed being worked: its name, its path" (`products/ka-desk/docs/UXD.md` lines 195, 201 and 416).

Cause, on `main`: `seed_line` (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/stands.rs` lines 72–94) fills `words::PICKED_SEED`, "Picked seed: {seed file name}" (`domain/words.rs` line 240), with `file_name(path)` (lines 141–146), the last part of the path `read_journey` gives. A seed held as a folder is given as `<folder>/seed.md`, so every such seed reads "Picked seed: seed.md". A seed held as one file reads with its `.md` ending, for example "Picked seed: seed-a.md".

The rule the seed's name follows, worked out from the path as the server gives it:

1. Take the last part of the path that is not empty, as `file_name` does today.
2. If that part is exactly `seed.md` and a non-empty part comes before it, the name is that earlier part, the folder's name, as given.
3. Otherwise, if that part ends in `.md` and is longer than `.md`, the name is that part with the final `.md` removed.
4. Otherwise the name is that part, as given.

The name keeps every other character as the server gave it, with no change to case, spaces, punctuation or language (`products/ka-desk/docs/CONTENT.md` lines 126 and 268). The line's path is unchanged: it stays the full path the server gives, with its "Copy path" control (UX-I5). The words in `words.rs` keep their text and their names, so `PICKED_SEED`, `SEED_FILE_NAME` and `SEED_NO_NAME` are unchanged, and the committed public-item list (`products/ka-desk/crates/ka-desk-core/tests/architecture/core-public-items.txt`) does not change. A picked seed with no path keeps saying `words::SEED_NO_NAME`. The seed's stations, its count, the open stations and the scene are untouched. `scene.rs` reads only the seed's stations (line 55).

The cases that show it done, in `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/tests/stands.rs`:

- `/work/inst/journeys/tracker18/2026-12-08_open-a-project/seed.md` reads "Picked seed: 2026-12-08_open-a-project", and the line's path is that full path.
- `/work/inst/journeys/tracker18/seed-a.md`, the test's `SEED`, reads "Picked seed: seed-a". The two existing cases that expect "Picked seed: seed-a.md" (lines 71 and 157) change to "Picked seed: seed-a". The case at line 63 is renamed to say the seed is named from its path, with the `.md` ending dropped.
- A trailing slash is skipped: `/p/2026-12-08_one/seed.md/` reads "Picked seed: 2026-12-08_one".
- `seed.md` with no folder before it reads "Picked seed: seed.md".
- `/p/notes.txt` reads "Picked seed: notes.txt", and `/p/.md` reads "Picked seed: .md".
- `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `cargo test -p ka-desk-app --test architecture` and `cargo clippy --workspace --all-targets -- -D warnings` pass from `products/ka-desk`.

The `change_marks` tests that hold "Picked seed: seed-a.md" or "Picked seed: a.md" (`domain/change_marks/tests/stands_and_walked.rs` lines 12 and 66, `domain/change_marks/tests/header_and_ends.rs` line 216) build their lines by hand and do not go through `seed_line`. They stay as they are.

The other remarks, read against the documents and left out of this change, with the reason. Each one asks for something a product document rules against on purpose, so building it would mean changing that document first, which is not a change unit's to do:

- A short station card with the "Reached when" text shown only on request. UX-F3 says "ka-desk never shortens a reached-when on its own" (`UXD.md` line 202–203), and DESIGN says "There is no fixed height on a question, answer, reached-when or error" (`DESIGN.md` § Layout).
- A path that starts at the instance's root, or a "Copy path" control with no path printed. UX-I5 shows "the file's path in a monospaced line", and CONTENT says paths "must remain faithful to their source" (`CONTENT.md` lines 126 and 268).
- One line for every reading that cannot be shown yet. S-1 asks for "one line for each kind the server cannot give" (`products/ka-desk/docs/SDD.md` § 6).
- A long panel that stands unturned or scrolls inside itself, with the header kept still. DESIGN turns the columns 5 degrees at every wide width and flattens them only for a narrow window, zoom, enlarged text or a font fallback. It keeps "the header in the page layout" and allows the page to scroll vertically (`DESIGN.md` § Layout, § Elevation & Depth).
- A status that reads at a glance when the header says "State cannot be shown yet" and *Running now* says nothing is running. S-1 fixes the header's words to "Walk running" or "State cannot be shown yet", never "Resting".
- The trail band covering the near end of the path. The water plane already stops 200 pixels above the window's bottom, clear of the band (`products/ka-desk/web/src/style.css` line 528), since the eighth unit drew the approved scene.

What must not be weakened. Every name and path stays as the server gives it, apart from the name rule above. Nothing on the screen asks for a move or sends an answer, and the app writes no journey file. No project list is worked out from folders, and no state is judged from a folder's files. The rule reads only the path string `read_journey` gives and opens no file. What the server does not give is never shown as empty or as a guess: a seed with no path keeps saying its name cannot be shown. Every committed Behave scenario still passes through the test build at the close.

Not in this change, and still the station's own: the owner's real-Mac sign-off.

**Category:** bug   <!-- set by the PM; refactor only when Behaviour is preserving, feature only when it is changing -->
**Behaviour:** changing   <!-- set by the PM; changing if the FDR-level contract (the behaviours the suite pins, or for a product with no code what its documents state), any public name, or what one accepts or returns changes or is added to; touching nothing existing does not make a change preserving — and, for nfdr, if what an enforcement command reports changes: a check that gains a rule, a new check, or a new CI job is changing even where no product behaviour moves -->
**Lane:** small   <!-- set by the PM at open: small only when all six clauses of `<CORE>/doctrine/flow/development_flow.md` § The small lane hold together, medium only by the rule of `<CORE>/doctrine/flow/development_flow.md` § The medium lane, full otherwise; the chain reads the first word, and every value but small or medium walks the full lane -->
**Classified because:** UXD UX-F3 and UX-S5 ask for the seed's name, and the screen shows its file name, so a stated contract is broken and the category is `bug`. It is `changing` because the line the suite pins ("Picked seed: seed-a.md", `tests/stands.rs` lines 71 and 157) reads differently. Small because all six clauses hold: (1) the rule, its four steps and every case with its exact words are given; (2) nothing about what is built is left open, and the cause is named (`file_name` in `seed_line`); (3) every line cited was read on `main` at 5ae10f22; (4) no new module, layer or package, one function in one file and its tests; (5) no saved data or its format, no concurrency or timing, nothing of security; (6) UX-F3, UX-S5 and UX-I5 and CONTENT's names-and-paths rules are carried, and no public name changes, so QC-47's public-item list holds.
**Size:** fits — the whole change is one function in `stands.rs` and the cases in its test file: 2 files, none new, a few dozen lines. That is plainly no larger than one measured task. The smallest sealed ka-desk change, `ka-desk · tobiishi · 2026-12-24_keep-the-header-word-and-show-a-loss-at-once`, touched 20 files. The largest piece that must land whole is the name rule with its cases, which cannot be divided.

**Sealed:** 2026-12-24 — accepted; merged to `main` via `--no-ff`.
