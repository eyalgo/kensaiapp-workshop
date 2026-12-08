# SDD — ka-desk

**Status:** Settled
**Owner:** CTO — writes every part; the CPO and the CDO decide the parts the lane table names, through `SDD_open_issues.md` items carrying their `Seat:`
**Version:** 5 — folds the owner’s accepted workflow cuts, with installation and continuous integration immediately after seed picking; closes the companion.
**Inputs read:** PRD Settled (8) · SRS Settled (6) · UXD Settled (5) · NFDR Settled (3) · ADR-0001–0009 Accepted · ADR index no Status line · Finish line no Status line · Project card no Status line · Project domain doctrine no Status line · Project AI responsibility no Status line · Writing bar Settled (1.2.1) · SDD Draft (4 at intake) · SDD companion no Status line, one committed owner answer preserved in `trail/sdd/cycle-3.md` · `trail/sdd/cycle-1.md`–`cycle-2.md` no Status lines · SDD self-answer reports consulted as background, no Status lines · Definition brief absent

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
3. **Judgment worth isolating.** The application owns freshness, request reconciliation, input retention and presentation priority. It owns no journey rules (`products/ka-desk/docs/SRS.md:L123-L165,218`; `products/ka-desk/docs/UXD.md:L373-L402`).
4. **Substitutions that will be exercised.** A scripted server replaces the real server in tests; the native bridge has a test-only counterpart. No database or second production platform is inside this cut (`products/ka-desk/docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`; `products/ka-desk/docs/SRS.md:L264-L267`).
5. **Runtime constraints.** The two-second disk-to-screen bar and a responsive window require asynchronous I/O. Local-only use and the narrow persistence rule do not justify distributed application services (`products/ka-desk/docs/SRS.md:L180-L205`).
6. **First falsification.** Open a project, ask the PM to pick through a server-offered action, and observe the resulting picked seed. Lose the reply and recover without repeating the request or inventing its outcome. This tests both directions through the chosen shape in one workflow (owner direction: `products/ka-desk/docs/trail/sdd/cycle-2.md:L25`; requirements: `products/ka-desk/docs/SRS.md:L150-L165`; RN-10).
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

Launch through the selected core's own entrypoint. The contract checked on 2026-12-05 starts `mcp/kensaiapp_server.py` through `tools/locked_python.sh`, as required by NFDR QC-21 and QC-39 (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L3-L9`; `products/ka-desk/docs/nfdr.md:L209-L220,407-L422`). Do not make a local copy of the server.

Poll the active project asynchronously at a bounded interval. Choose and measure interval, deadlines and render budget together against NFR-1; no overlapping backlog of reads is allowed. Re-check capabilities on connection and while connected, so supported additions become usable without a restart or installer (ADR-0005; `products/ka-desk/docs/SRS.md:L186-L189,219`).

Validate a whole tool response before using any part of it. Tag requests with connection and project generations; late responses cannot repaint a different project or revive withdrawn actions. Valid results from separate tools are not automatically one atomic snapshot (`products/ka-desk/docs/SRS.md:L258`; RN-2).

On process loss, mark its projects' retained readings old, withdraw actions and keep the window responsive. Restart only the affected child and refresh its capabilities. A schema-invalid part retains its previous value marked old, or stays unavailable; it never becomes empty (`products/ka-desk/docs/SRS.md:L164-L165,191–194,258`).

### Request lifecycle and capability gates

Bind a displayed action to a server-supplied identity and the project reading that offered it. Revalidate it at dispatch, latch it before awaiting I/O, and let the server make the final eligibility decision. A tool appearing in `tools/list` alone is not permission to offer it (`products/ka-desk/docs/SRS.md:L150-L153,218`).

Do not replay a mutation after timeout, disconnection or process restart. An acknowledged request stays pending until an ordered, later server observation establishes its state. Only a read issued after acknowledgment may clear it (`products/ka-desk/docs/SRS.md:L152-L155,162`; `products/ka-desk/docs/nfdr.md:L54-L70`; RN-3).

Separate request acknowledgment from run observation and journey completion. A launcher start acknowledgment is not “running”; a stop acknowledgment is not “stopped.” Preserve the different session and observed actor rules (`products/ka-desk/docs/SRS.md:L152-L157`).

If transport loss leaves acceptance unknown, keep that request unavailable until the server can reconcile it. Explain that its result is unknown, without claiming it started, completed or was refused, and offer no retry that could duplicate it (RN-7; `products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`). Across app restarts, exclusion must come from the server, because ka-desk retains no request ledger (`products/ka-desk/docs/SRS.md:L153-L155,180–182`).

