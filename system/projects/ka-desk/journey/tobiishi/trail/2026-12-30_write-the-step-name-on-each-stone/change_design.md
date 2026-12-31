# Change Design — write the step name on each stone

**Date:** 2026-12-30
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the plain step words on each stone of the project screen's scene, and the *Running now* line that names a lone running audit's run
**Needs a plan:** yes — the words are made in the core, carried to the page, drawn, styled and laid out, and the two documents follow, in an order the tests need across two crates' worth of Rust, the web package and the docs.
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` opened; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` opened
**Planned by:** ad-hoc-plan — stub design; development-design did not run on this change.

---

## 1. Change Summary

The core's `project-view` part gains one rule, the stone's plain words (CP-700 to CP-702), and gives them on every stone's scene object in a new field, `words`, beside `name`. *Running now* names a lone running audit's run (CP-711). The web `surface-bridge` type gains the field, and the `view-renderer` part draws it as a text element inside each stone, styles it upright and lifted, white on done and blue on running, and lays the stones out larger, in rows of about three, so every stone's words can be read whole. `docs/DESIGN.md` and `docs/CONTENT.md` are brought into line. No module is added.

---

## 2. Blast Radius

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` — `project-view` (`src/domain/scene/`, `src/domain/view/`, `src/domain/project_screen/`, `src/domain/words.rs`) | Modified | The stone words rule (new child file of `scene`); `SceneObject` gains `words`; `running_stones` fills it from the step and its entry's run; the panel's step lines name a lone running audit's run |
| `crates/ka-desk-core` — unit frame (`tests/architecture/core-public-items.txt`) | Modified | The public-items list follows `SceneObject`'s new field |
| `web` — `surface-bridge` (`src/bridge/port.ts`) | Modified | `SceneObject` gains `words?: string` |
| `web` — `view-renderer` (`src/view/scene.ts`, `src/view/scene-place.ts`, `src/style.css`) | Modified | Each stone carries a words element; its look; the stones' size and places |
| `docs/DESIGN.md`, `docs/CONTENT.md` | Modified | The plate sentences, the stones' size and path, and one stated exception for a stone's words |

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/scene/stone_words.rs` | Makes a stone's plain words from its step and run — new | 400 (new) |
| `project-view` | `crates/ka-desk-core/src/domain/scene/stone_words/tests.rs` | Holds the stone words rule's unit tests — new | 800 (new) |
| `project-view` | `crates/ka-desk-core/src/domain/scene.rs` | Builds the scene's objects from the held readings | 400 (96 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/scene/tests.rs` | Holds the scene's tests | 800 (477 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/scene/moves/tests.rs` | Holds which stone moves | 800 (189 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/view/project.rs` | Declares the project view's records | 400 (198 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/view/tests.rs` | Holds the view records' tests | 800 (687 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/words.rs` | Holds every word the core shows | 400 (308 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/running.rs` | Draws *Running now* | 400 (259 at base) |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` | Holds *Running now*'s tests | 800 (499 at base) |
| unit frame | `crates/ka-desk-core/tests/architecture/core-public-items.txt` | Lists the crate's public items | no budget (text) |
| `surface-bridge` | `web/src/bridge/port.ts` | Declares the view's types | 400 (228 at base) |
| `view-renderer` | `web/src/view/scene.ts` | Draws the scene's objects | 400 (193 at base) |
| `view-renderer` | `web/src/view/scene-place.ts` | Gives each object its place on the water plane | 400 (92 at base) |
| `view-renderer` | `web/src/style.css` | Draws every element's look | no budget (CSS) |
| `view-renderer` | `web/tests/ui/support/fixtures.ts` | Builds the view fixtures the UI tests share | 800 (232 at base) |
| `view-renderer` | `web/tests/ui/support/scene.ts` | Shares the scene tests' reads and paths | 800 (77 at base) |
| `view-renderer` | `web/tests/ui/scene.test.ts` | Holds what the scene draws in the page | 800 (568 at base) |
| `view-renderer` | `web/tests/ui/reflow-and-contrast.test.ts` | Holds reflow and the ground behind every text | 800 (320 at base) |
| `view-renderer` | `web/tests/ui/move.test.ts` | Holds a stone's one movement | 800 (341 at base) |
| `view-renderer` | `web/tests/ui/scene-look.test.ts` | Holds the scene's look | 800 (490 at base) |
| `view-renderer` | `web/tests/ui/scene-words.test.ts` | Holds that every stone's words can be read whole — new | 800 (new) |
| `view-renderer` | `web/tests/unit/scene-place.test.ts` | Holds the place rule | 800 (108 at base) |
| — | `docs/DESIGN.md` | States the design language | no budget (Markdown) |
| — | `docs/CONTENT.md` | States the content standard | no budget (Markdown) |

---

## 3. Sub-jobs

### Sub-job A — the stone words rule (`project-view`)
**Scope:** a function from a step name and an optional run to the stone's plain words, by CP-700 to CP-702, with the audit step's name and run prefix held beside it, and the word "Audit" in `words.rs`.
**Exposes:** `stone_words(step: &str, run: Option<&str>) -> String`, and the audit step's name, visible inside `crate::domain`.
**Depends on:** none

### Sub-job B — the words on the scene object (`project-view`, unit frame)
**Scope:** `SceneObject.words: Option<String>`, skipped in JSON when absent; `running_stones` sets it from `stone_words(step.name, entry.run)`; gates and posts leave it absent; every literal that builds a `SceneObject`, the documented example and the public-items list follow.
**Exposes:** the view's `words` field on every stone.
**Depends on:** Sub-job A. Adding the field and filling every literal land together: the crate does not build between them.

### Sub-job C — the panel's lone audit run (`project-view`)
**Scope:** `step_lines` names the run of a running `audit` step even when it has one entry.
**Exposes:** nothing new.
**Depends on:** Sub-job A (the audit step's name).

### Sub-job D — the words in the page (`surface-bridge`, `view-renderer`)
**Scope:** `SceneObject.words?: string`; each stone holds one words element, a child of the stone, its text set from `words`, kept across redraws and removed with the stone.
**Depends on:** Sub-job B (the field's name and shape).

### Sub-job E — the words' look (`view-renderer`)
**Scope:** colour by stone state, upright and lifted off the stone's surface, the scene type, one line, painted over the stone's own ball.
**Depends on:** Sub-job D.

### Sub-job F — the arrangement, and its proof (`view-renderer`)
**Scope:** larger stones; stone places in rows of about three, slanted so each stands strictly farther; the readability proofs of CP-707 to CP-710 over the paths of CP-709, at least one read from painted pixels.
**Depends on:** Sub-jobs D and E. The places and their proofs land together: the arrangement has no other test that says it is right.

### Sub-job G — the two documents
**Scope:** CP-713 and CP-714.
**Depends on:** Sub-job F (the size the stones and words end at).

**Build sequence:**
```
Parallel start: Sub-job A
After A: Sub-job B, Sub-job C  [parallel]
After B: Sub-job D
After D: Sub-job E
After E: Sub-job F
After F: Sub-job G
```

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — the stone words rule | Map each character: a hyphen to a space, and the first character after a space or at the start through `char::to_uppercase`; then fall back to the input when the result is empty or all spaces. The audit case is a `strip_prefix` of `audit-development-` on the run, whose remainder goes through the same rule before "Audit" is filled in. |
| B — the words on the scene object | None |
| C — the panel's lone audit run | None |
| D — the words in the page | Make the words element a child of the stone, so the stone's movement and its removal carry it with no code of their own; set it through `textContent`; give it no `data-scene-object` and no `data-scene-for`, so the readers that list the scene's objects do not count it. |
| E — the words' look | Turn the words back to face the viewer as the ball is turned (`rotateX(-64deg)`), but first translate them along the plane's normal (`translateZ`) by at least half their height, so their lower half stands above the stone's surface and does not sink. |
| F — the arrangement, and its proof | Place stones by position into rows of three across the plane's width, with each next position a small step farther than the one before even inside a row, and size the stone so its words' on-screen box lies inside its on-screen ellipse at every depth. The painted proof screenshots the scene element (as `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps` does), and checks that the words' colour appears in the lower part of each words box; a sunken half paints the stone's colour there instead. Prove it fails by drawing one stone's words without the lift. |
| G — the two documents | None |

---

## 5. Test Additions

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `crates/ka-desk-core/src/domain/scene/stone_words/tests.rs` | 1 Unit | none | Every example of CP-700 to CP-702 and the locked edges |
| B | `crates/ka-desk-core/src/domain/scene/tests.rs`, `moves/tests.rs`, `view/tests.rs` | 1 Unit | none (the scene built from held readings, as the file's other tests are) | Each stone carries its words; gates and posts none; the JSON carries `words` beside `name` |
| C | `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` | 1 Unit | none | A lone running audit names its run; a lone running other step does not |
| D | `web/tests/ui/scene.test.ts`, `reflow-and-contrast.test.ts`, `move.test.ts` | 4 UI | none (the real renderer, mounted by `mountRenderer`) | Words element per stone; markup stays text; kept, renamed, removed; only plates and stone words inside the scene; rides the movement |
| E | `web/tests/ui/scene-look.test.ts` | 4 UI | none | White on done, blue on running, 4.5 to 1; upright and lifted; the scene type, one line; over its ball |
| F | `web/tests/ui/scene-words.test.ts`, `support/scene.ts`, `scene-look.test.ts`, `unit/scene-place.test.ts` | 4 UI and 1 Unit | none | 11px, inside its stone, nothing overlaps, painted proof, at both windows, rest, hop top, lift and full turn, on CP-709's paths; the overlap test gives way to no overlap; the place contract |
| G | — | — | — | None: checked by reading |

---

## Testing the change from outside the code

- Each stone carries its plain step words, and a lone running audit's run is named in *Running now* — reached through the browser way in that `docs/nfdr.md` § 9 records (`**Behave way in:** browser`): a scenario opens a project whose change has done and running steps, and reads each stone's words and the panel's lines from the page drawn in the browser.

---

## Records this change makes false

None — read `docs/SDD.md` § 3 (the `project-view` and `view-renderer` rows), `docs/nfdr.md` § 1 and § 1.2, `docs/adr/` and `docs/fdr.md`; nothing in them goes false. `docs/DESIGN.md` and `docs/CONTENT.md`, which do, are edited by this change.

---

## Architect Review Notes

- **Placement:** the words rule is `project-view`'s, the part that owns "renderable view records" (`docs/SDD.md` § 3), as a child file of `domain/scene`, the way `scene/moves.rs` is. The page only draws the field (NFDR QC-2).
- **Field shape:** `words` is optional so a gate and a post carry none and their JSON is unchanged.
- **The two documents in this change:** the owner approved the `DESIGN.md` edit on 2026-12-30, and the `CONTENT.md` edit follows from the owner's words that the names be "not technical" (`change_request.md`, *Two documents change with it*).
