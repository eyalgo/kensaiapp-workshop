# SDD — ka-desk

**Status:** Settled
**Owner:** CTO — writes every part; the CPO and the CDO decide the parts the lane table names, through `SDD_open_issues.md` items carrying their `Seat:`
**Version:** 12 — folds the owner's answer to the PM's item on whether S-1 owes the move of the change in flight and its step lines from *Running now* into *Where the project stands* (`trail/sdd/cycle-10.md` § 5.1): "leave as is for now", so S-1 does not owe the move and its *Reached when* stands as worded. S-1's *Not in this slice* names the move, and RN-27 records that UX-F2 step 3 and UX-S5 are met by a later slice, once the journey server gives the chain. RN-7's one citation into `UXD.md` that UXD version 8 moved is refreshed (RN-28). No part, seam, slice, edge or unit moves. Nothing is left on the companion, so it is removed and the SDD stays settled.
**Inputs read:** PRD Settled (8), whole · SRS Settled (7), whole · UXD Settled (8), whole · DESIGN Settled (12), status line only · CONTENT Settled (4), status line only · FDR Settled (14), status line only · NFDR Settled (14), its Version line only, because this fold cites nothing in it anew · ADR-0001–0002 and ADR-0004–0010 Accepted and ADR-0003 Superseded by ADR-0010, by their status lines · Finish line no Status line · Project card no Status line · Project domain doctrine no Status line · Project AI responsibility no Status line · Writing bar Settled (1.2.1) · SDD Settled (11 at intake), whole · SDD companion no Status line, one owner's answer for the CTO on § 5.1, preserved whole in `trail/sdd/cycle-10.md` · `trail/sdd/cycle-9.md` whole and `trail/sdd/self_answer-14.md` whole, no Status lines · the product's `crates/ka-desk-core/src/domain/project_screen/running.rs`, its `change_lines` and `from_change` functions, checked 2026-12-29, no Status line · Definition brief absent

This software design document (SDD) defines ka-desk's architecture and delivery slices. Use it to build a truthful window onto KensaiApp, with the server responsible for journey facts and actions (`products/ka-desk/docs/SRS.md:L218-L219,265–272`).

The parts and units tables use product-relative paths, as their machine-readable schema requires. Commands run from `products/ka-desk`; their arguments and named output paths are relative to that directory. Document citations use instance-relative paths.

## Who decides what

The chief technology officer (CTO) drafted all parts. The chief product officer (CPO) decides product value; the chief design officer (CDO) decides experience. The table below defines their lanes.

PRD means product requirements document; SRS means software requirements specification; UXD means user experience design. An ADR is an architecture decision record. NFDR means Non-Functional Design Requirements (`<CORE>/doctrine/setup/setting_up_a_project.md:L350-L357`). Model Context Protocol (MCP) is the server transport contract.

Review Notes distinguish decisions derived from settled inputs from the owner’s answers preserved in `trail/sdd/`.

**The rule every row follows:** a part is decided by the seat that would have to be overruled for it
to be wrong. Where two seats would each be overruled about different clauses of one part, the part is
split by named clause and each clause names its seat. No part is shared — a shared row is an open
question in the shape of an answer.

| Part | Decided by |
|---|---|
| § 1 What this design must achieve | **CPO** |
| § 2 The shape, and what it was chosen over | **CTO** |
| § 3 The parts, and the seams between them | **CTO** |
| § 4 — runtime and deployment shape, instrumentation and failure visibility, identity, authorization, data protection | **CTO** |
| § 4 — the experience conditions the UXD binds on every surface | **CDO** |
| § 5 step 1 — the entries themselves | **CPO** |
| § 5 step 1 — that each entry is genuinely observable, not an architecture box | **CDO** |
| § 5 step 2 Strike the fragments | **CPO** |
| § 5 step 3 Separate dependency from preference | **CTO** |
| § 5 step 4 Size each one against a reached-when | **CPO** |
| § 5 step 5 Order by what each slice falsifies | **CTO** |
| § 6 *Slug*, *Delivers*, *Moves toward*, *Not in this slice* | **CPO** |
| § 6 *Rests on*, *Why here in the order* | **CTO** |
| § 6 *Reached when* — the behaviour observable in the running product | **CDO** |
| § 6 *Reached when* — the command and its result, and the artifact that must exist | **CTO** |
| § 6 *Traces to* — the PRD section | **CPO** |
| § 6 *Traces to* — the SRS `FR-n` / `NFR-n` / `DR-n` / `C-n` | **CTO** |
| § 6 *Traces to* — the UXD section | **CDO** |
| § 7 The order, and why | **CTO** |
| § 9 Trade-offs taken | **CTO** |
| § 10 Re-cut record | the seat whose ground moved — see below |
| § 11 Technical risks | **CTO** |
| § 12 — the PRD boundary | **CPO** |
| § 12 — the SRS boundary, and the downstream boundary | **CTO** |
| § 12 — the UXD boundary | **CDO** |
| *Open Questions* | **CTO** |

§ 8 is decided by nobody — it is left as written. *SDD Review Notes* names the seat whose call it was on every entry.

**§ 10 has no standing deciding seat, deliberately.** A re-cut is written when a cut meets a reality
that contradicts it, and the trigger says whose ground moved: a *Reached when* that cannot be met
belongs to whichever half failed; a slice that turned out to be a fragment is the CPO's, by § 5
step 2; no slice left that can be started is the CTO's, by step 3; an upstream change belongs to the
seat that owns that document. The CTO writes the record, and it names that seat as the one whose
call moved. A standing decider here would have one seat recording another's error as its own
verdict, which is how a correction stops being distinguishable from a drift.

**What each seat must not decide:** the CTO, whether a slice is worth delivering — that is product
value. The CPO, the architecture style, the data model and the seams. The CDO, product scope and the
technical order.

---

# Part A — What is being cut

## 1. What this design must achieve

Let the owner see what needs them, follow work, and ask KensaiApp to act from one Mac window. Preserve the approved experience and the boundary that every journey fact and action comes through KensaiApp. These are the product's stated goals and constraints (`products/ka-desk/docs/PRD.md:L120-L134`; `products/ka-desk/docs/SRS.md:L264-L272`).

The terminus is every current PRD success bar, including its owner-observed use, visual acceptance and release gates. An automated suite or a completed slice must not substitute for it (`system/projects/ka-desk/finish_line.md:L12-L28`; `products/ka-desk/docs/PRD.md:L137-L196,552-L577`).

## 2. The shape, and what it was chosen over

### Forces before the choice

1. **Where change arrives.** New server capabilities must become usable without an installer. Keep schema adaptation separate from screen policy and rendering (`products/ka-desk/docs/SRS.md:L218-L219`).
2. **Contracts outside our control.** The server owns journey facts and action eligibility; macOS owns window and local services. Guard these boundaries without introducing a remote service (`products/ka-desk/docs/SRS.md:L232-L244,265–267`).
3. **Judgment worth isolating.** The application owns freshness, request reconciliation, input retention and presentation priority. It owns no journey rules (`products/ka-desk/docs/SRS.md:L123-L165,218`; `products/ka-desk/docs/UXD.md:L429-L461`).
4. **Substitutions that will be exercised.** A scripted server replaces the real server in tests; the native bridge has a test-only counterpart. No database or second production platform is inside this cut (`products/ka-desk/docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`; `products/ka-desk/docs/SRS.md:L264-L267`).
5. **Runtime constraints.** The two-second disk-to-screen bar and a responsive window require asynchronous I/O. Local-only use and the narrow persistence rule do not justify distributed application services (`products/ka-desk/docs/SRS.md:L180-L205`).
6. **First falsification.** Open one named project of one instance, read it through the three readings the server gives today, and draw it live in the approved look, with no control that asks for a move. Lose the server and recover with the old reading marked. This tests the reading direction of the shape through every part and seam except `request-state`; the request direction is first tested by `pick-and-see` (the owner's re-cut: `products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`; the readings: the server's module description, checked 2026-12-08; RN-15).
7. **Reversal cost.** Keep Rust view records independent of MCP and Tauri. A transport replacement then changes an adapter; replacing the Rust/TypeScript boundary changes the bridge and its contract tests. This is the CTO's design choice, RN-1.

The runtime and language choices are already accepted in ADR-0001 and ADR-0007; the candidates below weigh how responsibility fits inside those constraints. They do not reopen the owner's runtime decision (`products/ka-desk/docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`; `products/ka-desk/docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`).

| Shape | Right when | Wrong when | Taken? |
|---|---|---|---|
| Rust application core with narrow ports, native adapters, and a TypeScript rendering surface | Freshness and request rules must agree across production and tests while server capabilities change | Most responses can be drawn unchanged and there is no meaningful application state | **yes** — the stale, pending and attribution rules must agree across surfaces (`products/ka-desk/docs/SRS.md:L144-L165,218–219`); consistent with ADR-0004 and ADR-0008 |
| One Tauri application crate with handlers passing server responses directly to the page | The server provides a complete, stable view and the page holds little state | Each handler and page event must independently protect outstanding requests and retained input | no — this would be simpler if the server owned the complete screen, but the specified session behavior remains ka-desk's (`products/ka-desk/docs/SRS.md:L153-L165`; `products/ka-desk/docs/UXD.md:L429-L461`) |
| In-memory event pipeline between adapters, core and page | Several independent views need the same ordered transitions and replay during one session | One project view can consume a single ordered model without a second event vocabulary | no — keep ordered state updates, but not a general event bus; one active project and minimal persistence favor direct typed ports (`products/ka-desk/docs/SRS.md:123,180–182,267`) |

Undoing the chosen shape means merging ports into native handlers and replacing contract tests, while retaining the page's view contract. Reversing the accepted runtime or package choices requires an upstream architectural decision, not an incidental refactor.

## 3. The parts, and the seams between them

### The parts

| Part | Lives in | Owns | Must not own |
|---|---|---|---|
| `project-view` | crates/ka-desk-core | Validated readings, freshness, header priority, waiting order and renderable view records | Journey classification, file reading, DOM or animation |
| `request-state` | crates/ka-desk-core | Offered intents, in-flight exclusion, acknowledgment and observed-result reconciliation | Launching a process, declaring completion from acknowledgment, durable move records |
| `instance-session` | crates/ka-desk-core | Instance selection, core-selection policy, last-open selection, the project name the owner typed while the server cannot list projects, and transient drafts | Filesystem access, independently judging whether a folder is an instance |
| `desk-dispatch` | crates/ka-desk-core | The one session lock and the set of ports the core works through (`DeskPorts`); handing each named command and each tick to the part whose rule it is; publishing each revisioned view; the native-service ports and the log port with the values they carry: the catalogue of failures and warnings, each failure's stable name, and the rule that a log line carries only safe identifying context | Any rule of `project-view`, `request-state` or `instance-session`; platform access; a second domain model |
| `journey-connection` | crates/ka-desk-app | MCP process lifecycle, schemas, capability discovery and mapping server replies to core types | Journey rules, scraping launcher text into eligibility, direct journey reads |
| `local-settings` | crates/ka-desk-app | Whole-file settings validation, atomic replacement and unchanged damaged-file preservation | Saving readings, requests, typed text, window size or pause state |
| `local-environment` | crates/ka-desk-app | Core discovery, bounded login-PATH extraction and executable availability through separate adapters | Reading adjacent secrets, installing tools, checking journey processes |
| `native-services` | crates/ka-desk-app | Folder chooser, clipboard, narrow help link, window state, reduced motion and system logging | Generic page-supplied shell, URL or filesystem access |
| `app-entry` | crates/ka-desk-app | Composition root, typed Tauri handlers and shutdown coordination | Screen policy or a second domain model |
| `surface-bridge` | web | Typed commands and ordered view delivery across production or test transport | Server calls, capability decisions or platform access |
| `view-renderer` | web | Keyed DOM updates, the static scene drawn from the view's scene record, semantic controls, layers, focus and screen-reader announcements | Guessing state, replacing preserved input on refresh, or starting an animation |
| `motion-controller` | web | The scene's effects, its turn toward the pointer, state transitions and pause/reduced-motion cancellation | Journey state, independent clocks deciding completion or essential scene-only information |

