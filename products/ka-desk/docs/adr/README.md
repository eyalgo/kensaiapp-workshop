# Architecture decision log — ka-desk

> The decision log for ka-desk. One file per architecturally significant decision, in this
> directory, numbered `NNNN-slug.md` and **append-only**: a reversal is a new record that supersedes
> an old one, never an edit to it.
>
> This index is a **projection** of those records and is rewritten as they land. Where a row here and
> the record it names disagree, **the record is right and the row is stale**.
>
> Written by the Principal Architect from the FDR, the PRD and the documents the project card's
> `Source material:` line names, within the scope the project's finish line sets. ka-desk has no SRS
> and no SDD, so every record here is a proposal the owner confirms, and a decision none of the
> product's documents states is written into the decisions document, `architecture_decisions.md`. What
> each record contains is `<CORE>/templates/product-templates/adr_record_template.md`.

| # | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md) | Build ka-desk as a Rust core and a web surface in a Tauri window | Proposed | 2026-11-24 |
| [ADR-0002](0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md) | Reach KensaiApp only as a client of the journey server, over its stdio transport | Proposed | 2026-11-24 |
| [ADR-0003](0003-run-one-journey-server-from-the-core-the-start-command-names.md) | Run one journey server, from the shared core the start command names | Proposed | 2026-11-24 |
| [ADR-0004](0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md) | Keep every rule in the Rust core, and let the web surface only draw and send presses | Proposed | 2026-11-24 |
| [ADR-0005](0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md) | Follow the journey by asking the journey server again, on a short fixed interval | Proposed | 2026-11-24 |
| [ADR-0006](0006-draw-the-scene-and-its-motion-in-the-page-with-css.md) | Draw the scene and its motion as page elements, with CSS and the Web Animations API | Proposed | 2026-11-24 |
| [ADR-0007](0007-write-the-surface-in-typescript-with-no-component-framework.md) | Write the web surface in TypeScript, with no component framework | Proposed | 2026-11-24 |
| [ADR-0008](0008-split-the-code-into-two-rust-crates-and-one-web-package.md) | Split the code into two Rust crates and one web package | Proposed | 2026-11-24 |
| [ADR-0009](0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md) | Reach the real core in end-to-end tests through a loopback bridge built only for tests | Proposed | 2026-11-24 |
