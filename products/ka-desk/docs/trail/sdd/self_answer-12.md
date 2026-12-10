# Self-answer report — ka-desk software design document

This report records one stand-in round on the software design document's open-issues companion. The companion held one item, § 5.1, raised by the PM on 2026-12-10 from the walk of `look-and-read`, asking which part of the design owns the scene drawn behind the project view. This run answered it in the CTO's seat: the static scene is `view-renderer`'s and the scene's motion is `motion-controller`'s, confirming the item's own reading with three additions. While reading the SDD whole, the run found its citations into the NFDR stale, because the NFDR moved to version 10, and raised that as one new item, § 2.1, for the next round. Nothing was left for the owner and no companion was opened elsewhere. The producing skill is owed its fold.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-10
- **Sources re-read:** None. Every claim the answer rests on sits in this repository or in the shared core on this machine: the product's code, its NFDR, its ADRs, its UXD and its SRS. No answer rested on a vendor's or a platform's published statement.
- **Inputs read:** the companion, whole · SDD Settled (9), whole · NFDR Settled (10): QC-4, QC-8, QC-9, QC-13, and the lines the SDD cites · ADR-0006 and ADR-0004, whole; ADR-0008 line 33 · UXD UX-S14, UX-I7, UX-I16, UX-A12, UX-A13 · SRS § 3.10, FR-56 to FR-66 · the product's `web/src/view/scene.ts`, `web/src/style.css` lines 371–486, `web/src/bridge/port.ts` lines 90–101, `web/tests/architecture/imports.test.ts` and `surface-reach.test.ts`, `crates/ka-desk-core/src/domain/scene.rs` · `ls products/ka-desk/web/src` (no `motion/`) · the sealed unit's `change_design.md` (`ka-desk · tobiishi · 2026-12-10_draw-the-scene-and-the-turned-columns`, in the trail), its placement entries · the PM's refine report that raised the item, and the open station `2026-12-08_look-and-read` · `trail/sdd/self_answer-11.md`.
- **Liveness:** Checked 2026-12-10: the companion's header names `SDD.md`, a bare filename, and that file sits beside it in `products/ka-desk/docs/`.
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling. The directory held reports numbered 1 to 11 on 2026-12-10, so this run takes 12.
- **Scope:** No item list was supplied, so every open item was eligible. The companion held one item, 5.1, and §§ 1–4 each read "None". No slot was already filled.

## Items worked

### 5.1 — § 3 gives `motion-controller` the "CSS scene", but the scene's static drawing now sits with `view-renderer`

