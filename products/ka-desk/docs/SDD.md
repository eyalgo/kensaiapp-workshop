# SDD — ka-desk

**Status:** Draft
**Owner:** CTO — writes every part; the CPO and the CDO decide the parts the lane table names, through `SDD_open_issues.md` items carrying their `Seat:`
**Version:** 2 — folds the stand-in's confirmation of the uncertain-request experience; the five-slice cut still awaits the owner's answer.
**Inputs read:** PRD Settled (7) · SRS Settled (4) · UXD Settled (4) · NFDR Settled (2) · ADR-0001–0009 Accepted · ADR index no Status line · Finish line no Status line · Project card no Status line · Project domain doctrine no Status line · Project AI responsibility no Status line · Writing bar Settled (1.2.1) · SDD Draft (1 at intake) · answered SDD companion no Status line, preserved in `trail/sdd/cycle-1.md` · `trail/sdd/self_answer-1.md` no Status line

This software design document (SDD) defines ka-desk's architecture and delivery slices. Use it to build a truthful window onto KensaiApp, with the server responsible for journey facts and actions (`products/ka-desk/docs/SRS.md:L218-L219,265–272`).

The parts and units tables use product-relative paths, as their machine-readable schema requires. Commands run from `products/ka-desk`; their arguments and named output paths are relative to that directory. Document citations use instance-relative paths.

## Who decides what

The chief technology officer (CTO) drafted all parts. The chief product officer (CPO) decides product value; the chief design officer (CDO) decides experience. The table below defines their lanes.

PRD means product requirements document; SRS means software requirements specification; UXD means user experience design. An ADR is an architecture decision record. NFDR means Non-Functional Design Requirements (`<CORE>/doctrine/setup/setting_up_a_project.md:L350-L357`). Model Context Protocol (MCP) is the server transport contract.

Review Notes distinguish decisions derived from settled inputs from proposals awaiting another seat in `SDD_open_issues.md`.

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

The terminus is every current PRD success bar, including its owner-observed use, visual acceptance and release gates. An automated suite or a completed slice must not substitute for it (`system/projects/ka-desk/finish_line.md:L12-L28`; `products/ka-desk/docs/PRD.md:L136-L192,542–567`).

## 2. The shape, and what it was chosen over

### Forces before the choice

1. **Where change arrives.** New server capabilities must become usable without an installer. Keep schema adaptation separate from screen policy and rendering (`products/ka-desk/docs/SRS.md:L218-L219`).
2. **Contracts outside our control.** The server owns journey facts and action eligibility; macOS owns window and local services. Guard these boundaries without introducing a remote service (`products/ka-desk/docs/SRS.md:L232-L244,265–267`).
3. **Judgment worth isolating.** The application owns freshness, request reconciliation, input retention and presentation priority. It owns no journey rules (`products/ka-desk/docs/SRS.md:L123-L165,218`; `products/ka-desk/docs/UXD.md:L373-L402`).
4. **Substitutions that will be exercised.** A scripted server replaces the real server in tests; the native bridge has a test-only counterpart. No database or second production platform is inside this cut (`products/ka-desk/docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`; `products/ka-desk/docs/SRS.md:L264-L267`).
5. **Runtime constraints.** The two-second disk-to-screen bar and a responsive window require asynchronous I/O. Local-only use and the narrow persistence rule do not justify distributed application services (`products/ka-desk/docs/SRS.md:L180-L205`).
6. **First falsification.** Open a project through the ordinary folder flow and watch a real server reading replace the page's state. Kill that server and recover without losing the last reading or blocking the window (`products/ka-desk/docs/SRS.md:L98-L110,161–165`; `products/ka-desk/docs/UXD.md:L332-L348`).
7. **Reversal cost.** Keep Rust view records independent of MCP and Tauri. A transport replacement then changes an adapter; replacing the Rust/TypeScript boundary changes the bridge and its contract tests. This is the CTO's design choice, RN-1.

The runtime and language choices are already accepted in ADR-0001 and ADR-0007; the candidates below weigh how responsibility fits inside those constraints. They do not reopen the owner's runtime decision (`products/ka-desk/docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`; `products/ka-desk/docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`).