**Which part owns a port, and what belongs to no part.** NFDR QC-5 keeps `ports` from importing anything of `domain`, so a value a port's signature carries is declared under `ports/`, beside the port (`products/ka-desk/docs/nfdr.md:L103-L119`). Three statements place that code. First, a port and every value declared beside it are owned by the part the seams table names as that port's owner, wherever the file sits. The reading port and the readings it carries are `project-view`'s; the settings port and the discovery ports with their values are `instance-session`'s; the request port is `request-state`'s. A value one port declares and another carries stays the declaring port's owner's. Second, the native-service ports and the log port with its failures and warnings are `desk-dispatch`'s, because every core part constructs a failure and the desk is the one holder of the native ports. Third, the crate's frame belongs to the unit `crates/ka-desk-core` and to no part: `src/lib.rs`, `src/domain.rs`, `src/ports.rs`, `src/error.rs` with its tests, `Cargo.toml`, `crawk.toml` and `tests/architecture.rs`. The Rust packet, NFDR QC-5 and QC-47 govern it (`products/ka-desk/docs/nfdr.md:L149-L174`), and a design lists it under the unit's name with no part label. The stamped base error type stays empty: every failure the core meets is a port-carried value, and no variant is added to it. A new port needs its seam row before it is declared, so its owner is read from the table rather than invented (RN-25).

### The units

| Unit | Language | Kind |
|---|---|---|
| `crates/ka-desk-core` | Rust | crate |
| `crates/ka-desk-app` | Rust | binary crate |
| `web` | TypeScript | package |

Use a virtual Cargo workspace with its composition root in the binary crate, and the TypeScript package in `web`. These placements implement ADR-0008 and the Rust and TypeScript language layout packets. The existing card needs its derived language and test fields aligned before a skeleton can consume both tables; RN-9 records the boundary.

### The seams

These are application contracts, not invented names for future MCP tools. Server wire schemas remain the server's; map them only after checking a concrete supported schema.

| Seam | What crosses | Owner of the contract |
|---|---|---|
| Server ↔ `journey-connection` | MCP lifecycle, declared tool schemas, project-scoped readings, offered actions and request results | KensaiApp server; ka-desk validates and adapts |
| `journey-connection` ↔ `project-view` | Instance/project identity, connection generation, reading sequence, complete typed result or explicit failure, per-kind availability | `project-view` owns the internal reading port |
| `journey-connection` ↔ `request-state` | Server-issued action identity and arguments, eligibility, run identity/status/start time when supplied, acknowledgment/refusal and subsequent observation | `request-state` owns the internal request port; server owns meanings and admission |
| `instance-session` ↔ `local-environment` | Folder candidates and discovered core candidates; tool availability and diagnostic result | `instance-session` owns the discovery port; adapter owns platform checks |
| `instance-session` ↔ `local-settings` | Entire allowlisted setting or unreadable/missing result, saved result or preserved-file path | `instance-session` owns the settings port |
| `desk-dispatch` ↔ `native-services` | Named chooser/copy/help operations, time, motion preference, window title and structured log events | `desk-dispatch` owns each narrow port and the values it carries; native adapter performs it |
| `desk-dispatch` ↔ `surface-bridge` | Revisioned view records and named intents carrying instance, project, item and view identity | `desk-dispatch` owns the application command/view contract; the record shapes that cross are `project-view`'s |
| `surface-bridge` ↔ `view-renderer` | Accepted view revision, command result and draft updates | `surface-bridge` owns transport delivery; renderer owns DOM lifetime |
| `view-renderer` ↔ `motion-controller` | Stable item keys, semantic transitions and effective pause state | `motion-controller` owns effect lifecycle; renderer owns content and focus |

**What is held.** Persist only instance folder entries, optional chosen cores and last-open instance/project. Keep missing marks and discovered cores transient. Validate the entire setting before applying it (`products/ka-desk/docs/SRS.md:L248-L250,259–260`).

Keep readings keyed by instance and project, with per-response validity, observation time, connection generation and capability coverage. Waiting records retain the server's kind, identity, question/count/path and order data (`products/ka-desk/docs/SRS.md:L251-L252,258`).

Hold request records only in memory: target identity, typed intent, local request sequence, request time, acknowledgment and authoritative observations. Actor attribution distinguishes a role, a launcher pressed here, and a launcher merely observed (`products/ka-desk/docs/SRS.md:L150-L157,253`).

Keep answer drafts and drop reasons under instance/project/item identity for the session, independently of rendered controls. Keep the tool inventory separate from server reachability (`products/ka-desk/docs/SRS.md:L116-L119,254`; `products/ka-desk/docs/UXD.md:L429-L461`, UX-I6).

### Reading, switching and recovery

Use one child server per canonical core path, with explicit `instance_root` on every call. Maintain independent per-project request and reading state even when instances share that child. Do not pass a role option or manufacture or remove a seat stamp (ADR-0010, which supersedes ADR-0003 and keeps one server for each core in use; `products/ka-desk/docs/SRS.md:L240-L241`).

Launch through the selected core's own entrypoint. The contract checked on 2026-12-05 starts `mcp/kensaiapp_server.py` through `tools/locked_python.sh`, as required by NFDR QC-21 and QC-39 (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9`; `products/ka-desk/docs/nfdr.md:L303,L545`). Do not make a local copy of the server.

Poll the active project asynchronously at a bounded interval. Choose and measure interval, deadlines and render budget together against NFR-1; no overlapping backlog of reads is allowed. Re-check capabilities on connection and while connected, so supported additions become usable without a restart or installer (ADR-0005; `products/ka-desk/docs/SRS.md:L186-L189,219`).

Validate a whole tool response before using any part of it. Tag requests with connection and project generations; late responses cannot repaint a different project or revive withdrawn actions. Valid results from separate tools are not automatically one atomic snapshot (`products/ka-desk/docs/SRS.md:L258`; RN-2).

Open a project view only on `read_journey`'s answer for the typed name. `read_change_step` and `read_walk_states` each answer for a name that has no project folder, as their own descriptions say. So an answer from either of them alone never opens a project, and neither is shown as the named project's state while `read_journey` is refused. A refusal from `read_journey`, for a missing journey folder or for a journey file that could not be read, is shown in the server's words. It is read as neither a wrong name nor a folder that is not an instance (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L415-L421,L469-L473,L520-L528,L1278-L1347`, checked 2026-12-08; RN-18, RN-20).

On process loss, mark its projects' retained readings old, withdraw actions and keep the window responsive. Restart only the affected child and refresh its capabilities. A schema-invalid part retains its previous value marked old, or stays unavailable; it never becomes empty (`products/ka-desk/docs/SRS.md:L164-L165,191–194,258`).

### Request lifecycle and capability gates

Bind a displayed action to a server-supplied identity and the project reading that offered it. Revalidate it at dispatch, latch it before awaiting I/O, and let the server make the final eligibility decision. A tool appearing in `tools/list` alone is not permission to offer it (`products/ka-desk/docs/SRS.md:L150-L153,218`).

Do not replay a mutation after timeout, disconnection or process restart. An acknowledged request stays pending until an ordered, later server observation establishes its state. Only a read issued after acknowledgment may clear it (`products/ka-desk/docs/SRS.md:L152-L155,162`; `products/ka-desk/docs/nfdr.md:L76`; RN-3).

Separate request acknowledgment from run observation and journey completion. A launcher start acknowledgment is not “running”; a stop acknowledgment is not “stopped.” Preserve the different session and observed actor rules (`products/ka-desk/docs/SRS.md:L152-L157`).

If transport loss leaves acceptance unknown, keep that request unavailable until the server can reconcile it. Explain that its result is unknown, without claiming it started, completed or was refused, and offer no retry that could duplicate it (RN-7; `products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`). Across app restarts, exclusion must come from the server, because ka-desk retains no request ledger (`products/ka-desk/docs/SRS.md:L153-L155,180–182`).

A stopped question uses the same submission boundary, but keeps its own states: editing, sending, sent, taken or refused/answered elsewhere. A later reading must establish “taken”; preserve the draft if submission is refused or the question changed (`products/ka-desk/docs/SRS.md:L143-L146`; `products/ka-desk/docs/UXD.md:L124-L162`).

Capability coverage is separate for each gated field and waiting kind, project discovery, eligibility, answer transport and run observation. Missing coverage remains visible; it never means no waiting, no run or no project. Preserve other supported parts (`products/ka-desk/docs/SRS.md:101,124–139,143–155,165,219`).

The server contract checked on 2026-12-05 and again on 2026-12-08 describes three read tools and launcher/move acknowledgments, not the complete gated contracts (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L93-L149`). Do not infer liveness from state files or eligibility from a refine report. Each slice's entry condition requires its real server contract; scripted responses prove only ka-desk's side.

## 4. What every slice inherits

These conditions bind every implemented surface. A development increment may omit a later slice's feature, but cannot claim the first conforming release or disguise an omitted implementation as a missing server capability. The owner accepted the exact cuts with installation and continuous integration (CI) second (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`), and on 2026-12-08 placed a read-only look with one real reading first (`products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`).

### CTO conditions

| Condition | Failure that violates it | Source |
|---|---|---|
| One local macOS app with one server child per distinct core; no application backend | A browser-only release, child per instance sharing a core, or remote journey service | SRS FR-1, NFR-4, C-1–C-4; ADR-0001, ADR-0010 |
| All reads and moves cross the server; domain remains free of platform I/O | Reading journey files, checking run PIDs, or invoking a journey launcher directly | SRS FR-9, FR-37, FR-43, FR-52, NFR-15, C-2; NFDR § 1.2 |
| End-to-end changes appear within two seconds at both stated sizes; slow I/O never blocks input | A late visible state or unresponsive switch/pause/copy control | SRS NFR-1, NFR-2, NFR-12; AC-7 |
| Only declared, validated replies enter state; failures preserve truth and recover automatically | Partial reply used, unavailable reported empty, or manual reload required after recovery | SRS DR-8, FR-29, FR-53, NFR-3 |
| No duplicate mutation from repeated input, a late reply, reconnect or restart | More than one accepted run for the same outstanding action | SRS FR-45, FR-47, NFR-5; server admission is a release prerequisite |
| The page receives named commands, never shell/filesystem/process privileges | Arbitrary paths, URLs or shell strings become executable commands | SRS NFR-7, NFR-8, C-2; NFDR QC-26 |
| Only the setting and unchanged damaged copies persist; no journey or core writes | Stored drafts, pause, window size, request ledger, log file or mutated source folder | SRS FR-63–FR-65, NFR-9–NFR-11, DR-10 |
| Core discovery takes only the instance's core location; login inspection takes only PATH | Another environment value appears in a log, view or child environment because of file parsing | SRS FR-13–FR-19, FR-20, NFR-9; NFDR QC-41, QC-43 |
| Failure and request records use the OS log with readable fields and correct actor attribution | Hidden instance/project/outcome fields, owner launcher logged as a role, or answer text/secrets logged | SRS NFR-13–NFR-14; logging excludes question/answer bodies by design |
| Production listens on no socket; the test bridge is compiled only under `test-bridge` | Release imports/enables the listener or grants a page a generic network route | SRS NFR-7; ADR-0009; NFDR QC-28 |
| Network is limited to the font service; offline uses fallback fonts with no warning | Telemetry, update checks, project data leaving the Mac or blocked offline controls | SRS FR-4, NFR-6, NFR-17; UXD UX-I21 |
| Build a free, universal Mac disk image without paid signing or an updater | Release needs terminal installation, adds another tool or claims automatic updates | SRS FR-2–FR-5, C-5–C-7; NFDR QC-40 |

