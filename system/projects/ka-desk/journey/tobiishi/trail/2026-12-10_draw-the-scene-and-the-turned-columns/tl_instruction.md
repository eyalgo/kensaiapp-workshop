# Tech Lead instruction — draw-the-scene-and-the-turned-columns: the project view in the approved look, standing still

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened, and its seven concern files read; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened, and its seven concern files read
**Product root:** `products/ka-desk` — every path below is relative to it. Every command below runs from the change worktree's root.
**Scope:** A scene of water, sky and horizon behind the project view, drawing the change's steps as stones, the open stations as gates and the stations ahead as posts, from a new `scene` record the core sends; the five parts stood in two turned columns with the trail band at the bottom centre; nothing moves (CP-441 to CP-471).

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/src/
    domain.rs                              ← modified (declares scene; re-exports the three records)
    domain/
      scene.rs                             ← new (builds the scene record)
      scene/
        tests.rs                           ← new (layer 1)
      project_screen.rs                    ← modified (the three shared reading helpers)
      project_screen/
        running.rs                         ← modified
        stands.rs                          ← modified
      view.rs                              ← modified (Body::ProjectView.scene)
      view/
        project.rs                         ← modified (Scene, SceneObject, SceneKind)
        tests.rs                           ← modified (layer 1)
      screen/
        project.rs                         ← modified (fills the field)
        tests.rs                           ← modified (layer 1)
  web/
    package.json, pnpm-lock.yaml           ← modified (madge; TypeScript 6 API beside 7)
    src/
      bridge/port.ts, bridge/index.ts      ← modified (the scene's types)
      view/scene.ts                        ← new (draws the scene)
      view/project-view.ts                 ← modified
      style.css                            ← modified
    tests/
      architecture/cycles.test.ts          ← new (layer 6)
      architecture/imports.test.ts         ← modified (layer 6)
      ui/scene.test.ts                     ← new (layer 4)
      ui/frame.test.ts                     ← new (layer 4)
      ui/reflow-and-contrast.test.ts       ← modified (layer 4)
      ui/support/fixtures.ts, screens.ts   ← modified
      e2e/look-and-read.spec.ts            ← new (layer 5)
      e2e/support/scripted-journey-server.mjs, test-build.ts  ← modified
      e2e/support/node.d.ts                ← modified only if a new Node call needs declaring
```

Placement follows `docs/SDD.md` § 3: which objects the scene draws is `project-view` (`crates/ka-desk-core`), drawing them is `view-renderer` (`web/src/view/`), and their types are `surface-bridge` (`web/src/bridge/`). No `web/src/motion/` is created, and `crates/ka-desk-app` does not change.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Dependency added beyond the design — madge cannot read TypeScript 7:** design § 4 E leaves this as a finding for the plan to raise, and § Architect Review Notes says "No other package is added". Tried for this plan in a throwaway copy of `web/`: madge 8.0.0 on `typescript` 7.0.2 exits 1 with `TypeError: Cannot read properties of undefined (reading 'readFile')`, because TypeScript 7.0 ships no API. With `typescript` pointed at `npm:@typescript/typescript6` and TypeScript 7 kept as `@typescript/native`, `pnpm exec tsc --version` printed `Version 7.0.2`, `tsc --noEmit` exited 0, madge processed all 24 modules with no cycle, and it exited 1 on a planted type-only cycle. This is the route `typescript/toolchain.md` § *TypeScript — the compiler package* gives: "A tool that needs the 6.0 API is installed beside 7.0 under an npm alias". Without it NFDR QC-47's check cannot run. The package is added because madge needs the compiler API and for no other use; this line is where it is named with its reason (QC-24).
- **Reordered — Sub-job E is Task 1:** the design starts A and E in parallel. E goes first because it carries the one dependency risk of the change. It uses nothing A makes.
- **Task split — Sub-job D:** it holds two responsibilities, the scene's look with its layer order (Task 5) and the frame of the parts (Task 6). Each is testable and leaves the tests green.
- **Behaviours moved from Sub-job C to the stylesheet's task:** design § 5 puts the drawn boxes, the strictly rising bottom edges (40 posts included) and the click that passes through in C's tests. None can pass before the stylesheet exists. Task 4 asserts the page contract (elements, attributes, order); Task 5 adds the geometry to the same `scene.test.ts`.
- **Spec coverage — CP-441's size:** the spec says the scene spans the window's width and the body's height below the header. Design § 5 asserts no test of it, and today's `.project-view` is 720 pixels wide at most. Added to Task 5.
- **Behaviour added — the scene does not move when the parts grow (CP-448):** when the server is lost, a lost line and old marks make the parts taller. CP-448 has the scene "change nothing", and QA's scenario compares each object's box before and after. Added to Task 5.
- **Behaviour added — Task 2:** a journey reading not yet answered gives a bare scene. Design § 3 A names the case and § 5 A(2) leaves it out.
- **Behaviour added — Task 5:** every drawn element of the scene lies inside an element carrying `data-scene-object`. CP-442's set is closed, and QA's scenario fails a drawn element that belongs to no object.
- **Behaviour locked — the two custom properties are named:** the design gives each object its place and the list's length as two CSS custom properties without naming them. Pinned to `--scene-place` (the index from 0) and `--scene-count`, so Task 4's test can read them.
- **Override — the focus-ring hit test:** design § 5 D(5) asks that `elementFromPoint` at the ring's corners hit the control. An outline is outside the control's box and is never hit, so that assertion fails on a correct page. Task 6 asserts that nothing but the control or an element around it is hit at the ring's corners, and that the control is hit at its centre.
- **Behaviour locked — the opaque ground:** Task 6's test also asserts that `.project-view` paints no ground of its own. Without that clause the test passes at the base, where every text sits on the one paper card.
- **Correction to design § 2 and § 5 — fewer Rust literals:** `desk/following/tests.rs` and `desk/opening/tests.rs` build no `Body::ProjectView`; each only destructures it with `..`. The one literal in the tests is `project_view()` in `view/tests.rs`. Task 2 does not target the two `desk` test files.
- **Test builders:** design § 5 A says `scene/tests.rs` uses the project-screen tests' builders. Those are private to `project_screen`'s own test module, so `scene/tests.rs` writes the few it needs.
- **File outside the design's table:** `web/tests/e2e/support/node.d.ts` is where this package declares the Node calls its tests make, since it carries no `@types/node`. Task 1 widens it only if the new test needs a call it does not declare.
- **Task shape — Task 3** has nothing a test can assert (type declarations and fixtures). **Task 7** is already-green: Tasks 2, 4, 5 and 6 build everything it observes. Design § 4 F's hint is kept in it.
- **Hints carried:** design § 4's hints for A, C, D, E and F are in Tasks 2, 4, 5, 6, 1 and 7, cut back to the approach. D's is split between Tasks 5 and 6 by what each builds.
- **The core's required architecture test is not planned:** `deferred_decisions.md` already holds it as an open packet departure.

## Corrections owed while there

- `web/tests/architecture/imports.test.ts` — the comment over `LOGGER` says the check lets the logger through for the whole of `view/` → say it is let through for `view/shared-controls.ts` alone. Rides Task 1.
- `web/src/view/project-view.ts` — the comment on `createProjectView` lists what it draws without the scene → name the scene. Rides Task 4.
- `web/src/style.css` — the comment over `.project-view` says "one reading surface, its parts one under another" → describe the frame. Rides Task 6.
- `web/tests/e2e/support/scripted-journey-server.mjs` — the header says it lists the three reading tools and its list of what the control file holds has no offered tools → say both. Rides Task 7.
- Owed outside this change's reach: `docs/SDD.md` § 3, the `motion-controller` row's **Owns** cell ("CSS scene") — the scene's static drawing is now `view-renderer`'s → `motion-controller` owns "the scene's effects, state transitions and pause/reduced-motion cancellation", and `view-renderer` owns "keyed DOM updates, the static scene drawn from the view's scene record, semantic controls, layers, focus and screen-reader announcements".

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {"finding": "readable",
         "runners": [{"platform": "linux",
                      "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml",
                                 "anchor": "runs-on: ubuntu-24.04"}}]},
  "decisions": {"override": null, "amd64": null},
  "candidates": [
    {"language": "typescript", "image": "docker.io/library/node", "tag": "24",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/typescript/environment.md",
                      "anchor": "`docker.io/library/node`"},
     "tag_source": {"file": "products/ka-desk/web/package.json",
                    "anchor": "\"node\": \"24\""}},
    {"language": "rust", "image": "docker.io/library/rust",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "`docker.io/library/rust`"}}
  ],
  "guest": null
}
```

---

### Task 1: The web package's cycle and public-items test (`web/tests/architecture/cycles.test.ts`, `web/tests/architecture/imports.test.ts`, `web/package.json`, `web/pnpm-lock.yaml`, `web/tests/e2e/support/node.d.ts`)

**Dependencies:** None

**What to build:** The web unit's required architecture test (CP-467), and the dependencies it runs on, added with `pnpm` rather than by editing the manifest by hand. All three are dev dependencies:

- `madge` at the exact version `8.0.0`;
- `typescript` as `npm:@typescript/typescript6@^6.0.2`, which gives madge the compiler API;
- `@typescript/native` as `npm:typescript@^7.0.2`, which keeps `tsc` on TypeScript 7.

The forbidden edges of NFDR § 1.2 stay in `imports.test.ts`; the new file names it as their home and does not restate them. In `imports.test.ts`, the logger exception narrows to `view/shared-controls.ts`, the one view module that imports it today (CP-468).

#### Behaviours to verify (developer adds `tests/architecture/cycles.test.ts`)

- `the_modules_of_web_src_form_no_import_cycle` — layer 6 Architecture — fakes: none (reads the tree, runs madge as a child process) — `madge --circular --extensions ts,tsx,mts,cts --ts-config tsconfig.json src` exits 0; on exit 1 the failure message carries each cycle madge prints.
- `madge_reads_every_production_module_of_web_src_and_skips_none` — layer 6 Architecture — fakes: none — madge's `--json` tree holds every `.ts` file under `src/` and it reports no skipped file.
- `the_web_package_exposes_no_public_item` — layer 6 Architecture — fakes: none — the committed list is empty, and it matches: `package.json` names no `exports` and no `main`, and `web/index.ts` does not exist.
- `view_imports_only_motion_and_bridge_types` (modified, `imports.test.ts`) — layer 6 Architecture — fakes: none — an import of the logger from any view module but `view/shared-controls.ts` is reported.

#### Held by review

- A missing madge fails the test and never skips it (QC-47) — no test removes the tool; the reader checks that nothing in the file skips, returns early or catches the launch failure.
- `tsc` is still TypeScript 7 — `pnpm --dir products/ka-desk/web exec tsc --version` prints `Version 7.`.

#### Implement

Infer from failing tests.

# Hint: run madge as a child process from the Node project of `vitest.config.ts`. A run that parsed nothing passes `--circular` vacuously, which is why the tree is compared with the source files.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/architecture`, then `pnpm --dir products/ka-desk/web exec tsc --noEmit`.

Pass criteria: every architecture test passes; the type check exits 0.

---

### Task 2: The scene record in the core (`crates/ka-desk-core/src/domain/scene.rs`, `domain/scene/tests.rs`, `domain.rs`, `domain/project_screen.rs`, `domain/project_screen/running.rs`, `domain/project_screen/stands.rs`, `domain/view.rs`, `domain/view/project.rs`, `domain/view/tests.rs`, `domain/screen/project.rs`, `domain/screen/tests.rs` — all under `crates/ka-desk-core/src/`)

**Dependencies:** None

**What to build:** The record `Scene { path: bool, objects: Vec<SceneObject> }`, with `SceneObject { key, kind, name }` and the enum `SceneKind { Stone, Gate, Post }`, on the new field `Body::ProjectView.scene`, always present in the JSON:

```
"scene": { "path": <bool>, "objects": [ { "key": "<kind>-<n>", "kind": "stone" | "gate" | "post", "name": "<the server's name, as given>" } ] }
```

- `scene_of(project: &OpenProject, offers: Offers) -> Scene` is `pub(super)` in the new `domain/scene.rs`, and `screen/project.rs` calls it with the same `offers` it hands `project_screen`.
- `objects` runs from near to far: a stone for each step of a `Running` change, then a gate for each open station, then a post for each station of a picked seed that is neither open nor ticked. Each group keeps the server's order. `key` is the kind and the index within that kind (`stone-0`, `gate-0`, `post-1`).
- With no journey reading shown, `objects` is empty whatever the change-step reading holds. `path` is true exactly when `objects` is not empty.
- Three helpers in `project_screen.rs`, visible to `domain`, are used by the parts and the scene alike: `journey_status(project, offers)`, `change_status(project, offers)` and `is_open(station, open_stations)`.

#### Behaviours to verify (developer adds `domain/scene/tests.rs`, and tests in `view/tests.rs` and `screen/tests.rs`)

- `a_change_in_flight_draws_its_steps_then_the_open_station_then_the_station_ahead` — layer 1 Unit — fakes: none — running steps `plan` and `review`; seed stations "Route cut" (ticked), "Walk it" (open, not ticked), "Harbour gate"; "Walk it" open: exactly stone `plan`, stone `review`, gate "Walk it", post "Harbour gate", and `path` is true.
- `with_no_journey_reading_the_scene_is_empty_though_a_change_is_running` — layer 1 Unit — fakes: none — for each of not offered, not yet answered, returning, unusable with nothing held, and unreachable with nothing held: no object and `path` false.
- `only_a_running_change_draws_stones` — layer 1 Unit — fakes: none — `NoStateFile`, `Ended`, `NothingPending`, `Unreadable`, `NotAChangeWalk` and change-step not offered each give no stone.
- `an_open_station_with_no_seed_is_one_gate_on_a_path` — layer 1 Unit — fakes: none.
- `a_running_change_with_no_steps_draws_no_stone_and_keeps_the_gate` — layer 1 Unit — fakes: none.
- `with_no_open_station_there_is_no_gate` — layer 1 Unit — fakes: none.
- `an_open_station_is_only_its_gate_and_a_ticked_one_that_is_not_open_is_not_drawn` — layer 1 Unit — fakes: none — a seed station both open and ticked gives a gate and no post; one ticked and not open gives nothing.
- `with_no_seed_or_a_seed_with_no_stations_there_is_no_post` — layer 1 Unit — fakes: none.
- `a_lost_server_keeps_the_objects_it_held` — layer 1 Unit — fakes: none — lost with all readings held gives the same objects as before the loss; lost with nothing held gives an empty scene.
- `a_station_name_holding_markup_is_kept_as_given` — layer 1 Unit — fakes: none — `<img src=x onerror=alert(1)>` unchanged.
- `each_object_has_a_key_unique_in_the_scene` — layer 1 Unit — fakes: none — `stone-0`, `stone-1`, `gate-0`, `post-0`.
- `a_project_view_body_serializes_its_scene_with_the_contract_names` (`view/tests.rs`) — layer 1 Unit — fakes: none — `path`, `objects`, `key`, `kind` as `"stone"`, `"gate"`, `"post"`, and `name`; an empty scene is `{"path":false,"objects":[]}`. The `project_view()` literal takes the field.
- `the_project_view_body_carries_the_scene_of_the_same_readings_as_its_parts` (`screen/tests.rs`) — layer 1 Unit — fakes: none — the body's scene equals `scene_of` for the same project and offers; while *Running now* shows "Step: plan", the scene holds stone `plan`.

`project_screen/tests.rs` is not edited: it passing unchanged shows that routing the parts through the helpers changed no line (CP-461).

#### Held by review

- Each of the three new public records carries a `///` with a worked example that runs as a doc test (`rust/conventions.md` § *Documentation comments*).
- `scene.rs` adds no import cycle: nothing it imports imports it back (QC-47; no test of the core checks this yet).

#### Implement

Infer from failing tests.

# Hint: build the list in one pass of three appends (stones, gates, posts) and set `path` from whether it is empty; the order is a property of how the list is built, so nothing is sorted. Route `running_part`, `stands_part` and `walked_part` through the three helpers, so the scene and the parts read one status by construction. `scene.rs` is a sibling of `project_screen`, not a child: a child would import its parent while the parent called it.

#### Verification gate

Run `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::scene:: domain::view:: domain::screen:: domain::project_screen::`, then `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --doc Scene`, then `cargo clippy --manifest-path products/ka-desk/Cargo.toml --workspace --all-targets -- -D warnings`.

Pass criteria: every test and doc test run passes, and at least one of each ran; clippy exits 0.

---

### Task 3: The scene's types at the bridge (`web/src/bridge/port.ts`, `web/src/bridge/index.ts`, `web/tests/ui/support/fixtures.ts`, `web/tests/ui/support/screens.ts`)

**Dependencies:** Task 2

**What to build:** The TypeScript shape of Task 2's JSON, re-exported as types from `bridge/index.ts`:

- `type SceneKind = "stone" | "gate" | "post"`;
- `type SceneObject = { readonly key: string; readonly kind: SceneKind; readonly name: string }`;
- `type Scene = { readonly path: boolean; readonly objects: readonly SceneObject[] }`;
- a required `scene: Scene` on the `project_view` member of `Body`.

In the test support, `projectBody` gives an empty scene (`path: false`, no objects) unless a test names one, a builder makes a scene from stone, gate and post names, and `everyBody()`'s project view carries two stones, a gate and a post, so every later reflow, contrast, colour and motion check runs over a drawn scene.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec tsc --noEmit`, then `pnpm --dir products/ka-desk/web exec vitest run tests/ui/project-view.test.ts tests/ui/reflow-and-contrast.test.ts`.

Pass criteria: the type check exits 0; the tests have no new failures.

---

### Task 4: Drawing the scene record (`web/src/view/scene.ts`, `web/src/view/project-view.ts`, `web/tests/ui/scene.test.ts`)

**Dependencies:** Task 3

**What to build:** `createScene(doc: Document, scene: Scene): { element: HTMLElement; update: (scene: Scene) => void }` in the new `scene.ts`; `project-view.ts` places its element inside the project view's section, before the parts, and hands it each newer view's `scene`. The page contract, which the stylesheet styles and QA's scenarios read:

- the root is the one element carrying `data-scene`, with `aria-hidden="true"` and `inert`, no control and no tab index;
- inside it, always, one element each carrying `data-scene-object` = `sky`, `horizon`, `water`;
- one `path` element, `hidden` unless `scene.path`;
- one element per object, in the order given, with `data-scene-object` = its `kind`, `data-scene-for` = its `name`, and the custom properties `--scene-place` (index from 0) and `--scene-count` (the list's length);
- no text node anywhere in the scene.

The page draws the record as given: it sorts, filters and derives nothing (QC-2).

#### Behaviours to verify (developer adds `tests/ui/scene.test.ts`)

- `the_project_view_draws_one_scene_with_sky_horizon_and_water` — layer 4 UI — fakes: the bridge, `fakeBridge()` through `mountRenderer()`.
- `the_first_use_body_and_the_project_list_draw_no_scene` — layer 4 UI — fakes: the bridge, as above — and a view that leaves the project view leaves no `[data-scene]` behind.
- `the_objects_come_in_the_given_order_with_their_kind_name_place_and_count` — layer 4 UI — fakes: the bridge, as above — stones `plan`, `review`, gate "Walk it", post "Harbour gate"; also when the given order is not the usual one, it is kept.
- `the_path_element_is_hidden_unless_the_view_says_there_is_a_path` — layer 4 UI — fakes: the bridge, as above.
- `an_empty_scene_holds_no_stone_gate_or_post` — layer 4 UI — fakes: the bridge, as above.
- `a_newer_view_updates_the_objects_in_place_by_key` — layer 4 UI — fakes: the bridge, as above — a kept key keeps its node, a gone key goes, a new one is added, sky, horizon, water and path keep their nodes; the same view twice changes nothing.
- `the_scene_is_hidden_from_assistive_technology_and_holds_nothing_focusable` — layer 4 UI — fakes: the bridge, as above.
- `the_scene_shows_no_text` — layer 4 UI — fakes: the bridge, as above.
- `a_station_name_holding_markup_adds_no_element` — layer 4 UI — fakes: the bridge, as above — no `img` on the page, and `data-scene-for` holds the characters (CP-469).

#### Held by review

- The custom properties are set through `style.setProperty`, never by writing a `style` attribute: the content security policy in `crates/ka-desk-app/tauri.conf.json` allows no inline style attribute, and no browser test runs under it.

#### Implement

Infer from failing tests.

# Hint: set `data-scene-for` through `dataset`, so a name stays attribute text. Keep the four fixed elements and match objects by `key`. Keep `.project-view`, `.part`, `data-part` and each part's `section` with its `h2`: the browser checks and QA's steps find the parts by them.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/scene.test.ts tests/ui/project-view.test.ts tests/architecture`, then `pnpm --dir products/ka-desk/web exec tsc --noEmit`.

Pass criteria: this task's tests pass, the others have no new failures, the type check exits 0.

---

### Task 5: The scene's look and the layer order (`web/src/style.css`, `web/tests/ui/scene.test.ts`)

**Dependencies:** Task 4

**What to build:** The scene's look from `docs/DESIGN.md` § Colors and § Elevation & Depth (sky, horizon, water plane, path, upright objects, their perspective), drawn behind everything: scene, then the reading panels, the list layer, the header and the focus ring. Objects are coloured by kind only, never by a state, and never in either waiting colour (CP-451). Nothing moves: no animation, no transition, no pointer turn (CP-463).

#### Behaviours to verify (developer extends `tests/ui/scene.test.ts`, with `style.css` imported)

All at a 1440 by 900 viewport.

- `the_scene_spans_the_window_from_the_header_to_its_bottom` — layer 4 UI — fakes: the bridge, as in Task 4 — its box reaches both side edges, starts at or above the header's bottom and ends at or below the window's bottom, with a project view shorter than the window.
- `sky_horizon_and_water_each_have_a_drawn_box` — layer 4 UI — fakes: the bridge — and each stone, gate and post does too; a path is drawn when given and not drawn when not.
- `each_object_stands_strictly_higher_than_the_one_before_it` — layer 4 UI — fakes: the bridge — bottom edges strictly decrease down the list, for two stones, a gate and a post.
- `forty_posts_still_rise_strictly` — layer 4 UI — fakes: the bridge.
- `every_drawn_element_of_the_scene_lies_inside_an_object` — layer 4 UI — fakes: the bridge — every drawn element with no children has an ancestor, or is itself, carrying `data-scene-object`.
- `a_click_on_a_scene_object_reaches_no_scene_element_and_changes_nothing` — layer 4 UI — fakes: the bridge — `elementFromPoint` at an object's centre is not in the scene, and a click there leaves the page's text as it was.
- `a_lost_line_and_old_marks_move_no_scene_object` — layer 4 UI — fakes: the bridge — each object's box is the same before and after a newer view that adds `lost`, `old` and old marks on lines.

#### Held by review

- No scene object is coloured for a state, and no rule of the scene names a waiting colour.
- No soft shadow, blur, glow or colour ramp beyond what DESIGN.md § Elevation & Depth allows, and no `url()` that fetches (CP-452).

#### Implement

Infer from failing tests.

# Hint: size the scene from the window, never from the parts, so the parts growing moves nothing in it. Put it at the back with explicit stacking: `body` paints the sky colour today and would cover a scene stacked below the in-flow blocks. The reflow tests measure every drawn element's box and `scrollWidth`, and `overflow` clipping does not hide a transformed child's projected box, so every scene element, the tilted water included, stays inside the window's width. An object's bottom edge must rise strictly with `--scene-place` for any `--scene-count`.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/scene.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/styles.test.ts tests/ui/reduced-motion.test.ts`.

Pass criteria: this task's tests pass, the others have no new failures.

---

### Task 6: The frame of the five parts (`web/src/style.css`, `web/tests/ui/frame.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts`)

**Dependencies:** Task 4, Task 5

**What to build:** The approved frame, with the values of `docs/DESIGN.md` § Layout and § Elevation & Depth:

- each part is its own opaque paper panel, and the section around them paints no ground; the lost and "Reading again" lines keep their white plates;
- left column, top to bottom: `waits`, `running`, `next`; right column: `stands`; `walked` is the trail band at the bottom centre; the columns stand at the window's outer edges;
- each column part is turned toward the centre about its column's outer edge (5 degrees, 1400px perspective); the trail band is not turned;
- below 960 CSS pixels, and at 200% text at any width: no transform, one column in DOM order, nothing scrolling sideways.

The DOM order, and so the reading and Tab order, does not change (CP-456).

#### Behaviours to verify (developer adds `tests/ui/frame.test.ts`, and one test in `tests/ui/reflow-and-contrast.test.ts`)

- `in_a_wide_window_each_part_stands_in_its_column` — layer 4 UI — fakes: the bridge, `fakeBridge()` through `mountRenderer()` — 1440 by 900: waits, running, next left of centre, one above the next; stands right of it.
- `the_trail_band_is_centred_at_the_bottom_between_the_columns` — layer 4 UI — fakes: the bridge — its horizontal centre is within 1 pixel of the window's, its top is below the vertical middle, and it overlaps neither column. Also with a view tall enough to scroll.
- `two_columns_hold_at_960_pixels_wide` — layer 4 UI — fakes: the bridge — the same placement, nothing scrolling sideways (CP-454, every width DESIGN.md sets two columns).
- `both_columns_face_the_centre_and_the_trail_band_is_not_turned` — layer 4 UI — fakes: the bridge — from the composed transforms: left parts face right, the right part faces left, the trail band faces straight out, and no part is mirrored.
- `the_first_three_parts_fit_the_wide_window_on_a_large_project` — layer 4 UI — fakes: the bridge — with 79 trail stations' count, a long seed and the walk's steps, waits, running and stands lie wholly inside 1440 by 900 with no scroll.
- `below_960_pixels_and_at_200_percent_text_the_parts_stand_flat_in_one_column` — layer 4 UI — fakes: the bridge — at 959 by 900, at 320 wide, and at 200% text at 1440 by 900 (set on the root font size): no part has a 3D transform, the parts stand in DOM order, nothing scrolls sideways.
- `each_focused_control_lies_in_the_window_with_nothing_over_it` — layer 4 UI — fakes: the bridge — Tab through every control at 1440 by 900, at 320 wide and at 200% text: the control and its focus ring lie inside the window, `elementFromPoint` at its centre hits it, and at the ring's corners hits only it or an element around it.
- `the_list_layers_controls_are_over_the_scene_and_the_parts` — layer 4 UI — fakes: the bridge — with the project list's layer open over the project view, each of its controls passes the same check.
- `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` (`reflow-and-contrast.test.ts`) — layer 4 UI — fakes: the bridge — `.project-view` paints no ground, and for every element of it with text of its own, the nearest painted ground (itself or an ancestor) is opaque paper or white, not the scene and not the page's sky (CP-459).

#### Implement

Infer from failing tests.

# Hint: place each part in a grid by its `data-part` and turn each on its own; a wrapper around a column would reorder the DOM. Align parts to the top of their cells, so a part is as tall as its content and a tall part in one column does not push the other column's parts apart. Flatten with a container query on an ancestor of the parts, its threshold in `rem` equal to 960 pixels at default text size: a viewport media query in `rem` does not follow the root font size, and a container query does. The trail band stays within 1 pixel of centre with or without a scrollbar when the root reserves the scrollbar gutter on both edges.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec vitest run tests/ui/frame.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/scene.test.ts tests/ui/project-view.test.ts tests/ui/list-layer.test.ts tests/ui/styles.test.ts tests/ui/reduced-motion.test.ts`.

Pass criteria: this task's tests pass, the others have no new failures.

---

### Task 7: The look-and-read browser check (`web/tests/e2e/look-and-read.spec.ts`, `web/tests/e2e/support/scripted-journey-server.mjs`, `web/tests/e2e/support/test-build.ts`)

**Dependencies:** Task 2, Task 4, Task 5, Task 6

**What to build:** The browser check the station's machine bar names (CP-466), against the test build, the real core and the scripted server. The server's control file gains the list of tools it offers, all three by default, and `ScriptedServer` gains a method that sets it, so the existing specs run unchanged. The test gives its own readings: steps `plan` and `review`, and the seed stations "Route cut" (ticked), "Walk it" (open) and "Harbour gate".

#### Behaviours to verify (developer adds `tests/e2e/look-and-read.spec.ts`)

- `the_scene_draws_the_change_in_flight_from_near_to_far` — layer 5 End-to-End — fakes: none (the scripted server is the test build's journey server) — 1440 by 900: stones `plan` then `review` by bottom edge, one gate "Walk it", one post "Harbour gate" with its bottom higher than the gate's, a path, nothing for "Route cut", and no object of a kind outside sky, horizon, water, path, stone, gate, post.
- `with_read_journey_withdrawn_the_scene_is_water_sky_and_horizon_only` — layer 5 End-to-End — fakes: none — after *Where the project stands* says the journey cannot be shown: no path, stone, gate or post; once the tool is offered again, the objects return with the parts.
- `the_scene_is_hidden_unfocusable_and_never_a_tab_stop` — layer 5 End-to-End — fakes: none — absent from the accessibility tree, nothing in it focusable, and Tab through the whole view never lands in it.
- `the_parts_stand_in_two_columns_turned_toward_the_centre_with_the_trail_band_below` — layer 5 End-to-End — fakes: none — CP-454's placement and CP-455's facing.

#### Implement

Tests cannot go red.

Reason: Task 2 sends the scene record, Task 4 draws it, and Tasks 5 and 6 give it its look and the frame, so everything this check observes is built before it is written.

# Hint: filter `tools/list` by the control file's list. The core asks for the tools again while connected (ADR-0005), so withdrawing `read_journey` reaches the open view; wait on what *Where the project stands* says, never on a time.

#### Verification gate

Run `pnpm --dir products/ka-desk/web exec playwright test tests/e2e/look-and-read.spec.ts tests/e2e/project.spec.ts tests/e2e/no-network.spec.ts`.

Pass criteria: `look-and-read.spec.ts` collects its tests and they pass; `project.spec.ts` (a change shows within 2 seconds, CP-464) and `no-network.spec.ts` (CP-470) have no new failures.