| Shape | Right when | Wrong when | Taken? |
|---|---|---|---|
| Rust application core with narrow ports, native adapters, and a TypeScript rendering surface | Freshness and request rules must agree across production and tests while server capabilities change | Most responses can be drawn unchanged and there is no meaningful application state | **yes** — the stale, pending and attribution rules must agree across surfaces (`products/ka-desk/docs/SRS.md:L144-L165,218–219`); consistent with ADR-0004 and ADR-0008 |
| One Tauri application crate with handlers passing server responses directly to the page | The server provides a complete, stable view and the page holds little state | Each handler and page event must independently protect outstanding requests and retained input | no — this would be simpler if the server owned the complete screen, but the specified session behavior remains ka-desk's (`products/ka-desk/docs/SRS.md:L153-L165`; `products/ka-desk/docs/UXD.md:L373-L402`) |
| In-memory event pipeline between adapters, core and page | Several independent views need the same ordered transitions and replay during one session | One project view can consume a single ordered model without a second event vocabulary | no — keep ordered state updates, but not a general event bus; one active project and minimal persistence favor direct typed ports (`products/ka-desk/docs/SRS.md:123,180–182,267`) |

Undoing the chosen shape means merging ports into native handlers and replacing contract tests, while retaining the page's view contract. Reversing the accepted runtime or package choices requires an upstream architectural decision, not an incidental refactor.

## 3. The parts, and the seams between them

### The parts

| Part | Lives in | Owns | Must not own |
|---|---|---|---|
| `project-view` | crates/ka-desk-core | Validated readings, freshness, header priority, waiting order and renderable view records | Journey classification, file reading, DOM or animation |
| `request-state` | crates/ka-desk-core | Offered intents, in-flight exclusion, acknowledgment and observed-result reconciliation | Launching a process, declaring completion from acknowledgment, durable move records |
| `instance-session` | crates/ka-desk-core | Instance selection, core-selection policy, last-open selection and transient drafts | Filesystem access, independently judging whether a folder is an instance |
| `journey-connection` | crates/ka-desk-app | MCP process lifecycle, schemas, capability discovery and mapping server replies to core types | Journey rules, scraping launcher text into eligibility, direct journey reads |
| `local-settings` | crates/ka-desk-app | Whole-file settings validation, atomic replacement and unchanged damaged-file preservation | Saving readings, requests, typed text, window size or pause state |
| `local-environment` | crates/ka-desk-app | Core discovery, bounded login-PATH extraction and executable availability through separate adapters | Reading adjacent secrets, installing tools, checking journey processes |
| `native-services` | crates/ka-desk-app | Folder chooser, clipboard, narrow help link, window state, reduced motion and system logging | Generic page-supplied shell, URL or filesystem access |
| `app-entry` | crates/ka-desk-app | Composition root, typed Tauri handlers and shutdown coordination | Screen policy or a second domain model |
| `surface-bridge` | web | Typed commands and ordered view delivery across production or test transport | Server calls, capability decisions or platform access |
| `view-renderer` | web | Keyed DOM updates, semantic controls, layers, focus and screen-reader announcements | Guessing state or replacing preserved input on refresh |
| `motion-controller` | web | CSS scene, state transitions and pause/reduced-motion cancellation | Journey state, independent clocks deciding completion or essential scene-only information |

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
| Core ↔ `native-services` | Named chooser/copy/help operations, time, motion preference, window title and structured log events | Core owns each narrow port; native adapter performs it |
| Core ↔ `surface-bridge` | Revisioned view records and named intents carrying instance, project, item and view identity | Core owns the application command/view contract |
| `surface-bridge` ↔ `view-renderer` | Accepted view revision, command result and draft updates | `surface-bridge` owns transport delivery; renderer owns DOM lifetime |
| `view-renderer` ↔ `motion-controller` | Stable item keys, semantic transitions and effective pause state | `motion-controller` owns effect lifecycle; renderer owns content and focus |

**What is held.** Persist only instance folder entries, optional chosen cores and last-open instance/project. Keep missing marks and discovered cores transient. Validate the entire setting before applying it (`products/ka-desk/docs/SRS.md:L248-L250,259–260`).

Keep readings keyed by instance and project, with per-response validity, observation time, connection generation and capability coverage. Waiting records retain the server's kind, identity, question/count/path and order data (`products/ka-desk/docs/SRS.md:L251-L252,258`).

Hold request records only in memory: target identity, typed intent, local request sequence, request time, acknowledgment and authoritative observations. Actor attribution distinguishes a role, a launcher pressed here, and a launcher merely observed (`products/ka-desk/docs/SRS.md:L150-L157,253`).

Keep answer drafts and drop reasons under instance/project/item identity for the session, independently of rendered controls. Keep the tool inventory separate from server reachability (`products/ka-desk/docs/SRS.md:L116-L119,254`; `products/ka-desk/docs/UXD.md:L373-L402`, UX-I6).