- **Bucket:** 5. Raised from downstream — an item from a seat that did not write the SDD
- **Verdict:** confirmed with addition
- **Why:** The item sits under *Raised from downstream* and carries no slot but **Answer**, yet its last field offers "one reading" of the two rows. That reading is a lean, so this run weighed it as a draft, as the prompt's § The two buckets asks, and confirms it with three additions. The item corrects a statement the code contradicts and cites where it occurs (`web/src/view/scene.ts`, `web/src/style.css`), so it does not widen the document and "not until it occurs" does not apply.

  *Check 1 — whose.* The change lands in SDD § 3, *The parts*, which the lane table gives the CTO, and the item carries `Seat: cto`. The answer binds the document's agreement with the code and nothing else: no person, no money, no risk the owner carries. No unseeable ground can be named. So it is this seat's, in the owner's stead, and the slot is written.

  *Check 2 — does the reasoning hold.* Every fact the item states was checked and holds. SDD line 116 gives `motion-controller` "CSS scene" and forbids it "Journey state"; line 115 gives `view-renderer` "keyed DOM updates, semantic controls, layers, focus and screen-reader announcements". The scene is a view record built in the core from the held readings (`crates/ka-desk-core/src/domain/scene.rs`; `web/src/bridge/port.ts` lines 90–101), and its stones, gates and posts stand for journey facts. NFDR QC-9 lets `web/src/motion/` import nothing of the product but `web/src/logger.ts`, and `imports.test.ts` enforces it, so that part cannot read the record. NFDR QC-8 lets `web/src/view/` import the bridge's types, so that part can. The product draws the static scene in `web/src/view/scene.ts`, styled by `style.css` lines 371–486, and `web/src/motion/` does not exist yet. The sealed unit's design placed it there on the same reasoning (`change_design.md`, § the placement entries). The conclusion is right and the argument carries it.

  *The three additions.* First, the scene's turn toward the pointer is motion, not drawing: UXD UX-I16 says it stops when motion is paused. It is named in the `motion-controller` row so the next unit, which brings motion, does not place it in the view. Second, `view-renderer`'s *Must not own* gains "starting an animation": NFDR QC-13 and ADR-0006 put every animation under the one motion module, and `surface-reach.test.ts` already refuses `animate(` outside it. Without this clause the two rows would share the scene with no fence between them, which § 3's own rule calls an open question in the shape of an answer. Third, the static scene must stand with every animation stopped (UXD UX-I16; SRS FR-58), so the thing pause switches off cannot be the thing that draws it. That is a reason the item did not give, and a later reader needs it.

  *Check 3 — the settled record.* ADR-0006 decides the scene is drawn as page elements with CSS and that every animation runs under one motion module; it names no part, so nothing in it moves. ADR-0008 line 33 says `src/view/` draws the core's view and `src/motion/` runs every animation, which is this answer. ADR-0004 keeps every rule in the core and the surface drawing, which the record-from-core shape satisfies. The seam row `view-renderer` ↔ `motion-controller` already gives the renderer "content" and the motion controller "effect lifecycle", so the row that was wrong is the parts row alone and the seam row stands. RN-1's promise that no scene decision is reopened holds: no ADR moves. The open architecture companion's § 3.1 asks whether NFDR QC-8 is an open or a closed list; both readings let the view import the bridge's types, so this answer does not turn on it.

  *Check 4 — the failure paths.* Empty: a scene with no objects draws sky, horizon and water and hides the path (UXD UX-S14), all static, all the renderer's. Absent or old reading: the scene stays as last drawn, from the record the core sends; ownership does not change. Refused (pause or reduced motion): the static scene stays and every effect stops, which the split makes possible by construction. Stale: when motion arrives and an effect needs a journey fact, such as which stone waits (UX-I7), the renderer marks it on the element and the motion module reads the mark, never the record; the seam row's "semantic transitions" carries that. Concurrent: `scene.ts` updates by key and removes what the next scene lacks, so two readings in a row cannot leave a stale object.

  Nothing tipped toward another verdict. Had the item proposed moving the static drawing into `motion-controller`, it would have been overridden on QC-9 alone.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.1 — The SDD's citations into `nfdr.md`, and its claim that they follow NFDR version 9, are stale since the NFDR moved to version 10

- **What the document is owed:** Its Version line and Inputs line read NFDR version 10, and every `products/ka-desk/docs/nfdr.md:L…` citation is refreshed to version 10's lines, with a Review Note recording the refresh as RN-22 did for version 9.
- **Why it is worth a cycle:** The prompt's first ground, *a fact in it is now false*. Measured 2026-12-10: `nfdr.md` line 5 reads version 10, which inserted QC-47 at lines 129–145 and moved every entry after it. The SDD cites QC-3 at L66 (now line 68), QC-21 at L241 (now 265), QC-39 at L472 (now 496), QC-45 at L536–L553 (now from 560), § 9 at L565–L617 (now from 589), and the launcher-attribution log entry at L442 (now 800). Its Version line says "Citations follow ADR-0010 and NFDR version 9" and its Inputs line "NFDR Settled (9)". What each cited entry says is unchanged, so no design statement moves; the pointers do, and a reader following any of them lands on the wrong entry. The fold this round already owes can carry the refresh, so the cycle costs no extra run. The item sits in *Choices to confirm*, with its slot at its placeholder, as the skill fixes for a raised item.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd ka-desk`