A stopped question uses the same submission boundary, but keeps its own states: editing, sending, sent, taken or refused/answered elsewhere. A later reading must establish “taken”; preserve the draft if submission is refused or the question changed (`products/ka-desk/docs/SRS.md:L143-L146`; `products/ka-desk/docs/UXD.md:L121-L156`).

Capability coverage is separate for each gated field and waiting kind, project discovery, eligibility, answer transport and run observation. Missing coverage remains visible; it never means no waiting, no run or no project. Preserve other supported parts (`products/ka-desk/docs/SRS.md:101,124–139,143–155,165,219`).

The server contract checked on 2026-12-05 describes three read tools and launcher/move acknowledgments, not the complete gated contracts (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L93-L149`). Do not infer liveness from state files or eligibility from a refine report. Each slice's entry condition requires its real server contract; scripted responses prove only ka-desk's side.

## 4. What every slice inherits

These conditions bind every implemented surface. A development increment may omit a later slice's feature, but cannot claim the first conforming release or disguise an omitted implementation as a missing server capability. The owner accepted the exact cuts, with installation and continuous integration (CI) second (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`).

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

Tests use committed fixtures, scripted servers and isolated settings directories. Keep the specification layer through Behave and the test bridge, as the accepted test strategy requires (`products/ka-desk/docs/nfdr.md:L477-L519`). The test bridge must use the real Rust core, not a second implementation of screen policy. Browser tests do not establish native installation or the actual Mac webview's behavior (ADR-0009; `products/ka-desk/docs/nfdr.md:L493-L511`).

### CDO conditions

Apply UXD § 7 and § 8 to every implemented screen: waiting precedence, the resting exception, unavailable and old states, stable keyed updates, keyboard order, focus replacement, retained text and accessible controls. These clauses are derived from settled experience requirements (`products/ka-desk/docs/UXD.md:L373-L418`; RN-6).

Treat the scene as a redundant view. Use words for every state; keep those words after the transition. Motion pause and live macOS reduced-motion take effect together, and no effect may delay an action or hide focus (`products/ka-desk/docs/SRS.md:L167-L176`; `products/ka-desk/docs/UXD.md:L404-L418`).

Match the approved look through CSS and Web Animations, as ADR-0006 fixes. Apply the current PRD's reference baseline, including soft water edges, and its allowance for improvements preserving that baseline (`products/ka-desk/docs/PRD.md:L323-L335`; `products/ka-desk/docs/UXD.md:L425-L437`). With motion enabled, other animations quiet down without completely stopping when attention is needed; pause and reduced motion still stop all motion (`products/ka-desk/docs/SRS.md:L171-L174`; `products/ka-desk/docs/UXD.md:L390`; RN-13).

This SDD chooses no palette, dimensions, effect parameters or animation taste. Check the real initial window, large text and narrow reflow; never resize a window to make a no-scroll bar pass (`products/ka-desk/docs/UXD.md:L373-L402`; `products/ka-desk/docs/SRS.md:L271`).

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

The owner has settled the direction: complete workflows, starting with one small viewing-and-action loop (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). The owner accepted all seven cuts, placing installation and CI immediately after the first workflow (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). RN-10 records that authorization; the remaining five expansions retain their separate boundaries.

Every slice includes the native adapters, core policy and surface behavior its workflow needs. None delivers a shell or infrastructure for later value. All implemented surfaces follow § 4, including truthful waiting, accessibility, recovery and motion. Partial development coverage must be distinguished from absent server capabilities; only the complete release claims the whole PRD.

Commands below are acceptance obligations to implement, not results from this document-authoring run. They supplement applicable NFDR checks, including Behave, without replacing the accepted test strategy (`products/ka-desk/docs/nfdr.md:L477-L519`). Run from the product root. Each named test file must exist, collect at least one test, report no failures and exit zero. Artifacts here are build/test outputs, not additional product persistence.

Before starting a slice, establish its real server entry contracts. Fixtures support isolated development but cannot establish external readiness or satisfy real-server acceptance. The missing contracts in Open Questions remain external gates, not server work scheduled inside ka-desk.

### S-1 — Ask for a seed pick and see what was picked