### Reading, switching and recovery

Use one child server per canonical core path, with explicit `instance_root` on every call. Maintain independent per-project request and reading state even when instances share that child. Do not pass a role option or manufacture or remove a seat stamp (ADR-0003; `products/ka-desk/docs/SRS.md:L240-L241`).

Launch through the selected core's own entrypoint. The contract checked on 2026-12-05 starts `mcp/kensaiapp_server.py` through `tools/locked_python.sh`, rather than the older path in NFDR QC-39 (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9`; `products/ka-desk/docs/nfdr.md:L368-L374`). Re-derive the NFDR entries; do not make a local copy of the server.

Poll the active project asynchronously at a bounded interval. Choose and measure interval, deadlines and render budget together against NFR-1; no overlapping backlog of reads is allowed. Re-check capabilities on connection and while connected, so supported additions become usable without a restart or installer (ADR-0005; `products/ka-desk/docs/SRS.md:L186-L189,219`).

Validate a whole tool response before using any part of it. Tag requests with connection and project generations; late responses cannot repaint a different project or revive withdrawn actions. Valid results from separate tools are not automatically one atomic snapshot (`products/ka-desk/docs/SRS.md:L258`; RN-2).

On process loss, mark its projects' retained readings old, withdraw actions and keep the window responsive. Restart only the affected child and refresh its capabilities. A schema-invalid part retains its previous value marked old, or stays unavailable; it never becomes empty (`products/ka-desk/docs/SRS.md:L164-L165,191–194,258`).

### Request lifecycle and capability gates

Bind a displayed action to a server-supplied identity and the project reading that offered it. Revalidate it at dispatch, latch it before awaiting I/O, and let the server make the final eligibility decision. A tool appearing in `tools/list` alone is not permission to offer it (`products/ka-desk/docs/SRS.md:L150-L153,218`).

Do not replay a mutation after timeout, disconnection or process restart. An acknowledged request stays pending until an ordered, later server observation establishes its state. Only a read issued after acknowledgment may clear it (`products/ka-desk/docs/SRS.md:L152-L155,162`; `products/ka-desk/docs/nfdr.md:L469`; RN-3).

Separate request acknowledgment from run observation and journey completion. A launcher start acknowledgment is not “running”; a stop acknowledgment is not “stopped.” Preserve the different session and observed actor rules (`products/ka-desk/docs/SRS.md:L152-L157`).

If transport loss leaves acceptance unknown, keep that request unavailable until the server can reconcile it. Explain that its result is unknown, without claiming it started, completed or was refused, and offer no retry that could duplicate it (RN-7; `products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`). Across app restarts, exclusion must come from the server, because ka-desk retains no request ledger (`products/ka-desk/docs/SRS.md:L153-L155,180–182`).

A stopped question uses the same submission boundary, but keeps its own states: editing, sending, sent, taken or refused/answered elsewhere. A later reading must establish “taken”; preserve the draft if submission is refused or the question changed (`products/ka-desk/docs/SRS.md:L143-L146`; `products/ka-desk/docs/UXD.md:L121-L156`).

Capability coverage is separate for each gated field and waiting kind, project discovery, eligibility, answer transport and run observation. Missing coverage remains visible; it never means no waiting, no run or no project. Preserve other supported parts (`products/ka-desk/docs/SRS.md:101,124–139,143–155,165,219`).

