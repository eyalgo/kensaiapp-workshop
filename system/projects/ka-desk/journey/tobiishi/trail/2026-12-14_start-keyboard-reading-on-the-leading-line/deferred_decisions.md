# Deferred Decisions — Start keyboard reading on the leading line

## Waiting-item and resting-next-move focus — record gap, handed on by development-specs (2026-12-14)

**Record:** `products/ka-desk/docs/fdr.md`, R-31, R-65 and R-115; `products/ka-desk/docs/UXD.md`, UX-I14.
**Product today:** At base `9b27c642`, the core supplies the qualified waiting line and missing-kind lines, with “Walk running” or “State cannot be shown yet” as the header; it supplies no actual waiting-item or resting-next-move form (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:L59,L164-L169,L199-L215`; `products/ka-desk/crates/ka-desk-core/src/domain/words.rs:L201`).
**Why not this change:** The request says “implement only forms this slice actually receives” and “add no positive tabindex, single-key shortcut, move control or answer field”. The repair changes focus for the supplied S-1 reading, not the unreceived information states or action workflows. No rule builds those other forms or pins their absence. Record-required checks remain in the spec, not in this collection.
**Owner:** none — for shukuba-refine
**Status:** open