- **Slug:** `pick-and-see`
- **Delivers:** After this, the owner can open one instance's project, ask the PM to pick when the server offers it, and see the resulting picked seed.
- **Reached when:** Add an instance through the ordinary folder chooser, discover or choose its core, and select a server-listed project. Show enough current project context to understand the offered pick and its result. Press once, show the role and acknowledgment, then show completion only after a later reading establishes the picked seed. Withhold the reply, double-press, quit/reopen and disconnect: no duplicate is admitted and no unobserved result is claimed. Preserve the unknown-result experience in RN-7. Show a refusal and its server reason without changing the journey. Recover the live reading after server loss; retain the old reading, keep controls usable and restore only permitted settings on reopening. Missing tools, missing core and damaged settings have their specified recovery. Keyboard operation, pause and reduced motion work throughout. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `cargo test -p ka-desk-app --test architecture`, and `pnpm --dir web exec playwright test tests/e2e/pick-and-see.spec.ts` pass. The native entrypoint, web entrypoint, named browser test and scripted reconciliation fixtures exist. A real Mac window completes the pick/observe/recovery loop against a prepared project; server conformance proves duplicate exclusion across restart.
- **Rests on:** §§ 2–4; no earlier slice. Entry requires real instance validation, project enumeration, journey readings and a seed-pick offer with role attribution, admission and request/run reconciliation. Tool discovery alone is insufficient. Full launcher and stopped-answer contracts are not entry requirements.
- **Traces to:** PRD § Core Features, Project view, Project switcher, Finding KensaiApp, Every journey move from the screen and Live; SRS FR-1, FR-6–FR-7, FR-13–FR-20, FR-21–FR-24, FR-42–FR-49 (seed-pick subset), FR-50–FR-65, NFR-1–NFR-17 as applicable, DR-1–DR-10, C-1–C-4; UXD UX-F4, UX-F6, UX-F8–UX-F9, UX-I1, UX-I6, UX-I9, UX-I11–UX-I21 and § 8.
- **Moves toward:** The current PRD's live, truthful and role-owned action bars from one window (`system/projects/ka-desk/finish_line.md:L12-L21`; PRD § Success Metrics).
- **Not in this slice:** Launcher control and full running-chain presentation (`run-and-stop`), question answering (`answer-and-follow`), the remaining role moves and owner choices (`advance-journey`), complete list reach (`find-and-copy`), multiple-instance management (`switch-and-continue`) or installation (`install-and-use`). Necessary first-use handling, settings integrity and failure recovery stay inside this slice.
- **Why here in the order:** One role-owned intent followed by a confirmed reading tests the native boundary, both application ports and the surface. It avoids bringing every move, list and instance workflow into the first experiment. Reversal remains confined to one supported action path and the app boundary.

### S-2 — Install a CI-checked disk image and use the first workflow

- **Slug:** `install-and-use`
- **Delivers:** After this, the owner can download a CI-checked installer, install ka-desk, open it from its icon and complete the pick-and-see workflow without a terminal.
- **Reached when:** Download the published disk image, install and open on the owner's Mac, accepting the unknown-developer warning by hand. Find the instance/core through ordinary first use and complete a real pick/observe loop from the icon. Repeat with a new installer and the retained permitted setting. Verify login PATH, missing tools, offline fonts and ordinary window behavior. The installer adds only ka-desk, with no updater, network listener or test bridge. **Machine bar:** `cargo test -p ka-desk-app --test architecture`, `cargo test -p ka-desk-app`, and `cargo tauri build --target universal-apple-darwin --bundles dmg` pass. A `.dmg` exists under `target/universal-apple-darwin/release/bundle/dmg/` and its app bundle opens. The committed CI workflow must run the applicable NFDR checks and the `pick-and-see` browser check on a clean checkout, then build the disk image from that checked revision. Its run must succeed, retain the test results and disk image, and link both to the same commit. The workflow lives under the instance root at `.github/workflows/ka-desk.yml`; product commands run in `products/ka-desk`. A failed required check must prevent the image being offered as checked. The downloaded image must be that checked artifact. The downloadable asset and native installation/action evidence are required; browser tests cannot replace them (RN-14).
- **Rests on:** §§ 2–4 and `pick-and-see` for an app that does useful work after installation. No other slice is a prerequisite for this workflow. A release claiming the whole PRD requires all slices, external gates and every PRD acceptance bar.
- **Traces to:** PRD § Success Metrics, Installed and opened as an app, § UX Notes and § Gates & External Dependencies; SRS FR-1–FR-7, FR-20, NFR-6–NFR-7, NFR-17, C-1, C-5–C-9, AC-1–AC-2, AC-5; UXD UX-F6, UX-I18–UX-I21; CI and second position: the owner’s answer, `products/ka-desk/docs/trail/sdd/cycle-3.md:L25`.
- **Moves toward:** Installation and ordinary daily opening (`system/projects/ka-desk/finish_line.md:L12-L21`; PRD § Success Metrics).
- **Not in this slice:** Launcher control (`run-and-stop`), answers (`answer-and-follow`), remaining role moves (`advance-journey`), list reach (`find-and-copy`), instance switching (`switch-and-continue`), automatic updating (outside the PRD), or an implementation slice made only of weeks of watching. The PRD's observation period remains release acceptance evidence.
- **Why here in the order:** The owner requires installation and CI immediately after `pick-and-see` (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). This exposes clean-build, packaging, icon-launch and native-webview failures before expanding the action set. CI checks the useful first workflow rather than standing alone as infrastructure.