The server contract checked on 2026-12-05 describes three read tools and launcher/move acknowledgments, not the complete gated contracts (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L93-L149`). Do not infer liveness from state files or eligibility from a refine report. Each slice's entry condition requires its real server contract; scripted responses prove only ka-desk's side.

## 4. What every slice inherits

These conditions bind every implemented surface. A development increment may omit a later slice's feature, but cannot claim the first conforming release or disguise an omitted implementation as a missing server capability. The draft cut is subject to companion § 3.1.

### CTO conditions

| Condition | Failure that violates it | Source |
|---|---|---|
| One local macOS app with one server child per distinct core; no application backend | A browser-only release, child per instance sharing a core, or remote journey service | SRS FR-1, NFR-4, C-1–C-4; ADR-0001, ADR-0003 |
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

Expose the public help address through a native command with one fixed destination taken from SRS FR-19. Do not grant the page a generic opener. Its browser handoff fulfills UX-I20; it does not authorize ka-desk to fetch that page (RN-4; `products/ka-desk/docs/UXD.md:L373-L402`).

Preserve a damaged setting before creating a replacement, using a unique destination and no overwrite. If preservation fails, keep the original untouched, report the failure and prohibit saving over it. Never recover a partial setting (`products/ka-desk/docs/SRS.md:L180-L182,250,260`; RN-5).

Tests use committed fixtures, scripted servers and isolated settings directories. Keep the specification layer through Behave and the test bridge, as the accepted test strategy requires (`products/ka-desk/docs/nfdr.md:L427-L462`). The test bridge must use the real Rust core, not a second implementation of screen policy. Browser tests do not establish native installation or the actual Mac webview's behavior (ADR-0009; `products/ka-desk/docs/nfdr.md:L418-L462`).

### CDO conditions

Apply UXD § 7 and § 8 to every implemented screen: waiting precedence, the resting exception, unavailable and old states, stable keyed updates, keyboard order, focus replacement, retained text and accessible controls. These clauses are derived from settled experience requirements (`products/ka-desk/docs/UXD.md:L373-L418`; RN-6).

Treat the scene as a redundant view. Use words for every state; keep those words after the transition. Motion pause and live macOS reduced-motion take effect together, and no effect may delay an action or hide focus (`products/ka-desk/docs/SRS.md:L167-L176`; `products/ka-desk/docs/UXD.md:L404-L418`).

Match the approved look through CSS and Web Animations, as ADR-0006 fixes. This SDD chooses no new palette, dimensions or animation taste. Check the real initial window, large text and narrow reflow; never resize a window to make a no-scroll bar pass (`products/ka-desk/docs/UXD.md:L373-L402,420–449`; `products/ka-desk/docs/SRS.md:L271`).

§ 4 is the authoring surface; `docs/nfdr.md` is the enforcement store. Re-derive a conflicting NFDR entry from this section and the settled SRS, rather than inheriting an older constraint. In particular, align the server entrypoint and owner-launcher attribution (RN-8).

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

The five product cuts below are drafted for CPO confirmation in companion § 3.1. Their ordinary behaviors derive from the cited UXD flows. The uncertain-request behavior follows the stand-in's confirmation, not the owner's, in `products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20` (RN-7).

Commands below are acceptance commands to implement, not commands this document-authoring run has passed. They supplement the applicable NFDR checks, including Behave, rather than replacing that test strategy (`products/ka-desk/docs/nfdr.md:L427-L462`). Run them from the product root. Each named test file must exist, collect at least one test, report no failures and exit zero. Artifacts named here are build/test outputs, not new product persistence.

Before starting a slice, establish the server capabilities named in its entry condition. A scripted contract is useful for developing adapters but cannot satisfy that condition or prove the real slice reached. The current external gap is recorded in Open Questions; this cut does not schedule server work in ka-desk.

### S-1 — Follow a project from a Mac window

- **Slug:** `follow-project`
- **Delivers:** After this, the owner can choose an instance and project and watch its current work, waiting items and position change without reloading.
- **Reached when:** Through ordinary first use, add an instance, discover or choose its core, and select a server-listed project. Show the five parts, supplied waiting kinds and copyable paths, the running chain and supplied roles. Demonstrate waiting, resting, no journey, partial capability and old-reading states. Switching between instances cannot mix readings; restart restores only the permitted setting. Missing tools and damaged settings have their specified recovery. Pause and reduced motion stop effects while input stays usable. Kill and restore one child server: its last reading stays marked old, other cores keep working, and it recovers automatically. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `cargo test -p ka-desk-app --test architecture`, and `pnpm --dir web exec playwright test tests/e2e/follow-project.spec.ts` pass. `crates/ka-desk-app/src/main.rs`, `web/src/main.ts` and `web/tests/e2e/follow-project.spec.ts` exist. The running Mac window also passes the real-server change/recovery check; the browser bridge alone cannot satisfy it.
- **Rests on:** §§ 2–4, especially reading isolation, settings and capability coverage; no earlier slice. Entry requires real server instance validation and project enumeration, plus the existing journey-reading contracts. Other absent capabilities must remain explicitly unavailable.
- **Traces to:** PRD § Core Features, Project view, Project switcher, Finding KensaiApp and Live. SRS FR-1, FR-6–FR-29, FR-31–FR-37, FR-50, FR-53–FR-65, NFR-1–NFR-4, NFR-8–NFR-17, DR-1–DR-5, DR-7–DR-10, C-1–C-4; UXD UX-F2, UX-F3, UX-F5, UX-F6, UX-F8, UX-F9, UX-I5–UX-I19 and § 8.
- **Moves toward:** The finish line's current PRD bars for live, truthful project reading, finding KensaiApp, identifying missing tools, waiting prominence, motion and accessible use (`system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** Sending moves (`make-journey-moves`), sending stopped-question answers (`answer-stopped-question`), the complete large-list reach and search bar (`find-every-entry`), or owner installation (`install-on-mac`). This is a read-only development increment, not a conforming release; do not label absent ka-desk actions as absent server capabilities.
- **Why here in the order:** It exercises the full native-to-server-to-view path and proves truth under failure before any mutation. It includes the necessary onboarding, persistence and motion; separate infrastructure or visual-shell slices would deliver nothing independently. Reversal remains confined to the app boundary before action reconciliation is built.

### S-2 — Ask for journey moves and follow their outcomes

- **Slug:** `make-journey-moves`
- **Delivers:** After this, the owner can ask for each eligible journey move, including starting and stopping an owner launcher, and follow what actually happened.
- **Reached when:** Use server-supplied offers and attribution. Ask for a role move and a launcher start/stop; distinguish acknowledgment from running or done. Hold back the run, double-press, lose a reply, switch project and restart: no duplicate is admitted and no unobserved completion is shown. While acceptance is unknown, explain that the result is unknown and keep the action unavailable, with no duplicate-producing retry (RN-7). Show server refusals unchanged. Confirm stop/drop, preserve a drop reason and replace a withdrawn confirmation with its explanation and correct focus. Show elapsed request/run time without treating its ticking as a state change. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/journey-moves.spec.ts` pass. `web/tests/e2e/journey-moves.spec.ts` and scripted request/reconciliation fixtures under `crates/ka-desk-app/tests/` exist. Real-server conformance demonstrates a second request is refused while the first is outstanding, including after app restart; a local latch alone fails the bar.
- **Rests on:** §§ 3–4 and `follow-project` for a selected project, authoritative readings and a place to observe outcomes. Entry requires server eligibility, actor classification, run/start-time observation and reconciliation/admission that closes the request-observation gap.
- **Traces to:** PRD § Core Features, Every journey move from the screen and Which role ran it; SRS FR-42–FR-49, FR-51–FR-52, NFR-5, NFR-14–NFR-16, DR-6, C-2–C-3; UXD UX-F4, UX-I1–UX-I4, UX-I6, UX-I9, UX-I11, UX-I14, UX-I22.
- **Moves toward:** Moves through their owner and never ahead of disk, with the PRD's owner-observed confirmation still required (`products/ka-desk/docs/PRD.md:L136-L192`; `products/ka-desk/docs/SRS.md:L284-L285`).
- **Not in this slice:** Answer delivery (`answer-stopped-question`), full-list search (`find-every-entry`) and packaging (`install-on-mac`). It adds no role map, launcher roster or local process checker.
- **Why here in the order:** Reconciliation is the highest remaining truth risk. Prefer proving it before answer delivery; that is a preference, not a dependency between the two action slices.

### S-3 — Answer a stopped question in the window

- **Slug:** `answer-stopped-question`
- **Delivers:** After this, the owner can answer a stopped step's question without opening another application and see when the answer is taken.
- **Reached when:** Open the leading stopped question, type and send through the server, see sent before taken, and observe taken only from a later valid reading. Exercise refusal, an answer given elsewhere, loss and recovery, project switching, closure of the field and quitting with unsent text. Retain the text in every prescribed case. Definition questions still point outside the app; they do not acquire an answer editor. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/stopped-question.spec.ts` pass. `web/tests/e2e/stopped-question.spec.ts` and scripted answer fixtures under `crates/ka-desk-app/tests/` exist. A real stopped question reaches its asking role through the server, without a ka-desk filesystem write.
- **Rests on:** §§ 3–4 and `follow-project` for server-identified questions and their live view; it does not depend on `make-journey-moves`. Entry requires stopped-question identity/revision, answer submission and authoritative sent/taken/refused reconciliation.
- **Traces to:** PRD § Core Features, Answering in the app and Paths, not documents; SRS FR-33–FR-41, FR-51–FR-54, NFR-8, NFR-10, NFR-14, DR-5, DR-8; UXD UX-F1, UX-I6, UX-I9, UX-I11–UX-I14 and § 8.
- **Moves toward:** Answering in the app while preserving the never-ahead and accessible-use bars (`products/ka-desk/docs/PRD.md:L136-L192`).
- **Not in this slice:** Other journey actions (`make-journey-moves`), document reading/editing (outside the PRD), full-list finding (`find-every-entry`) and installation (`install-on-mac`).
- **Why here in the order:** It proves the second user-to-server path and text retention. It may precede the move slice if its external contract arrives first; common request-state code does not make move delivery a prerequisite.

### S-4 — Reach every seed and trail entry at the large size

- **Slug:** `find-every-entry`
- **Delivers:** After this, the owner can reach any unpicked seed or trail entry by name while the project view keeps its leading information visible.
- **Reached when:** With 28 unpicked seeds and 79 trail stations, and with the smaller reference project, use bounded previews and each full-list layer. Find by part of a name without changing server order; reach every supplied entry and copy its path. Refresh without moving focus or scroll. Check waiting and resting layouts, narrow reflow, large text and keyboard return from the layer. The two-second update bar still holds. **Machine bar:** `pnpm --dir web exec playwright test tests/e2e/full-lists.spec.ts`, `pnpm --dir web exec vitest run tests/ui`, and `cargo test -p ka-desk-core` pass. `web/tests/e2e/full-lists.spec.ts` and committed small/large reading fixtures exist. Check the actual initial Mac window without resizing it to pass.
- **Rests on:** §§ 3–4 and `follow-project` for the live reading and project view. Entry requires complete unpicked-seed and trail collections from the server; an unavailable collection is not a successful empty-list test.
- **Traces to:** PRD § Success Metrics, Readable at both sizes; SRS FR-27–FR-30, FR-33, FR-50, FR-61–FR-62, NFR-1, NFR-12; UXD UX-F7, UX-I5, UX-I11, UX-I14, UX-I18 and § 8.
- **Moves toward:** Readability and reach by name at both sizes without sacrificing waiting prominence or live updates (`products/ka-desk/docs/PRD.md:L136-L192`; `products/ka-desk/docs/SRS.md:129,186–189,209`).
- **Not in this slice:** Action delivery (`make-journey-moves`, `answer-stopped-question`), a document reader (outside the PRD) or installer delivery (`install-on-mac`).
- **Why here in the order:** Prefer testing mutation truth first, but this slice can follow `follow-project` immediately. Its independent risk is DOM continuity and layout under the required data volume.

### S-5 — Install and open ka-desk as a Mac app

- **Slug:** `install-on-mac`
- **Delivers:** After this, the owner can download a disk image, install ka-desk and open it from its icon without using a terminal.
- **Reached when:** Download the published disk image, install and open it on the owner's Mac, accepting the unknown-developer warning by hand. Repeat with a new installer. From the icon, verify the login PATH, first-use/core/tool states and ordinary window behavior. The installer adds only ka-desk, with no updater, network listener or test bridge. **Machine bar:** `cargo test -p ka-desk-app --test architecture` and `cargo test -p ka-desk-app` pass; `cargo tauri build --target universal-apple-darwin --bundles dmg` exits zero. A `.dmg` exists under `target/universal-apple-darwin/release/bundle/dmg/` and its app bundle opens. The downloadable release asset and the owner's installation check are required artifacts/evidence, not replaced by a browser test.
- **Rests on:** §§ 2–4 and `follow-project`, which supplies an independently useful app to install. It does not depend on the other three slices merely to deliver installation. A release claiming the whole PRD additionally requires every slice, every external gate and every PRD acceptance bar.
- **Traces to:** PRD § Success Metrics, Installed and opened as an app, § Scope (In) and § Gates & External Dependencies; SRS FR-1–FR-5, FR-20, NFR-6–NFR-7, C-1, C-5–C-9, AC-1–AC-2, AC-5; UXD UX-F6, UX-I18–UX-I21.
- **Moves toward:** Installation and ordinary daily opening, within the current PRD finish line (`system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** The remaining features of the three middle slices, automatic updating (outside the PRD), or a new slice consisting only of four weeks of watching. The PRD's observation period remains acceptance evidence, not implementation work.
- **Why here in the order:** Prefer packaging after the interaction contracts settle to reduce repeated releases. It may follow `follow-project` immediately to expose icon-launch and native-webview differences sooner.

## 7. The order, and why

This is the projection of § 6's `Rests on` fields. Only `depends_on` constrains the build order. The presentation order of the four later slices is a preference; external contract readiness can change their order without changing these edges.

| From | Relation | To | Why — the reason this holds |
|---|---|---|---|
| `make-journey-moves` | `depends_on` | `follow-project` | A move in this product needs the selected live project and the view in which its outcome is observed. |
| `answer-stopped-question` | `depends_on` | `follow-project` | An answer needs the identified waiting question and a live view that can establish its result. |
| `find-every-entry` | `depends_on` | `follow-project` | Full lists extend that project's supplied collections and return to its existing view. |
| `install-on-mac` | `depends_on` | `follow-project` | An installer alone delivers nothing; it needs the useful app the owner can open. |
| `make-journey-moves` | `validates` | `follow-project` | Mutation followed by observation tests whether reading freshness protects the displayed truth. |
| `find-every-entry` | `validates` | `follow-project` | The large case tests the same live state and layout under the required volume. |
| `install-on-mac` | `validates` | `follow-project` | Icon launch tests native services and PATH behavior outside the development harness. |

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
- **TO-6:** Read-only delivery first postpones in-app action value but reveals transport and rendering errors without starting work. This product trade-off is a CPO draft, not a settled preference; companion § 3.1 owns its confirmation.

## 11. Technical risks

| Risk | Observable trigger | Response |
|---|---|---|
| Missing server discovery or gated contracts | Instance validation/project listing or a required typed field cannot be obtained from the selected core | Do not start a slice whose entry contract is absent; develop fixtures only as ka-desk-side evidence. Keep C-9 release gate explicit. |
| Unresolved request-observation gap | A started request can be missed before any read sees it, or restart permits duplicate admission | Keep the action unavailable until authoritative reconciliation. Require server conformance before the move slice reaches its bar. |
| Stale or interleaved replies | A previous project's reply arrives late, or a pre-request read arrives after acknowledgment | Reject by identity/generation; require post-acknowledgment observations for reconciliation; never derive success from mixed snapshots. |
| Polling cannot meet the total latency bar | Real disk change exceeds two seconds at either stated size | Measure server, polling and rendering time separately; adjust bounded cadence or adapter scheduling. If the external server dominates, report that gate; do not weaken the bar. |
| Installed app sees a different environment | Icon launch reports a tool missing that the owner's login shell finds | Exercise bounded login-PATH extraction and the git-stub check in the native release test; show precise missing-tool state. |
| Damaged settings cannot be preserved | Moving the unreadable file aside fails or a target already exists | Keep original bytes untouched, do not overwrite or partially load, and expose the failure. |
| Browser tests conceal native behavior | Real Mac focus, motion, clipboard, window or shell behavior differs | Fail native acceptance even when browser tests pass; repair the adapter or page against the real window. |
| Capability evolution outgrows the agreed schema | A server advertises a changed or unknown shape that cannot be validated | Reject that response honestly; require compatible contracts for the no-new-installer promise before release. |

## 12. What this design is not

The PRD owns product value, scope and success; the SRS owns requirements; the UXD owns observable experience. This design changes none of them. A development increment is not a claim that their complete promises have passed.

This document authors neither a new ADR nor an individual change design. Existing ADR-0001–0009 remain its recorded architectural baseline. § 2, § 9 and Review Notes surface the added decisions for the Principal Architect's decision record.

The cut does not authorize ka-desk to implement missing server capabilities, add document editing, create instances, add another platform, retain extra data or replace the PRD's owner acceptance with tests (`products/ka-desk/docs/SRS.md:L264-L272`; `products/ka-desk/docs/PRD.md:L436-L474`).

## SDD Review Notes

- **RN-1:** *(CTO, added)* The internal view/command boundary and named parts make ADR-0004 and ADR-0008 concrete. A pure application core protects freshness without pretending to own journey rules. No accepted runtime, language, polling or scene decision is reopened (re: §§ 2–3; source: ADR-0001–0009; SRS NFR-15).
- **RN-2:** *(CTO, added)* Scope replies by instance, project, connection generation and read sequence. The server reads files per call, so separate responses cannot be assumed atomic. These identifiers prevent a late reply from changing the wrong view (re: § 3; source: `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L13-L17`; SRS DR-8).
- **RN-3:** *(CTO, added)* Latch before dispatch, prohibit mutation replay and reconcile acknowledged requests only through reads issued after acknowledgment. Client-side timing cannot solve cross-restart admission; server correlation and admission remain entry contracts (re: §§ 3–4; source: SRS FR-44–FR-47, FR-63; NFDR QC-3).
- **RN-4:** *(CTO, added)* A fixed-destination native help command satisfies UX-I20 without exposing a generic opener. The browser navigates only following the owner's action; ka-desk performs no repository fetch (re: §§ 3–4; source: SRS FR-19, NFR-6–NFR-8; UXD UX-I20).
- **RN-5:** *(CTO, added)* If damaged-setting preservation fails, refuse writes over the original rather than invent a partial recovery. A unique preserved copy and atomic normal writes keep the SRS's bytes and persistence promise (re: §§ 3–4; source: SRS FR-65, DR-10).
- **RN-6:** *(CPO and CDO, derived clauses separately)* § 1's scope and terminus are the CPO clauses settled by the current PRD and finish line. § 4's experience and § 6's ordinary observable bars are CDO clauses derived from settled UXD flows and interactions. They introduce no new aesthetic choices. The intermediate slice boundaries remain drafts under RN-10; RN-7 records the stand-in's confirmation of uncertain-request presentation (`products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`).
- **RN-7:** *(CDO, added)* When submission might have succeeded but cannot be reconciled, explain that its result is unknown and keep that action unavailable. This is neither a success nor a refusal and adds no retry action. The stand-in, not the owner, confirmed this experience (`products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`). It preserves the distinction between acknowledgment and observation without authorizing another submission, because SRS FR-44–FR-48 and NFR-5 forbid claiming an unobserved outcome or admitting duplicates. This settles presentation only; the server reconciliation contract remains an entry condition for `make-journey-moves` (re: §§ 3, 6; source: `products/ka-desk/docs/SRS.md:L152-L156,194`; `products/ka-desk/docs/UXD.md:L376-L377,781-L783`).
- **RN-8:** *(CTO, changed relative to the older enforcement record)* The server entrypoint follows its checked contract; log and view attribution follow SRS version 4. Re-derive NFDR QC-21/QC-39 and QC-36/QC-37 as needed; the SDD does not edit accepted ADR history (re: §§ 3–4; source: `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9`; SRS FR-44, FR-47, FR-49, NFR-14).
- **RN-9:** *(CTO, added)* The units table uses Rust and TypeScript from ADR-0008. As checked on 2026-12-05, the card has unfilled languages and a Python test default (`system/projects/ka-desk/project.md:L10-L14`; `products/ka-desk/docs/nfdr.md:L540-L543`). The Principal PM's product-card derivation must align them before skeleton use; this is metadata alignment, not an owner product choice (`<CORE>/doctrine/setup/kensaiapp_structure.md`, § Product card). No unit is mislabeled `none` to hide the mismatch.
- **RN-10:** *(CPO, added; draft)* Five increments separate observation, moves, answers, collection reach and installation. Setup, adapters and effects belong inside the first observable increment rather than separate infrastructure slices. The alternative combines read and move delivery; companion § 3.1 owns the product-value, naming, sizing and fencing decision (re: §§ 5–7; source: PRD § Core Features and § Success Metrics).
- **RN-11:** *(CTO, added)* § 6 names acceptance commands and test artifacts for each slice. They are future verification obligations, not existing code or claimed results. Native and owner-observed bars remain distinct from the test bridge (re: §§ 4, 6; source: SRS AC-1, AC-7, AC-9–AC-10, AC-13–AC-14; ADR-0009).
- **RN-12:** *(CTO, added)* Every later slice depends only on the useful project view. Move and answer delivery have different external contracts; neither requires the other. Packaging and collection work may move earlier without changing a true dependency (re: §§ 6–7; source: SRS FR-2–FR-3, FR-30, FR-38–FR-49).

## Open Questions

- [OPEN: What concrete server schemas provide instance validation, project enumeration and each gated reading? Settle by inspecting the available server's declared schemas and a real conformance check before `follow-project` begins. Do not infer projects from directory contents.]
- [OPEN: How does the server correlate a request with later observations and prevent duplicate admission before a run is first visible, including across ka-desk restart? Settle with a documented server contract and a withheld-reply/restart conformance check before `make-journey-moves`. A client-only latch is insufficient.]
- [OPEN: What question identity/revision and receipt establish sent, taken, refused and answered elsewhere without repeating an uncertain submission? Settle against the real answer contract before `answer-stopped-question`.]
- [OPEN: Which compatible capability-discovery and schema-evolution mechanism lets every PRD-gated part light up without a new installer? Settle with a server upgrade/addition exercise before the first conforming release; unknown schemas remain unavailable.]
- [OPEN: What bounded poll interval, request deadline and render budget meet two seconds on both required sizes? Settle by measuring the real disk-to-screen path in `follow-project` and `find-every-entry`; no guessed interval is an acceptance result.]
