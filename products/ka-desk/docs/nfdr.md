# NFDR — ka-desk

**Status:** Settled
**Owner:** Principal Architect
**Version:** 15 — Folds the owner's two answers on the companion, both from PRD version 11. ADR-0011 supersedes ADR-0005: the core reads on the interval what the open screen shows, so the instance screen reads its listed projects, and QC-32, QC-33 and QC-34 trace to ADR-0011. QC-50 is new: the instance screen shows a change within 2 seconds, with one instance reading at a time and the per-project reads bounded. QC-51 is new: which running walk is the change's own comes from `read_change_step` alone, the stop is offered for that walk alone, and another walk gets no line. QC-33 keeps the instance reading old when its server goes. QC-2 names the instance screen's projects in the server's order. QC-12 and QC-14 let `journey_server` implement the instance-reading port. QC-26 adds opening an instance's screen. QC-1, QC-3 and QC-37 hold as written. § 9 and § 10 follow (RN-39 to RN-41). No decisions-document entry changes. `docs/threats.md` stays as this run found it. Closes the companion. Version 14 — Folds the companion's two items, both raised by the PM. QC-47's Rust half names crawk, the tool the Rust language guide now requires, in place of `cargo-modules`: a hand-written `crawk.toml` in each crate folder, one run per crate, and a test that fails on any non-zero exit or on a crawk that cannot start; § 9's layer-6 row and § 10 follow, and RN-31 names the loops that stand instead of counting three (RN-37). QC-5 states the one-way edge inside `ka-desk-core`, `ports` importing nothing of `domain`, checked by the core's layer-6 test; § 10 follows. ADR-0008 stays as written, and RN-38 records that one of its reasons no longer holds. No decisions-document entry and no ADR changes. `docs/threats.md` stays as this run found it. Closes the companion. Version 13 — Records the answered macOS guest environment for the complete Rust and TypeScript gate suite as QC-49, with its verification-map row and provenance (RN-36). Preserves the card-owned commands and toolchains, CI installer obligations and separate native owner checks. Closes the companion. Version 12 — Folds the companion's two items, both on macOS's reduced-motion setting, as corrections to sets the code and its architecture test already hold. QC-12 adds `reduced_motion`, the owner of reading that setting, to the current set of adapters, names its call among what the layer-6 test asserts, and counts three test-build `std::fs` exceptions, the third the scripted setting behind `#[cfg(feature = "test-bridge")]`; § 10's QC-12 row says three. QC-20 names the same three files. QC-25's entry points add the setting and the test build's fourth variable, `KA_DESK_TEST_REDUCED_MOTION` (RN-34). § 9 names the release build's reader among what no automated layer reaches, and the owner's release check turns the setting on and off (RN-35). No other entry, no decisions-document entry and no ADR changes. `docs/threats.md` stays as this run found it. Closes the companion. Version 11 — Folds the companion's last item: QC-8's list of what `web/src/view/` may import is closed, and it now names `web/src/logger.ts` for every view module, so `app-error.ts`, `font-stylesheet.ts` and the bridge's runtime modules stay out of the view (RN-33). QC-48 is new: `web/src/logger.ts` imports nothing of the product, checked by the same layer-6 test, and QC-16's swap now rests on it as well as on QC-5, QC-8 and QC-9. § 10 follows. No other entry, no decisions-document entry and no ADR changes. Closes the companion. Version 10 — Folds the companion's last item: QC-47 states the shared doctrine's required architecture test for each unit of two or more modules, `ka-desk-core`, the `ka-desk-app` library and the web package: no import cycle among its modules, checked by `cargo-modules` or madge, and the list of its public items, with `cargo-modules` present wherever the card's `Test command:` runs (RN-31). § 9's layer-6 row and § 10 gain it. § 2 gains the line pointing at `docs/threats.md`, written by this run (RN-32). No other entry, no decisions-document entry and no ADR changes. Closes the companion. Version 9 — Folds the companion's last item: QC-23 keeps naming no window of its own for an advisory exception, so the security step's stated default decides it, as the owner ruled; the lapse of an advisory older than that window when its exception is first written is ended by the renewal written the same day (RN-30). No entry, no decisions-document entry and no ADR changes. Closes the companion. Version 8 — QC-12 and QC-20 say that, in a release build, `std::fs` is named only by its three owners, and that the test build's scripted folder chooser and recorded help service name it behind the `test-bridge` feature; QC-12 adds `window_title` as the owner of the window's title and reads as the current set of adapters (RN-24, RN-27). QC-25's entry points add ka-desk's own `PATH` and `HOME` and the test build's three variables, with a layer-6 check (RN-25). § 9's layer 5 reaches the core's command dispatch, not the Tauri handlers, which join what no automated layer reaches (RN-26). QC-36 adds one line for each failure an adapter continues past (RN-28). Every ADR stays as it was. One item stays open in the companion. Version 7 — QC-35's no-network check draws every screen the delivered workflows have, with both font hosts blocked twice (refused, then left unanswered), asserts each is drawn in a typeface on the computer and each control it offers works, and makes each move the screen offers; a build that offers no move makes none and does not fail for that. QC-35's trace gains SRS NFR-17 and AC-25 (version 7, RN-28); its obligation and every ADR stay as they were (RN-23). Version 6 took an instance's core in KensaiApp's own order in QC-41, with ADR-0010 superseding ADR-0003 and the entries that traced to ADR-0003 tracing to ADR-0010 (RN-22). Closes the companion.
**Inputs read:** NFDR Settled (14, baseline), whole · ADR-0005 Accepted at intake, whole, superseded by this run · ADR-0001–0002, ADR-0004 and ADR-0006–0010 Accepted and ADR-0003 Superseded by ADR-0010, by their index rows, ADR-0002's and ADR-0004's `Binds` and ADR-0010 as the form of a superseding record · ADR index no Status line · `architecture_decisions.md` no document Status line, D-3, unchanged · architecture companion no Status line, two owner's answers, preserved in `trail/architecture/cycle-14.md` · `trail/architecture/self_answer-13.md` no Status line · FDR Settled (15), its change from version 14 read from its diff · SRS Settled (8), its change from version 7 read from its diff, with NFR-1–NFR-3, NFR-12, NFR-16, AC-7 and AC-32 read whole · SDD Settled (13): § 3 whole, § 4, § 9, RC-3, § 11, RN-25 to RN-33 and Open Questions · PRD Settled (11): § Success Metrics, *Live* and *Every project of an instance is one press away* · UXD Settled (9) · DESIGN Settled (14) · CONTENT Settled (6), each read for its status line only, because this fold binds no experience, look or word · `docs/threats.md` no Status line, left as found · `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py` no Status line, its module description, `read_change_step`'s description and its tool table re-read 2026-12-31 · the product's `crates/ka-desk-core/src/ports/` and `crates/ka-desk-app/src/adapters/` listings and the port `journey_server` implements, no Status line, re-read 2026-12-31 · project card, finish line and project doctrine no Status line · Source material: docs/PRD_open_issues.md and docs/trail/prd/cycle-1.md absent at the instance-relative paths the card names; docs/proposals/2026-11-19_kensaiapp-management-app/brief.md Proposed, read for its status line only · product-architecture skill and prompt, ADR record and companion templates, commit-via-builder, commit-format and unsettled-inputs doctrine no Status line

**Version 14 input snapshot (historical):** NFDR Settled (13, baseline): QC-5, QC-47, § 9, § 10 and the Review Notes, the rest unchanged · ADR-0008 Accepted, read whole for item 3.2 and left as written · ADR-0001–0002, ADR-0004–0007 and ADR-0009–0010 Accepted and ADR-0003 Superseded by ADR-0010, by their index rows · ADR index no Status line · `architecture_decisions.md` no document Status line, unchanged · architecture companion no Status line, two stand-in answers, preserved in `trail/architecture/cycle-13.md` · `trail/architecture/self_answer-12.md` no Status line · FDR Settled (14) · SRS Settled (7) · SDD Settled (10), its § 2 shape row read for item 3.2 · PRD Settled (8) · UXD Settled (7) · DESIGN Settled (7) · CONTENT Settled (3), each read for its status line only, because this run folds two items and changes nothing they bear on · `docs/threats.md` no Status line, left as found · `arch_defaults.md` § *The four layers*, `languages/rust/testing.md` § *The cycle rule (layer 6)* and `languages/rust/conventions.md` no Status line · the product's `crates/ka-desk-core/src/lib.rs`, the `ports/` and `domain/` lines the companion cites, `domain/project_screen.rs` and its three child modules, `crates/ka-desk-app/src/adapters/help.rs` and `help/recorded.rs` no Status line, re-read 2026-12-23 · project card, finish line and project doctrine no Status line · Source material: docs/PRD_open_issues.md and docs/trail/prd/cycle-1.md absent at the instance-relative paths the card names; docs/proposals/2026-11-19_kensaiapp-management-app/brief.md Proposed, read for its status line only · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 13 input snapshot (historical):** NFDR Settled (12, baseline) · FDR Settled (14) · SRS Settled (7) · SDD Settled (10) · PRD Settled (8) · ADR-0001–0002 and ADR-0004–0010 Accepted, ADR-0003 Superseded by ADR-0010 · ADR index, architecture_decisions.md and fdr_decisions.md no document Status line · architecture companion no Status line, one stand-in answer preserved in trail/architecture/cycle-12.md · architecture answer trail cycles 1–11 and self_answer-1 through self_answer-11 no Status line · UXD Settled (7), selected sections; DESIGN Settled (7) and CONTENT Settled (2), read for collisions with this fold · threats.md and code-quality.md no Status line · project card, finish line and project doctrine no Status line · Source material: docs/PRD_open_issues.md and docs/trail/prd/cycle-1.md absent at the instance-relative paths the card names; docs/proposals/2026-11-19_kensaiapp-management-app/brief.md Proposed, material README and tokens no Status line · committed product CI workflow, rust-toolchain.toml and web/package.json no Status line · product-architecture skill, authoring prompt and templates; gate-suite prompt, Rust and TypeScript environment packets; task-map, setup, governance and commit doctrine no Status line

**Version 12 input snapshot (historical):** NFDR Settled (11, baseline): QC-12, QC-20, QC-25, § 9, § 10 and the Review Notes, the rest unchanged · ADR-0008 Accepted, the record QC-12 traces to, searched for the adapter set: it names the adapters it was accepted with, QC-12 holds the current set (RN-27), and it does not move · ADR-0001–0002, ADR-0004–0007 and ADR-0009–0010 Accepted and ADR-0003 Superseded by ADR-0010, by their index rows · ADR index no Status line · `architecture_decisions.md` no document Status line, unchanged · architecture companion no Status line, two stand-in answers, preserved in `trail/architecture/cycle-11.md` · `trail/architecture/self_answer-10.md` no Status line · SDD Settled (10): § 3's `native-services` row and its seam with the core, which name reduced motion · FDR Settled (14): R-60, R-126 · SRS Settled (7): AC-12 · PRD Settled (8) · UXD Settled · DESIGN Settled · CONTENT Settled, each read for its status line only, because this run folds two items and changes nothing they bear on · `docs/threats.md` no Status line, its test-build boundary read and the file left as found · the product's `crates/ka-desk-app/src/adapters/reduced_motion.rs`, `src/adapters/reduced_motion/scripted.rs`, `src/main.rs` and `tests/architecture.rs` no Status line, re-read 2026-12-10 · project card, finish line and project doctrine no Status line · proposal brief Proposed, read for its status line only · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 11 input snapshot (historical):** NFDR Settled (10, baseline): § 1.2, QC-13, QC-16, § 9, § 10 and the Review Notes, the rest unchanged · ADR-0004, ADR-0006 and ADR-0008 Accepted, the records QC-8, QC-9 and QC-16 trace to, searched for the logger: ADR-0008 places `src/logger.ts` beside `src/view/` and `src/motion/`, and none moves · ADR-0001–0002, ADR-0005, ADR-0007 and ADR-0009–0010 Accepted and ADR-0003 Superseded by ADR-0010, by their index rows · ADR index no Status line · `architecture_decisions.md` no document Status line, unchanged · architecture companion no Status line, one stand-in answer, preserved in `trail/architecture/cycle-10.md` · `trail/architecture/self_answer-9.md` no Status line · SDD Settled (10), its change from version 9 read from its diff: § 3's `view-renderer` and `motion-controller` rows, RN-23 and RN-24, none in conflict with this fold · FDR Settled (14) · SRS Settled (7) · PRD Settled (8) · UXD Settled (7) · DESIGN Settled (6) · CONTENT Settled (2), each read for its status line only, because this run folds one item and changes nothing they bear on · the product's `web/src/` listing, `web/src/logger.ts`, the imports of every module of `web/src/view/` and `web/tests/architecture/imports.test.ts` no Status line, re-read 2026-12-10 · project card, its change since version 10 read from its diff, finish line and project doctrine no Status line · proposal brief Proposed, read for its status line only · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 10 input snapshot (historical):** NFDR Settled (9, baseline): § 1.2, § 2, § 8, § 9, § 10 and the Review Notes, the rest unchanged · ADR-0001–0002 and ADR-0004–0010 Accepted and ADR-0003 Superseded by ADR-0010, searched for the cycle rule and found not to state it · `architecture_decisions.md` no document Status line, searched for the same, unchanged · architecture companion no Status line, preserved in `trail/architecture/cycle-9.md` · `trail/architecture/self_answer-8.md` no Status line · FDR Settled (14) · SRS Settled (7) · SDD Settled (8) · PRD Settled (8) · UXD Settled (7) · DESIGN Settled (6) · CONTENT Settled (2), each read for its status line only, because this run folds one item and changes nothing they bear on · `arch_defaults.md`, `testing_doctrine.md`, `languages/rust/testing.md`, `languages/typescript/testing.md`, `languages/rust/environment.md` and `languages/README.md` no Status line · the product's code at the lines the companion cites, its two crates' module roots, `crates/ka-desk-app/tests/architecture.rs` and `web/vitest.config.ts` no Status line, re-read 2026-12-10 · threats template no Status line · project card, finish line and project doctrine no Status line · proposal brief Proposed, read for its status line only · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 9 input snapshot (historical):** NFDR Draft (8, baseline): QC-23, the advisory exception record line, QC-45, RN-10, RN-29 and § 10's QC-23 row, the rest unchanged · ADR-0001–0002 and ADR-0004–0010 Accepted and ADR-0003 Superseded by ADR-0010, searched for an advisory window and found not to state one · `architecture_decisions.md` no document Status line, D-8 · architecture companion no Status line, preserved in `trail/architecture/cycle-8.md` · `trail/architecture/self_answer-7.md` and `trail/architecture/cycle-1.md` § 2.10 no Status line · FDR Settled (14) · SRS Settled (7) · SDD Settled (8) · PRD Settled (8) · UXD Settled (7) · DESIGN Settled (6) · CONTENT Settled (2), each read for its status line only, because this run folds one item and changes nothing they bear on · `checks/deps/advisory_exceptions.toml` and the instance's upkeep register, its chrono row, no Status line, re-read 2026-12-09 · project card, finish line and project doctrine no Status line · proposal brief Proposed, read for its status line only · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 8 input snapshot (historical):** NFDR Settled (7, baseline), whole · ADR-0001–0002 and ADR-0004–0010 Accepted and ADR-0003 Superseded by ADR-0010; ADR-0008 read whole for items 3.4 and 3.7, the rest searched for the entries this run changes · `architecture_decisions.md` no document Status line, D-8 and D-10 · architecture companion no Status line, preserved in `trail/architecture/cycle-7.md` · `trail/architecture/self_answer-6.md` no Status line · FDR Settled (14) · SRS Settled (7) · SDD Settled (8): § 6 S-1 for the window title, RN-4 · PRD Settled (8) · UXD Settled (7) · DESIGN Settled (6) · CONTENT Settled (2), each read for its status line only, because this run folds the answered items and changes nothing they bear on · the product's code at the lines the companion cites, `crates/ka-desk-app/tests/architecture.rs` and `src/entrypoints/commands.rs` no Status line, re-read 2026-12-09 · `languages/rust/errors_logging.md` no Status line · project card, finish line and project doctrine no Status line · proposal brief Proposed, read for its status line only · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 7 input snapshot (historical):** NFDR Settled (6, baseline), whole · ADR-0001–0002 and ADR-0004–0010 Accepted and ADR-0003 Superseded by ADR-0010, searched for the no-network check and found not to state how it is checked (ADR-0004 states only that the page reaches no network but the two typefaces) · `architecture_decisions.md` no document Status line, searched for the same · architecture companion no Status line, preserved in `trail/architecture/cycle-6.md` · `trail/architecture/self_answer-5.md` no Status line · SRS Settled (7): NFR-6, NFR-17, AC-2, AC-25, RN-28, and the change from version 6 read from its diff · `trail/srs/cycle-6.md` no Status line · FDR Settled (14): R-67, R-92 · SDD Settled (8): § 3 and RC-2, § 6 S-1 and S-2 · PRD Settled (8) · UXD Settled (7) · DESIGN Settled (6) · CONTENT Settled (2), each read for its status line only, because this run folds one item and changes nothing they bear on · project card, finish line and project doctrine no Status line · proposal brief Proposed, read for its status line only · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 6 input snapshot (historical):** NFDR Settled (5, baseline), whole · ADR-0003 Accepted at intake, whole, superseded by this run · ADR-0001–0002 and ADR-0004–0009 Accepted, searched for the core order and found not to state it · `architecture_decisions.md` no document Status line, D-1 · architecture companion no Status line, preserved in `trail/architecture/cycle-5.md` · `trail/architecture/self_answer-4.md` no Status line · FDR Settled (14): R-39, R-68, R-73, R-79 to R-83, R-94, R-96, R-110, PD-1 · SRS Settled (6): FR-13, DR-9, NFR-9, AC-3 · SDD Settled (8), searched for the core order, `instance_core`, QC-41 and ADR-0010 · PRD Settled (8), the note on hosts and satellites and § Core Features, *Finding KensaiApp* · UXD Settled (7) · DESIGN Settled (6) · CONTENT Settled (2), each read for its status line only, because this run folds one item and changes nothing they bear on · project card, finish line and project doctrine no Status line · proposal brief Proposed, read for its status line only · KensaiApp's `.claude/hooks/resolve_core.py` and `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py` no Status line, re-read 2026-12-08 · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 5 input snapshot (historical):** SDD Settled (8): § 6 S-1, S-2 and S-3, RN-10 and RN-14 read in full, and § 7 with its other changes since its version 5 read from their diff, for entries they would conflict with · NFDR Settled (4, baseline) · ADR-0001–0009 Accepted and `architecture_decisions.md` no document Status line, searched for slice names · architecture companion no Status line, preserved in `trail/architecture/cycle-4.md` · `trail/architecture/self_answer-3.md` no Status line · FDR Settled (14) · SRS Settled (6) · PRD Settled (8) · UXD Settled (7) · DESIGN Settled (6) · CONTENT Settled (2), each read for its status line only, because this run folds one item and changes nothing they bear on · project card and finish line no Status line · product-architecture skill and prompt, commit-via-builder doctrine no Status line