### S-3 — Start work, follow it and stop it

- **Slug:** `run-and-stop`
- **Delivers:** After this, the owner can start eligible work, follow its running step and role, and stop it from the same project view.
- **Reached when:** From a prepared eligible project, start a server-offered launcher and follow the current chain, step, role and gate. Distinguish the start acknowledgment from an observed run. Confirm a stop; distinguish its acknowledgment from the observed end. A launcher observed without a press here names no initiator. Exercise refused start/stop, lost replies, reconnect, restart, withdrawn eligibility and a server-confirmed gone run. Keep gone work under waiting, retain last readings on failure and never check a process locally. Elapsed time changes no state by itself. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/run-and-stop.spec.ts` pass. The named browser test and launcher/run fixtures exist. Real-server conformance establishes start, observation, stop and duplicate exclusion for each supported launcher kind; release coverage must match the server's declared offers.
- **Rests on:** §§ 3–4 and `pick-and-see` for the working app, selected project and request/reading boundary. Entry additionally requires launcher eligibility, actor classification, run/start-time observation, liveness and stop reconciliation. It requires no seed to have been picked in ka-desk.
- **Traces to:** PRD § Core Features, Every journey move from the screen and Which role ran it, and § UX Notes, running and gone states; SRS FR-25–FR-26, FR-31–FR-37, FR-42–FR-54, NFR-5, NFR-14–NFR-16; UXD UX-F2–UX-F4, UX-F8–UX-F9, UX-I2, UX-I4, UX-I9, UX-I11, UX-I14, UX-I22.
- **Moves toward:** Following and controlling real work without the screen getting ahead of disk (PRD § Success Metrics; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** Creating a prerequisite station via another role move (`advance-journey`), answering questions (`answer-and-follow`), full-list search (`find-and-copy`), instance management (`switch-and-continue`) or installation (`install-and-use`). Prepared eligible projects let this workflow stand alone.
- **Why here in the order:** Prefer testing a long-lived run after the first short request loop. Start/stop attribution and liveness are different contracts; after `install-and-use`, this slice can precede the other expansions once its own server contracts exist.

### S-4 — Answer a stopped question and follow its receipt

- **Slug:** `answer-and-follow`
- **Delivers:** After this, the owner can read a stopped step's question, answer it in the window and see when the asking role takes the answer.
- **Reached when:** Open the leading stopped question, type and send through the server, see sent before taken, and show taken only from a later valid reading. Follow the subsequent server state without claiming the answer automatically resumed work. Exercise refusal, an answer given elsewhere, uncertain submission, disconnect/recovery, closing the field and quitting with unsent text. Retain the draft in every prescribed case. A definition question offers its path outside the app and never acquires an in-app editor. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/answer-and-follow.spec.ts` pass. The named browser test and answer fixtures exist. A real stopped question reaches its asking role through the server and is subsequently observed taken, with no ka-desk journey-file write.
- **Rests on:** §§ 3–4 and `pick-and-see` for the working app and authoritative request/reading boundary. Entry requires question identity/revision, submission and sent/taken/refused reconciliation. The stopped work may have been started outside ka-desk, so `run-and-stop` is not a dependency.
- **Traces to:** PRD § Core Features, Answering in the app and Paths, not documents; SRS FR-31–FR-36, FR-38–FR-41, FR-50–FR-54, NFR-8, NFR-10, NFR-14, DR-5, DR-8; UXD UX-F1, UX-I6, UX-I9, UX-I11–UX-I14 and § 8.
- **Moves toward:** Answering what waits while preserving input and showing only observed receipt (PRD § Success Metrics; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** Starting or stopping work (`run-and-stop`), acting on owner-choice items (`advance-journey`), searching complete lists (`find-and-copy`), instance switching (`switch-and-continue`) or installation (`install-and-use`). Reading or editing definition documents remains outside the PRD.
- **Why here in the order:** This tests text retention and answer receipt, not another role-move form. It can precede `run-and-stop` if the answer contract becomes available first.

### S-5 — Take the next offered journey step and review its result

- **Slug:** `advance-journey`
- **Delivers:** After this, the owner can use every remaining server-offered role move, including resolving an owner-choice item, and review the resulting journey position.
- **Reached when:** On prepared project states, use the server's complete set of role-move offers and supplied owner-choice items. Ask the named role, see its acknowledgment and observe the resulting seed, station or trail state. Exercise confirmation, drop-reason retention, cancellation, refusal, a withdrawn action and uncertain submission. Waiting precedence, resting/no-journey states and all five project parts remain truthful. Complete an offer-by-offer conformance matrix against the server's declared capabilities; a fixed local roster or only a second hard-coded button fails. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/advance-journey.spec.ts` pass. The named browser test, role-move fixtures and offer-coverage matrix exist. Real-server runs establish the corresponding observed outcomes, through the owning roles.
- **Rests on:** §§ 3–4 and `pick-and-see` for the working role-request loop and project context. Entry requires each offered role move's typed arguments, eligibility and outcome reconciliation, plus owner-choice identities. Prepared projects remove a dependency on running launchers or answering stopped work in this app.
- **Traces to:** PRD § Core Features, Project view, Every journey move from the screen, Which role ran it and Paths, not documents; SRS FR-21–FR-24, FR-27–FR-37, FR-42–FR-54, FR-61–FR-62, NFR-5, NFR-14–NFR-16; UXD UX-F3–UX-F4, UX-I1–UX-I3, UX-I6, UX-I9, UX-I11, UX-I14.
- **Moves toward:** Every eligible role-owned move from the window and visible waiting decisions (PRD § Success Metrics and § Scope (In); `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** Launcher control (`run-and-stop`), stopped-answer submission (`answer-and-follow`), complete searchable collections (`find-and-copy`), instance management (`switch-and-continue`) or installation (`install-and-use`). It adds no local journey rules or document editor.
- **Why here in the order:** It tests whether the first action's contract generalizes across supplied arguments and outcomes. Prefer that expansion after one role loop and one long-running loop are understood; neither launcher nor answer delivery is technically required.

### S-6 — Find any seed or trail entry and copy its path

- **Slug:** `find-and-copy`
- **Delivers:** After this, the owner can find every unpicked seed or trail entry by name and copy its path without losing the live project context.
- **Reached when:** At the smaller reference size and with 28 unpicked seeds and 79 trail stations, use bounded previews and each full-list layer. Find by part of a name, preserve server order, reach every supplied entry and copy its path. Refresh without moving focus or scroll; return to the same project context. Check waiting/resting layouts, narrow reflow, large text and keyboard return. The two-second update bar still holds. **Machine bar:** `pnpm --dir web exec playwright test tests/e2e/find-and-copy.spec.ts`, `pnpm --dir web exec vitest run tests/ui`, and `cargo test -p ka-desk-core` pass. The named browser test and small/large fixtures exist. Check the real initial Mac window without resizing it to pass, including native clipboard behavior.
- **Rests on:** §§ 3–4 and `pick-and-see` for the live project view. Entry requires complete seed/trail collections and paths from the server. An unavailable collection is not a successful empty-list case.
- **Traces to:** PRD § Success Metrics, Readable at both sizes, and § Core Features, Paths, not documents; SRS FR-27–FR-30, FR-33, FR-50, FR-61–FR-62, NFR-1, NFR-12; UXD UX-F7, UX-I5, UX-I11, UX-I14, UX-I18 and § 8.
- **Moves toward:** Complete reach by name at both sizes while waiting stays first (PRD § Success Metrics; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** New journey actions (`advance-journey`), launcher control (`run-and-stop`), answer submission (`answer-and-follow`), instance management (`switch-and-continue`) or installation (`install-and-use`). A document reader remains outside the PRD.
- **Why here in the order:** Its separate risk is preserving layout and DOM continuity under volume. It can lead the five expansions after `install-and-use`; placing it after action expansion is preference only.

### S-7 — Change projects or instances and continue safely

- **Slug:** `switch-and-continue`
- **Delivers:** After this, the owner can manage several instances, switch projects during outstanding work, and continue without mixing readings, requests or drafts.
- **Reached when:** Add, remove and reselect instances and their server-listed projects, including instances sharing one core and instances using different cores. Switch during a pick request and return to its actual outcome. Verify late replies cannot repaint the new project; loss of one core leaves another usable. Reopen the last project; handle a missing instance or vanished project through the specified fallback. Persist only the allowlisted setting. For every other installed action workflow, switch away and back with its request or text pending and preserve the specified state. **Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, and `pnpm --dir web exec playwright test tests/e2e/switch-and-continue.spec.ts` pass. The named browser test and multi-instance fixtures exist. Repeat isolation and recovery against real instances in the Mac window.
- **Rests on:** §§ 3–4 and `pick-and-see` for the app, first instance and useful request loop. Entry requires per-instance project discovery and capability/read/request scoping. No later workflow is required to prove switching; each added workflow must then satisfy this cross-workflow bar.
- **Traces to:** PRD § Core Features, Project switcher and Finding KensaiApp, and § Data & Privacy; SRS FR-6–FR-20, FR-45–FR-47, FR-53–FR-54, FR-63–FR-65, NFR-2–NFR-4, NFR-9, DR-1–DR-3, DR-8–DR-10; UXD UX-F5–UX-F6, UX-F9, UX-I6–UX-I8, UX-I16–UX-I19.
- **Moves toward:** Ordinary daily use across the owner's instances without losing truth or input (PRD § Core Features and § Data & Privacy; `system/projects/ka-desk/finish_line.md:L12-L21`).
- **Not in this slice:** New move/launcher/answer types (`advance-journey`, `run-and-stop`, `answer-and-follow`), full-list search (`find-and-copy`) or installation (`install-and-use`). First-instance settings integrity and recovery already belong to `pick-and-see`.
- **Why here in the order:** It tests identity and lifetime across sessions without needing the complete action set. It can lead the five expansions after `install-and-use`; later action implementations must repeat the relevant switching checks.

## 7. The order, and why

This projects § 6's `Rests on` fields. Among the table’s relations, only `depends_on` imposes a technical prerequisite. The owner fixes `pick-and-see` first and `install-and-use`, including CI, second (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). The five expansions after them can reorder as their own external contracts become available. Do not encode the owner’s priority as a false technical dependency on installation. They consume the app and its request/reading boundary, not a requirement that a seed was previously picked using ka-desk.

| From | Relation | To | Why — the reason this holds |
|---|---|---|---|
| `install-and-use` | `depends_on` | `pick-and-see` | Installs an app that already completes a useful workflow. |
| `run-and-stop` | `depends_on` | `pick-and-see` | Adds launcher control to the working selected-project request/reading boundary. |
| `answer-and-follow` | `depends_on` | `pick-and-see` | Adds question receipt to the working app and authoritative view. |
| `advance-journey` | `depends_on` | `pick-and-see` | Extends the demonstrated role-request loop to the remaining offers. |
| `find-and-copy` | `depends_on` | `pick-and-see` | Extends the live project view with complete collection reach. |
| `switch-and-continue` | `depends_on` | `pick-and-see` | Extends the first instance and working request loop across project identities. |
| `install-and-use` | `validates` | `pick-and-see` | Clean CI builds and icon launch test packaging, native services and PATH outside the development harness. |
| `run-and-stop` | `validates` | `pick-and-see` | Long-lived runs test whether acknowledgment and observation remain distinct. |
| `advance-journey` | `validates` | `pick-and-see` | Varied offers test whether the first action is a reusable contract rather than a special case. |
| `find-and-copy` | `validates` | `pick-and-see` | Large collections test live reading and layout under required volume. |
| `switch-and-continue` | `validates` | `pick-and-see` | Switching with work outstanding tests identity and late-response isolation. |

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
- **TO-6:** The first increment now needs seed-pick eligibility and reconciliation as well as reading contracts. It buys a complete viewing-and-action loop, as the owner directed. The owner accepted seed picking and the six expansions, with installation and CI second (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). Reversing the first workflow requires a fresh product-value decision.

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

## 11. Technical risks

| Risk | Observable trigger | Response |
|---|---|---|
| Missing server discovery or gated contracts | Instance validation/project listing or a required typed field cannot be obtained from the selected core | Do not start a slice whose entry contract is absent; develop fixtures only as ka-desk-side evidence. Keep C-9 release gate explicit. |
| Unresolved request-observation gap | A started request can be missed before any read sees it, or restart permits duplicate admission | Keep the action unavailable until authoritative reconciliation. Require server conformance before any action slice reaches its bar, starting with `pick-and-see`. |
| Stale or interleaved replies | A previous project's reply arrives late, or a pre-request read arrives after acknowledgment | Reject by identity/generation; require post-acknowledgment observations for reconciliation; never derive success from mixed snapshots. |
| Polling cannot meet the total latency bar | Real disk change exceeds two seconds at either stated size | Measure server, polling and rendering time separately; adjust bounded cadence or adapter scheduling. If the external server dominates, report that gate; do not weaken the bar. |
| Installed app sees a different environment | Icon launch reports a tool missing that the owner's login shell finds | Exercise bounded login-PATH extraction and the git-stub check in the native release test; show precise missing-tool state. |
| Damaged settings cannot be preserved | Moving the unreadable file aside fails or a target already exists | Keep original bytes untouched, do not overwrite or partially load, and expose the failure. |
| Browser tests conceal native behavior | Real Mac focus, motion, clipboard, window or shell behavior differs | Fail native acceptance even when browser tests pass; repair the adapter or page against the real window. |
| Capability evolution outgrows the agreed schema | A server advertises a changed or unknown shape that cannot be validated | Reject that response honestly; require compatible contracts for the no-new-installer promise before release. |

## 12. What this design is not

The PRD owns product value, scope and success; the SRS owns requirements; the UXD owns observable experience. This design changes none of them. A development increment is not a claim that their complete promises have passed.

This document authors neither a new ADR nor an individual change design. Existing ADR-0001–0009 remain its recorded architectural baseline. § 2, § 9 and Review Notes surface the added decisions for the Principal Architect's decision record.

The cut does not authorize ka-desk to implement missing server capabilities, add document editing, create instances, add another platform, retain extra data or replace the PRD's owner acceptance with tests (`products/ka-desk/docs/SRS.md:L264-L272`; `products/ka-desk/docs/PRD.md:L430-L484`).

## SDD Review Notes

- **RN-1:** *(CTO, added)* The internal view/command boundary and named parts make ADR-0004 and ADR-0008 concrete. A pure application core protects freshness without pretending to own journey rules. No accepted runtime, language, polling or scene decision is reopened (re: §§ 2–3; source: ADR-0001–0009; SRS NFR-15).
- **RN-2:** *(CTO, added)* Scope replies by instance, project, connection generation and read sequence. The server reads files per call, so separate responses cannot be assumed atomic. These identifiers prevent a late reply from changing the wrong view (re: § 3; source: `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L13-L17`; SRS DR-8).
- **RN-3:** *(CTO, added)* Latch before dispatch, prohibit mutation replay and reconcile acknowledged requests only through reads issued after acknowledgment. Client-side timing cannot solve cross-restart admission; server correlation and admission remain entry contracts (re: §§ 3–4; source: SRS FR-44–FR-47, FR-63; NFDR QC-3).
- **RN-4:** *(CTO, added)* A fixed-destination native help command satisfies UX-I20 without exposing a generic opener. The browser navigates only following the owner's action; ka-desk performs no repository fetch (re: §§ 3–4; source: SRS FR-19, NFR-6–NFR-8; UXD UX-I20).
- **RN-5:** *(CTO, added)* If damaged-setting preservation fails, refuse writes over the original rather than invent a partial recovery. A unique preserved copy and atomic normal writes keep the SRS's bytes and persistence promise (re: §§ 3–4; source: SRS FR-65, DR-10).
- **RN-6:** *(CPO and CDO, derived clauses separately)* § 1's scope and terminus are the CPO clauses settled by the current PRD and finish line. § 4's experience and § 6's ordinary observable bars are CDO clauses derived from settled UXD flows and interactions. They introduce no new aesthetic choices. The owner settled the intermediate slice boundaries under RN-10; RN-7 records the stand-in's confirmation of uncertain-request presentation (`products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`).
- **RN-7:** *(CDO, added)* When submission might have succeeded but cannot be reconciled, explain that its result is unknown and keep that action unavailable. This is neither a success nor a refusal and adds no retry action. The stand-in, not the owner, confirmed this experience (`products/ka-desk/docs/trail/sdd/cycle-1.md:L13-L20`). It preserves the distinction between acknowledgment and observation without authorizing another submission, because SRS FR-44–FR-48 and NFR-5 forbid claiming an unobserved outcome or admitting duplicates. This settles presentation only; the server reconciliation contract remains an entry condition beginning with `pick-and-see` (re: §§ 3, 6; source: `products/ka-desk/docs/SRS.md:L152-L156,194`; `products/ka-desk/docs/UXD.md:L376-L377,781-L783`).
- **RN-8:** *(CTO, derived from the corrected enforcement record)* The server entrypoint and readable actor attribution remain the design’s requirements. Checked 2026-12-08: NFDR version 3 carries the aligned core validation/start pair and role/owner attribution (`products/ka-desk/docs/nfdr.md:L209-L220,369-L422`). The former re-derivation warning is removed; accepted ADR history stays unchanged (re: §§ 3–4; SRS FR-44, FR-47, FR-49, NFR-14).
- **RN-9:** *(CTO, added)* The units table uses Rust and TypeScript from ADR-0008. As checked on 2026-12-05, the card has unfilled languages and a Python test default (`system/projects/ka-desk/project.md:L10-L14`; `products/ka-desk/docs/nfdr.md:L601-L605`). The Principal PM's product-card derivation must align them before skeleton use; this is metadata alignment, not an owner product choice (`<CORE>/doctrine/setup/kensaiapp_structure.md`, § Product card). No unit is mislabeled `none` to hide the mismatch.
- **RN-10:** *(CPO, owner-confirmed cut; CTO, technical order)* The owner required complete workflows beginning with a small viewing-and-action loop (`products/ka-desk/docs/trail/sdd/cycle-2.md:L25`). The owner then accepted seed picking and all six expansions, with installation and CI immediately next (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). Therefore § 6 places `install-and-use` second and includes CI in that usable delivery. The remaining five slices retain their scopes. § 7 keeps technical dependencies separate from this authorized priority: those five need the first working app, not the installer. Their ordering freedom begins after the owner’s first two deliveries. RN-14 states the CI verification design; RN-7 remains the stand-in’s separate experience answer.
- **RN-11:** *(CTO, added)* § 6 names acceptance commands and test artifacts for each slice. They are future verification obligations, not existing code or claimed results. Native and owner-observed bars remain distinct from the test bridge (re: §§ 4, 6; source: SRS AC-1, AC-7, AC-9–AC-10, AC-13–AC-14; ADR-0009).
- **RN-12:** *(CTO, changed)* Later slices consume the working app and request/reading boundary delivered by `pick-and-see`. Prepared eligible project states let launcher control, stopped answers and other role moves proceed independently. Installation is second by the owner’s answer in RN-10; switching can move among the five expansions that follow without requiring every action type (re: §§ 6–7; source: SRS FR-2–FR-3, FR-8–FR-12, FR-38–FR-49; RC-1).
- **RN-13:** *(CDO, derived from changed upstream)* PRD version 8 makes the reference the expected baseline, includes soft water edges and requires quieter continuing background motion when attention is needed (`products/ka-desk/docs/PRD.md:L191-L196,323-L346`). § 4 carries these requirements without choosing their visual implementation. Checked 2026-12-07: settled UXD version 5 states the water-edge exception and quieter continuing motion (`products/ka-desk/docs/UXD.md:L3-L5,390,425-L437`). Those upstream requirements authorize removing the former alignment obligation and companion item 2.1; no answer was supplied or attributed to the owner. SRS FR-66 and AC-31 provide the corresponding requirement and verification bar (`products/ka-desk/docs/SRS.md:L172,307`). RN-10 records the owner’s separate acceptance of the workflow cuts.

- **RN-14:** *(CTO, added)* CI belongs inside `install-and-use`, because the owner explicitly placed installation and CI second (`products/ka-desk/docs/trail/sdd/cycle-3.md:L25`). Its checks exercise the first useful workflow and produce the installer for the same revision; they do not create a separate infrastructure slice. Reuse the applicable NFDR verification map and test strategy, including Behave, with fixtures rather than the owner’s instances (`products/ka-desk/docs/nfdr.md:L477-L570`). A clean build, retained results, revision-linked artifact and failed-check exclusion make “CI-checked” falsifiable. Native installation and visual acceptance remain the SRS’s own bars (`products/ka-desk/docs/SRS.md:L276-L307`). NFDR § 8’s earlier no-CI premise must be re-derived against this owner-authorized condition; this SDD neither changes that enforcement store nor selects a delivery route.

## Open Questions

- [OPEN: What concrete server schemas provide instance validation, project enumeration and each gated reading? Settle by inspecting the available server's declared schemas and a real conformance check before `pick-and-see` begins. Do not infer projects from directory contents.]
- [OPEN: How does the server correlate a request with later observations and prevent duplicate admission before a run is first visible, including across ka-desk restart? Settle with a documented server contract and a withheld-reply/restart conformance check before `pick-and-see`, and for each newly supported action in `run-and-stop` and `advance-journey`. A client-only latch is insufficient.]
- [OPEN: What question identity/revision and receipt establish sent, taken, refused and answered elsewhere without repeating an uncertain submission? Settle against the real answer contract before `answer-and-follow`.]
- [OPEN: Which compatible capability-discovery and schema-evolution mechanism lets every PRD-gated part light up without a new installer? Settle with a server upgrade/addition exercise before the first conforming release; unknown schemas remain unavailable.]
- [OPEN: What bounded poll interval, request deadline and render budget meet two seconds on both required sizes? Settle by measuring the real disk-to-screen path in `pick-and-see` and `find-and-copy`; no guessed interval is an acceptance result.]
