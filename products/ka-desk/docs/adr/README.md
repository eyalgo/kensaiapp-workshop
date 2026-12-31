# Architecture decision log — ka-desk

> The decision log for ka-desk. One file per architecturally significant decision, in this
> directory, numbered `NNNN-slug.md` and **append-only**: a reversal is a new record that supersedes
> an old one, never an edit to it.
>
> This index is a **projection** of those records and is rewritten as they land. Where a row here and
> the record it names disagree, **the record is right and the row is stale**.
>
> The accepted records retain the sources and context of their decisions. Current requirements
> and design, including their status and version, live in `../SRS.md` and `../SDD.md`.
> The design's relationship to these records is in SDD § 2, § 9 and RN-1.
> `../architecture_decisions.md` preserves the earlier derivations made before those documents existed. Current enforceable obligations live in `../nfdr.md`, including the
> selected core's supported launch contract. The 2026-12-07 provenance correction follows
> `../trail/architecture/cycle-2.md` § 2.2; it changes no record's status or historical text.
> What each record contains is `<CORE>/templates/product-templates/adr_record_template.md`.

| # | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md) | Build ka-desk as a Rust core and a web surface in a Tauri window | Accepted | 2026-11-24 |
| [ADR-0002](0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md) | Reach KensaiApp only as a client of the journey server, over its stdio transport | Accepted | 2026-11-24 |
| [ADR-0003](0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md) | Run one journey server for each KensaiApp core in use, found from each instance | Superseded by ADR-0010 | 2026-11-25 |
| [ADR-0004](0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md) | Keep every rule in the Rust core, and let the web surface only draw and send presses | Accepted | 2026-11-24 |
| [ADR-0005](0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md) | Follow the journey by asking the journey server again, on a short fixed interval | Superseded by ADR-0011 | 2026-11-24 |
| [ADR-0006](0006-draw-the-scene-and-its-motion-in-the-page-with-css.md) | Draw the scene and its motion as page elements, with CSS and the Web Animations API | Accepted | 2026-11-24 |
| [ADR-0007](0007-write-the-surface-in-typescript-with-no-component-framework.md) | Write the web surface in TypeScript, with no component framework | Accepted | 2026-11-24 |
| [ADR-0008](0008-split-the-code-into-two-rust-crates-and-one-web-package.md) | Split the code into two Rust crates and one web package | Accepted | 2026-11-24 |
| [ADR-0009](0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md) | Reach the real core in end-to-end tests through a loopback bridge built only for tests | Accepted | 2026-11-24 |
| [ADR-0010](0010-find-each-instances-core-in-kensaiapps-own-order.md) | Find each instance's core in KensaiApp's own order, and run one journey server for each core in use | Accepted | 2026-12-08 |
| [ADR-0011](0011-follow-what-the-open-screen-shows-by-asking-the-server-again-on-a-short-interval.md) | Follow what the open screen shows by asking the journey server again, on a short fixed interval | Accepted | 2026-12-31 |
