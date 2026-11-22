# Deferred Decisions — browser-harness

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry is stamped
with the stage that wrote it.

---

## The failing legs naming the instructions' step for making a socket — record gap, handed on by development-specs (2026-11-21)
**Record:** `products/tracker18/docs/fdr.md` R-204, its last sentence ("an end-to-end run that reaches no socket fails, naming `DOCKER_HOST` and this step"), and the example row "The machine runs Linux with rootless Podman, and `DOCKER_HOST` is not set"; SDD § 4 TS-1 ("naming `DOCKER_HOST` and the instructions' step for making a socket"); ADR-0008 § Decision, the one-socket bullet; NFDR QC-88, which names the step "once the instructions carry it".
**Product today:** the README carries no step for making a socket: `grep -c -i 'DOCKER_HOST\|socket' products/tracker18/README.md` → 0 at commit `c3d12dea`. Before this change no leg exists to fail.
**Why not this change:** the request puts "the README's setup text (`setup-text`)" out of this change, and the step is that text. A message cannot name a step the instructions do not hold yet. CP-725 has the legs name `DOCKER_HOST` and the socket path tried, and states nothing on the step either way. Once `setup-text` writes the step, the harness's message owes it a name, by QC-88's own condition.
**Owner:** none — for shukuba-refine
**Status:** open
