# Self-answer report — SDD

## Header

- **Companion:** products/tracker18/docs/SDD_open_issues.md
- **Document:** products/tracker18/docs/SDD.md, version 6
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:** None. Every claim the one answer rests on is inside this repository or the shared core it reads: the SDD, the NFDR, the sealed unit's design, the language packets, the SDD template, the card and the product tree. No vendor page or outside reference bears on where a folder sits or which packet governs a file.

## Items worked

### 5.1 — § 3's units frame does not place `images/`, and the card's `Languages:` line names no shell

- **Bucket:** 5. Raised from downstream — an item from a seat that did not write the SDD
- **Verdict:** answered
- **Why:** **`images/` sits at the product root outside both units, with no unit row, and the card's `Languages:` line gains `Shell`.** Decided from scratch: the item carries no draft, only the two forms the fold could take, and it cites its occurrence, so it is taken rather than parked.

  1. **Check 1 — whose it is.** The item carries `Seat: cto`, and the three tests agree. Where the edit lands: `SDD.md` § 3, *The units*, which is the CTO's by § *Who decides what* (`SDD.md` line 82). What it commits: this document's agreement with the product tree and the card, and nothing that binds a person, an outside party or a risk. Grounds I cannot see: none. The second half of the item, whether the card names `Shell`, is still this seat's to answer: § 3 already states what the card must read (RN-6, "the units table states the design fact, and the card lists the languages"), the card is then written by `product-card`, and the item says so itself ("Writing the card itself is `product-card`'s"). One question with a wide consequence, not two seats, so the item does not split.

  2. **Check 2 — the question.** Right question, answerable, and the two halves are answered together.
     *Where `images/` sits.* The frame paragraph (`SDD.md` lines 244 to 254) says what the root unit's frame places. The frame is the Python packet's layout for a package root, and what it places is what the Python skeleton tree holds: `main.py`, `errors.py`, `pyproject.toml`, `tests/`, a `README.md` and a `.gitignore` (`<CORE>/templates/skeleton-templates/python/`, listed 2026-11-21). A folder of two Dockerfiles and one bash script is not in that layout, so "the root unit's frame places `images/`" would be false of the frame. The other form the item offers is the true one: `images/` sits outside both units, as NFDR QC-1 says of `.behave/` ("outside both units, and no part of the tracker", `nfdr.md` lines 57 to 67), and as the Architect placed it, kind (e), "no part in `docs/SDD.md` § 3 owns building the suite's images" (`system/projects/tracker18/journey/tobiishi/trail/2026-11-20_browser-images/change_design.md` § Architect Review Notes, *Placement*). It holds no Python module (`find products/tracker18/images -type f` → `build.sh`, `chrome/Dockerfile`, `firefox/Dockerfile`), so the root listing test of QC-1, which reads Python parts (`tests/architecture/test_shapes.py` line 135), passes as it stands, and the seal's green run shows it did. No unit row: the units table is "one row per distinct value in `Lives in`" (`SDD.md` line 237; the template's same rule), and no part lives in `images/`. Making the image build a seventh part would move QC-1's "six parts", ADR-0002 and the root listing test, a design change nothing asked for.
     *Whether the card names `Shell`.* Yes. The card's `Languages:` line is step 1 of the resolution chain and stops it on a managed project (`<CORE>/doctrine/engineering/languages/README.md` § The resolution chain). A polyglot product "resolves every declared language's packet and applies each one per task, by the extensions of the files that task touches" (§ Conflict and polyglot), so under `Python, JavaScript` a `.sh` file is governed by no declared packet and falls to the floor unless a run diverges by hand. The one run that has touched it did exactly that and logged it: "the shell packet is resolved for this one file and binds its form", a "packet divergence, logged" (the same `change_design.md`, § Architect Review Notes, *Shell*). The registry has a `Shell` row for `.sh` (`languages/README.md` § The language registry), the card's own comment spells `Shell` as an example value (`system/projects/tracker18/project.md`, the `Languages:` comment), and `product-card`'s prompt says it in so many words: "a build harness written in shell is a third" language to declare, and "a language left off this line is invisible to everything downstream" (`<CORE>/../skills/interactive-product/.claude/skills/product-card/prompts/rich.md` § `Languages:`). The SDD's current sentence, that the card "must read `Python, JavaScript` for the units table and the card to agree", states a one-way rule: every language the units table names is on the card (`sdd_template.md` § 3, "a language here that the card does not declare is an error"). The card may name a language no unit row carries, and `Shell` is that case: a packet governing one file in a folder that is no unit. So § 3 says the card reads `Python, JavaScript, Shell`, with no third row.

  3. **Check 3 — what is settled.** The NFDR's sibling item, `architecture_open_issues.md` § 3.1, drafts QC-1 to say the root holds `images/` "outside both units and no part of the tracker, as it says of `.behave/`"; this answer says the same of the same folder, so the two records will agree. QC-1's "They form two units" stays true. ADR-0008 and § 4 RT-4 ask for the two definitions and the one build command, so the folder is there by design, and § 6 `first-board`'s artifact line leaves where it lives to the change design, which placed it. The Architect read the shell packet against the product's records and recorded one yielding: the packet's `testing.md` wants a shell file run by its suite, and NFDR QC-87 and the spec's CP-498 say the build is run by no test, so the records win (`languages/README.md` § Precedence). Naming `Shell` on the card does not reopen that: the precedence rule is the same whether the packet is reached by declaration or by divergence, and the record of the yielding is in the sealed unit. My own earlier answers this run: none.

  4. **Check 4 — the failure paths.** *Empty:* `images/` with no definition is `build.sh`'s own case, which exits 1 naming the folder; § 3 says nothing about it and need not. *Absent:* the shell packet ships no `layout.md`, which is why a shell unit would take `directory` for its Kind; here there is no unit row, so nothing is missing. The skeleton launcher, on an SDD with a units table, copies trees per unit language (`<CORE>/launchers/product-skeleton/launcher.sh`, the `scoped_units` branch at line 696), so a card language with no unit row places no frame, and the product is built in any case, which the never-overwrite guard respects. The gate tool: tracker18 has no CI, so its gates run on the owner's Mac whatever the card declares (`nfdr.md` § 8; `languages/README.md` § Gate environment defaults; `gate_suite.py` `OwnersMacCause.NO_CI`). *Stale:* the card's `Languages:` goes stale if the browsers ever stop coming from images and `images/` leaves the tree; a change moves it then, as a change moved it in. The frame paragraph's dated sentence, that the card read `<blank>` on 2026-11-17, is history and the fold may keep or drop it. *Concurrent:* the NFDR item and this one move on the same folder in two documents; both say outside both units, so the fold order does not matter. *Refused:* the card's `Test command:` runs no `bash -n`; the shell packet's parse gate is the packet's and the sealed unit ran it as a measured run (D11). Whether the card's command should add it is the card's, not § 3's, and I do not raise it: the suite that gates the product is pytest, and the packet's own quality gate names the suite as the one that carries the weight.

  5. **Where I was close to a different answer.** Close to placing `images/` in the root unit's frame, which is the item's first form and reads naturally beside `tests/`. What tipped it is that the frame is the packet's layout, and the layout does not place the folder; writing that it does would make the next reader look for a Dockerfile folder in the Python skeleton and find none. On `Shell`, the one argument against is `product-card`'s own caution that "over-declaring costs a product a frame for a language it does not have"; it does not bite here, because the skeleton places frames per unit row and the product is already built. If you read `Shell` as over-declaring anyway, override that one sentence of the fold and the placement stands.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd tracker18`
- **system/projects/tracker18/project.md** — `<CORE>/launchers/product-card/launcher.sh tracker18`
