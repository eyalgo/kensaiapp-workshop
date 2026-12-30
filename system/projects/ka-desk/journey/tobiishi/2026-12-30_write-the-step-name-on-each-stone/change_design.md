# Change Design — write the step name on each stone

**Date:** 2026-12-30
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the step names written on the stones in the project screen's scene
**Needs a plan:** yes — the name's drawing, its look, the stones' size and places and the design document's words land in an order the tests need, across the scene code, its stylesheet and the design language.
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` opened; no Rust file is touched; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` and its concern files opened
**Planned by:** ad-hoc-plan — stub design; development-design did not run on this change.

---

## 1. Change Summary

Each stone of the scene gets a name element, a child of the stone, holding its step's name as plain text. It stands upright on the stone's centre in the scene type, white on a done stone and blue on a running one. The stones grow to hold their names and their places spread so nothing covers a name. One module is affected, the web package's `view-renderer` part (`web/src/view/` and the stylesheet), with the design language's three plate sentences brought into line. The core already gives every stone its name, so no Rust changes.

---

## 2. Blast Radius

| Module | Status | What changes |
|---|---|---|
| `web` — `view-renderer` (`web/src/view/`, `web/src/style.css`) | Modified | The scene draws each stone's name as text inside the stone; the stylesheet gives the name its upright look and colour and the stone its size; the stone places spread so names stay clear |
| `docs/DESIGN.md` | Modified | The three sentences that give every scene word a plate say what is true of the stones; version and review note |

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `view-renderer` | `web/src/view/scene.ts` | Draws the scene's objects, now with each stone's name as its text | 400 lines (193 at base) |
| `view-renderer` | `web/src/view/scene-place.ts` | Gives each object its place on the water plane | 400 lines (92 at base) |
| `view-renderer` | `web/src/style.css` | Draws every element's look, now the stone name's and the larger stone's | no budget (CSS is no registered language) |
| `view-renderer` | `web/tests/ui/scene.test.ts` | Holds what the scene draws in the page | 800 lines (568 at base) |
| `view-renderer` | `web/tests/ui/reflow-and-contrast.test.ts` | Holds reflow and the ground behind every text | 800 lines (320 at base) |
| `view-renderer` | `web/tests/ui/scene-look.test.ts` | Holds the scene's look against the approved reference | 800 lines (490 at base) |
| `view-renderer` | `web/tests/ui/scene-names.test.ts` | Holds that every stone's name can be read — new | 800 lines (new) |
| `view-renderer` | `web/tests/ui/support/scene.ts` | Shares the scene tests' reads and fixtures | 800 lines (77 at base) |
| `view-renderer` | `web/tests/ui/move.test.ts` | Holds a stone's one movement | 800 lines (341 at base) |
| `view-renderer` | `web/tests/unit/scene-place.test.ts` | Holds the place rule | 800 lines (108 at base) |
| — | `docs/DESIGN.md` | States the product's design language | no budget (Markdown) |

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| The name on the stone (`scene.ts`) | Make the name a child of the stone element, so the stone's movement and its removal carry the name with no code of their own; set it through `textContent`, never markup; give it no `data-scene-object` and no `data-scene-for`, so the readers that list the scene's objects do not count it |
| The name's look (`style.css`) | Turn the name back to face the viewer about the stone's centre, as the ball and the gates are turned (`rotateX(-64deg)`), keep it on one line, and draw it above the ball inside the stone |
| The stones' size and places (`style.css`, `scene-place.ts`) | Size the stone from its name, so the name's on-screen box lies inside the stone's on-screen ellipse at every depth: the stone and the upright name shrink alike across the screen, while the flat stone also shrinks in height by the tilt, so the ratio holds at every depth; then lay the places across the plane's width, in lanes rather than in one file, so no two stones overlap and no ball at the top of its hop reaches a farther stone's name, keeping `placeOf`'s existing contract |
| The design document (`DESIGN.md`) | None |

---

## 5. Test Additions

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| The name on the stone | `web/tests/ui/scene.test.ts` | 4 UI | none (the real renderer, mounted by `mountRenderer`) | Each stone holds its name whole; two stones of one step; markup stays text; a running stone turned done keeps its name element; a leaving stone takes its name; replace `the_scenes_only_text_is_each_gates_name_on_its_plate` |
| The name on the stone | `web/tests/ui/reflow-and-contrast.test.ts` | 4 UI | none | `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` keeps its rule outside the scene and allows only plate and stone names inside it |
| The name's look | `web/tests/ui/scene-look.test.ts` | 4 UI | none | White on done, blue on running, both at least 4.5 to 1; upright; scene type |
| Size and places | `web/tests/ui/scene-names.test.ts`, `web/tests/ui/support/scene.ts`, `web/tests/ui/scene-look.test.ts`, `web/tests/unit/scene-place.test.ts`, `web/tests/ui/move.test.ts` | 4 UI and 1 Unit | none | Letters at least 11px, nothing covers a name, name inside its stone, at 1440 by 900 and 960 by 900, motion's extremes and rest, fullest path; the overlap test gives way to no overlap; the place contract holds; the name rides the movement |
| The design document | — | — | — | None: checked by reading |

---

## Testing the change from outside the code

- Every stone carries its step's name, readable — reached through the browser way in that `docs/nfdr.md` § 9 records (`**Behave way in:** browser`): a scenario opens a project whose change has finished and running steps, and reads each stone's name from the page drawn in the browser.

---

## Records this change makes false

None — read `docs/SDD.md` § 3 (the `view-renderer` row: "the static scene drawn from the view's scene record"), `docs/nfdr.md` § 1 and § 1.2, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` and `docs/fdr.md`; nothing in them goes false. `docs/DESIGN.md`, which does, is edited by this change.

---

## Architect Review Notes

- **One module:** § 3 is omitted, as the template says for one affected module: every file is the `view-renderer` part's, and `docs/DESIGN.md` is a document, not a module.
- **Publishes text:** `yes`, because the change puts labels in front of a person to read. The words are the journey server's step names, shown verbatim, so the content step has no string to author beyond confirming that.