**Version 4 input snapshot (historical):** FDR Settled (14) · SRS Settled (6) · SDD Settled (5) · PRD Settled (8) · NFDR Settled (3, baseline) · ADR-0001–0009 Accepted · UXD Settled (5) · DESIGN Settled (5) · CONTENT Settled (2) · architecture_decisions.md and fdr_decisions.md no document Status line · architecture companion no Status line, preserved in `trail/architecture/cycle-3.md` · architecture cycles 1–2 and self_answer-1–2, SDD cycle 3 and PRD cycle 1 no Status line · project card, finish line and project doctrine no Status line · proposal `docs/proposals/2026-11-19_kensaiapp-management-app/brief.md` Proposed; material README, tokens and reference screens no Status line · committed Rust and web toolchain files no Status line · core governance and setup doctrine, product-architecture prompt and gate-suite prompt no Status line

**Version 3 input snapshot (historical):** FDR Settled (version 14) · SRS Settled (version 6) · SDD Draft (version 4) · PRD Settled (version 8) · NFDR Settled (version 2, baseline) · ADR-0001–0009 Accepted · architecture_decisions.md no document Status line · architecture companion no Status line, preserved in `trail/architecture/cycle-2.md` · `trail/architecture/cycle-1.md`, `self_answer-1.md` no Status line · finish line, project card and project doctrine no Status line · `trail/prd/cycle-1.md` no Status line · proposal `docs/proposals/2026-11-19_kensaiapp-management-app/brief.md` Proposed; its material README, tokens and reference screens no Status line · UXD Settled (version 5), DESIGN Draft (version 4), CONTENT Settled (version 2), fdr_decisions.md no document Status line, and SDD and DESIGN companions no Status line, read for collisions · `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py` module description no Status line, checked 2026-12-07 · core governance, setup, flow and engineering doctrine and gate-suite prompt no Status line

> The NFDR is the product's **standing obligations, consolidated and verifiable**: every quality
> constraint a change is checked against, derived from the SDD, the SRS, the FDR, the PRD and the
> documents the project card's `Source material:` line names, from the ADR records and the doctrine defaults, or
> from an entry of the decisions document, `architecture_decisions.md` — never invented here.
> It is updated in place with versioning (unlike the ADRs, which
> supersede). The project's finish line sets what the NFDR covers and is never the source of a
> constraint. The decisions document preserves earlier derivations; new obligations trace to the
> current requirements, design or a named doctrine floor, never to an unstated choice here.
> **Every entry carries a stable typed ID** (`QC-n`, never reused or renumbered), **a
> `verified by:` tail** naming the command, test layer, or review gate that fails when the
> obligation is broken, and **an inline trace tag** naming the fact it realizes: an SDD condition,
> an SRS requirement, an FDR rule, a PRD
> or `Source material:` statement, an ADR record, a doctrine default, or an entry of the decisions
> document (`*(traces to: architecture_decisions.md D-<n>)*`). An entry with no nameable
> verification is not yet an entry. A conditional section that does not bind this product is
> declared not applicable with the reason — never silently omitted.
> **`Inputs read:` names every input this revision read and the status each carried at the time** —
> an obligation derived from a Draft source is still binding, and the line is how a later reader
> knows which ones were.

Every command below runs from `products/ka-desk/`. The Rust commands run over the Cargo workspace
there; the web commands run over the package in `web/`.

---

## 1. Structural integrity

### 1.1 Architectural invariants

- **QC-1:** Every reading of a journey, every move and every launcher start or stop is a tool call to
  a journey server, made by the `journey_server` adapter in `crates/ka-desk-app`. Only two modules
  start a process: `journey_server`, which starts the servers, and `login_environment`, which runs the
  owner's login shell (QC-43) and the developer-tools check of QC-44. Only `instance_core` reads a file
  inside an instance folder, and only what QC-41 names. — *verified by:* structural check, test
  layer 6: `cargo test -p ka-desk-app --test architecture` asserts that `std::process` and
  `tokio::process` are named only in `src/adapters/journey_server.rs`,
  `src/adapters/login_environment.rs` and their submodules, and that the path of an instance's
  `.env` is built only in `src/adapters/instance_core.rs` *(traces to: ADR-0002; ADR-0010;
  architecture_decisions.md D-9; FDR PD-1, R-70, R-79)*
- **QC-2:** The web surface holds no journey rule. What waits and in what order, the header's words,
  which moves are offered, each started move's mark, each answer's state, and the instance screen's
  projects with what each stone says come from the view the core sends, and the surface draws them
  in the order given, the projects in the server's order, without sorting, filtering or deriving
  them. — *verified by:* named review gate at `development-design`, for every change that touches
  `web/src/view/`. No command can check it: whether a piece of TypeScript is a rule of the journey is
  a judgement about meaning, and a scan for `.sort(` or `.filter(` would flag drawing code as well as
  rules. *(traces to: ADR-0004; FDR PD-1, R-41; SDD § 3, the `instance-view` part;
  `trail/architecture/cycle-14.md` § 3.2)*
- **QC-3:** The core latches a request before dispatch, revalidates the server-issued action against
  its instance, project and offering view, and never replays a mutation after timeout, disconnection
  or restart. Acknowledgment records the request, never proof that a launcher is running, a stop
  finished or a move done. An acknowledged request's pending mark is reconciled only by a read
  issued after that acknowledgment; an earlier read or a reply for another project or connection
  generation cannot clear it or revive a withdrawn action. Unknown acceptance stays unknown and unavailable until authoritative
  reconciliation. A move is offered again only when that reconciliation establishes no run for it
  is going and the server offers it. Role moves name only the role supplied by the server; launcher
  presses made here name the owner, and an observed launcher names no initiator. A step name never
  supplies a missing role. — *verified by:* test layer 1, `cargo test -p ka-desk-core`, request-state
  tests covering repeated presses before dispatch, pre-acknowledgment reads, timeout with possible
  acceptance, reconnect without reconciliation, late replies after project switching, withdrawn
  actions, owner start/stop requests, observed launchers and a step lacking a role. Assert at most one
  dispatch, no unobserved outcome, no premature re-offer and exact attribution in each applicable
  case *(traces to: ADR-0002; SDD § 3, Request lifecycle and capability gates, RN-2–RN-3;
  SRS FR-44–FR-49, NFR-5, NFR-15; FDR R-90–R-92, R-116–R-123;
  `trail/architecture/cycle-1.md` § 1.1; `trail/architecture/cycle-2.md` § 2.1)*
- **QC-4:** The web package depends on no component framework and no 3D engine, and no module asks a
  canvas for a `webgl` or `webgl2` context. — *verified by:* structural check, test layer 6:
  `pnpm --dir web exec vitest run tests/architecture`, which reads `web/package.json` and `web/src/`
  *(traces to: ADR-0006; ADR-0007)*
- **QC-51:** Which running walk is the change's own walk, the run that carries the change in flight,
  comes only from the server's `read_change_step` answer: the `journey_server` adapter maps it to the
  walk of the state file that answer names as the one it answered from. A walk `read_walk_states`
  lists that `read_change_step` did not answer from is another walk. No module tells the change's own
  walk from a run's name. The core offers a stop for the change's own walk alone. Another walk gets no
  line, no step, no role, no running time and no stop; it counts only toward the header's "Walk
  running" and the instance screen's walk state. A launcher start pressed here whose run the server
  reads as another walk ends its acknowledgment on the first read issued after it that shows that walk
  running (QC-3), and from then on only those words show it. — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the adapter's tests against a scripted server whose `read_change_step`
  answers from the walk launcher's file, then from the change launcher's file, then with no step,
  while `read_walk_states` lists the product-docs walk running beside it, and in one case a running
  walk of the change launcher's kind that `read_change_step` did not answer from; each asserts which
  walk the mapped reading names as the change's own, and that the last is another walk. And test
  layer 1, `cargo test -p ka-desk-core`, request-state and project-view tests that assert a stop is
  offered for the change's own walk alone, that another running walk gets no line and no stop and
  still makes the header read "Walk running", and that a start whose run reads as another walk ends
  its acknowledgment on the first later read that shows it running *(traces to: SRS FR-42, FR-44,
  FR-47, FR-49, FR-75, FR-76, NFR-15, DR-4; SDD § 3, the `request-state` and `journey-connection`
  parts, *Reading, switching and recovery* and *Request lifecycle and capability gates*, RN-31;
  FDR R-134, R-136, R-137, R-138; `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`,
  `read_change_step`'s description, L98–L104, checked 2026-12-31; `trail/architecture/cycle-14.md`
  § 3.1)*

### 1.2 Forbidden imports

The one graph. Each module's allowed and forbidden imports are stated together here and nowhere
else.