Expose the public help address through a native command with one fixed destination taken from SRS FR-19. Do not grant the page a generic opener. Its browser handoff fulfills UX-I20; it does not authorize ka-desk to fetch that page (RN-4; `products/ka-desk/docs/UXD.md:L429-L461`).

Preserve a damaged setting before creating a replacement, using a unique destination and no overwrite. If preservation fails, keep the original untouched, report the failure and prohibit saving over it. Never recover a partial setting (`products/ka-desk/docs/SRS.md:L180-L182,250,260`; RN-5).

Tests use committed fixtures, scripted servers and isolated settings directories. Keep the specification layer through Behave and the test bridge, as the accepted test strategy requires (`products/ka-desk/docs/nfdr.md:L638-L698`). The test bridge must use the real Rust core, not a second implementation of screen policy. Browser tests do not establish native installation or the actual Mac webview's behavior (ADR-0009; `products/ka-desk/docs/nfdr.md:L659-L678`).

### CDO conditions

Apply UXD § 7 and § 8 to every implemented screen: waiting precedence, the resting exception, unavailable and old states, stable keyed updates, keyboard order, focus replacement, retained text and accessible controls. These clauses are derived from settled experience requirements (`products/ka-desk/docs/UXD.md:L429-L477`; RN-6).

Treat the scene as a redundant view. Use words for every state; keep those words after the transition. Motion pause and live macOS reduced-motion take effect together, and no effect may delay an action or hide focus (`products/ka-desk/docs/SRS.md:L167-L176`; `products/ka-desk/docs/UXD.md:L465-L477`).

Match the approved look through CSS and Web Animations, as ADR-0006 fixes. Apply the current PRD's reference baseline, including soft water edges, and its allowance for improvements preserving that baseline (`products/ka-desk/docs/PRD.md:L323-L335`; `products/ka-desk/docs/UXD.md:L481-L511`). With motion enabled, other animations quiet down without completely stopping when attention is needed; pause and reduced motion still stop all motion (`products/ka-desk/docs/SRS.md:L171-L174`; `products/ka-desk/docs/UXD.md:L441`; RN-13).

This SDD chooses no palette, dimensions, effect parameters or animation taste. Check the real initial window, large text and narrow reflow; never resize a window to make a no-scroll bar pass (`products/ka-desk/docs/UXD.md:L429-L461`; `products/ka-desk/docs/SRS.md:L271`).

§ 4 is the authoring surface; `docs/nfdr.md` is the enforcement store. Re-derive a conflicting NFDR entry from this section and the settled SRS, rather than inheriting an older constraint. RN-8 records the checked alignment of server entrypoint and owner-launcher attribution. The installation slice adds the owner-authorized CI obligation; the NFDR’s operational environment must follow it (RN-14).

---

# Part B — How to cut it

## 5. The cut, step by step

### Step 1 — List what becomes observably different

Before any slicing, list the things that would be **observably different** about the running product
between where it is now and its finish line. Write each as one sentence in the form *after this, <someone>
can <do something they could not>*.

The list is made from behaviour, never from the architecture's boxes. "Set up the database", "build
the API layer" and "add the design system" are parts of the shape, not entries on this list. If an
entry cannot be finished in that sentence form, it is not yet a candidate.

### Step 2 — Strike the fragments

Strike every entry whose only value is that a later entry needs it, and fold it into the entry that
gives it value. A cut that needs a later cut to be worth anything is not a slice but a fragment of
one — `<CORE>/roles/loaders/principal_pm_global.md` owns that rule, and this step is where it is
applied to a design rather than to a program.

This is the step that catches infrastructure built ahead of its subject. A checker with nothing to
check is not a step forward, however finished it looks.

### Step 3 — Separate dependency from preference

For every remaining pair, ask **can the later one be built at all without the earlier one?** — not
whether building it first would be tidier. A stated order is often a preference wearing a
dependency's clothes, and the two behave differently the moment the build slips: a real dependency
blocks, a preference reorders for free.

Record each answer as a typed edge in § 7, with the reason on the same row. An edge with no reason
is a preference that has been written down as a fact.

### Step 4 — Size each one against a reached-when

A slice is the right size when someone who **did not build it** can check it is finished from the
outside. Write the *Reached when* before deciding the slice is settled — the size follows the
checkable bar, not the other way round.

- **Too broad** when a plausible intermediate result could change the slice's direction or its
  acceptance. Two answers are hiding inside one slice.
- **Too narrow** when its result cannot change what happens next. Nothing is learned by finishing
  it, so it is a task inside a slice rather than a slice.

Cut where the decision changes, not where the size is convenient.

### Step 5 — Order by what each slice falsifies

**The first slice is the smallest reversible one that proves the shape** — not the foundation the
rest will need. A first slice sized to the whole architecture cannot be wrong cheaply, and being
wrong cheaply is the one thing a first slice is for.

After the first, every slice's place in the order carries a reason: what an earlier slice must have
settled for it, or what it de-risks for the later ones. A slice that could sit anywhere in the order
says so plainly; a number is not a reason.

### The four tests one slice passes

Apply all four to every block in § 6. A slice that fails one is not yet a slice.

1. **It delivers something observable.** After it, something works that did not work before, and a
   person can watch it happen.
2. **Its inputs already exist when it starts.** Nothing it needs is still being built beside it.
3. **It states what it does not include** — the adjacent work a reader would assume is inside, and
   the slice that owns that instead.
4. **Its place in the order is a reason**, not a number.

### Six cuts that look like slices and are not

Hunt these by name before § 6 is settled. The first five are the Principal PM's, at
`<CORE>/roles/loaders/principal_pm_global.md` § *You are not a scheduler*, applied here to a design;
the sixth is what a plan drifts into when it has a monitor in it.

- **A dependency stated as an ordering preference** — a fact and a habit are not the same thing.
- **A slice whose only value is that a later slice needs it.**
- **A slice no finish line claims.**
- **A slice no project would own any of** — which project owns which seed is settled at the cut,
  not here, and a slice may well split across two.
- **A milestone that only restates its last task's completion.**
- **A slice whose completion evidence is that someone kept watching.** Observation is not delivery;
  a poll that reports no change keeps a plan alive without advancing it
  (`huangruiteng/loopx`, `skills/loopx-pr-program/SKILL.md`: "Quiet monitor polls keep liveness but
  do not count as delivery progress").

---

# Part C — The cut

## 6. The slices

The owner has settled the direction: complete workflows, starting with one small loop (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). On 2026-12-08 the owner re-cut the order, because `pick-and-see` could not start: its entry gate waits on server contracts the journey server does not offer (RC-2). The first slice is now the approved look with one real reading, read-only. Installation and CI stay second. `pick-and-see` and the other expansions follow, each entering when its own server contracts exist (`products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`). RN-10 and RN-15 record that authorization; the eight slices below carry it.

Every slice includes the native adapters, core policy and surface behavior its workflow needs. None delivers a shell or infrastructure for later value. All implemented surfaces follow § 4, including truthful waiting, accessibility, recovery and motion. Partial development coverage must be distinguished from absent server capabilities; only the complete release claims the whole PRD.

Commands below are acceptance obligations to implement, not results from this document-authoring run. They supplement applicable NFDR checks, including Behave, without replacing the accepted test strategy (`products/ka-desk/docs/nfdr.md:L638-L698`). Run from the product root. Each named test file must exist, collect at least one test, report no failures and exit zero. Artifacts here are build/test outputs, not additional product persistence.

Before starting a slice, establish its real server entry contracts. Fixtures support isolated development but cannot establish external readiness or satisfy real-server acceptance. The missing contracts in Open Questions remain external gates, not server work scheduled inside ka-desk. `look-and-read` is the one slice whose entry contracts the server offers today, which is why it is first (RC-2).

### S-1 — Show the approved look, with one real project read live

- **Slug:** `look-and-read`
- **Delivers:** After this, the owner can open one named project of one instance and see its journey live in the approved look, with nothing on the screen that asks for a move.
- **Reached when:** On first use, add an instance through the ordinary folder chooser. Find its core as a host or a satellite, or choose one when none is found. See the missing-tools screen when a needed tool is absent. The server cannot list projects yet, so the owner names the project in a labelled field, "Project name", under the instance in the project list, beside the line saying its projects cannot be listed yet, and opens it with "Open the project" or Enter. The control is offered only once the field holds text, and is withdrawn with the reason while the server cannot be reached, the text kept. Focus is in the field when the list opens with no project open for that instance, and Escape closes the list. The chosen folder joins the list before any reading. The project opens on `read_journey`'s answer for the typed name. When `read_journey` refuses, for a missing journey folder or a journey file it could not read, the server's answer shows under the instance, in its words, with the typed name kept and focus in the field. The instance is not marked missing on it, and the refusal is not read as "has no journey yet". An answer from `read_change_step` or `read_walk_states` alone opens nothing, and is not shown as the named project's state while `read_journey` is refused. The listed instance offers "Remove from the list", which asks first and touches no folder, so a wrong folder can be taken off. ka-desk never works the list out from folders (RN-16, RN-18). The project view opens in the approved look: the scene with its depth, the panels and the trail band, drawn from the server's three readings and nothing else. What is running now names the running step, with no role. The step's place in the chain says it cannot be shown yet, because none of the three readings gives the chain (RN-21). Where the project stands shows the open station and the seed being worked with its stations; the finish line's place says it cannot be shown yet. The seeds not yet picked say they cannot be shown yet, and the trail band shows its counts. What waits leads with "Nothing waits on you that ka-desk can show", above one line for each kind the server cannot give. The header and the window title read "Walk running" or "State cannot be shown yet", never "Resting". Each shown item's path has its copy control. No move control and no answer field is shown. A change on disk appears within 2 seconds with no reload, and moves no focus. Stop the server: every part keeps its reading marked old, the window stays responsive, and the reading returns on its own. Pause and macOS reduced motion each stop all motion, with every state's word kept. Focus is visible and starts on the leading line; the layout reflows in a narrow window and at 200% text; offline, fallback typefaces draw every part. On reopening, ka-desk returns to the same project from its one setting; when the server refuses that project, the project list is the body, with the refusal under its instance and the field empty. A damaged setting is set aside and the screen says where. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `cargo test -p ka-desk-app --test architecture`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm --dir web exec vitest run` and `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` pass. `web/tests/e2e/look-and-read.spec.ts` exists and collects at least one test. Committed scripted servers answer the three readings at tracker18's size and with 79 trail stations, and the timing test shows a changed answer on screen within 2 seconds at both. A development build on a real Mac opens one of the owner's real projects through the real server of that instance's core. The owner sees the scene, the parts and a live change, and stops the motion.
- **Rests on:** §§ 2–4; no earlier slice. Entry requires only what the server offers today: its start contract (NFDR QC-21, QC-39) and the declared shapes of `read_journey`, `read_change_step` and `read_walk_states`. Today's server does not say whether a folder is an instance: a call that names `instance_root` is checked only for being an absolute path, and a reading of a project with no journey folder under that root is refused with the same words whether the folder or the name is wrong (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L84-L91,L520-L528,L1621-L1638`, checked 2026-12-08). So a refused first reading is shown in the server's words and is not read as the server's judgement of the folder, and SRS FR-9 still holds, because ka-desk judges nothing from the folder's files (RN-18). The reading whose answer opens the project view, and whose refusal is shown, is `read_journey`. `read_change_step` and `read_walk_states` answer for a name with no project folder, so neither opens a project on its own (`server.py:L415-L421,L469-L473,L1311-L1347`, checked 2026-12-08; RN-20). No action, eligibility, admission, liveness or project-listing contract is required.
- **Traces to:** PRD § Core Features, The project view, Live, Finding KensaiApp, Saying what is missing, Paths, not documents, Plain words and Motion that can be stopped; § UX Notes, The look is the approved look and Motion is part of the product; § Key Use Cases, 2 and 3; SRS FR-1, FR-6–FR-8, FR-10 (the removal), FR-12–FR-33, FR-50, FR-53–FR-65, NFR-1–NFR-4, NFR-6–NFR-13, NFR-15–NFR-17, DR-1–DR-4, DR-8–DR-10, C-1–C-4, C-8; UXD UX-F2, UX-F3, UX-F5 while the server cannot list projects, UX-F6 steps 3–8, UX-F9, UX-S1–UX-S7, UX-S9–UX-S14, UX-I5, UX-I7–UX-I11, UX-I14–UX-I21 and § 8.
- **Moves toward:** The PRD's bars Live, Finds KensaiApp by itself, Says what is missing, Motion can be stopped and Shows the design, as the finish line reads them (`system/projects/ka-desk/finish_line.md:L12-L21`; PRD § Success Metrics).
- **Not in this slice:** Any control that asks for a move or sends an answer (`pick-and-see`, `run-and-stop`, `answer-and-follow`, `advance-journey`); the full lists of seeds and trail entries with their find field (`find-and-copy`); server-listed projects, several instances and switching between them (`switch-and-continue`), while "Remove from the list" on the one instance this slice lists stays here, because UX-F6 step 8 needs a way to take a wrong folder off; the installer and CI (`install-and-use`). What waits on the owner, the finish line and the seeds not yet picked are not shown, because the server does not give them; their places say so, as FR-29 requires. The change in flight and its step lines shown in *Where the project stands*, as UX-F2 step 3 and UX-S5 place them: by the owner's answer of 2026-12-26 they stay in *Running now* for this stage, with the steps the walk waits on and those ka-desk kept. They move in a later stage, once the journey server gives the chain. The owner named that condition and no slice; `run-and-stop` is the slice whose *Traces to* already carries UX-F2 and SRS FR-25 (RN-27).
- **Why here in the order:** It is the smallest reversible slice that proves the shape's reading direction, through the adapters, the ports, the view records, the surface and the motion. It is also the one slice whose entry gate the server meets today. `pick-and-see` could not start (RC-2), so a first slice that needs no missing contract is what lets the build begin; the request direction is proven next, in `pick-and-see`.