- **QC-5:** `crates/ka-desk-core` (the `domain` and `ports` layers) may import only itself and the
  standard library's `core`, `alloc` and the parts of `std` that reach no machine, plus `serde` for
  the shapes of the view. It must not import from: `ka-desk-app`, `tauri` or any `tauri-*` crate,
  `tokio`, any HTTP, process, file-dialog, clipboard or system-log crate, or any adapter. Inside the
  crate the edge between its two layers runs one way: `domain` may import `ports`, and `ports` imports
  nothing of `domain`, whether through `crate::domain`, `super::domain` or a `domain` item re-exported
  at the crate root. A value a port's own signature carries is declared in `ports`, beside the port;
  an abstraction whose signature has to carry a `domain` type is declared in `domain`, beside the code
  it is handed to.
  — *verified by:* the build: `crates/ka-desk-core/Cargo.toml` names none of them, so an import fails
  `cargo build --workspace`; structural check, test layer 6,
  `cargo test -p ka-desk-app --test architecture`, which reads that manifest's dependency list; and
  structural check, test layer 6, `cargo test -p ka-desk-core --test architecture`, which fails when a
  file under `crates/ka-desk-core/src/ports/` names a `domain` item by any of those three paths.
  QC-47's cycle check alone does not catch a one-way edge from `ports` to `domain`
  *(traces to: ADR-0008; `<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers*;
  `trail/architecture/cycle-13.md` § 3.2)*
- **QC-6:** `crates/ka-desk-app/src/adapters/` may import `ka-desk-core`'s `domain` types and `ports`,
  and the libraries that reach the machine. It must not import from `src/entrypoints/` or from
  `src/main.rs`, and no adapter imports another adapter.
  — *verified by:* structural check, test layer 6, `cargo test -p ka-desk-app --test architecture`
  *(traces to: ADR-0008)*
- **QC-7:** `crates/ka-desk-app/src/entrypoints/` (the Tauri command handlers) may import
  `ka-desk-core` and `tauri`. It must not import from `src/adapters/`; a handler is handed what it
  calls and holds no branching beyond delegation. Only `src/main.rs` imports an adapter.
  — *verified by:* structural check, test layer 6, `cargo test -p ka-desk-app --test architecture`
  *(traces to: ADR-0004; ADR-0008; `arch_defaults.md` § *Application Layer*, § *Composition Root*)*
- **QC-8:** `web/src/view/` may import only its own modules, `web/src/motion/`, the `type`
  declarations of `web/src/bridge/` and `web/src/logger.ts`, the last for every module of the view.
  It must not import anything else of the product: not `web/src/bridge/`'s adapters or its runtime
  modules, not `web/src/main.ts`, `web/src/app-error.ts` or `web/src/font-stylesheet.ts`, and not a
  module added to `web/src/` later that this entry does not name. It must not import from
  `@tauri-apps/api` or any `@tauri-apps/*` package.
  — *verified by:* structural check, test layer 6, `pnpm --dir web exec vitest run tests/architecture`
  *(traces to: ADR-0004; ADR-0008; `trail/architecture/cycle-10.md` § 3.1)*
- **QC-9:** `web/src/motion/` may import nothing of the product but `web/src/logger.ts`. It must not
  import from `web/src/view/`, `web/src/bridge/` or `@tauri-apps/*`.
  — *verified by:* structural check, test layer 6, `pnpm --dir web exec vitest run tests/architecture`
  *(traces to: ADR-0006; ADR-0008)*
- **QC-10:** `web/src/bridge/` declares the port the surface reaches the core through, and holds its
  two adapters: the Tauri adapter, the only module in `web/src/` that imports `@tauri-apps/api`, and
  the loopback adapter, which only the test build's composition root wires. `web/src/bridge/` must not
  import from `web/src/view/` or `web/src/motion/`. Only `web/src/main.ts` imports an adapter.
  — *verified by:* structural check, test layer 6, `pnpm --dir web exec vitest run tests/architecture`
  *(traces to: ADR-0008; ADR-0009)*

- **QC-47:** The modules inside each unit of two or more modules form no import cycle, and each such
  unit's public items are held in a list its architecture test keeps. The units are `ka-desk-core`, the
  `ka-desk-app` library and the web package; the `ka-desk-app` binary declares no module of its own,
  and the one crawk run over its crate folder reads it with the library. A unit, a module, one import
  edge and a unit's public items are what the language guide's `testing.md` § *The cycle rule
  (layer 6)* states them to be; where crawk, reading source text only, misses that definition (macro
  output, a `#[path]` module, an item-level `#[cfg(test)]`), the definition governs. Each crate folder
  commits a hand-written `crawk.toml` holding one `[check]` table with `deny-cycles = true` and
  `deny-parent-child-cycles = true` and no `[[check.allow-cycle]]` entry. crawk is present, at the
  version the product pins, wherever the card's `Test command:` runs: the card's `Setup command:`
  installs it on the host and its `Dependencies command:` in each gate environment, and the CI
  workflow of QC-45 installs it the same way. madge comes in through `web/package.json`. A missing
  tool fails the test; it never skips it. — *verified by:* structural check, test layer 6:
  `cargo test -p ka-desk-core --test architecture` runs
  `crawk -p <crate root> check -c <crate root>/crawk.toml`, `<crate root>` being
  `crates/ka-desk-core`, as a child process from `crates/ka-desk-core/tests/architecture.rs`, and
  `cargo test -p ka-desk-app --test architecture` runs it once for `crates/ka-desk-app`, reading the
  crate's library and binary targets together; neither is given `-t` or `--include-tests`, and each
  test fails on any non-zero exit (`1` a cycle, `2` a missing or invalid configuration) and when crawk
  cannot be started. `pnpm --dir web exec vitest run tests/architecture` runs `madge --circular` over
  `web/src/` and fails on its exit of `1`. Each test also compares its unit's public items with its
  committed list and fails when they differ *(traces to:
  `<CORE>/doctrine/engineering/arch_defaults.md` § *The modules inside one unit form no import
  cycle*; `<CORE>/doctrine/engineering/testing_doctrine.md` § *The required architecture test*;
  `languages/rust/testing.md` and `languages/typescript/testing.md` § *The cycle rule (layer 6)*;
  `trail/architecture/cycle-9.md` § 3.1; `trail/architecture/cycle-13.md` § 3.1)*
- **QC-48:** `web/src/logger.ts` imports nothing of the product: no module of `web/src/view/`,
  `web/src/motion/` or `web/src/bridge/`, and not `web/src/main.ts` or any other file under
  `web/src/`. QC-8 and QC-9 let the view and the motion module import it, so whatever it imported
  would reach them at one remove, where no check on their own imports would see it; QC-10 already
  keeps `@tauri-apps/api` out of it. — *verified by:* structural check, test layer 6,
  `pnpm --dir web exec vitest run tests/architecture` *(traces to: ADR-0004; ADR-0008;
  `trail/architecture/cycle-10.md` § 3.1)*

### 1.3 Layer isolation

- **QC-11:** `ka-desk-core` reaches no process, network, file, environment variable or clock, by
  import or by call: `std::fs`, `std::process`, `std::net`, `std::env::var`, `std::env::vars`,
  `std::thread::sleep`, `SystemTime::now` and `Instant::now` are listed under `disallowed-methods` and
  `disallowed-types` in `crates/ka-desk-core/clippy.toml`. — *verified by:*
  `cargo clippy --workspace --all-targets -- -D warnings` *(traces to: ADR-0008;
  `languages/rust/conventions.md`, the bullet on the four layers)*
- **QC-12:** In `ka-desk-app`, each kind of machine access has one owner: `journey_server` owns the
  servers' child processes and their standard input and output; `login_environment` owns running the
  owner's login shell and the developer-tools check; `settings_file` owns the one file ka-desk writes
  and the setting aside of an unreadable one; `instance_core` owns reading an instance's folder and a
  chosen core's folder; `tool_finder` owns looking for files on the `PATH`; `system_clock` owns the
  clock; `clipboard` owns the clipboard; `folder_dialog` owns the folder chooser; `help` owns the
  fixed-destination browser handoff of QC-26; `window_title` owns setting the window's title;
  `reduced_motion` owns reading macOS's reduced-motion setting; `logger` owns the system log and
  standard error. This list is the current set of `ka-desk-app`'s adapters, each behind the port or ports of
  `ka-desk-core` it implements, and a new port's adapter joins it. `journey_server` implements the
  instance-reading port that `instance-view` owns as well as the reading and request ports, because
  only it speaks to the servers (QC-1). No other module of the crate does any of these. In
  a release build, `std::fs` is named only in `settings_file`, `instance_core` and `tool_finder`, and
  `settings_file` writes the one file ka-desk keeps. The test build's scripted folder chooser, recorded
  help service and scripted reduced-motion setting also name `std::fs`, inside `folder_dialog`, `help`
  and `reduced_motion`, and only behind `#[cfg(feature = "test-bridge")]` (QC-28).
  — *verified by:* structural check, test layer 6, `cargo test -p ka-desk-app --test architecture`,
  which asserts where each of `std::process`, `std::fs`, `std::io::stderr`, `eprintln!`,
  `SystemTime::now`, the system-log binding, the clipboard plugin, the dialog plugin, the native
  browser-handoff API, the window's title call and the reduced-motion call
  (`accessibilityDisplayShouldReduceMotion`) is named. For `std::fs` it names the three test-build
  files as the only exceptions, asserts that each is declared behind the feature, and fails when any
  stops naming `std::fs`, so an exception cannot outlive its use *(traces to: ADR-0002; ADR-0010;
  ADR-0008; SDD § 3, native-services, RN-4, and § 6 S-1, the window title;
  `trail/architecture/cycle-7.md` §§ 3.1, 3.4; `trail/architecture/cycle-11.md` § 3.1; SDD § 3, the
  seams, `journey-connection` ↔ `instance-view`; `trail/architecture/cycle-14.md` § 3.2)*
- **QC-13:** In the web surface, every animation is started through `web/src/motion/`, which owns the
  pause control's state and the reduced-motion setting. With either on, no animation runs: no element
  has a running CSS animation and `document.getAnimations()` holds none in the running state. With
  motion stopped, a change of state is still marked by its word. With motion enabled and attention
  needed, background animations become quieter but continue; pause and live reduced motion override
  that state. Effects neither delay actions nor hide focus. `web/src/logger.ts` owns the console.
  — *verified by:* test layer 4, `pnpm --dir web exec vitest run tests/ui`, the motion tests, which turn
  each on in turn and assert no animation runs, toggle reduced motion while running, assert continuing
  background motion for each waiting kind with motion enabled, and exercise controls and visible
  focus during effects; and structural check, test layer 6, which asserts that `animate(` and
  `console.` appear only in `web/src/motion/` and `web/src/logger.ts`. The owner compares quieter
  motion and waiting prominence at release under SRS AC-13/AC-31: no numeric measure of those visual
  judgments is supplied, so the continuing/stopped tests do not replace that review
  *(traces to: ADR-0006; FDR R-59–R-61, R-126–R-127; SRS AC-13, AC-31; SDD § 4, CDO conditions)*

### 1.4 Replaceability

The FDR promises no replacement for the journey server (`fdr.md` PD-2), so the first entry is about
the server changing, not about swapping it.

- **QC-14:** A change to the journey server's tools, their schemas or its transport touches the
  `journey_server` adapter in `crates/ka-desk-app` only, and the ports it implements only where the
  server gains or loses something ka-desk shows. No other layer changes.
  — *verified by:* named review gate at `development-design`, when a change touches the adapter or the
  port. No command can tell a change caused by the server from one made for another reason.
  *(traces to: ADR-0002; FDR PD-2)*
- **QC-15:** Swapping where or how the kept things are stored touches the `settings_file` adapter
  only. — *verified by:* named review gate at `development-design`, when a change touches the settings
  store port or its adapter. No command can tell, before a swap is made, which layers it should have
  touched; the settings store's contract suite (§ 9, layer 2) then holds the new adapter to the port
  *(traces to: ADR-0008; FDR R-13)*
- **QC-16:** Replacing the Tauri shell touches `crates/ka-desk-app` and the Tauri adapter in
  `web/src/bridge/` only; `ka-desk-core`, `web/src/view/` and `web/src/motion/` do not change.
  — *verified by:* structural check, test layer 6: QC-5, QC-8 and QC-9 keep those three free of any
  `tauri` import, and QC-48 keeps the logger the view and the motion module share free of every module
  of the product, which is what makes the swap stop at the boundary *(traces to: ADR-0001; ADR-0004)*
- **QC-42:** A change in how KensaiApp lays out an instance's core — where a host holds it, how a
  satellite's `.env` names it, or the server's start line — touches the `instance_core` adapter and the
  start line in the `journey_server` adapter only. The domain's order of QC-41 does not change for
  these. Which of the `CORE=` line and `core/` comes first is also KensaiApp's (ADR-0010), and QC-41's
  order follows it: if KensaiApp changes that, the domain's order changes with it, and this entry does
  not claim otherwise.
  — *verified by:* named review gate at `development-design`, when a change touches either adapter. No
  command can tell that KensaiApp moved one of its facts; ADR-0010 names where each fact is held, so the
  gate reads them there *(traces to: ADR-0010)*

## 2. Security

**Threats file:** The product's trust boundaries and threat classes are kept in `docs/threats.md`, which its security review reads.

The trust boundaries, in the order data crosses them: (a) the journey servers' standard output, which
carries text that runs wrote into journey files; (b) the page in the web view, which draws that text
and sends commands to the core; (c) the folders the owner chooses, as an instance or as a core; (d) an
instance's `.env` file, which may hold secrets beside its `CORE=` line; (e) the output of the owner's
login shell, which the owner's shell files write; (f) the folders on the `PATH`; (g) the settings file
read at start; (h) the two font hosts the page reaches. The threats that matter are an instruction or
markup carried in journey text, drawn by a page that can ask the core for moves, and a secret from an
instance's `.env` or a shell file leaking into what ka-desk shows, logs or keeps.

- **QC-17:** Every answer from a journey server is parsed against the declared output shape of the
  tool that gave it, in the `journey_server` adapter, before any of it reaches the domain. An answer of
  any other shape is a typed error, and the reading is not used. — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the adapter's tests against a scripted server that answers with missing
  fields, wrong types and lines that are not JSON *(traces to: ADR-0002;
  `<CORE>/doctrine/engineering/quality_defaults.md` § *Input at the boundary*)*
- **QC-18:** Text that comes from the journey — names, questions, reasons, paths, a launcher's output —
  reaches the page as text only. No module in `web/src/` uses `innerHTML`, `outerHTML`,
  `insertAdjacentHTML`, `document.write` or `eval`. — *verified by:* structural check, test layer 6,
  `pnpm --dir web exec vitest run tests/architecture`; and test layer 4, a view test that draws a seed
  named `<img src=x onerror=alert(1)>` and asserts it shows as those characters and adds no element
  *(traces to: ADR-0004; `quality_defaults.md` § *Outside content*)*
- **QC-19:** The page runs under a content security policy, set in the Tauri configuration, that
  allows scripts only from the app itself, with no inline script and no `eval`; styles from the app
  and `https://fonts.googleapis.com`; fonts from the app and `https://fonts.gstatic.com`; and no other
  connection. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, a test that reads the policy
  from `crates/ka-desk-app/tauri.conf.json` and asserts each directive *(traces to: ADR-0004; FDR R-66;
  `quality_defaults.md` § *The boundary set*)*
- **QC-20:** ka-desk opens no path a journey server returns: it shows and copies it (`fdr.md` R-53),
  and never reads, writes or lists it. A folder the owner adds as an instance is handed to a server,
  and ka-desk itself reads in it only what QC-41 names. A folder the owner chooses as a core is checked
  only for the two entries of QC-21. — *verified by:* structural check, test layer 6: in a release
  build, QC-12 confines `std::fs` to `settings_file`, `instance_core` and `tool_finder`, and
  `settings_file` writes the one file ka-desk keeps. The test build's scripted folder chooser,
  recorded help service and scripted reduced-motion setting also name `std::fs`, inside
  `folder_dialog`, `help` and `reduced_motion`, and only behind `#[cfg(feature = "test-bridge")]`
  (QC-28). `cargo test -p ka-desk-app --test architecture` asserts that the settings adapter opens
  only the path it builds from the operating system's per-user config folder *(traces to: FDR R-49,
  R-54, R-79, PD-3; `quality_defaults.md` § *Input at the boundary*, the path bullet;
  `trail/architecture/cycle-7.md` § 3.1; `trail/architecture/cycle-11.md` § 3.1)*
- **QC-21:** A folder the owner adds as an instance reaches a server only as an absolute path to an
  existing directory; the server decides whether it is an instance. A candidate core is used only
  through the selected core's supported start contract, currently `tools/locked_python.sh` and
  `mcp/kensaiapp_server.py` under that core. The `instance_core` adapter checks those entries and
  supplies a typed validation result to the domain. An absent, relative, non-directory or unsuitable
  chosen core is refused and asks for another choice; an old-layout marker alone cannot validate it.
  Validation and QC-39 must name the same supported contract. — *verified by:* test layer 1,
  `cargo test -p ka-desk-core`, instance-list and core-choice tests using fake validation results;
  test layer 2, `cargo test -p ka-desk-app`, fixture-folder checks for missing entries, files in place
  of directories and a former-layout-only core, plus the supported pair. No test starts the real
  core *(traces to: ADR-0010; FDR R-9, R-10, R-83, R-110; SRS FR-18–FR-19; SDD § 3, Reading,
  switching and recovery, RN-8; `trail/architecture/cycle-2.md` § 2.1)*
- **QC-22:** No secret is committed to the product's tree, and none is written to the system log, to
  standard error, to the screen, to the settings file or to a commit. ka-desk reads no credential.
  From an instance's `.env` it takes the value of the `CORE=` line and nothing else: every other line
  is dropped as it is read, and is never kept, logged, shown or passed on. From the owner's login shell
  it takes `PATH` and nothing else (QC-43). It takes no secret from its own environment.
  — *verified by:* the secrets scan `development-security` runs over the change's diff; test layer 2,
  `cargo test -p ka-desk-app`, the `instance_core` tests, which read a fixture `.env` holding a fake
  token beside its `CORE=` line, and the `login_environment` tests, whose fake shell exports one, and
  assert the token appears in no log line, no view and no settings file; and structural check, test
  layer 6, which asserts `std::env::var` is named only in `src/main.rs` *(traces to: ADR-0010;
  architecture_decisions.md D-9; FDR R-79; `quality_defaults.md` § *Secrets*)*
- **QC-23:** Every change's `development-security` step screens ka-desk's dependencies with
  `cargo audit` and `pnpm --dir web audit --audit-level critical`. A critical advisory that reaches
  ka-desk is fixed. One that ka-desk does not reach is recorded as an exception in the advisory
  exception record below, under the security step's stated default window, with a row in the
  instance's upkeep register, so each exception is scheduled. This document names no window of its
  own. — *verified by:* the `development-security` step of every change, which runs both commands and
  writes its committed security report *(traces to: architecture_decisions.md D-8;
  `trail/architecture/cycle-1.md` § 2.10; `quality_defaults.md` § *Dependencies*)*
- **QC-24:** A dependency is added deliberately: a change that adds a crate to a `Cargo.toml` or a
  package to `web/package.json` names it and why in its design. — *verified by:* named review gate at
  `development-design`. No command in this house checks a manifest's diff against a design today; the
  gate holds until one exists *(traces to: `quality_defaults.md` § *Dependencies*)*
- **QC-25:** The set of points where data or control enters ka-desk is: the settings file; a journey
  server's standard output; the folder chooser's result; the `CORE=` line of an instance's `.env` and
  whether the instance holds a `core/` folder (QC-41); the `PATH` the owner's login shell prints
  (QC-43); the files found on that `PATH` (QC-44); the commands the page sends the core (QC-26); the
  `PATH` and `HOME` of ka-desk's own environment, read only in `src/main.rs`, `HOME` to build QC-29's
  per-user settings folder and `PATH` as QC-43's fallback; macOS's reduced-motion setting, read by
  the `reduced_motion` adapter (QC-12); and, in the test build only, the loopback bridge (QC-28) and
  the four `KA_DESK_TEST_*` variables naming the fake login shell, the scripted chooser's answer file,
  the help record and the scripted reduced-motion setting's file. ka-desk reads no argument from its
  start, and has no other entry point. — *verified by:* structural check, test layer 6,
  `cargo test -p ka-desk-app --test architecture`, which asserts that `env::var`, `env::var_os`,
  `env::vars` and `env::args` are named only in `src/main.rs`, so a new environment read outside the
  composition root fails; and named review gate at `development-design`, triggered by a change that
  adds an entry point. A scanner can find a new socket or a new environment read, it cannot find a new
  trust assumption. *(traces to: `quality_defaults.md` § *The boundary set*;
  `trail/architecture/cycle-7.md` § 3.2; `trail/architecture/cycle-11.md` § 3.1)*
- **Advisory exception record:** `checks/deps/advisory_exceptions.toml`, the file `development-security`
  writes when this line names none. An entry stands until the lapse date the security step sets from
  its default window, and it is renewed by re-recording why ka-desk does not reach the advisory.

## 3. Authentication & access control

**Identity is not applicable.** ka-desk serves one owner, on that owner's own computer, with no user
accounts and no remote access (`fdr.md` PD-4, PD-6, OOS-6, OOS-8). The boundary that makes it true is
that a release build listens on no socket (QC-28), so no one but the person at the computer reaches it.
Its installer is public (PD-8), but whoever installs it runs it as themselves, on their own computer.
Any second user, any remote access or any listening port in a release build would make this section
bind. The owner confirmed this reading (`trail/architecture/cycle-1.md` § 2.11).

**The privilege half binds**, because the page and the core have different reach.

- **QC-26:** The page may send the core only ka-desk's own commands: read the view, ask for a move,
  send an answer, add an instance, remove an instance, choose an instance's core folder, open a
  project, open an instance's screen, choose a folder, copy a path, set motion paused, open KensaiApp help. The help command takes
  no destination from the page: the native adapter hands only the fixed public address of SRS FR-19
  to the operating system's browser service, after the owner's press, and performs no fetch.
  Its Tauri capability grants no permission
  of the `shell`, `fs`, `http`, `process`, `opener` or `updater` plugins. — *verified by:* test layer
  2, `cargo test -p ka-desk-app`, a test that reads `crates/ka-desk-app/capabilities/` and the
  registered command list and asserts both sets; the help adapter's fake native service verifies the
  fixed destination and rejects page-supplied URLs or paths. The owner checks the actual help handoff
  at release (§ 9), because a fake native service does not exercise the installed Mac browser service
  *(traces to: ADR-0004; FDR R-81, R-94;
  SDD § 4, CTO conditions, RN-4; SRS FR-19; SRS FR-67, FR-74 and SDD § 3, the seams,
  `desk-dispatch` ↔ `surface-bridge`, for the instance's screen; `trail/architecture/cycle-14.md`
  § 3.2; `quality_defaults.md` § *Capability*)*
- **QC-27:** The core's reach is: it starts the owner's login shell once when it opens, the
  developer-tools check of QC-44, and one journey server for each core in use (QC-39), and no other
  subprocess command. The only browser handoff is QC-26's fixed native help operation. It persists
  only the settings file, using an atomic replacement, and moves only an unreadable settings file
  aside (QC-29); it opens no network connection; it reads in an instance folder only what QC-41 names.
  — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a run of the test build against
  a fake login shell, a fake native help service and scripted servers that record each start or
  handoff they received, and a temporary home
  whose written files are asserted after the run; with QC-1, QC-12 and QC-20 at layer 6 *(traces to:
  ADR-0002; ADR-0010; architecture_decisions.md D-9; FDR PD-1, PD-3, R-49, R-75; SDD § 4, RN-4–RN-5;
  `quality_defaults.md` § *Capability*)*
- **QC-28:** A release build holds no listening socket. The loopback bridge exists only under the cargo
  feature `test-bridge`, which is not in the crate's `default` features, and the web surface's loopback
  adapter is wired only when that build is made. — *verified by:* structural check, test layer 6,
  `cargo test -p ka-desk-app --test architecture`, which asserts the module sits behind
  `#[cfg(feature = "test-bridge")]` and that `default` in `crates/ka-desk-app/Cargo.toml` does not
  name it *(traces to: ADR-0009)*

## 4. Privacy, data retention & compliance

- **QC-29:** ka-desk keeps between runs one settings file, in the operating system's per-user config
  folder for the app, holding exactly: the list of instance folders, with, for an instance, the core
  folder the owner chose for it where they chose one; and which project was open last. It keeps no core
  it found from an instance, no started-move mark, no log file and nothing else. A core folder the
  owner chooses for an instance replaces the one kept before. When the file is there but cannot be
  read, it is moved aside, with its contents unchanged, to a new name beside it that no file holds yet,
  and ka-desk starts as on first use; it never overwrites that file, nor one set aside before.
  The complete setting is validated before any part is applied. If preservation fails, the original
  remains untouched and saves over it are refused; no replacement is created. Normal saves replace
  the complete setting atomically, leaving no partially applied setting after a failed save.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the settings adapter's tests, which write
  and read back the file in a temporary folder and assert its keys are exactly those; and which set
  aside a damaged file twice, and assert both set-aside files are byte for byte what they were.
  Inject preservation and replacement failures through the filesystem seam and assert original
  bytes survive, a pre-existing preservation target is untouched, no partial setting is applied and
  blocked saves write nothing; with
  QC-27 *(traces to: FDR R-13, R-14, R-76, R-77, R-82, R-90, R-95, PD-4;
  `trail/architecture/cycle-1.md` §§ 1.1 and 1.2; FDR R-113–R-114; SDD § 4, RN-5; SRS DR-10)*
- **QC-30:** Nothing about the owner's projects leaves the computer. The only destinations ka-desk
  reaches are the two font hosts of QC-19, reached by the page for the two typefaces; the core reaches
  none, and ka-desk never asks the network for a new version of itself. — *verified by:* test layer 2,
  the policy test of QC-19 and the bundle test of QC-40, and QC-27's layer-5 run, which asserts the
  core made no connection *(traces to: FDR PD-5, R-66, R-74; `quality_defaults.md` § *The boundary
  set*, the destinations bullet)*
- **QC-31:** ka-desk holds no personal data. — *verified by:* named review gate at `development-specs`
  and `development-design`, re-reviewed whenever a change adds a field to the settings file or to the
  view; there is no machine check for a reason to hold a field *(traces to: PRD § Data & Privacy;
  `quality_defaults.md` § *Data*)*

## 5. Performance & capacity

- **QC-32:** A change to a journey file appears on the screen within 2 seconds of the file changing,
  with no reload, on a project of 28 seeds not yet picked and 79 stations in its trail as well as on
  one of tracker18's size. — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a
  timing test of the test build against a scripted journey server that serves each size and changes
  its answer at a known moment; the test asserts the page shows the change within 2 seconds of that
  moment. That measures ka-desk's own share. The real server's reading time on the largest project is
  not in it, because a test may not run the core's server against the owner's instances, so the full
  bar is also read by the owner at release, as the PRD reads it *(traces to: PRD § Success Metrics,
  *Live*; FDR RN-4; ADR-0011)*
- **QC-50:** On the instance screen, a change on disk to a listed project's picked seed, or to whether
  a walk of it runs, appears within 2 seconds of the change, with no reload, on every instance the
  owner runs, whatever its number of projects. The core takes one instance reading per interval: the
  server's list of the instance's projects, once the server gives one, and `read_journey` and
  `read_walk_states` for each listed project by name. No more per-project reads run at once than the
  bound the change's design sets, and no instance reading starts while the last one is still out.
  — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a timing test of the test
  build against a scripted journey server that lists the sample instances SRS AC-32 names, among them
  one of more than one project, so that SDD TO-8's per-project reads are inside the time measured. It
  changes one project's seed, then its walk, at known moments, and asserts that the instance screen
  shows each within 2 seconds of its moment, that the scripted server never holds two instance
  readings of one instance at once, and that it never holds more per-project reads at once than the
  bound. The scripted list copies the server's listing schema once that schema is checked (SDD § 3,
  the seams). Until the server lists projects the screen draws no stone and this test has nothing to
  time, so the change that draws the stones writes it. That measures ka-desk's own share. The real
  server's time on the owner's largest instance is not in it, because a test may not run the core's
  server against the owner's instances, so the owner reads the full bar over every instance they run
  at release, as AC-32 reads it *(traces to: SRS FR-73, NFR-18, AC-32; SDD § 4, CTO conditions; SDD
  § 3, *Reading, switching and recovery*; SDD § 9 TO-8, § 11; FDR R-157, R-159, RN-39; ADR-0011;
  `trail/architecture/cycle-14.md` § 3.2)*

## 6. Availability & reliability

- **QC-33:** When a journey server's process exits, closes its output or answers with an error the
  transport cannot recover from, the core keeps the last readings of each instance on that core, each
  project reading and, where it holds one, the instance screen's instance reading, marks them old,
  offers no move and no answer for those instances, and starts a new server process for that
  core at the next reading. A valid reading from the new process clears the old-reading mark of the reading it replaces; it
  does not alone clear an unreconciled request or permit a retry (QC-3). Instances on another core
  are not touched. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the adapter's tests
  against two scripted servers, one of which exits mid-run; and test layer 1, the domain's tests of
  the old-reading state, including recovery with a request still unreconciled, and an instance
  reading kept and marked old when its server goes and cleared by the next valid instance reading
  *(traces to: FDR R-50, R-51, R-121–R-122, R-158; ADR-0002; ADR-0010; ADR-0011; SRS FR-73; SDD § 3,
  Reading, switching and recovery, and What is held; `trail/architecture/cycle-14.md` § 3.2)*
- **QC-34:** No call to a journey server, no run of the login shell and no look on the `PATH` runs on
  the window's event loop, so a server that does not answer or a shell that hangs leaves the window
  responsive and the last reading on screen. — *verified by:* test layer 2, `cargo test -p
  ka-desk-app`, a test whose scripted server never answers and which asserts a second command is
  served while the first waits, and one whose fake shell never exits *(traces to: FDR R-50; ADR-0011;
  architecture_decisions.md D-9)*
- **QC-35:** With no network, every part of the screen works, drawn in fallback typefaces: the font
  stylesheet is loaded so that its failure blocks nothing, and every font stack in the tokens ends in a
  typeface on the computer. — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a
  run with both font hosts blocked, once refusing their requests and once leaving them unanswered, that
  draws every screen the delivered workflows have, asserts each is drawn in a typeface on the computer
  and that each control it offers works, and makes each move the screen offers and asserts it is
  offered and asked. On a build that offers no move, the run makes none and does not fail for that
  *(traces to: FDR R-67; SRS NFR-17, AC-25 (version 7, RN-28))*

## 7. Observability & monitoring

ka-desk is opened from its icon, and no step of using it needs a terminal (`fdr.md` R-72, R-73). It
keeps no log file (QC-29). So a failure is made visible on the screen, as the FDR's states set
(R-50, R-78, R-84), and outside the window in the macOS system log, under ka-desk's bundle
identifier, where Console shows it (`architecture_decisions.md` D-10). The same lines also go to
standard error, for a run started from a terminal while ka-desk is being built.

- **QC-36:** Each failure the core meets writes one line to the system log and to standard error,
  naming what failed and its safe identifying context: a journey server not starting, an answer of
  the wrong shape, the settings file unreadable and the path it was set aside to, the login shell failing or
  running past its limit, an instance's core not found, a chosen core refused, a missing tool, a
  refused move or answer, or damaged-setting preservation failing. Every named field is readable as
  written in the operating system's log, never hidden in its place. Log identifiers and safe error
  categories, not raw payloads: question bodies, answer bodies and values QC-22 excludes never reach
  either sink. No stack trace reaches the window. Each failure an adapter of `ka-desk-app` continues
  past writes one line too, at `warn`, to the system log and to standard error, naming the adapter,
  what failed and why continuing is correct, under the same rule on safe fields. The adapter writes it
  through the one log, the `Log` port, which the composition root hands it (QC-6, QC-7). The test
  build's bridge is held to the same rule. The one exception is a log sink that cannot write its own
  line: it drops it, with a comment saying so, because nowhere is left to report it.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the logger and adapter error-path tests,
  which assert safe identifying fields in both fake sinks and inject distinct fake secrets and
  question/answer bodies into failures to assert their absence, and which inject each failure an
  adapter continues past and assert its line in both fake sinks; and named review gate at
  `development-implementation`, for a dropped error that no test can inject, such as a failed kill of
  a shell already past its limit, where no command can make the failure happen. At release, the owner
  reads the actual system log under SRS AC-29 and verifies the fields remain readable: a fake sink
  cannot prove the native logger's field visibility *(traces to: architecture_decisions.md D-10;
  SRS NFR-13–NFR-14, AC-29; SDD § 4, CTO conditions; `trail/architecture/cycle-2.md` § 2.1;
  `trail/architecture/cycle-7.md` § 3.7; `quality_defaults.md` § *Failure visibility*;
  `languages/rust/errors_logging.md`, the rule that an error is never discarded)*
- **QC-37:** Each move ka-desk asks for, launcher start or stop it requests, and answer it sends
  writes one line to the system log and to standard error: time, instance, project, action or question
  identifier, actor and outcome. A role action names the role supplied by the server; a launcher
  pressed here names the owner instead. A merely observed launcher is not logged as ka-desk's
  request and has no inferred initiator; a step name never supplies an absent role. Outcomes keep
  acknowledgment, observation, refusal and unknown acceptance distinct. Required fields stay
  readable as written, while question/answer bodies and secrets remain excluded as in QC-36.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, fake-clock and scripted-server tests
  for acknowledged/refused role moves, owner launcher starts/stops, an answer, unknown acceptance
  and a merely observed launcher. Assert exact fields in both sinks, no invented actor, no fabricated
  request event and no supplied fake secret or body. The native release log review of QC-36 also
  covers these events, because fake sinks cannot prove operating-system field visibility
  *(traces to: architecture_decisions.md D-10; SRS NFR-14, AC-29; FDR R-117–R-121;
  SDD § 3, What is held, and § 4, CTO conditions; `trail/architecture/cycle-2.md` § 2.1)*

## 8. Operational constraints

The execution context — headless, the test command, parallelism — is the project card's
(`system/projects/ka-desk/project.md`). CI must satisfy QC-45 and QC-46, derived from SDD § 6 S-2
and RN-14. Its build environment must support QC-40's universal macOS bundle; committed workflow
and toolchain files supply runner and tool versions, not a version or paid service chosen here.

QC-49 records the local gate environment separately from that CI obligation. A missing workflow
never waives QC-45 or proves an installer checked (RN-4).

- **QC-49:** The complete Rust and TypeScript suite named by the project card's `Test command:`
  runs in the macOS guest — `environment: macos-guest`. The card owns that command and its
  `Dependencies command:`; the committed toolchain and package files own their version choices.
  This entry selects no container image, version or paid service. A missing guest, unavailable
  toolchain or dependency, or a refused run leaves the suite unproved and never authorizes a
  fallback to the owner's Mac. QC-40, QC-45, QC-46 and § 9's separate native owner checks remain
  binding. — *verified by:* `python3 <CORE>/tools/gate_suite.py check`, with the fresh path contract,
  tracked-file inventory, sourced evidence and decision record required by
  `<CORE>/prompts/gate_suite.md` § *The check*, answers `resolves` for the entry committed on
  `main`. This checks environment resolution only; guest readiness and suite success require
  their own run and are not established by that answer *(traces to:
  `trail/architecture/cycle-12.md` § 3.1, the stand-in's answer, not the owner's;
  `<CORE>/prompts/gate_suite.md` § *The environment entry*)*

- **QC-38:** Withdrawn in version 2, and its ID is not reused. It had ka-desk started by one command
  from a terminal that named the core whose server ka-desk ran. ka-desk is now opened from its icon
  (`fdr.md` R-72, R-73), reads no argument from its start (QC-25), and finds each instance's core by
  QC-41.
- **QC-39:** One journey server is started for each distinct canonical core path, using the selected
  core's own supported start contract validated by QC-21: currently
  `<core>/tools/locked_python.sh <core>/mcp/kensaiapp_server.py`, with the `PATH` of QC-43, with no
  `--role`, and with no `KENSAIAPP_SEAT` set or removed by ka-desk. The `journey_server` adapter speaks
  its stdio transport, one JSON-RPC 2.0 message per line, and every call carries `instance_root`. It
  calls only tools the server advertises, rechecking capabilities on connection and while connected.
  A missing capability leaves its part unavailable, without deriving a local substitute; a newly
  available compatible capability becomes usable without an app restart or installer. Tool presence
  alone is not action eligibility: the server's offer and QC-3 still govern dispatch.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, scripted-server tests for absent and
  added capabilities, listed-but-ineligible actions and explicit instance roots. A fake process
  launcher records command, arguments and environment, asserting the QC-21 pair, no role or seat
  alteration, one process for shared canonical cores and separate processes for different cores;
  process-loss cases retain old readings and block unsafe actions under QC-33
  *(traces to: ADR-0002; ADR-0010; SRS NFR-4, NFR-15–NFR-16; SDD § 3, Reading, switching and
  recovery, RN-8; `trail/architecture/cycle-2.md` § 2.1;
  `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, module description checked 2026-12-07)*
- **QC-40:** A release is one disk image (`.dmg`) made by Tauri's bundler from a release build, with
  only the crate's `default` features. The app in it is a universal macOS binary, for Apple silicon and
  Intel, signed ad hoc (`signingIdentity` `-`), with no notarization, and with no updater: no
  `tauri-plugin-updater` in any manifest and no `updater` section in the Tauri configuration.
  — *verified by:* test layer 2, `cargo test -p ka-desk-app`, a test that reads
  `crates/ka-desk-app/tauri.conf.json` and `crates/ka-desk-app/Cargo.toml` and asserts the bundle
  target, the signing identity, the absence of an updater and that `default` names no `test-bridge`.
  That an installed app opens is read by the owner at each release, because no automated layer here
  installs a disk image *(traces to: architecture_decisions.md D-11; ADR-0001; FDR R-71, R-74, PD-9,
  PD-10, OOS-12)*
- **QC-41:** The domain takes an instance's core in KensaiApp's own order: when the instance's `.env`
  has a `CORE=` line with a value, that line decides the core; else the `core/` folder the instance
  holds; else the core folder the owner chose for it (QC-29). A found folder is used only when it holds
  the two entries of QC-21. A `CORE=` line that names a folder that is gone or fails QC-21 means the
  instance's core is not found (SRS DR-9): the domain goes to the chosen folder or asks (FDR R-81,
  R-94), and never falls back to `core/`. The `instance_core` adapter reads the `CORE=` line as
  KensaiApp reads it: the first line, not blank and not a comment, whose key is `CORE`, its value
  trimmed of spaces and quotes, and a relative value resolved from the instance root. A line whose value
  is empty counts as no line. — *verified by:* test layer 1, `cargo test -p ka-desk-core`, the
  core-finding tests of the order, including a named core that fails QC-21 while `core/` is there; and
  test layer 2, `cargo test -p ka-desk-app`, the `instance_core` tests over fixture instances: a host,
  a satellite with a quoted value, one with a relative value, one with a commented-out line, one with
  no `.env`, one whose named core is gone, one holding `core/` whose line names another usable core
  (the named core is used), one holding `core/` whose line names a core that is gone (not found, not
  `core/`), and one holding `core/` whose `CORE=` value is empty (`core/` is used) *(traces to:
  ADR-0010; FDR R-79 to R-83, R-94, R-96, R-110; SRS DR-9; `trail/architecture/cycle-5.md` § 3.1)*
- **QC-43:** When ka-desk opens, `login_environment` runs the owner's login shell, the one named in
  the owner's account record, once, as a login and interactive shell, under a time limit, and takes
  from its output only `PATH`, read between markers ka-desk prints around it, so anything else the
  shell files print is ignored. Where the shell fails, prints no `PATH` or runs past its limit, ka-desk
  uses the `PATH` it was opened with and writes the line of QC-36. The limit's value is a change's
  design; the window opens without waiting for it (QC-34). — *verified by:* test layer 2,
  `cargo test -p ka-desk-app`, the `login_environment` tests against fake shells: one that prints
  noise around the markers, one that exits with an error, and one that never exits *(traces to:
  architecture_decisions.md D-9; FDR R-72, R-84)*
- **QC-44:** `tool_finder` looks for each tool on the list of `fdr.md` R-99 by the name of its program
  (Claude Code as `claude`, git as `git`, uv as `uv`), as an executable file in a folder of the `PATH`
  of QC-43. It runs none of them, and reads no version (R-100). On macOS, `/usr/bin/git` is a stub that
  offers to install Apple's developer tools when they are missing, so it counts as git only when the
  developer-tools check finds them: `login_environment` runs `xcode-select -p`, which installs nothing,
  and the check passes when it exits 0 and the folder it prints holds `usr/bin/git`. ka-desk never runs
  the stub. — *verified by:* test layer 2, `cargo test -p ka-desk-app`, the `tool_finder` tests over a
  fixture `PATH` of temporary folders, with each tool taken away in turn and a file that is not
  executable, and the `login_environment` tests with a fake `xcode-select` that fails; and structural
  check, test layer 6, which asserts that no module starts `git`, `claude` or `uv` *(traces to:
  architecture_decisions.md D-9; FDR R-75, R-84, R-87, R-99, R-100)*

- **QC-45:** The committed CI workflow at `.github/workflows/ka-desk.yml` runs the applicable
  automated test layers in § 9 and the § 10 checks marked “CI before installer”, including
  Behave scenarios and `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`, on a clean checkout before
  building the installer with `cargo tauri build --target universal-apple-darwin --bundles dmg`.
  Commands run from `products/ka-desk` unless they explicitly name another root. Applicability
  follows the delivered SDD workflows, including their shared setup and recovery boundaries;
  missing implementation is not a reason to omit a required check. Every named required test file
  exists, collects at least one test and passes. Missing tests, empty collection, failed or skipped
  required checks, and absent results fail the installer gate. QC-23's security exception policy
  remains binding; CI adds no advisory deadline or separate release policy. Browser and Behave
  checks keep § 9's fixture isolation and ADR-0009's real-core test bridge; the installer has no
  test bridge, under QC-28 and QC-40. Native owner checks and review gates remain separate.
  — *verified by:* test layer 2, the CI workflow contract tests use fixture run results to
  exercise the prerequisite gate with passing results and with each missing, empty, failed or
  skipped required result, and assert the build cannot start in any failing case. The workflow retains command results and test
  collection counts for its required jobs, including the named browser check and Behave
  *(traces to: SDD § 6, acceptance-command convention and S-2, RN-14;
  `trail/architecture/cycle-3.md` § 3.1; `trail/architecture/cycle-4.md` § 3.1; ADR-0009)*
- **QC-46:** The retained required-check results, the built disk image and the image offered for
  download belong to the same checked commit. The downloaded image is the retained built artifact,
  not a rebuild or an image borrowed from another run. A missing result or artifact, a revision
  mismatch or different downloaded bytes prevents the image being offered as checked.
  — *verified by:* test layer 2, the CI artifact-provenance contract tests exercise matching and
  mismatched fixture results, metadata and image bytes. The workflow's artifact comparison checks the
  checked commit against the build and retained artifact metadata, and compares the retained
  image's digest with the downloaded image. Missing evidence, a stale or concurrent run's different commit, and
  changed bytes each fail; CI retains this comparison with the required-check results
  *(traces to: SDD § 6 S-2; `trail/architecture/cycle-3.md` § 3.1)*

## 9. Test strategy

The layer set is **not defined here** — it is `<CORE>/doctrine/engineering/testing_doctrine.md`, and
this table is one project's realization of it. Tooling and paths come from the Rust and TypeScript
packets (`languages/rust/testing.md`, `languages/typescript/testing.md`). If this table and the
doctrine disagree on the layers, this table is the copy and is wrong.

| Level | Scope | Tool | Where it lives |
|---|---|---|---|
| 1 — Unit | `ka-desk-core`: every rule of the screen — waiting order, header words, move offers and marks, answer states, the instance list, the instance screen's reading and record, which running walk is the change's own and the stop it alone is offered, the order of finding a core, the missing state, the old-reading state — with `mockall`'s checked mocks for the ports; `web/src/motion/`'s state; `web/src/logger.ts` | `cargo test -p ka-desk-core`; Vitest | `crates/ka-desk-core/src/` unit modules; `web/tests/unit/` |
| 2 — Integration | `ka-desk-app`'s adapters: `journey_server` against scripted MCP stdio servers the tests commit; `settings_file` in a temporary folder; `instance_core` over fixture instances; `tool_finder` over a fixture `PATH`; `login_environment` against fake shells; the logger and fixed help handoff; the Tauri configuration, bundle, policy and capability tests; CI prerequisite and artifact-provenance contracts (QC-45–QC-46); contract suites for the hand-written fakes of the clock, the settings store, native services and the journey server's process | `cargo test -p ka-desk-app` | `crates/ka-desk-app/tests/` |
| 3 — Application | omitted | — | — |
| 4 — UI | `web/src/view/` draws a given view truthfully; `web/src/motion/` preserves continuing motion under attention and stops it under pause/reduced motion; effects preserve control response and focus | Vitest Browser Mode | `web/tests/ui/` |
| 5 — End-to-End | the test build, its page in Chromium through the bridge's loopback adapter, the core's command dispatch that each Tauri command handler delegates to, the real core, a fake login shell and scripted journey servers: golden path, the waiting, running and resting states, a refused move, the server gone, first use, a missing tool, a core asked for, no network, the instance screen and the path at the top, the 2-second timing on a project view and on the instance screen | Playwright | `web/tests/e2e/` |
| 6 — Architecture | the import graph of § 1.2, the isolation of § 1.3, QC-1, QC-4, QC-18, QC-20, QC-22, QC-25, QC-28, QC-44; for each unit of two or more modules (`ka-desk-core`, the `ka-desk-app` library, the web package), no import cycle among its modules and the list of its public items (QC-47) | `cargo test` with crawk, Vitest with madge | `crates/ka-desk-core/tests/architecture.rs`; `crates/ka-desk-app/tests/architecture.rs`; `web/tests/architecture/` |
| 7 — Specification | the FDR's rules as Behave scenarios | Behave | `.behave/` |

- **Layer 3 is omitted.** The command handlers carry no logic (QC-7), so a layer that enters inside the
  boundary would run the same use cases layer 1 runs with mocks and layer 5 runs through the page. It
  adds no door the other two lack.
- **Layer 4 applies**, because ka-desk has a screen.
- **The bridge's Tauri adapter, the Tauri command handlers, the window, the release build's
  reduced-motion reader and the installer are reached by no automated layer.** On macOS nothing
  drives the Tauri window (ADR-0009), and nothing here installs a disk image. Layer 5's loopback
  bridge is an adapter, and QC-6 forbids an adapter to import `src/entrypoints/`, so it hands each command to the core's dispatch that each handler delegates to.
  The handlers are acceptable outside every layer because QC-7 keeps each one to delegation and
  QC-26's layer-2 test checks the registered command list; a handler wired wrongly shows in the owner's
  release check that the window's controls work. So the
  adapter is kept to a thin mapping of the bridge port onto Tauri's command call, and the owner checks
  the native boundaries by their own use at each release: the installer installs, the app opens from
  its icon after the one first-open warning (`fdr.md` R-71 to R-73, PD-10), the window draws and its
  controls, focus, motion, clipboard and fixed help handoff work, with ka-desk running and pause off,
  turning macOS's reduced-motion setting on stops all motion with each state's word kept and turning
  it off resumes it (`fdr.md` R-60, R-126; SRS AC-12), and the required system-log fields remain
  readable (SDD § 4; QC-36–QC-37). The release build's reduced-motion reader,
  `WorkspaceReducedMotion` in the `reduced_motion` adapter, is reached only by that check: every
  automated test runs the test build, which wires the scripted setting in its place (`src/main.rs`),
  and no test may read the machine's own setting (the bullet below on a test reading nothing of the
  machine). It is acceptable outside every layer because it is one call with no branch and no
  failure, and QC-12's layer-6 test keeps that call inside the adapter. The browser route does not
  establish these native results.
- **Layers 6 and 7 are QA-role ATDD work**, as `testing_doctrine.md` defines. QA's place in the chain
  and the conditions for its invocation are owned by `<CORE>/doctrine/flow/development_flow.md`
  § *Stage 1a runs only where QA's step applies*. This table records the product's layers and
  scenario home; it does not duplicate that routing or decide the project card's pending fields.
- **A test reads nothing of the machine.** No test starts the core's real journey server, runs the
  owner's real login shell, looks on the real `PATH` or reads an instance on the owner's computer. The
  scripted servers, the fake shells, the fixture instances and the fixture `PATH` are committed beside
  the tests (`testing_doctrine.md` § *A test reads nothing of the machine it runs on*).

The Behave line below records whether this product needs its behaviour tested with Behave. `behave`
means it does. `none — <reason>` means it does not, and the reason says why. Behave is one tool for
every product, whatever languages the product is written in, so the line names no language.

**Behave:** behave

The way-in line below records how Behave reaches this product, one of the three ways in the Behave
starter ships (`<CORE>/templates/behave-starter/README.md` § *The three ways in*).

**Behave way in:** browser

## 10. Verification map

“CI before installer” is QC-45's check-before-build gate for the delivered SDD workflows.
The build and artifact-comparison rows name their later gates explicitly. CI supplements the named
development gates; it replaces no review or native owner check.
Repeated commands may run once per checked commit when that execution covers every applicable row.
The workflow retains which rows and tests ran and their results. Dependency findings are judged
under QC-23's existing exception policy, and the secrets scan retains its change-diff scope.

| QC | Check | Command / layer | Runs over | Gated at |
|---|---|---|---|---|
| QC-1 | only two adapters start a process; only one reads an instance | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-3 | one dispatch; ordered authoritative reconciliation; late replies revive nothing; exact role/owner/unknown attribution | `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-4 | no component framework, no 3D engine, no WebGL context | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-5 | `ka-desk-core` manifest and imports; `ports` imports nothing of `domain` | `cargo build --workspace`; `cargo test -p ka-desk-app --test architecture`; `cargo test -p ka-desk-core --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-6 | adapters' imports | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-7 | entrypoints import no adapter | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-8 | view's imports: a closed list, the logger in it | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-9 | motion's imports | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-10 | bridge's imports; only `main.ts` imports an adapter | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-11 | the core reaches no machine | `cargo clippy --workspace --all-targets -- -D warnings` | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-12 | one owner per kind of machine access; `std::fs`'s three test-build exceptions behind the feature and dropped when unused | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-13 | background motion continues under attention; pause/live reduced motion stop it; effects preserve controls/focus; animations only in motion | `pnpm --dir web exec vitest run tests/ui` (layer 4); `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation`; visual judgment remains QC-13's release review; CI before installer (QC-45) |
| QC-16 | the swap stops at the shell | covered by QC-5, QC-8, QC-9, QC-48 (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-17 | server answers parsed at the adapter | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-18 | journey text drawn as text | `pnpm --dir web exec vitest run tests/architecture` (layer 6); `pnpm --dir web exec vitest run tests/ui` (layer 4) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-19 | content security policy | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-20 | no returned path opened; instance folders read only by `instance_core` | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-21 | instance path and core validated against the supported start contract; former layout alone refused | `cargo test -p ka-desk-core` (layer 1); `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-22 | no secret committed, shown, logged or kept | the `development-security` secrets scan; `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-app --test architecture` (layer 6) | the change; the tree | `development-security`; `development-implementation`; CI before installer (QC-45) |
| QC-23 | critical advisories fixed or excepted | `cargo audit`; `pnpm --dir web audit --audit-level critical` | the tree | `development-security`; CI before installer (QC-45) |
| QC-25 | the environment is read only in the composition root | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; a new entry point remains QC-25's review at `development-design`; CI before installer (QC-45) |
| QC-26 | the page's commands and grants; fixed help destination only | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; native handoff remains § 9's release check; CI before installer (QC-45) |
| QC-27 | the core's start, write and connection sets | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-28 | no bridge in a release build | `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-29 | allowlisted setting; preservation and atomic-save failures leave original bytes and apply no partial setting | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-30 | no destination but the font hosts; no update check | `cargo test -p ka-desk-app` (layer 2); `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-32 | 2 seconds, at both sizes | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-33 | isolated server recovery preserves old readings, the projects' and the instance screen's, and does not clear unreconciled requests | `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-34 | no server call, shell run or `PATH` look on the event loop | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-35 | with both font hosts refused and unanswered: every delivered screen drawn in a typeface on the computer, each control it offers working, each move it offers made (NFR-17, AC-25) | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-36 | safe readable failure fields in both sinks, for core failures and for each failure an adapter continues past; no secrets or question/answer bodies; no stack trace in view | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; a drop no test can inject remains QC-36's review at `development-implementation`; actual OS-log visibility remains QC-36's release review; CI before installer (QC-45) |
| QC-37 | request fields, exact actor/outcome, no invented observed request, no secrets or bodies | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; actual OS-log visibility remains QC-36's release review; CI before installer (QC-45) |
| QC-39 | supported start, one process per core, explicit roots, unchanged seat environment, capability refresh and eligibility | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-40 | the release bundle: universal, ad hoc, no updater | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-41 | KensaiApp's order: a `CORE=` line with a value, then `core/`, then the chosen folder; a named core that cannot be used is not found, never `core/`; the line read as KensaiApp reads it | `cargo test -p ka-desk-core` (layer 1); `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-43 | only `PATH` taken from the login shell; fallback on failure | `cargo test -p ka-desk-app` (layer 2) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-44 | tools looked for, never run; the git stub not counted alone | `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-app --test architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-45 | prerequisite ordering; every required test exists, collects and passes; failure blocks build | CI workflow contract tests (layer 2); required-job results | clean checkout at the checked commit | CI before installer |
| QC-45 | web motion and logger units in § 9 | `pnpm --dir web exec vitest run tests/unit` (layer 1) | committed fixtures | CI before installer |
| QC-45 | FDR scenarios for the delivered workflows through the real-core browser bridge | `behave .behave` (layer 7) | committed fixtures and test build | CI before installer |
| QC-45 | the first workflow, `look-and-read` | `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` (layer 5) | committed fixtures and test build | CI before installer |
| QC-45 | universal disk image after required checks | `cargo tauri build --target universal-apple-darwin --bundles dmg` | checked checkout; QC-40 release configuration | CI after required checks |
| QC-46 | same checked commit; retained results and artifact; downloaded bytes match; missing or mismatched evidence fails | CI artifact-provenance contract tests (layer 2); artifact metadata and digest comparison | fixture results and artifacts; required results, built image and download | contract tests: CI before installer; artifact comparison: CI before offering the image as checked |
| QC-47 | no import cycle inside `ka-desk-core`, the `ka-desk-app` library or the web package; each unit's public items match its list; a missing crawk or `crawk.toml` fails | `cargo test -p ka-desk-core --test architecture`; `cargo test -p ka-desk-app --test architecture`; `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-48 | the logger imports nothing of the product | `pnpm --dir web exec vitest run tests/architecture` (layer 6) | the tree | `development-implementation`; CI before installer (QC-45) |
| QC-49 | the recorded whole-suite environment resolves | `python3 <CORE>/tools/gate_suite.py check`, with the context and fresh decision record required by the gate-suite prompt | the tree: committed decision on `main` and sourced CI, language and toolchain evidence | after committing an environment decision; before a gate uses it; resolution only, not readiness or suite success |
| QC-50 | the instance screen within 2 seconds over the sample instances; one instance reading at a time; per-project reads within the bound | `pnpm --dir web exec playwright test` (layer 5) | the tree | `development-implementation`, from the change that draws the instance screen's stones; the full bar remains the owner's release reading under AC-32; CI before installer (QC-45) |
| QC-51 | the change's own walk taken from `read_change_step` alone; a stop for it alone; another walk gets no line and no stop; a start that reads as another walk ends its acknowledgment | `cargo test -p ka-desk-app` (layer 2); `cargo test -p ka-desk-core` (layer 1) | the tree | `development-implementation`; CI before installer (QC-45) |

---

## NFDR Review Notes

- **RN-1:** *(changed in version 3)* The earlier derivations were made without an SRS or SDD.
  The current full definition supplies SRS Settled version 6 and SDD Draft version 4, alongside
  FDR Settled version 14 and PRD Settled version 8. This revision folds the stand-in's answer, not an
  owner answer (`trail/architecture/cycle-2.md` § 2.1), and derives the affected obligations from
  those current inputs. Draft is recorded, not treated as absence. The accepted ADRs and numbered
  entries of `architecture_decisions.md` remain historical inputs; none is rewritten or superseded.
  The SDD's first-workflow proposal is separate from these obligations and is not decided here
  *(re: header, index and decisions introduction; source: project card `Definition: full`;
  SDD § 2, § 9, RC-1; `trail/architecture/cycle-2.md` §§ 2.1–2.2)*
- **RN-2:** The brief's table places three rows in the decision log and three in this document (the
  brief § *Only the PRD and the finish line are written first*). Its rows land as: the Rust core, web
  surface and Tauri shell, ADR-0001; never writing in a journey folder and sending intents, ADR-0002
  with QC-1 and QC-27; only through the MCP server, ADR-0002; how soon a change appears, QC-32; motion
  paused and reduced motion honoured, QC-13; the owner's machine with no account and no database,
  § 3's not-applicable statement, QC-29 and QC-30. — *because* the brief is Proposed, so each row is
  placed here as a reading of it, not as a ruling *(source: the brief)*
- **RN-3:** The 2-second bar of QC-32 is verified in two parts, ka-desk's share by a test and the
  server's share by the owner at release. — *because* a test that ran the real journey server against
  the owner's instances would read the machine it runs on, which the testing doctrine forbids
  *(re: QC-32; source: `testing_doctrine.md` § *A test reads nothing of the machine it runs on*)*
- **RN-4:** *(changed in versions 4 and 13)* SDD S-2 and RN-14 require CI checks before the installer.
  The former no-CI premise cannot exempt the workflow from QC-45. Local gates use the evidence
  check in `<CORE>/prompts/gate_suite.md` § *The check*; an explicit environment entry is owed only
  when that check says so. QC-49 records the answered environment decision; RN-36 gives its
  authorization and the check that established the gap. The CI runner and toolchain choices
  remain in the committed configuration; this document specifies the required checks and bundle
  target without selecting a runner version or paid service
  *(re: § 8, QC-45–QC-46; source: SDD § 6 S-2, RN-14;
  `trail/architecture/cycle-3.md` § 3.1; gate-suite prompt § *The check*, § *The environment entry*)*
- **RN-5:** The Behave call is `behave`: ka-desk is a product this house owns, with code, that a person
  uses (the owner's criteria of 2026-11-10, rule 1). The way in is `browser`, and it reaches ka-desk
  only through the test build of ADR-0009, which the owner left to the architect
  (`trail/architecture/cycle-1.md` § 2.9). — *because* on macOS the Tauri window cannot be driven by
  Playwright or by Tauri's own WebDriver, a command reaches no screen and a server reaches no page
  *(re: § 9; source: ADR-0009)*
- **RN-6:** *(changed in version 4)* The project card owns the test command and languages;
  read `system/projects/ka-desk/project.md` for their current values. This document binds the
  additional checks through § 10 rather than copying the card's fields
  *(source: project card; `trail/architecture/cycle-3.md` § 2.1)*
- **RN-7:** *(changed)* QC-3 and QC-29 fold the owner's answer on a move started before a restart: the
  journey server says whether a run for the move is still going, and ka-desk keeps no memory of its own
  (`trail/architecture/cycle-1.md` § 1.1; `fdr.md` R-90 to R-92). QC-3 adds the ordering the FDR leaves
  to the architecture: only a reading asked for after the move's `started` outcome may clear its mark,
  so a reading already on its way cannot re-offer a move whose run has just begun. ADR-0002 names the
  server's share of the same promise. *(re: QC-3, QC-29; source: `fdr.md` R-44, RN-20;
  `trail/architecture/cycle-1.md` § 1.1)*
- **RN-8:** *(changed in version 3)* QC-21 and QC-39 now validate and start the same supported pair,
  `tools/locked_python.sh` and `mcp/kensaiapp_server.py`, under the selected core. SDD § 3 and RN-8
  authorize this correction; the server's own module description confirms it. Capability refresh
  follows SRS NFR-16, while discovery remains distinct from action eligibility. Tests use fixture
  cores and a fake process launcher, retaining invalid-core refusal, one process per canonical core,
  explicit instance roots and unaltered role/seat environment. Old readings and request safety
  remain QC-33 and QC-3. Accepted ADR platform facts retain their historical text; no alternate
  transport or process model is introduced *(re: QC-21, QC-39; source:
  `trail/architecture/cycle-2.md` § 2.1; SDD § 3, RN-8;
  `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, module description checked 2026-12-07)*
- **RN-9:** *(added)* QC-29 and QC-36 fold the owner's answer on a settings file that is there but
  cannot be read: ka-desk starts as on first use, sets the file aside untouched, and says on the screen
  where it is (`trail/architecture/cycle-1.md` § 1.2; `fdr.md` R-76 to R-78). Setting it aside is a
  move to a new name, never a copy over an older one, so every file set aside stays as it was.
  *(re: QC-29, QC-36; source: `trail/architecture/cycle-1.md` § 1.2)*
- **RN-10:** *(added)* QC-23 follows the owner's override of the proposed release audit
  (`trail/architecture/cycle-1.md` § 2.10, the owner's answer). The advisory exception record's line no
  longer says an entry stands until the next release, because there is no release gate now: an entry
  stands until its lapse date. With no window named here, the security step uses its own default, and
  its report flags each such exception as "default window used — raise it into the NFDR", with a
  `reported` verdict for the PM. That is the security step's own wording for the case the owner chose,
  and naming a window here is what would end it. *(re: QC-23; source: `architecture_decisions.md` D-8;
  `development-security`'s `SKILL.md`, the report's top line and its verdict table)*
- **RN-11:** *(added)* QC-38 is withdrawn, and QC-39, QC-41 and QC-42 replace what it held, because the
  PRD's version 3 removed the start command and had ka-desk find each instance's core (`fdr.md` R-72,
  R-73, R-79; RN-13). Those answers came from the Principal PM walking the architecture records with
  the owner (`trail/prd/cycle-3.md` §§ 4.1 and 4.2). The owner's confirmation of one server from the
  start command's core (`trail/architecture/cycle-1.md` § 2.3) is overtaken by them, and ADR-0003 now
  records one server per core. *(re: QC-27, QC-38, QC-39, QC-41, QC-42; source: ADR-0003;
  `architecture_decisions.md` D-1)*
- **RN-12:** *(added)* QC-41 reads an instance's `CORE=` line by KensaiApp's own reading of it, in the
  host's `.claude/hooks/resolve_core.py`, and not by a reading of ka-desk's own. — *because* a satellite
  is named by that reading, and two readings of one line would disagree the first time a satellite
  quotes its value or comments a line out *(re: QC-41; source: ADR-0003, its platform facts)*
- **RN-13:** *(added)* QC-43 and QC-44 exist because ka-desk is opened from its icon. An app opened
  that way does not get the `PATH` the owner's shell files set, so the tools R-99 names would read as
  missing where the owner's terminal finds them, and no journey server would start
  (`architecture_decisions.md` D-9). QC-44's rule on `/usr/bin/git` keeps R-100 true on a Mac, where a
  stub sits at that path whether or not git is there, and keeps R-75 true, because running the stub
  can offer to install Apple's tools. *(re: QC-43, QC-44; source: `architecture_decisions.md` D-9;
  `fdr.md` R-75, R-99, R-100)*
- **RN-14:** *(added)* § 7 now writes to the macOS system log. — *because* QC-36 and QC-37 wrote to
  standard error, which reached the owner only while ka-desk was started from a terminal, and it no
  longer is (`architecture_decisions.md` D-10). *(re: § 7, QC-36, QC-37; source:
  `architecture_decisions.md` D-10)*
- **RN-15:** *(added)* QC-40 states the release's form from the PRD's version 5: a free installer on
  the workshop's GitHub releases, with no paid signing identity, that never updates itself
  (`fdr.md` R-71, R-74, PD-8 to PD-10). *(changed in version 4)* The accepted SDD now binds the
  check-before-build and artifact provenance obligations realized by QC-45–QC-46; those obligations
  supplement QC-40 without changing signing, updating or native acceptance
  *(re: QC-40, QC-45–QC-46; source: `architecture_decisions.md` D-11; SDD § 6 S-2, RN-14)*
- **RN-16:** *(added in version 3)* QC-3, QC-33 and QC-36–QC-37 fold the stand-in's correction:
  distinguish a role action, a launcher pressed here and one merely observed, and preserve readable
  required log fields without secrets or question/answer bodies. SDD § 3 also makes request identity,
  pre-dispatch latching, post-acknowledgment reads and no mutation replay explicit. QC-33's recovery
  clears an old-reading mark, not an unreconciled request. Fake-sink tests establish event contents;
  native release review establishes OS-log visibility. This separation prevents a green adapter
  test from standing in for the owner's readable record *(re: QC-3, QC-33, QC-36–QC-37 and map;
  source: `trail/architecture/cycle-2.md` § 2.1; SRS NFR-14, AC-29; SDD §§ 3–4, RN-2–RN-3, RN-7–RN-8)*
- **RN-17:** *(added in version 3)* The current design supplies three further obligations where
  the old constraints would permit a violation or forbid the design. QC-12 and QC-26–QC-27 allow
  only SDD RN-4's fixed native help handoff, with no arbitrary opener or app fetch; `help` is its
  isolated adapter owner. QC-29 realizes RN-5's whole-setting validation, preservation failure and
  atomic-save rules through fault-injected adapter checks. QC-13 realizes SDD § 4 and SRS AC-31:
  background motion continues under attention until pause or reduced motion stops it, and effects
  cannot delay controls or hide focus. The visual comparison remains the owner's release review;
  this record chooses no motion values. These are new upstream authorizations for the affected
  settled entries, not a rephrasing of untouched obligations *(re: QC-12–QC-13, QC-26–QC-27, QC-29,
  § 9 and map; source: SDD § 4, RN-4–RN-5, RN-13; FDR R-113–R-114, R-126–R-127)*
- **RN-18:** *(added in version 3)* The unfilled item 2.2 in the consumed companion is resolved
  against the current files, not represented as a confirming answer. The current SRS/SDD and card
  disprove the old provenance premise; the flow owns QA routing and places scenarios under
  `.behave`. The index, decisions introduction and § 9 now point to those authorities. No owner
  choice is required for these corrections, and no card field or accepted testing boundary is
  changed. The intake companion is preserved whole in cycle 2, including its blank slot
  *(re: provenance and § 9; source: `trail/architecture/cycle-2.md` § 2.2; project card;
  `<CORE>/doctrine/flow/development_flow.md` § Stage 1a;
  `<CORE>/doctrine/engineering/testing_doctrine.md`, Layers 6–7)*
- **RN-19:** *(added in version 4)* This fold consumes the stand-in's answer, not the owner's,
  in `trail/architecture/cycle-3.md` § 3.1. The underlying owner authorization is the SDD's accepted
  installation/CI cut (`trail/sdd/cycle-3.md` § 3.2). QC-45–QC-46 and § 10 turn its required checks,
  retained results and same-revision download into failure conditions. Comparing artifact digests
  makes “the downloaded image is the built image” machine-checkable; prerequisite tests exercise
  missing and failed evidence instead of treating a workflow's mere presence as success. These
  are verification obligations, not claims that this authoring run executed CI or built an image.
  The existing security exception policy, fixture isolation, test bridge boundary and native
  reviews retain their sources and meaning. No accepted ADR changes: this is enforcement of the
  SDD's delivery requirement, not a reversal of an architecture decision.
- **RN-20:** *(added in version 4)* The blank confirmation slot in cycle 3 § 2.1 is not an owner
  answer. The current card and SDD settle the factual correction without a preference decision:
  RN-6, the ADR index and the decisions introduction point to their owners. The version 3 input
  snapshot above is historical and remains intact; this revision's `Inputs read:` records its own
  intake. The whole companion, including the blank slot and stand-in attribution, is preserved in
  `trail/architecture/cycle-3.md`. The card's literal source entries `docs/PRD_open_issues.md` and
  `docs/trail/prd/cycle-1.md` do not resolve from the instance root at this intake; the setup answers
  were read from the product's `docs/trail/prd/cycle-1.md` instead, without treating that as a
  successful resolution of the card's entries.
- **RN-21:** *(added in version 5)* QC-45 and its § 10 row now name
  `tests/e2e/look-and-read.spec.ts` as CI's required browser check, where they named
  `tests/e2e/pick-and-see.spec.ts`. The row's label, "first viewing-and-action workflow", becomes "the
  first workflow, `look-and-read`", because that slice is read-only and shows no move control (SDD § 6
  S-1). The `pick-and-see` check is removed, not kept beside the new one: that slice waits on server
  contracts the journey server does not offer yet (SDD RN-10, which cites RC-2), and a required check for it would
  fail every run and block every installer. It joins CI when that slice is delivered, under QC-45's own
  rule that applicability follows the delivered SDD workflows. The authorization is the settled SDD,
  version 8: S-2 names the `look-and-read` check, and RN-14 says QC-45 must be re-derived to it. The fold
  consumes the stand-in's answer, not the owner's (`trail/architecture/cycle-4.md` § 3.1, reasoning in
  `trail/architecture/self_answer-3.md`); the owner's own call behind it is the re-cut of the slice
  order (SDD RN-10). A search of this document, the ADRs and `architecture_decisions.md` finds the old
  test name only in QC-45 and its row, so nothing else changes: the rest of QC-45, QC-46, § 8's prose
  and the § 9 table stand as they were, and no ADR moves
  *(re: QC-45 and § 10; source: SDD § 6 S-1, S-2, RN-10, RN-14; `trail/architecture/cycle-4.md` § 3.1)*
- **RN-22:** *(added in version 6)* QC-41 now takes an instance's core in KensaiApp's own order: a
  `CORE=` line with a value first, then `core/`, then the folder the owner chose. Version 5 put `core/`
  first, which is the reverse of KensaiApp's resolver, so for an instance that holds `core/` and names
  another core ka-desk would have run moves on a core a terminal in that instance does not use, and
  ADR-0003's own consequence would have failed. A named core that cannot be used is not found, by SRS
  DR-9, and the domain does not fall back to `core/`. An empty value counts as no line. QC-41's fixtures
  gain the three cases that tell the orders apart. ADR-0003 is Accepted and stated the old order in
  its own words, so ADR-0010 supersedes it and carries its decision whole, with the order corrected.
  The entries that traced to ADR-0003 (QC-1, QC-12, QC-21, QC-22, QC-27, QC-33, QC-39, QC-41, QC-42)
  now trace to ADR-0010, so a reader is not sent to a superseded record. Their obligations do not
  change, except QC-41 and one added sentence in QC-42: which of the line and `core/` comes first is a
  KensaiApp fact the domain's order follows, so QC-42's promise that the domain's order does not
  change covers the other three facts only. RN-11 and RN-12 keep their reference to ADR-0003 as
  history. The fold consumes the stand-in's answer, not the owner's (`trail/architecture/cycle-5.md`
  § 3.1, reasoning in `trail/architecture/self_answer-4.md`). It was checked against KensaiApp's
  `.claude/hooks/resolve_core.py`, `_resolve`, re-read 2026-12-08, and against FDR R-79, R-96 and
  R-110, which fix no order and agree with this one. No FDR, SRS or SDD change is owed
  *(re: QC-1, QC-12, QC-21, QC-22, QC-27, QC-33, QC-39, QC-41, QC-42 and § 10; source: ADR-0010;
  SRS DR-9; `trail/architecture/cycle-5.md` § 3.1)*
- **RN-23:** *(added in version 7)* QC-35's obligation is unchanged: with no network, every part of
  the screen works in fallback typefaces. Its *verified by:* changes. Version 6 checked it only by
  making a move, so it could not pass on a build that offers none, which is what the first slice is
  (SDD § 6 S-1: "No move control and no answer field is shown"), while QC-35's gate at
  `development-implementation` and CI before installer (QC-45) bound that slice. The check now draws
  every screen the delivered workflows have, asserts each is drawn in a typeface on the computer and
  each control it offers works, and makes each move the screen offers. It names no slice and lists no
  control, so a move joins the check when a delivered workflow first offers one, and no further NFDR
  change is owed; that follows QC-45's own rule that applicability follows the delivered SDD
  workflows. The run blocks the font hosts both by refusing their requests and by leaving them
  unanswered, because "its failure blocks nothing" covers a host that never answers as well as one
  that refuses; that is the existing words checked fully, not a new obligation. QC-35 realized SRS
  NFR-17 and AC-25 in substance but traced only to FDR R-67, so its trace and its § 10 row now name
  them. The authorization is SRS version 7, whose AC-25 reads "each move the screen offers can be
  made" and whose RN-28 says a build with no move is checked by every part drawn and working, and the
  stand-in's answer, not the owner's, in `trail/architecture/cycle-6.md` § 3.1, reasoning in
  `trail/architecture/self_answer-5.md`. A move still meets the network in AC-2's check and NFR-6's
  single destination, which QC-19 and QC-30 realize, and they do not change. QC-45, its required
  browser check and every ADR stay as they were: no record states how the no-network case is checked.
  Version 6's `Version:` line read "ADR-0010 supersedes ADR-0010" where it meant ADR-0003, as RN-22
  states; this revision's `Version:` line restates version 6 correctly, and the version 6 input
  snapshot is kept as it was read
  *(re: QC-35 and § 10; source: SRS NFR-17, AC-25, RN-28; FDR R-67; SDD § 6 S-1;
  `trail/architecture/cycle-6.md` § 3.1)*
- **RN-24:** *(added in version 8)* QC-12 and QC-20 said `std::fs` is named only by three owners, but
  the test build's scripted folder chooser (`adapters/folder_dialog/scripted.rs`) and recorded help
  service (`adapters/help/recorded.rs`) also name it, and the architecture test already allowed both.
  Both entries now say what holds in a release build and name the two test-build exceptions behind
  the `test-bridge` feature, which QC-28 already requires. QC-12's *verified by* also states what the
  test asserts: each exception is declared behind the feature, and the test fails when either stops
  naming `std::fs`, so an exception cannot outlive its use. QC-27 does not change, because its layer-5
  run already names the fake help service and its record. The authorization is the stand-in's answer,
  not the owner's, in `trail/architecture/cycle-7.md` § 3.1, reasoning in
  `trail/architecture/self_answer-6.md`, checked against `crates/ka-desk-app/tests/architecture.rs`,
  `fs_is_confined_and_the_two_test_build_exceptions_sit_behind_the_feature`. No ADR moves
  *(re: QC-12, QC-20 and § 10; source: QC-28; `trail/architecture/cycle-7.md` § 3.1)*
- **RN-25:** *(added in version 8)* QC-25's set of entry points left out ka-desk's own environment.
  It now names the `PATH` and `HOME` ka-desk reads in `src/main.rs`, for QC-43's fallback and QC-29's
  per-user folder, and the three `KA_DESK_TEST_*` variables the test build reads. Its sentence that
  ka-desk reads no argument from its start stays, because it is still true. QC-25 was checked by a
  review gate only; its environment half now has a command that fails, the layer-6 test
  `env_var_is_named_only_in_main`, and QC-25 gains a row in § 10 and a place in § 9's layer-6 row. The
  review gate stays for a new kind of entry point, which no scan can find. QC-22 does not change,
  because neither `PATH` nor `HOME` is a secret and the test variables exist only in the test build.
  The authorization is the stand-in's answer, not the owner's, in `trail/architecture/cycle-7.md`
  § 3.2, reasoning in `trail/architecture/self_answer-6.md` *(re: QC-25, § 9 and § 10; source:
  `trail/architecture/cycle-7.md` § 3.2)*
- **RN-26:** *(added in version 8)* § 9's layer 5 claimed to reach the Tauri command handlers. The
  loopback bridge is an adapter, and QC-6 forbids an adapter to import `src/entrypoints/`, so it hands
  each command to the core's dispatch that each handler only delegates to
  (`src/entrypoints/commands.rs`). Layer 5's scope now says so, and the handlers join § 9's list of
  what no automated layer reaches, with the reason it is acceptable: QC-7 keeps each handler to
  delegation, QC-26's layer-2 test checks the registered command list, and the owner's release check
  that the window's controls work runs the handlers. Layer 3 stays omitted, for the reason § 9 gives.
  The authorization is the stand-in's answer, not the owner's, in `trail/architecture/cycle-7.md`
  § 3.3, reasoning in `trail/architecture/self_answer-6.md`. No ADR moves *(re: § 9; source: QC-6,
  QC-7, QC-26; `trail/architecture/cycle-7.md` § 3.3)*
- **RN-27:** *(added in version 8)* QC-12 gains `window_title` as the owner of setting the window's
  title (SDD § 6 S-1 has the product set it), and says that its list is the current set of
  `ka-desk-app`'s adapters, each behind one port of `ka-desk-core`. Its *verified by* adds the window's
  title call to what the layer-6 test asserts, so the new owner has the same check as the rest.
  ADR-0008's Decision lists the ports and adapters as they stood when it was accepted; the help port
  (SDD RN-4) and the window-title port came after it, and QC-12 is where the current set is read. No
  later record is written beside ADR-0008: a list the next port makes untrue has a constraint's
  lifecycle, not a record's, and ADR-0008's decision, the split into two crates and one web package,
  still holds, with its own consequence that a new kind of machine access is a new port and a new
  adapter. ADR-0008's `Binds` already names QC-12. The authorization is the stand-in's answer, not
  the owner's, in `trail/architecture/cycle-7.md` § 3.4, reasoning in
  `trail/architecture/self_answer-6.md` *(re: QC-12 and § 10; source: ADR-0008; SDD § 6 S-1, RN-4;
  `trail/architecture/cycle-7.md` § 3.4)*
- **RN-28:** *(added in version 8)* QC-36 gains a second kind of line: each failure an adapter of
  `ka-desk-app` continues past writes one line at `warn`, naming the adapter, what failed and why
  continuing is correct. The Rust packet's rule is that an error is never discarded, and that where
  continuing is correct it is logged at `warn` with why (`languages/rust/errors_logging.md`); QC-36
  listed only failures the core meets, so the adapters had no obligation to log. The records already
  give the interface: QC-6 lets an adapter import the `Log` port, QC-7 keeps the wiring in
  `src/main.rs`, and the `Log` port takes a domain `Failure`, which a change may extend. So no port is
  added and ADR-0008 does not move. How each line is shaped is the change's design. The one allowed
  drop is a log sink that cannot write its own line. The review gate at `development-implementation`
  is a downgrade argued in QC-36's own tail: some drops, such as a failed kill after a time limit,
  cannot be made to happen by a test. D-10's system log and QC-29's "no log file" stand. The
  authorization is the stand-in's answer, not the owner's, in `trail/architecture/cycle-7.md` § 3.7,
  reasoning in `trail/architecture/self_answer-6.md` *(re: QC-36 and § 10; source:
  `languages/rust/errors_logging.md`; `trail/architecture/cycle-7.md` § 3.7)*
- **RN-29:** *(added in version 8)* No entry names `web/pnpm-workspace.yaml`, the file whose
  `overrides` entry pins tinypool past two critical advisories on a dev dependency. That is decided,
  not overlooked: removing the file brings both advisories back into the lockfile, and QC-23's
  `pnpm --dir web audit --audit-level critical`, which covers dev dependencies because it passes
  neither `--dev` nor `--prod`, reports them in every change's security step and in CI before the
  installer (§ 10). QC-23 then requires a fix or a recorded exception, so the removal cannot pass
  unseen. QC-24 watches added packages and is not the gate for this. Neither this document nor SDD § 3
  lists configuration files, and the file states its own reason. The authorization is the stand-in's
  answer, not the owner's, in `trail/architecture/cycle-7.md` § 3.6, reasoning in
  `trail/architecture/self_answer-6.md` *(re: QC-23, QC-24; source: `trail/architecture/cycle-7.md`
  § 3.6)*
- **RN-30:** *(added in version 9)* QC-23 is unchanged: it names no window for an advisory exception,
  and the security step's stated default decides it, 7 days for a critical or unscored advisory, counted
  from the advisory's publication or from the entry's latest renewal. That is the owner's ruling
  (`trail/architecture/cycle-1.md` § 2.10, recorded as `architecture_decisions.md` D-8), and RN-10
  already records that the "default window used" flag recurs under it. The first exception, for an
  advisory published 2026-09-14, was past that window the day it was written; that happens to any
  advisory older than the window when its exception is first written, and the renewal written the same
  day ends it, after which each renewal starts a window of its own. It is not a defect and it does not
  recur. The renewal is made by the next ka-desk change's security step, which re-checks that no
  ka-desk crate reaches the advisory. A longer window for an unfixed advisory ka-desk does not reach
  would cut the renewals but leave a reach a dependency change opens unchecked for longer, and it
  would reverse the owner's ruling, which only the owner may do. D-8 and every ADR stay as they are.
  The authorization is the stand-in's answer, not the owner's, in `trail/architecture/cycle-8.md`
  § 3.5, reasoning in `trail/architecture/self_answer-7.md` *(re: QC-23; source:
  `architecture_decisions.md` D-8; `trail/architecture/cycle-8.md` § 3.5)*
- **RN-31:** *(added in version 10; changed in version 14, RN-37)* QC-47 is new. The cycle rule binds without being chosen
  (`arch_defaults.md` § *The modules inside one unit form no import cycle*) and the test is required
  (`testing_doctrine.md` § *The required architecture test*), so § 9's layer-6 row, the doctrine's
  copy, was short of it; it is stated for every unit of two or more modules, so the row does not
  disagree with the doctrine on the `ka-desk-app` library or the web package. The `ka-desk-app` binary
  declares no module in `src/main.rs`, so it is a unit of one module and needs no test. This document
  names no crawk version: § 8 leaves tool versions to committed files, and the version is
  pinned where the tool is installed. The Rust packet installs nothing in a container or the macOS
  guest (`languages/rust/environment.md`, `**Container install:** none`) and on the owner's Mac the gate
  installs nothing (`languages/README.md`), so the card's `Setup command:` and `Dependencies command:`
  are where QC-47's install is met; on 2026-12-23 neither names a cycle tool, so the card owes that
  line before a change can add either Rust test and pass its gates. The rule is broken today, and
  these are the loops that stand, not a count: in `ka-desk-core`, `domain/project_screen.rs` imports
  from its three child modules and each of `running.rs`, `stands.rs` and `changed.rs` imports back from
  it, and `domain/view.rs` and `domain/command.rs` import each other; in the `ka-desk-app` library,
  `adapters/help.rs` and `adapters/help/recorded.rs` import each other. Each loop lies inside one part,
  so breaking it is the developer's, in the change that adds that crate's test (`arch_defaults.md`,
  the same section). No ADR moves. The authorization is the stand-in's answer, not the owner's, in
  `trail/architecture/cycle-9.md` § 3.1, reasoning in `trail/architecture/self_answer-8.md` *(re:
  QC-47, § 9, § 10; source: `trail/architecture/cycle-9.md` § 3.1)*
- **RN-32:** *(added in version 10)* `docs/threats.md` did not exist, so this run wrote it, and § 2
  gains the one line that points at it. The file carries the eight trust boundaries and the two threats
  § 2's opening paragraph names, adds the two entry points QC-25 names that the paragraph does not
  (ka-desk's own `PATH` and `HOME`, and the test build's loopback bridge and variables), and names as
  classes the attacks the entries of § 2 and § 3 already resist. § 2's paragraph and every entry stay
  as they stand *(re: § 2; source: `product-architecture` prompt § *The threats file*; QC-17 to QC-28)*
- **RN-33:** *(added in version 11)* QC-8's list is closed, and `web/src/logger.ts` joins it for
  every module of `web/src/view/`. Closed, because § 1.2 states each module's allowed and forbidden
  imports together and nowhere else, and QC-5, QC-7 and QC-9 read the same way; the architecture
  test's open reading, that QC-8 "does not name the logger either way", no longer holds. The logger is
  allowed to the whole view, not one file, because the TypeScript packet makes `src/logger.ts` the one
  console sink and forbids a silent catch or a floating rejection, QC-13 gives it the console, and
  QC-9 already gives `web/src/motion/` the same import. On 2026-12-10 no view module imports anything
  the closed list leaves out: the view's only imports from outside it are type-only imports from
  `../bridge` and the one logger import in `shared-controls.ts`. QC-48 is new and keeps that allowance
  from reaching further: the logger holds no journey rule (QC-2) and imports nothing today, and an
  import added to it later would reach the view and the motion module unseen. QC-16's verification
  names it for that reason. Two checks lag the rule, and each is a later change's work, not a
  defect of this fold: the layer-6 test still lets only `shared-controls.ts` import the logger, which
  is stricter than QC-8 and still passes, and no test yet asserts QC-48. No ADR moves. The
  authorization is the stand-in's answer, not the owner's, in `trail/architecture/cycle-10.md` § 3.1,
  reasoning in `trail/architecture/self_answer-9.md` *(re: QC-8, QC-16, QC-48, § 10; source:
  `trail/architecture/cycle-10.md` § 3.1)*
- **RN-34:** *(added in version 12)* QC-12, its § 10 row, QC-20 and QC-25 stated sets the product no
  longer matched once `ka-desk-app` began reading macOS's reduced-motion setting. QC-12 calls its list
  the current set of adapters and QC-25 says ka-desk has no other entry point, so both were false, and
  this fold corrects them to the set the code and its architecture test already hold:
  `reduced_motion` joins QC-12's adapters, with its call `accessibilityDisplayShouldReduceMotion`
  among what the layer-6 test asserts (`the_reduced_motion_call_is_named_only_in_reduced_motion`); the
  scripted setting in `reduced_motion` becomes the third test-build `std::fs` exception in QC-12, its
  § 10 row and QC-20 (`fs_is_confined_and_the_three_test_build_exceptions_sit_behind_the_feature`); and
  QC-25 adds the setting and the test build's fourth variable, `KA_DESK_TEST_REDUCED_MOTION`. The new
  owner traces to SDD § 3, whose `native-services` row already names reduced motion. It is a
  correction, not a widening, and no ADR moves: QC-12 is where the current set of adapters is read
  (RN-27). `docs/threats.md` still names three `KA_DESK_TEST_*` variables on its test-build boundary,
  now one short. This run does not change it, because that file is written once and then left as it
  stands (RN-32), so the line waits on a change that edits the threats file. The release reader needs
  no boundary line there: it reads one yes-or-no value from macOS and carries no content ka-desk has to
  distrust. The authorization is the stand-in's answer, not the owner's, in
  `trail/architecture/cycle-11.md` § 3.1, reasoning in `trail/architecture/self_answer-10.md` *(re:
  QC-12, QC-20, QC-25, § 10; source: `trail/architecture/cycle-11.md` § 3.1)*
- **RN-35:** *(added in version 12)* § 9's paragraph on what no automated layer reaches now names the
  release build's reduced-motion reader. Every automated test runs the test build, which wires the
  scripted setting in its place, and § 9 forbids a test to read the machine's own setting, so the
  owner's release check is the only check that reaches it. That check's word "motion" could be read as
  the pause control alone, so it now names the setting, turned on and then off with ka-desk running
  and pause off (FDR R-60, R-126; SRS AC-12, verified by a test and by the owner). No entry's
  obligation and no ADR changes. The authorization is the stand-in's answer, not the owner's, in
  `trail/architecture/cycle-11.md` § 3.2, reasoning in `trail/architecture/self_answer-10.md` *(re:
  § 9; source: `trail/architecture/cycle-11.md` § 3.2)*

- **RN-36:** *(added in version 13)* QC-49 folds the stand-in's answer, not the owner's, preserved
  whole in `trail/architecture/cycle-12.md` § 3.1; its reasoning is
  `trail/architecture/self_answer-11.md`. A fresh read-only gate check on 2026-12-11, before the
  entry was written, exited 1 and answered `owes a decision`: the product's CI runs on Linux,
  the container version cannot be determined for Rust, and no override is recorded. The evidence
  was the product's `.github/workflows/code-quality.yml` runner, `rust-toolchain.toml`,
  `web/package.json` and the two language environment packets, read under the gate-suite prompt.
  The answer chooses the macOS guest for the complete suite and keeps the commands, toolchains,
  dependency installation, CI installer bar and native owner checks with their existing owners.
  This is a routine environment setting, reversible without changing the product's architecture,
  so it earns no ADR; every accepted record stays as it stands. The check of the committed entry
  proves resolution only and makes no claim that a guest is ready or that a test passed
  *(re: QC-49, § 8, § 10; source: `trail/architecture/cycle-12.md` § 3.1;
  `<CORE>/prompts/gate_suite.md` § *The check*, § *The environment entry*)*
- **RN-37:** *(added in version 14)* QC-47's Rust half names crawk in place of `cargo-modules`,
  because the guide it traces to replaced the tool: `languages/rust/testing.md` § *The cycle rule
  (layer 6)* now says crawk "is the required tool for the cycle rule, not one standing option among
  others". The two `crawk.toml` keys, the absent `[[check.allow-cycle]]` entry and the absent `-t`
  follow the same section; an allow entry or `-t` would move the verdict off the definition, and
  `deny-parent-child-cycles` is what makes crawk count a loop between a module and its own submodule,
  which the definition counts. Each test fails on any non-zero exit, not only on `1`, because `2` is a
  missing or invalid configuration, and on a crawk that cannot be started, which keeps QC-47's rule
  that a missing tool fails and never skips. One run per crate folder reads its library and binary
  targets together, so `ka-desk-app` takes one run and QC-47's sentence on the binary no longer
  decides anything. Nothing in the product moves: on 2026-12-23 no crate holds a `crawk.toml`,
  `crates/ka-desk-core/tests/` does not exist, and nothing under `crates/` or `.github/` names
  `cargo-modules`, so the Rust half of QC-47 is unrealized and only the record changes. The card still
  installs no cycle tool, so it owes crawk's install at a pinned version on its `Setup command:` and
  `Dependencies command:` before a change can add either Rust test and pass its gates. RN-31 is
  corrected in place: it named `cargo-modules`, and its "three cycles in all" was short. It now names
  the loops that stand and gives no count, because a count goes stale with the next file. The web
  half, madge, does not change. No ADR moves. The authorization is the stand-in's answer, not the
  owner's, in `trail/architecture/cycle-13.md` § 3.1, reasoning in
  `trail/architecture/self_answer-12.md` *(re: QC-47, § 9, § 10, RN-31; source:
  `trail/architecture/cycle-13.md` § 3.1)*
- **RN-38:** *(added in version 14)* QC-5 now states the direction between `ka-desk-core`'s two
  layers: `domain` may import `ports`, and `ports` imports nothing of `domain`. `arch_defaults.md`
  § *The four layers* says so, and it binds here because ADR-0008 and the SDD's chosen shape ("Rust
  application core with narrow ports, native adapters", § 2) draw those layers; QC-5 named the two
  layers and stated no direction. The direction needs its own check, because QC-47's cycle check
  catches the two layers importing each other but not a one-way edge from `ports` to `domain` once the
  back edge is gone. `src/lib.rs` re-exports both layers at the crate root (`pub use domain::*;`,
  `pub use ports::*;`), so the check covers a path through the root as well as `crate::domain` and
  `super::domain`. The code breaks the direction today: `ports/journey.rs` line 6, `ports/native.rs`
  line 7 and `ports/settings.rs` line 6 import from `domain`, and `domain/project.rs` line 11 imports
  `ports::Moment`, so the two layers also form a cycle QC-47 forbids. The change that adds the check
  moves each type a port carries into `ports`, or an abstraction into `domain` where its signature has
  to carry a `domain` type; which, for each type, is that change's design. ADR-0008 is not superseded:
  its decision, two crates and one web package with `domain` and `ports` in `ka-desk-core`, still
  holds. What no longer holds is one of its reasons, in its Context and under *Alternatives ruled
  out*: that `domain` and `ports` "import each other and cannot be two crates". The current
  `arch_defaults.md` forbids that back edge and says each layer may be its own unit, "Rust's crates
  … included". The one-crate placement rests instead on the Rust guide's own placement
  (`languages/rust/conventions.md`, the four-layers bullet: "with `domain` and `ports` in one") and on
  ADR-0008's other reason, "more units than seams". ADR-0008 stays as written, the record of why the
  split was decided then, and its `Binds` already names QC-5. A superseding record is owed only if the
  split itself moves, for example `ports` taking a crate of its own. The authorization is the
  stand-in's answer, not the owner's, in `trail/architecture/cycle-13.md` § 3.2, reasoning in
  `trail/architecture/self_answer-12.md` *(re: QC-5, § 10, ADR-0008; source:
  `trail/architecture/cycle-13.md` § 3.2)*
- **RN-39:** *(added in version 15)* The owner's answer in `trail/architecture/cycle-14.md` § 3.1 has
  ka-desk follow and stop only the change's own walk, the run that carries the change in flight, and
  keep the start of every one of the owner's launchers. PRD version 11, SRS FR-42, FR-44, FR-47, FR-49,
  FR-75, FR-76 and NFR-15, and SDD § 3 and RN-31 state it. The item named QC-1, QC-3 and QC-37, and all
  three hold as written. QC-1 says every launcher start or stop is a tool call to a server, and the one
  stop ka-desk now asks for still is. QC-3's latch, reconciliation and attribution govern that stop and
  every start unchanged, and a start whose run reads as another walk is reconciled by the first read
  after its acknowledgment, as QC-3 already requires. QC-37 logs each start or stop ka-desk requests
  and never an observed launcher, which stays true when fewer stops are offered. What none of them
  stated is QC-51: which running walk is the change's own comes from `read_change_step` alone, never
  from a run's name, and the core offers the stop for that walk alone. It is a new entry rather than a
  longer QC-3 because it rests on its own platform fact, `read_change_step`'s description, and needs
  its own layer-2 check of the adapter's mapping. The server's `stop_launcher` stops whichever launcher
  it is named (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py` L200–L202, checked
  2026-12-31). That ka-desk names only the change's own walk is the owner's product choice, held by
  QC-51's layer-1 test and not by the server. No ADR is written: telling the walks apart is one mapping
  in the `journey_server` adapter, cheap to reverse, so it fails the first gate. The authorization is
  the owner's answer *(re: QC-1, QC-3, QC-37, QC-51, § 9, § 10; source:
  `trail/architecture/cycle-14.md` § 3.1)*
- **RN-40:** *(added in version 15)* The owner's answer in `trail/architecture/cycle-14.md` § 3.2 adds
  the instance screen, as PRD version 11 states it: each project of one instance as a stone with its
  seed and whether a walk of it runs, live. The item asked whether the reading, freshness and isolation
  entries hold when one screen shows many projects, and named ADR-0005. ADR-0005 does not hold. Its
  Decision says "Only the open project is read on the interval", and it ruled out re-reading every
  listed project because the screen showed one. The instance screen reads its listed projects on the
  interval (SDD § 3, *Reading, switching and recovery*; § 9 TO-8). So ADR-0011 supersedes it. ADR-0011
  keeps ADR-0005's decision for the project view and its reason for whatever is off the screen, and
  adds the instance screen's one instance reading per interval. The SDD's RC-3 says no ADR is
  superseded because no seam moved. The seams did not move, but a sentence of ADR-0005's Decision did,
  and the log's append-only rule makes that a new record. QC-32, QC-33 and QC-34, which traced to
  ADR-0005, now trace to ADR-0011, as version 6 retraced ADR-0003's entries to ADR-0010. The entries
  that change: QC-50 is new. It is the 2-second bar on the instance screen that FDR RN-39 leaves to
  this document, measured as SRS FR-73 and AC-32 measure it: sample instances in the automated test,
  every instance the owner runs at release. Its "one of more than one project" is this document's
  derivation, because TO-8's per-project reads are what can miss the bar (SDD § 11), and a sample of
  single-project instances would time none of them. QC-33 now keeps the instance reading old when its
  server goes and clears it with the next valid one, as SRS FR-73, FDR R-158 and the SDD's "its own
  observation time and old mark" ask. Before, it named the reading of each instance on that core, and
  its test covered the project reading only. QC-2 names the instance screen's projects, in the server's
  order, and what each stone says, because `instance-view` owns that record (SDD § 3), and a surface
  that sorted the projects would hold a rule. QC-12 said each adapter sits behind one port. The
  instance-reading port `instance-view` owns is implemented by `journey_server`, the one module that
  speaks to the servers (QC-1), so QC-12 now says so, and QC-14 says "ports". QC-26's closed list of
  page commands gains opening an instance's screen, which the path's middle name needs (SRS FR-74);
  the command's name is the change's design. What holds unchanged: QC-1 and QC-20 let only
  `instance_core` read in an instance folder, and only what QC-41 names, so the project list cannot be
  worked out from folders. QC-17 and QC-39 parse every answer and call only advertised tools, so a
  server that lists no projects leaves the stones undrawn. QC-18 draws project and seed names as text.
  QC-29 keeps nothing new between runs, because the instance reading is held only while ka-desk runs
  (SRS DR-11). Under QC-34 no instance read runs on the event loop, and QC-35 draws every delivered
  screen. § 1.2's graph does not move, because `instance-view` sits in `ka-desk-core`'s `domain` and
  its port in `ports`. The instance screen's stones wait on the server's listing contract (PRD § Gates
  & External Dependencies), so QC-50's timing test is written by the change that draws them. The
  authorization is the owner's answer and the new upstream sentences in SRS version 8 and SDD
  version 13 *(re: ADR-0005, ADR-0011, QC-2, QC-12, QC-14, QC-26, QC-32, QC-33, QC-34, QC-50, § 9,
  § 10; source: `trail/architecture/cycle-14.md` § 3.2; SDD § 3, § 9 TO-8, § 11, RC-3; SRS
  FR-67–FR-74, NFR-18, DR-11, AC-32; FDR R-157–R-159, RN-39)*
- **RN-41:** *(added in version 15)* The inputs moved under this settled NFDR between its version 14
  and this one: the PRD from version 8 to 11, the SRS from 7 to 8, the SDD from 10 to 13 and the FDR
  from 14 to 15, with the UXD at 9, DESIGN at 14 and CONTENT at 6. Beyond RN-39 and RN-40, nothing in
  their changes moves an entry. The four parts, the header that says both, and the stones that tell
  their state by colour and ball are experience, which the UXD owns and the FDR states as behaviour.
  QC-13 still holds: a running stone's ball stays still when motion stops, and the state's word stands
  beside the change in flight (SRS FR-59, FR-60). This document cites the moved documents by section
  and ID, never by line, and every ID it cites still names what it named, so no citation is refreshed.
  Two things move for the CTO's next SDD run, and neither is the owner's to decide. The SDD cites this
  document's lines at version 14 (SDD RN-26), and this version's new header line and QC-51 move every
  line after them. The SDD also cites ADR-0005 in § 3 and TO-2, which ADR-0011 now supersedes and
  whose decision for the project view it keeps *(re: QC-13, ADR-0011; source: the moved documents'
  `Status:` and `Version:` lines; SDD § 3, § 9 TO-2, RN-26)*