### S-2 — Install a CI-checked disk image and use the first workflow

- **Slug:** `install-and-use`
- **Delivers:** After this, the owner can download a CI-checked installer, install ka-desk, open it from its icon and see one real project live in the approved look, without a terminal.
- **Reached when:** Download the published disk image, install and open on the owner's Mac, accepting the unknown-developer warning by hand. Find the instance and its core through ordinary first use, name the project, and see it read live from the icon-launched app. Repeat with a new installer and the retained permitted setting. Verify login PATH, missing tools, offline fonts and ordinary window behavior. The installer adds only ka-desk, with no updater, network listener or test bridge. **Machine bar:** `cargo test -p ka-desk-app --test architecture`, `cargo test -p ka-desk-app`, and `cargo tauri build --target universal-apple-darwin --bundles dmg` pass. A `.dmg` exists under `target/universal-apple-darwin/release/bundle/dmg/` and its app bundle opens. The committed CI workflow must run the applicable NFDR checks and the `look-and-read` browser check, `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`, on a clean checkout, then build the disk image from that checked revision. Its run must succeed, retain the test results and disk image, and link both to the same commit. The workflow lives under the instance root at `.github/workflows/ka-desk.yml`; product commands run in `products/ka-desk`. A failed required check must prevent the image being offered as checked. The downloaded image must be that checked artifact. The downloadable asset and native installation evidence are required; browser tests cannot replace them (RN-14).
- **Rests on:** §§ 2–4 and `look-and-read`, for an app that shows a real project after installation. No other slice is a prerequisite for this workflow. A release claiming the whole PRD requires all slices, external gates and every PRD acceptance bar.
- **Traces to:** PRD § Success Metrics, Installed and opened as an app, § UX Notes and § Gates & External Dependencies; SRS FR-1–FR-7, FR-20, NFR-6–NFR-7, NFR-17, C-1, C-5–C-9, AC-1–AC-2, AC-5; UXD UX-F6, UX-I18–UX-I21; CI and second position: the owner's answers, `products/ka-desk/docs/trail/sdd/cycle-3.md:L25` and `products/ka-desk/docs/trail/sdd/cycle-4.md:L83-L84`.
- **Moves toward:** Installation and ordinary daily opening (`system/projects/ka-desk/finish_line.md:L12-L21`; PRD § Success Metrics).
- **Not in this slice:** Seed picking (`pick-and-see`), launcher control (`run-and-stop`), answers (`answer-and-follow`), remaining role moves (`advance-journey`), list reach (`find-and-copy`), instance switching (`switch-and-continue`), automatic updating (outside the PRD), or an implementation slice made only of weeks of watching. The PRD's observation period remains release acceptance evidence.
- **Why here in the order:** The owner keeps installation and CI immediately after the first slice (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`; `products/ka-desk/docs/trail/sdd/cycle-4.md:L83-L84`). This exposes clean-build, packaging, icon-launch and native-webview failures before any action is added. CI checks the useful first workflow rather than standing alone as infrastructure.

### S-3 — Ask for a seed pick and see what was picked

- **Slug:** `pick-and-see`
- **Delivers:** After this, the owner can ask the PM to pick when the server offers it, and see the resulting picked seed in the project already open.
- **Reached when:** On a resting project opened by `look-and-read`, "Next move" offers "Ask the PM to pick" when the server offers it, with its role. Press once: the control is replaced by the started mark naming the PM and "just now". Completion shows only after a later reading establishes the picked seed, with its movement and word. Withhold the reply, double-press, quit and reopen, and disconnect: no duplicate is admitted and no unobserved result is claimed. Preserve the unknown-result experience in RN-7. Show a refusal and its server reason without changing the journey. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/pick-and-see.spec.ts` pass. The named browser test and scripted reconciliation fixtures exist. A real Mac window completes the pick and the observed result against a prepared project; server conformance proves duplicate exclusion across restart.
- **Rests on:** §§ 3–4 and `look-and-read` for the app, the named project, the live reading and the view the picked seed appears in. Entry requires a seed-pick offer with role attribution, eligibility, admission and request/run reconciliation. Tool discovery alone is insufficient. Full launcher and stopped-answer contracts are not entry requirements. The re-cut leaves this entry gate unchanged (`products/ka-desk/docs/trail/sdd/cycle-4.md:L85-L87`).
- **Traces to:** PRD § Core Features, Every journey move from the screen and Which role ran it; § Key Use Cases, 4; § UX Notes, A move was asked for and A move was refused; SRS FR-42–FR-49 (seed-pick subset), FR-51–FR-52, NFR-5, NFR-14–NFR-15, DR-6; UXD UX-F4, UX-S4, UX-I1–UX-I3, UX-I8, UX-A9.
- **Moves toward:** The PRD's bars Moves go through their owner and Never ahead of the disk, from one window (`system/projects/ka-desk/finish_line.md:L12-L21`; PRD § Success Metrics).
- **Not in this slice:** First use, core finding, settings and the live reading (`look-and-read`); launcher control (`run-and-stop`); question answering (`answer-and-follow`); the remaining role moves and owner choices (`advance-journey`); complete list reach (`find-and-copy`); several instances (`switch-and-continue`); installation (`install-and-use`).
- **Why here in the order:** One role-owned intent followed by a confirmed reading is the first test of the request direction: the latch, the acknowledgment and the reconciling read. Whichever action slice lands first builds § 3's `request-state` part and its ports, and the owner's order makes that this slice. It enters when its own server contracts exist; among the action slices its place is the owner's preference, not a dependency (§ 7).

### S-4 — Start work, follow it and stop it

- **Slug:** `run-and-stop`
- **Delivers:** After this, the owner can start eligible work, follow its running step and role, and stop it from the same project view.
- **Reached when:** From a prepared eligible project, start a server-offered launcher and follow the current chain, step, role and gate. Distinguish the start acknowledgment from an observed run. Confirm a stop; distinguish its acknowledgment from the observed end. A launcher observed without a press here names no initiator. Exercise refused start/stop, lost replies, reconnect, restart, withdrawn eligibility and a server-confirmed gone run. Keep gone work under waiting, retain last readings on failure and never check a process locally. Elapsed time changes no state by itself. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/run-and-stop.spec.ts` pass. The named browser test and launcher/run fixtures exist. Real-server conformance establishes start, observation, stop and duplicate exclusion for each supported launcher kind; release coverage must match the server's declared offers.
- **Rests on:** §§ 3–4 and `look-and-read` for the working app, the named project and the reading boundary; it builds or extends § 3's request boundary (§ 7). Entry additionally requires launcher eligibility, actor classification, run/start-time observation, liveness and stop reconciliation. It requires no seed picked in ka-desk, so `pick-and-see` is not a dependency.
- **Traces to:** PRD § Core Features, Every journey move from the screen and Which role ran it, and § UX Notes, running and gone states; SRS FR-25–FR-26, FR-31–FR-37, FR-42–FR-54, NFR-5, NFR-14–NFR-16; UXD UX-F2–UX-F4, UX-F8–UX-F9, UX-I2, UX-I4, UX-I9, UX-I11, UX-I14, UX-I22.
- **Moves toward:** Following and controlling real work without the screen getting ahead of disk (PRD § Success Metrics; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** Creating a prerequisite station via another role move (`advance-journey`), answering questions (`answer-and-follow`), full-list search (`find-and-copy`), instance management (`switch-and-continue`) or installation (`install-and-use`). Prepared eligible projects let this workflow stand alone.
- **Why here in the order:** Testing a long-lived run after the first short request loop is a preference. Start/stop attribution and liveness are different contracts; after `install-and-use`, this slice can precede the other expansions once its own server contracts exist.

### S-5 — Answer a stopped question and follow its receipt

- **Slug:** `answer-and-follow`
- **Delivers:** After this, the owner can read a stopped step's question, answer it in the window and see when the asking role takes the answer.
- **Reached when:** Open the leading stopped question, type and send through the server, see sent before taken, and show taken only from a later valid reading. Follow the subsequent server state without claiming the answer automatically resumed work. Exercise refusal, an answer given elsewhere, uncertain submission, disconnect/recovery, closing the field and quitting with unsent text. Retain the draft in every prescribed case. A definition question offers its path outside the app and never acquires an in-app editor. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/answer-and-follow.spec.ts` pass. The named browser test and answer fixtures exist. A real stopped question reaches its asking role through the server and is subsequently observed taken, with no ka-desk journey-file write.
- **Rests on:** §§ 3–4 and `look-and-read` for the working app and the authoritative reading; it builds or extends § 3's request boundary. Entry requires the server giving a stopped step's question, with question identity/revision, submission and sent/taken/refused reconciliation. The stopped work may have been started outside ka-desk, so neither `run-and-stop` nor `pick-and-see` is a dependency.
- **Traces to:** PRD § Core Features, Answering in the app and Paths, not documents; SRS FR-31–FR-36, FR-38–FR-41, FR-50–FR-54, NFR-8, NFR-10, NFR-14, DR-5, DR-8; UXD UX-F1, UX-I6, UX-I9, UX-I11–UX-I14 and § 8.
- **Moves toward:** Answering what waits while preserving input and showing only observed receipt (PRD § Success Metrics; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** Starting or stopping work (`run-and-stop`), acting on owner-choice items (`advance-journey`), searching complete lists (`find-and-copy`), instance switching (`switch-and-continue`) or installation (`install-and-use`). Reading or editing definition documents remains outside the PRD.
- **Why here in the order:** This tests text retention and answer receipt, not another role-move form. It can precede `run-and-stop` or `pick-and-see` if the answer contract becomes available first.

### S-6 — Take the next offered journey step and review its result

- **Slug:** `advance-journey`
- **Delivers:** After this, the owner can use every remaining server-offered role move, including resolving an owner-choice item, and review the resulting journey position.
- **Reached when:** On prepared project states, use the server's complete set of role-move offers and supplied owner-choice items. Ask the named role, see its acknowledgment and observe the resulting seed, station or trail state. Exercise confirmation, drop-reason retention, cancellation, refusal, a withdrawn action and uncertain submission. Waiting precedence, resting/no-journey states and all five project parts remain truthful. Complete an offer-by-offer conformance matrix against the server's declared capabilities; a fixed local roster or only a second hard-coded button fails. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/advance-journey.spec.ts` pass. The named browser test, role-move fixtures and offer-coverage matrix exist. Real-server runs establish the corresponding observed outcomes, through the owning roles.
- **Rests on:** §§ 3–4 and `look-and-read` for the project context the offers act on; it builds or extends § 3's request boundary. Entry requires each offered role move's typed arguments, eligibility and outcome reconciliation, plus owner-choice identities. Prepared projects remove a dependency on running launchers or answering stopped work in this app.
- **Traces to:** PRD § Core Features, Project view, Every journey move from the screen, Which role ran it and Paths, not documents; SRS FR-21–FR-24, FR-27–FR-37, FR-42–FR-54, FR-61–FR-62, NFR-5, NFR-14–NFR-16; UXD UX-F3–UX-F4, UX-I1–UX-I3, UX-I6, UX-I9, UX-I11, UX-I14.
- **Moves toward:** Every eligible role-owned move from the window and visible waiting decisions (PRD § Success Metrics and § Scope (In); `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** Launcher control (`run-and-stop`), stopped-answer submission (`answer-and-follow`), complete searchable collections (`find-and-copy`), instance management (`switch-and-continue`) or installation (`install-and-use`). It adds no local journey rules or document editor.
- **Why here in the order:** It tests whether the request contract generalizes across supplied arguments and outcomes. Reading it after `pick-and-see` and `run-and-stop` is a preference; neither is technically required.

### S-7 — Find any seed or trail entry and copy its path

- **Slug:** `find-and-copy`
- **Delivers:** After this, the owner can find every unpicked seed or trail entry by name and copy its path without losing the live project context.
- **Reached when:** At the smaller reference size and with 28 unpicked seeds and 79 trail stations, use bounded previews and each full-list layer. Find by part of a name, preserve server order, reach every supplied entry and copy its path. Refresh without moving focus or scroll; return to the same project context. Check waiting/resting layouts, narrow reflow, large text and keyboard return. The two-second update bar still holds. **Machine bar:** `pnpm --dir web exec playwright test tests/e2e/find-and-copy.spec.ts`, `pnpm --dir web exec vitest run tests/ui`, and `cargo test -p ka-desk-core` pass. The named browser test and small/large fixtures exist. Check the real initial Mac window without resizing it to pass, including native clipboard behavior.
- **Rests on:** §§ 3–4 and `look-and-read` for the live project view and its path control. Entry requires the complete seed collection from the server; the trail is given today. An unavailable collection is not a successful empty-list case.
- **Traces to:** PRD § Success Metrics, Readable at both sizes, and § Core Features, Paths, not documents; SRS FR-27–FR-30, FR-33, FR-50, FR-61–FR-62, NFR-1, NFR-12; UXD UX-F7, UX-I5, UX-I11, UX-I14, UX-I18 and § 8.
- **Moves toward:** Complete reach by name at both sizes while waiting stays first (PRD § Success Metrics; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** New journey actions (`advance-journey`), launcher control (`run-and-stop`), answer submission (`answer-and-follow`), instance management (`switch-and-continue`) or installation (`install-and-use`). The paths of the single items the project view shows are already copied by `look-and-read`. A document reader remains outside the PRD.
- **Why here in the order:** Its separate risk is preserving layout and DOM continuity under volume. It can lead the expansions after `install-and-use`; placing it after action expansion is preference only.

### S-8 — Change projects or instances and continue safely

- **Slug:** `switch-and-continue`
- **Delivers:** After this, the owner can manage several instances, switch projects during outstanding work, and continue without mixing readings, requests or drafts.
- **Reached when:** Add, remove and reselect instances and their server-listed projects, including instances sharing one core and instances using different cores. Switch during an outstanding request of an installed action workflow and return to its actual outcome. Verify late replies cannot repaint the new project; loss of one core leaves another usable. Reopen the last project; handle a missing instance or vanished project through the specified fallback. Persist only the allowlisted setting. For every other installed action workflow, switch away and back with its request or text pending and preserve the specified state. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/switch-and-continue.spec.ts` pass. The named browser test and multi-instance fixtures exist. Repeat isolation and recovery against real instances in the Mac window.
- **Rests on:** §§ 3–4 and `look-and-read` for the app, the first instance and the named project. Entry requires per-instance project discovery and capability/read/request scoping. No action workflow is required to prove switching; each installed one must then satisfy this cross-workflow bar.
- **Traces to:** PRD § Core Features, Project switcher and Finding KensaiApp, and § Data & Privacy; SRS FR-6–FR-20, FR-45–FR-47, FR-53–FR-54, FR-63–FR-65, NFR-2–NFR-4, NFR-9, DR-1–DR-3, DR-8–DR-10; UXD UX-F5–UX-F6, UX-F9, UX-I6–UX-I8, UX-I16–UX-I19.
- **Moves toward:** Ordinary daily use across the owner's instances without losing truth or input (PRD § Core Features and § Data & Privacy; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** New move/launcher/answer types (`advance-journey`, `run-and-stop`, `answer-and-follow`), full-list search (`find-and-copy`) or installation (`install-and-use`). First-instance settings integrity and recovery already belong to `look-and-read`.
- **Why here in the order:** It tests identity and lifetime across sessions without needing the complete action set. It can lead the expansions after `install-and-use`; later action implementations must repeat the relevant switching checks.

## 7. The order, and why

This projects § 6's `Rests on` fields. Among the table's relations, only `depends_on` imposes a technical prerequisite. The owner fixes `look-and-read` first and `install-and-use`, including CI, second (`products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`). `pick-and-see` and the five other expansions follow, and each enters when its own server contracts exist, so none depends on another. Every one of them consumes the working app, the named project and the live reading that `look-and-read` delivers; none requires that a seed was picked, a launcher started or an answer sent in ka-desk. The first action slice to land builds § 3's `request-state` part and its ports, and the later ones extend it; which one that is follows the owner's order and the server's contracts, not a dependency. Do not encode the owner's priority as a false technical dependency.

| From | Relation | To | Why — the reason this holds |
|---|---|---|---|
| `install-and-use` | `depends_on` | `look-and-read` | Installs an app that already shows a real project live. |
| `pick-and-see` | `depends_on` | `look-and-read` | Adds the first request to the live reading and the view that show its result. |
| `run-and-stop` | `depends_on` | `look-and-read` | Adds launcher control to the running-now part and the reading boundary. |
| `answer-and-follow` | `depends_on` | `look-and-read` | Adds the answer field and its receipt to the view and the authoritative reading. |
| `advance-journey` | `depends_on` | `look-and-read` | Extends the project context the offers act on with every remaining role move. |
| `find-and-copy` | `depends_on` | `look-and-read` | Extends the live view and its path control with the two full lists. |
| `switch-and-continue` | `depends_on` | `look-and-read` | Extends the first instance and the named project across project identities. |
| `install-and-use` | `validates` | `look-and-read` | Clean CI builds and icon launch test packaging, native services and PATH outside the development harness. |
| `pick-and-see` | `validates` | `look-and-read` | A pick shown only by a reading issued after acknowledgment tests the reading sequence and generation rules under a request. |
| `run-and-stop` | `validates` | `pick-and-see` | Long-lived runs test whether acknowledgment and observation remain distinct; holds when `pick-and-see` lands first, as the owner orders. |
| `advance-journey` | `validates` | `pick-and-see` | Varied offers test whether the first action is a reusable contract rather than a special case; holds under the same order. |
| `find-and-copy` | `validates` | `look-and-read` | Large collections test live reading and layout under required volume. |
| `switch-and-continue` | `validates` | `look-and-read` | Switching with readings and requests outstanding tests identity and late-response isolation. |

## 8. Slice → seeds

A slice is not a seed. The Principal PM cuts it into one or more 根回し Nemawashi seeds under `<CORE>/roles/loaders/principal_pm_global.md`, using `<CORE>/templates/journey-templates/nemawashi_template.md`. This section maps the fields; it sets no route.

**Repeats** binds each seed; **divides** gives each seed only its independently useful share; **stays here** belongs only to the relationship among slices.

| Slice field | Seed section | Across the seeds |
|---|---|---|
| **Slug** | recorded in `## Source` as the slice this seed came from | repeats |
| **Delivers** | `## What it is` | divides — each share must be worth something on its own, or it is a fragment (§ 5 step 2) |
| **Rests on**, the SDD sections it realizes | `## What it is` | repeats |
| **Moves toward** | `## What it is` | repeats — a seed that advances no finish line is a finding |
| **Traces to**, and this SDD's path | `## Source` | repeats, narrowed to what the seed's share touches |
| **Rests on**, the slices it names by slug | `## Relation to existing work` | repeats — the order *among* these seeds is decided at the cut and is not in this SDD |
| **Not in this slice** | `## Out (later / elsewhere)` | repeats, and grows — each seed also fences off its siblings' shares, naming the seed that owns each |
| **Reached when** | the bar each 宿場 Shukuba opened from that seed is closed against | divides — the slice's own bar is met when the last of its seeds closes |
| **Why here in the order** | — | stays here |

**A seed's `## Stations — dynamic checklist` is not in this table, and that is a decision.** No
field of a slice maps to it: the route a seed is walked by is the PM's, drawn at the cut and after
it, and nothing in this document proposes one. An SDD that named the change units a slice should
break into would be writing the PM's checklist under another name — and a route written by the seat
that designed the thing anchors the seat that has to walk it, however plainly it is labelled a
suggestion. The owner's call, 2026-08-26.

**No field lands in exactly one of the seeds.** Where one looks as though it should — a dependency
in *Rests on* that only one seed turns out to consume — the edge in § 7 was drawn coarser than the
work it constrains. That is a finding about § 7, not a call to be made at the cut.

**A slice that cannot fill one of these fields is not yet a slice — go back to § 5.** The rule
survives the cut being one-to-many and binds harder for it: an unfillable field is no longer one gap
in one seed, it is the same gap in every seed the slice yields. A slice whose *Delivers* is vague
cannot be divided into shares that each stand on their own, and a slice with no fence leaves every
one of its seeds without one.

---

# Part D — What the cut costs, and what it cannot reach

## 9. Trade-offs taken

- **TO-1:** Ports and typed view records add translation work. They buy one place for freshness and pending-state rules; undoing them requires merging core policy into native handlers and replacing contract tests. This retains ADR-0004 and ADR-0008.
- **TO-2:** Polling spends repeated reads and part of the two-second budget. It buys the transport already accepted in ADR-0005; replacing it with server push changes the adapter, not the view or acknowledgment rules.
- **TO-3:** Refusing local fallbacks leaves some product features unavailable until the server supplies them. It buys the single source required by SRS C-2 and NFR-15; undoing it would change upstream requirements, not merely an adapter.
- **TO-4:** No durable request ledger requires the server to resolve admission and restart ambiguity. It buys the persistence boundary in SRS FR-63; a local ledger would need a changed SRS and PRD, not a hidden reliability fix.
- **TO-5:** The test bridge makes automated page/core behavior observable, but does not prove the actual native webview. Retain native release checks; replacing the bridge would require a test route that still reaches the real core (ADR-0009).
- **TO-6:** The first increment proves only the reading direction and defers the request direction to `pick-and-see`. It buys a first slice that can start against the server as it stands, which the owner chose on 2026-12-08 after `pick-and-see` could not start (`products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`); the earlier acceptance of seed picking first is `products/ka-desk/docs/trail/sdd/cycle-3.md:L25`. Reversing the first workflow requires a fresh product-value decision.
- **TO-7:** A field where the owner names the project stands in for the server-listed switcher the PRD gates. It buys a way to open a project before the listing contract exists; undoing it costs removing one field and its tests when `switch-and-continue` brings the server's list (RN-16).

## 10. Re-cut record

### RC-1 — Start with a complete viewing-and-action loop

- **Date:** 2026-12-05.
- **Trigger and deciding seat:** The owner rejected the read-only-first cut and asked the CTO to propose small, complete workflows. The product-value and boundary call belongs to the CPO (`products/ka-desk/docs/trail/sdd/cycle-2.md:L17-L25`).
- **Before:** Version 2 separated a broad read-only view, all journey moves, stopped answers, large lists and installation.
- **After, as proposed in that round:** § 6 starts with one seed-pick/observe loop, then expands through running work, answers, remaining role moves, list reach, instance switching and installation.
- **What stays:** The accepted runtime, languages, parts, seams, persistence boundary and truthful request lifecycle in §§ 2–4 remain. RN-7's confirmed uncertain-result presentation remains. This re-cut does not supersede an ADR.
- **What stops:** A read-only development increment is no longer the first delivery; all role and launcher actions no longer form one large action slice. Every request invariant needed by seed picking moves into the first slice.
- **Order effect:** Every later slice consumes the first working app boundary. None requires another later workflow; its own external contract remains an entry gate.
- **Resolution:** The owner accepted the exact cuts, placing installation and CI immediately after seed picking (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). RN-10 records the fold; no owner decision remains from this re-cut.

### RC-2 — 2026-12-08 — The first slice could not start, so a read-only look with one real reading goes first

- **Deciding seat:** The trigger is step 3's, no slice left that can be started, which is the CTO's. What goes first in its place is product value, the CPO's, and the owner answered it (`products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`).
- **Prior assumption:** Version 5 placed `pick-and-see` first, with an entry gate of instance validation, project enumeration, a role-attributed pick offer, admission and request/run reconciliation (version 5 § 6 S-1, *Rests on*).
- **Observed reality:** On 2026-12-08 the owner reported that the slice could not be started as cut, because the journey server offers none of those contracts (`products/ka-desk/docs/trail/sdd/cycle-4.md:L61-L89`). The finding `docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md` § *What the server still does not give* lists them as the development instance's work, items 7, 8, 10 and 12.
- **Retained:** The shape, the parts, the seams, the persistence boundary and the request lifecycle in §§ 2–4. Installation and CI stay second. `pick-and-see` and the five other expansions keep their scopes and their entry gates. RN-7's unknown-result presentation stands. No ADR is superseded, because no seam moved.
- **Changed:** § 6 opens with `look-and-read`, which shows one named project in the approved look from the three readings the server gives, read-only. `install-and-use` installs and checks it in place of `pick-and-see`. Every `depends_on` edge in § 7 now points at `look-and-read`. The owner names the project, because the server cannot list them (RN-16).
- **Stopped:** A first slice that waits on a server contract the server does not offer. Deriving a project list from folders, which the owner ruled out in the same answer.
- **Still unresolved:** When the server will offer the contracts `pick-and-see` and the later slices need; that is the development instance's work and the PRD's gate (`products/ka-desk/docs/PRD.md:L552-L577`). The experience of the field where the owner names the project was answered for the CDO by the stand-in on 2026-12-08 and folded in version 7 (`products/ka-desk/docs/trail/sdd/cycle-5.md` § 2.1; RN-16). Whether a refused first reading may be read as the server's word on the folder was answered on 2026-12-08 by the stand-in in the CTO's seat, not by the owner, and folded in version 8 (`products/ka-desk/docs/trail/sdd/cycle-6.md` § 2.2; RN-18, RN-20). Nothing from this re-cut stays open on the companion.

## 11. Technical risks

| Risk | Observable trigger | Response |
|---|---|---|
| Missing server discovery or gated contracts | Instance validation/project listing or a required typed field cannot be obtained from the selected core | Do not start a slice whose entry contract is absent; develop fixtures only as ka-desk-side evidence. `look-and-read` needs none of them, so the build begins there (RC-2). Keep C-9 release gate explicit. |
| Unresolved request-observation gap | A started request can be missed before any read sees it, or restart permits duplicate admission | Keep the action unavailable until authoritative reconciliation. Require server conformance before any action slice reaches its bar, starting with `pick-and-see`. |
| Stale or interleaved replies | A previous project's reply arrives late, or a pre-request read arrives after acknowledgment | Reject by identity/generation; require post-acknowledgment observations for reconciliation; never derive success from mixed snapshots. |
| Polling cannot meet the total latency bar | Real disk change exceeds two seconds at either stated size | Measure server, polling and rendering time separately; adjust bounded cadence or adapter scheduling. If the external server dominates, report that gate; do not weaken the bar. |
| Installed app sees a different environment | Icon launch reports a tool missing that the owner's login shell finds | Exercise bounded login-PATH extraction and the git-stub check in the native release test; show precise missing-tool state. |
| Damaged settings cannot be preserved | Moving the unreadable file aside fails or a target already exists | Keep original bytes untouched, do not overwrite or partially load, and expose the failure. |
| Browser tests conceal native behavior | Real Mac focus, motion, clipboard, window or shell behavior differs | Fail native acceptance even when browser tests pass; repair the adapter or page against the real window. |
| Capability evolution outgrows the agreed schema | A server advertises a changed or unknown shape that cannot be validated | Reject that response honestly; require compatible contracts for the no-new-installer promise before release. |
| A named project the server cannot read | The owner types a name the instance holds no project for, chooses a folder that is not an instance, or `read_journey` refuses the first reading for either reason or because a journey file could not be read | Show the server's answer under the instance in its words, keep the typed name with focus in the field, and keep the instance listed without a missing mark, with "Remove from the list" offered. Open the project view only on `read_journey`'s answer; an answer from `read_change_step` or `read_walk_states` alone opens nothing. Never read the refusal as the server's judgement of the folder, never scan folders for projects, and never judge the folder an instance from its files (RN-18, RN-20). |

## 12. What this design is not

The PRD owns product value, scope and success; the SRS owns requirements; the UXD owns observable experience. This design changes none of them. A development increment is not a claim that their complete promises have passed.

This document authors neither a new ADR nor an individual change design. Existing ADR-0001–0010 remain its recorded architectural baseline; ADR-0010 supersedes ADR-0003 and moves no seam of this design. § 2, § 9 and Review Notes surface the added decisions for the Principal Architect's decision record.

The cut does not authorize ka-desk to implement missing server capabilities, add document editing, create instances, add another platform, retain extra data or replace the PRD's owner acceptance with tests (`products/ka-desk/docs/SRS.md:L264-L272`; `products/ka-desk/docs/PRD.md:L430-L484`).

## SDD Review Notes

- **RN-1:** *(CTO, added)* The internal view/command boundary and named parts make ADR-0004 and ADR-0008 concrete. A pure application core protects freshness without pretending to own journey rules. No accepted runtime, language, polling or scene decision is reopened (re: §§ 2–3; source: ADR-0001–0009; SRS NFR-15).
- **RN-2:** *(CTO, added)* Scope replies by instance, project, connection generation and read sequence. The server reads files per call, so separate responses cannot be assumed atomic. These identifiers prevent a late reply from changing the wrong view (re: § 3; source: `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L13-L17`; SRS DR-8).
- **RN-3:** *(CTO, added)* Latch before dispatch, prohibit mutation replay and reconcile acknowledged requests only through reads issued after acknowledgment. Client-side timing cannot solve cross-restart admission; server correlation and admission remain entry contracts (re: §§ 3–4; source: SRS FR-44–FR-47, FR-63; NFDR QC-3).
- **RN-4:** *(CTO, added)* A fixed-destination native help command satisfies UX-I20 without exposing a generic opener. The browser navigates only following the owner's action; ka-desk performs no repository fetch (re: §§ 3–4; source: SRS FR-19, NFR-6–NFR-8; UXD UX-I20).
- **RN-5:** *(CTO, added)* If damaged-setting preservation fails, refuse writes over the original rather than invent a partial recovery. A unique preserved copy and atomic normal writes keep the SRS's bytes and persistence promise (re: §§ 3–4; source: SRS FR-65, DR-10).
- **RN-6:** *(CPO and CDO, derived clauses separately)* § 1's scope and terminus are the CPO clauses settled by the current PRD and finish line. § 4's experience and § 6's ordinary observable bars are CDO clauses derived from settled UXD flows and interactions. They introduce no new aesthetic choices. `look-and-read`'s observable bar is the UXD's own partial-information state: UX-S3's error column with UX-I10, UX-I14 and UX-I17, and the scene of UX-S14 under UX-I16 and UX-A7. The one experience it adds is the field of RN-16. The owner settled the slice boundaries under RN-10 and RN-15; RN-7 records the stand-in's confirmation of uncertain-request presentation (`products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`).
- **RN-7:** *(CDO, added)* When submission might have succeeded but cannot be reconciled, explain that its result is unknown and keep that action unavailable. This is neither a success nor a refusal and adds no retry action. The stand-in, not the owner, confirmed this experience (`products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`). It preserves the distinction between acknowledgment and observation without authorizing another submission, because SRS FR-44–FR-48 and NFR-5 forbid claiming an unobserved outcome or admitting duplicates. This settles presentation only; the server reconciliation contract remains an entry condition beginning with `pick-and-see` (re: §§ 3, 6; source: `products/ka-desk/docs/SRS.md:L152-L156,194`; `products/ka-desk/docs/UXD.md:L430-L431,921-L923`).
- **RN-8:** *(CTO, derived from the corrected enforcement record)* The server entrypoint and readable actor attribution remain the design’s requirements. Checked 2026-12-08: NFDR version 3 carries the aligned core validation/start pair and role/owner attribution (`products/ka-desk/docs/nfdr.md:L303,L505,L545`). The former re-derivation warning is removed; accepted ADR history stays unchanged (re: §§ 3–4; SRS FR-44, FR-47, FR-49, NFR-14).
- **RN-9:** *(CTO, added)* The units table uses Rust and TypeScript from ADR-0008. As checked on 2026-12-05, the card had unfilled languages and a Python test default. Checked 2026-12-08: the card names Rust and TypeScript and a Rust and web test command (`system/projects/ka-desk/project.md:L10-L14`), so the alignment this note asked for is done and a skeleton can consume both tables. No unit is mislabeled `none`.
- **RN-10:** *(CPO, owner-confirmed cut; CTO, technical order)* The owner required complete workflows beginning with a small loop (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`), then accepted seed picking first with installation and CI immediately next (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). On 2026-12-08 the owner re-cut the order, because seed picking could not start (`products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`; RC-2). The approved look with one real reading is first, installation and CI stay second, and `pick-and-see` and the other expansions follow on their own server contracts. § 6 and § 7 carry that order. § 7 keeps technical dependencies separate from this authorized priority: every later slice needs the first working app, not the installer and not another expansion. RN-14 states the CI verification design; RN-15 records what the CTO named within the owner's answer.
- **RN-11:** *(CTO, added)* § 6 names acceptance commands and test artifacts for each slice. They are future verification obligations, not existing code or claimed results. Native and owner-observed bars remain distinct from the test bridge (re: §§ 4, 6; source: SRS AC-1, AC-7, AC-9–AC-10, AC-13–AC-14; ADR-0009).
- **RN-12:** *(CTO, changed)* Later slices consume the working app, the named project and the live reading that `look-and-read` delivers. Prepared project states let seed picking, launcher control, stopped answers and other role moves proceed independently of one another; the first to land builds § 3's request boundary. Installation is second by the owner's answers in RN-10; switching and list reach can move among the expansions without requiring any action type (re: §§ 6–7; source: SRS FR-2–FR-3, FR-8–FR-12, FR-38–FR-49; RC-1, RC-2).
- **RN-13:** *(CDO, derived from changed upstream)* PRD version 8 makes the reference the expected baseline, includes soft water edges and requires quieter continuing background motion when attention is needed (`products/ka-desk/docs/PRD.md:L191-L196,323-L346`). § 4 carries these requirements without choosing their visual implementation. Checked 2026-12-07: settled UXD version 5 states the water-edge exception and quieter continuing motion (`products/ka-desk/docs/UXD.md:L3-L5,441,481-L511`). Those upstream requirements authorize removing the former alignment obligation and companion item 2.1; no answer was supplied or attributed to the owner. SRS FR-66 and AC-31 provide the corresponding requirement and verification bar (`products/ka-desk/docs/SRS.md:L172,307`). RN-10 records the owner’s separate acceptance of the workflow cuts.

- **RN-14:** *(CTO, added)* CI belongs inside `install-and-use`, because the owner explicitly placed installation and CI second (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`; `products/ka-desk/docs/trail/sdd/cycle-4.md:L83-L84`). Its checks exercise the first useful workflow, now `look-and-read`, and produce the installer for the same revision; they do not create a separate infrastructure slice. Reuse the applicable NFDR verification map and test strategy, including Behave, with fixtures rather than the owner's instances (`products/ka-desk/docs/nfdr.md:L638-L758`). A clean build, retained results, revision-linked artifact and failed-check exclusion make "CI-checked" falsifiable. Native installation and visual acceptance remain the SRS's own bars (`products/ka-desk/docs/SRS.md:L276-L307`). NFDR QC-45 names `pick-and-see`'s browser check as CI's required check (`products/ka-desk/docs/nfdr.md:L609-L626`); after this re-cut it must be re-derived to `look-and-read`'s. This SDD neither changes that enforcement store nor selects a delivery route.
- **RN-15:** *(CPO, owner's answer; CTO, the naming)* The owner's answer of 2026-12-08 sets what the first slice is and shows, and leaves its name, its reached-when, its machine bar and its trace-back to the CTO (`products/ka-desk/docs/trail/sdd/cycle-4.md:L75-L89`). The CTO named it `look-and-read`, a slug no part in § 3 carries. Its observable bar is written from the UXD's states for a server that gives some kinds and not others. Its machine half comes from the card's test command and the test strategy. Its traces are the SRS requirements a read-only live view realizes. What it shows is exactly the three readings the server's description declares, `read_journey`, `read_change_step` and `read_walk_states`, checked 2026-12-08 in the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`. Nothing in the slice derives a project list from folders, which the owner ruled out in the same answer (re: §§ 2, 6, 7, 9, 10; source: PRD § Core Features; SRS FR-29, FR-54, NFR-15, NFR-16; UXD UX-I10, UX-I17).
- **RN-16:** *(CDO, settled by the stand-in's answer, not the owner's)* The owner's answer has the owner name the project, because the server cannot list an instance's projects (`products/ka-desk/docs/trail/sdd/cycle-4.md` § 5.1). This SDD drafted a labelled field, "Project name", under the instance in the project list, and raised it for the CDO. The stand-in confirmed it in the CDO's seat on 2026-12-08, with additions (`products/ka-desk/docs/trail/sdd/cycle-5.md` § 2.1; the reasoning is `products/ka-desk/docs/trail/sdd/self_answer-8.md`). The additions are in `look-and-read`'s observable bar. The opening control is offered only once the field holds text, and is withdrawn with the reason while the server cannot be reached, the text kept. Focus is in the field when the list opens with no project open for that instance; Enter opens and Escape closes. The chosen folder joins the list before any reading. The field gives way to the server's list as soon as that server lists projects, with no new installer, and removing its code is the CTO's in `switch-and-continue` (TO-7). One clause of that answer is not folded: it called the first reading's answer "the server's word on the folder". The same seat corrected that on the UXD's round, because today's server gives no such word (`products/ka-desk/docs/trail/uxd/self_answer-7.md` § 2.1), and the settled UXD version 7 states the field without it (UX-F5, UX-F6 step 8, UX-S9, UX-I15, UX-A4, UX-A10; UXD RN-30 and RN-31). This SDD follows the UXD as settled; the technical half of that correction is RN-18. The typed name is kept as the project open last (SRS DR-2) (re: § 6 `look-and-read`, § 3 `instance-session`, TO-7, RC-2; source: SRS FR-10, FR-11, FR-12, FR-54, DR-2; UXD UX-F5, UX-F6, UX-S9, UX-I15).
- **RN-17:** *(CTO, changed)* Citations into `products/ka-desk/docs/nfdr.md` are refreshed to version 4's lines, checked 2026-12-08. The content they point at is unchanged in meaning; only its position moved when version 4 added QC-45 and QC-46 (re: §§ 3, 4, 6; RN-8, RN-14; source: `products/ka-desk/docs/nfdr.md:L3-L5`).
- **RN-18:** *(CTO, changed; confirmed by the stand-in in the CTO's seat, not the owner's: `trail/sdd/cycle-6.md` § 2.2)* Version 6 said that whether a folder serves as an instance is taken from the server's answer to its first reading. Checked 2026-12-08 against the server's source, that is false. A call that names `instance_root` is checked only for being an absolute path; the instance-root test applies only when the call leaves it out; and `read_journey` refuses a folder with no `system/projects/<project>/journey/` with one message, whether the folder or the name is wrong (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L84-L91,L520-L524,L1621-L1638`). A delivery Architect reading version 6 would mark a folder missing on a refused reading, and so show "Missing" for a typo. So `look-and-read`'s *Rests on* now says the server does not judge the folder, its *Reached when* shows the refusal in the server's words without a missing mark, and § 11's row and the first Open Question say the same. SRS FR-9 still holds: ka-desk judges nothing from the folder's files, and it no longer claims the server did. The CDO raised this on 2026-12-08 (`products/ka-desk/docs/trail/uxd/self_answer-7.md`), and the settled UXD version 7 already states the experience side (UX-F5, UX-S9). The sentence is this seat's, so version 7 drafted the correction and raised it on the companion rather than writing it as settled. The stand-in confirmed it in the CTO's seat on 2026-12-08, with the addition RN-20 records (`products/ka-desk/docs/trail/sdd/cycle-6.md` § 2.2; the reasoning is `products/ka-desk/docs/trail/sdd/self_answer-9.md`) (re: § 6 `look-and-read`, § 11, Open Questions; source: SRS FR-9, FR-10, FR-54; UXD UX-F5, UX-F6 step 8).
- **RN-19:** *(CTO, changed)* The UXD moved from version 5 to version 7 between this SDD's version 6 and this one, so every citation into `products/ka-desk/docs/UXD.md` is refreshed to version 7's lines, checked 2026-12-08; what they point at is unchanged in meaning. `look-and-read`'s *Traces to* gains UX-F5's field, UX-F6 step 8, UX-S9, UX-I15 and SRS FR-10's removal, because the settled UXD's first-use flow now ends in them, and its fence keeps removal of the one listed instance here while `switch-and-continue` owns several instances and switching. These follow the upstream change, not a new call of this seat's. The `instance-session` part now names the typed project name among what it owns, because the name is session state the core sends as the project of every reading (re: §§ 2, 3, 4, 6; source: UXD version 7, its Version line; SRS DR-2).
- **RN-20:** *(CTO, added; settled by the stand-in's answer in the CTO's seat, not the owner's)* The confirmation of RN-18 came with one addition, because the three readings do not agree on a wrong name. `read_journey` refuses a name with no journey folder. `read_change_step` and `read_walk_states` each answer for it, and each says in its own description that the project's folder need not exist (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L415-L421,L469-L473,L1278-L1347`, checked 2026-12-08). A design that opened the project view on any reading's answer would open a typo as a project whose state cannot be shown yet, and the refusal would never be seen. So `read_journey` is the reading whose answer opens the project view on the typed name and whose refusal is shown. An answer from either other reading alone never opens a project, and neither is shown as the named project's state while `read_journey` is refused. A refusal because a journey file could not be read (`server.py:L525-L528`) is shown the same way, in the server's words, and read as neither a wrong name nor a folder that is not an instance. The UXD's settled entry says "the server reads the project" and "the server refuses the reading" and names no tool, so nothing in it moves (`products/ka-desk/docs/UXD.md:L267,L288-L291`). The answer is preserved in `products/ka-desk/docs/trail/sdd/cycle-6.md` § 2.2, and its reasoning in `products/ka-desk/docs/trail/sdd/self_answer-9.md`. It left nothing on the companion, so this fold removes the file (re: § 3 *Reading, switching and recovery*, § 6 `look-and-read`, § 11, Open Questions; source: SRS FR-9, FR-10, FR-12, FR-54; UXD UX-F5, UX-S9).
- **RN-21:** *(CTO, changed; the owner's answer)* The PM raised on 2026-12-09, from the walk of `look-and-read`, that S-1's *Reached when* asked for the running step's place in the chain, which none of the three readings gives. `read_change_step` returns one entry per step the walk waits on, each with a name and a run, and `read_journey` and `read_walk_states` return no step (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L389-L397`, checked 2026-12-09). The owner answered: no gate. S-1 asks only that the step's place in the chain says it cannot be shown yet, until the journey server gives a chain, as FDR R-21 and R-68 require. S-1 waits on nothing outside the product (`products/ka-desk/docs/trail/sdd/cycle-7.md` § 5.1, the owner's answer). So S-1's *Reached when* now says the place cannot be shown yet, and § 7 gains no gate. The product's words already say so (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs:L209`, checked 2026-12-09). SRS FR-25, FDR R-105 and UXD UX-F2 and UX-S4 still ask for every step of the chain in order, so the chain is wanted at the first conforming release. Nothing in them moves; while the server gives no chain, the place follows UXD UX-I10 and SRS FR-29. One thing is noticed and not decided here, because it is the CPO's document. The PRD's § Gates & External Dependencies does not name the running change's chain among what the server does not give, although FR-25 and R-105 need it and today's server gives it to no reading. The stand-in's round that found this item already answered recorded the same (`products/ka-desk/docs/trail/sdd/self_answer-11.md` § Header, *Noticed, not acted on*). It is a gap for the PRD's companion, not for this one, because no part of this design changes with its answer (re: § 6 `look-and-read`, § 7; source: SRS FR-25, FR-29, FR-54; FDR R-21, R-68, R-105; UXD UX-F2, UX-S4, UX-I10; PRD § Gates & External Dependencies).
- **RN-22:** *(CTO, changed)* Two records this SDD cites moved between version 8 and this one, and the citations follow them with no change in meaning. ADR-0010, recorded 2026-12-08, supersedes ADR-0003. It keeps one journey server for each core in use and corrects the order in which an instance's core is found, to KensaiApp's own. This SDD states no order of its own: `local-environment` owns core discovery, and § 4 binds what it may read. So §§ 3, 4 and 12 cite ADR-0010 where they cited ADR-0003, and the baseline reads ADR-0001–0010. The NFDR moved from version 4 to version 9, so every citation into `products/ka-desk/docs/nfdr.md` is refreshed to version 9's lines, checked 2026-12-09. They are QC-3 at L66, QC-21 at L241, QC-39 at L472, and the log entry that names the owner for a launcher pressed here at L442. They are also QC-45 at L536–L553, § 9 at L565–L617, its native-check statement at L594–L597, and §§ 9–10 at L565–L674. The SRS moved from version 6 to version 7. That revision changed AC-25 in place and added RN-28 below every line this SDD cites, so no SRS citation moves (re: §§ 3, 4, 6, 12, RN-3, RN-8, RN-14; source: ADR-0010; `products/ka-desk/docs/adr/README.md`, its ADR-0003 row; `products/ka-desk/docs/nfdr.md:L3-L5`; `products/ka-desk/docs/SRS.md:L5`).
- **RN-23:** *(CTO, changed; settled by the stand-in's answer in the CTO's seat, not the owner's)* The PM raised on 2026-12-10, from the walk of `look-and-read`, that § 3 gave `motion-controller` the "CSS scene" while the product draws the static scene in `view-renderer`. The stand-in answered in the CTO's seat: `view-renderer` owns the static scene drawn from the view's scene record, and `motion-controller` owns the scene's motion, with three additions (`products/ka-desk/docs/trail/sdd/cycle-8.md` § 5.1; the reasoning is `products/ka-desk/docs/trail/sdd/self_answer-12.md`). The reasons are the NFDR's import graph and the UXD's pause rule. NFDR QC-9 lets `web/src/motion/` import nothing of the product but the logger, so that part cannot read the scene record (`products/ka-desk/docs/nfdr.md:L138-L141`). NFDR QC-8 lets `web/src/view/` import the bridge's types, so that part can (`products/ka-desk/docs/nfdr.md:L130-L137`). Every animation starts in `web/src/motion/` (NFDR QC-13, `products/ka-desk/docs/nfdr.md:L214-L228`; ADR-0006), so the renderer draws and never animates. The static scene must stay on screen with every animation stopped (UXD UX-I16; SRS FR-58), so the part pause switches off cannot be the part that draws it. The three additions are these. The scene's turn toward the pointer is motion, because UX-I16 stops it under pause, so the `motion-controller` row names it. The `view-renderer` row's *Must not own* gains "starting an animation", so the two rows share the scene with a fence between them. The static scene standing under pause is recorded here as a second reason. The seam row `view-renderer` ↔ `motion-controller` does not change: the scene's objects are items with stable keys, and what motion needs of their state crosses as marks the renderer puts on the elements, never as the record. No ADR moves: ADR-0006 names no part, and ADR-0008's split already places drawing in `src/view/` and animation in `src/motion/`. Checked 2026-12-10: `products/ka-desk/web/src/view/scene.ts` exists and `products/ka-desk/web/src/motion/` does not yet (re: § 3, the parts; source: NFDR QC-8, QC-9, QC-13; ADR-0006, ADR-0008; UXD UX-S14, UX-I16, UX-A12; SRS FR-56–FR-59).
- **RN-24:** *(CTO, changed)* The NFDR moved from version 9 to version 10 between this SDD's version 9 and this one. Version 10 added QC-47 inside § 1.2 (`products/ka-desk/docs/nfdr.md:L129-L147`), so every entry after it moved. Every citation into `products/ka-desk/docs/nfdr.md` is refreshed to version 10's lines, checked 2026-12-10. They are QC-3 at L68, QC-21 at L265, QC-37's owner-attribution line at L465, QC-39 at L496, QC-45 at L560–L577, § 9 at L589–L640, its native-check statement at L610–L621, and §§ 9–10 at L589–L696. What each cited entry says is unchanged, so no design statement moves. The companion's § 2.1 raised this refresh in the CTO's seat with its slot empty (`products/ka-desk/docs/trail/sdd/cycle-8.md` § 2.1). It is file housekeeping, the CTO's own call, so this run settles it and asks the owner nothing. One statement in RN-14 is now met rather than owed: NFDR QC-45 has named `look-and-read`'s browser check as CI's required check since NFDR version 5 (`products/ka-desk/docs/nfdr.md:L560-L563`; NFDR RN-21), so the re-derivation RN-14 asked for is done, and RN-14 stays as the record of the ask (re: §§ 3, 4, 6, RN-8, RN-14; source: `products/ka-desk/docs/nfdr.md:L3-L5`).
- **RN-25:** *(CTO, changed; settled by the stand-in's answer in the CTO's seat, not the owner's)* The PM raised on 2026-12-23, from the walk of `look-and-read`, that no part in § 3 owned the values the core's ports carry or the core's error type. Since NFDR version 14, QC-5 keeps `ports` from importing anything of `domain`, so those values live under `crates/ka-desk-core/src/ports/` (`products/ka-desk/docs/nfdr.md:L103-L119`). The parts table's three core rows named none of them, and designs had to invent labels for `domain/desk.rs`, `ports.rs` and `ports/native.rs`. The stand-in answered in the CTO's seat with three statements (`products/ka-desk/docs/trail/sdd/cycle-9.md` § 5.1; the reasoning is `products/ka-desk/docs/trail/sdd/self_answer-13.md`). A port and the values declared beside it belong to the part the seams table names as the port's owner, wherever the file sits, so ownership follows the port and not the folder. § 3 gains `desk-dispatch`, in `crates/ka-desk-core`. It owns the desk's lock and its twelve ports, the dispatch of each command and tick, the published view, and the native-service and log ports with their failures and warnings. The log port is its because every core part constructs a failure, so no one of the three existing parts can own the catalogue without owning another's failure. The crate's frame files belong to the unit and to no part, and the stamped base error type stays empty. The two seam rows whose owner read "Core" now name `desk-dispatch`; the record shapes crossing to `surface-bridge` stay `project-view`'s. The units table, every slice and every edge are unchanged. No ADR moves: ADR-0008's two crates and one package stand, and ADR-0004 keeps every rule in the core, where the new part sits. Checked 2026-12-23: `crates/ka-desk-core/src/domain/desk.rs` holds `DeskPorts` with twelve ports, `src/error.rs` holds an empty `Error` enum, and `Failure::` is constructed in `domain/connections.rs`, `domain/desk.rs` and five files under `domain/desk/` (re: § 3, the parts and the seams; source: NFDR QC-5, QC-47; ADR-0004, ADR-0008; SRS NFR-13, NFR-14; § 4, the logging condition).
- **RN-26:** *(CTO, changed)* The NFDR moved from version 10 to version 14 between this SDD's version 10 and this one. Its Version line says versions 11 to 14 added QC-48 and QC-49 and lengthened QC-5, QC-12, QC-20, QC-25 and QC-47, so every entry after QC-3 moved. Every live citation into `products/ka-desk/docs/nfdr.md` is refreshed to version 14's lines, checked 2026-12-23. They are QC-3 at L76, QC-5 at L103–L119, QC-8 at L130–L137, QC-9 at L138–L141, QC-47 at L149–L174, QC-13 at L214–L228, QC-21 at L303, QC-37's owner-attribution line at L505, QC-39 at L545, QC-45 at L609–L626, § 9 at L638–L698, its native-check statement at L659–L678, and §§ 9–10 at L638–L758. What each cited entry says is unchanged for this design, so no design statement moves. The lines RN-17, RN-22 and RN-24 recount for versions 4, 9 and 10 are records of those versions and are left as written. The companion's § 2.1 raised this refresh in the CTO's seat with its slot empty (`products/ka-desk/docs/trail/sdd/cycle-9.md` § 2.1). It is file housekeeping, the CTO's own call, so this run settles it and asks the owner nothing (re: §§ 3, 4, 6, RN-8, RN-14, RN-23; source: `products/ka-desk/docs/nfdr.md:L3-L5`).
- **RN-27:** *(CTO, changed; the owner's answer)* The PM raised on 2026-12-26, from the walk of `look-and-read`, that S-1's *Reached when* does not say which part shows the change in flight and its steps, and that the UXD puts them where the product does not. UX-F2 step 3 and UX-S5 place the change in flight and every step of its chain in *Where the project stands*, Part 3 (`products/ka-desk/docs/UXD.md:L172,L416`). The product draws the change and its step lines in *Running now*, Part 2, and Part 3 shows the open station without them (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs`, `change_lines` and `from_change`, checked 2026-12-29). While no reading gives the chain (RN-21), the steps shown are those the walk waits on and those ka-desk kept, never the whole chain. The question put to the owner was whether to leave the change in flight and its steps in *Running now* and move them in a later stage, once the full list of steps can be read. The owner answered on 2026-12-26: "leave as is for now" (`products/ka-desk/docs/trail/sdd/cycle-10.md` § 5.1, the owner's answer). So S-1 does not owe the move, its *Reached when* stands as worded, and S-1's *Not in this slice* names the move. The move waits on the journey server giving the chain. The owner named that condition and no slice; `run-and-stop` is the slice whose *Traces to* already carries UX-F2 and SRS FR-25. No part, seam, edge or unit moves. One thing is noticed and not decided here, because the UXD is the CDO's document. UX-F2 step 3 and UX-S5 state Part 3 and name no stage in which the change sits in Part 2, and SRS FR-25 asks for every step of the chain in order. So both are wanted at the first conforming release, and neither moves here. Whether the UXD records this stage is a matter for the UXD's own companion, not for this one, because no part of this design changes with its answer (re: § 6 `look-and-read`; source: SRS FR-24, FR-25, FR-26, FR-29, FR-54; UXD UX-F2, UX-S4, UX-S5, UX-I10; PRD § Core Features, The project view).
- **RN-28:** *(CTO, changed)* The UXD moved from version 7 to version 8 between this SDD's version 11 and this one. Version 8 added its RN-32 before its Open Questions and changed no other section's line count, so only a citation past its Review Notes moved (`products/ka-desk/docs/UXD.md:L3-L5`; its version 8 commit of 2026-12-25). RN-7's citation of the UXD's third open question is refreshed from L907–L909 to L921–L923, checked 2026-12-29. Every other citation into `products/ka-desk/docs/UXD.md` stands at its line. What the cited entry says is unchanged, so no design statement moves. It is file housekeeping, the CTO's own call, so this run settles it and asks the owner nothing (re: RN-7; source: `products/ka-desk/docs/UXD.md:L3-L5`).

## Open Questions

- [OPEN: What concrete server schemas provide instance validation, project enumeration and each gated reading? The declared shapes of the three readings are checked against the server before `look-and-read` begins; instance validation and project enumeration are checked before `switch-and-continue`, and a real conformance check runs before `pick-and-see`. Do not infer projects from directory contents. Until the server judges a folder, a refused `read_journey` cannot be told from a wrong project name, and ka-desk reads it as neither; the other two readings answer for any name and open nothing on their own (RN-18, RN-20).]
- [OPEN: How does the server correlate a request with later observations and prevent duplicate admission before a run is first visible, including across ka-desk restart? Settle with a documented server contract and a withheld-reply/restart conformance check before `pick-and-see`, and for each newly supported action in `run-and-stop` and `advance-journey`. A client-only latch is insufficient.]
- [OPEN: What question identity/revision and receipt establish sent, taken, refused and answered elsewhere without repeating an uncertain submission? Settle against the real answer contract before `answer-and-follow`.]
- [OPEN: Which compatible capability-discovery and schema-evolution mechanism lets every PRD-gated part light up without a new installer? Settle with a server upgrade/addition exercise before the first conforming release; unknown schemas remain unavailable.]
- [OPEN: What bounded poll interval, request deadline and render budget meet two seconds on both required sizes? Settle by measuring the real disk-to-screen path in `look-and-read` and `find-and-copy`; no guessed interval is an acceptance result.]
