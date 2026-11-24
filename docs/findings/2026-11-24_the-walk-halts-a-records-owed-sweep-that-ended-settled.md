# Finding — the walk halts a records-owed sweep that ended settled, 2026-11-24

*Found by an interactive session asked why tracker18's walk was halted, on the change
`2026-11-23_webkit-start-press-and-date-field`. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/chain_development.py`, `DevelopmentChain._settle_sweep`: after the unfolded-items
  check, `if end != Ended.SEALED.value:` halts with `records-owed — product-docs ended <end>`
  (line 4212 at the host's `8cfe7700a`, the same in the pin the walk ran on).
- `core/doctrine/flow/step_outcome_contract.md` § *The halts*, the `records-owed` row: "When the
  sweep ends `sealed` with every item folded, the chain … launches `development-specs` again."
- `core/tools/chain.py`, the product-docs chain's ends (line 856): its success end is
  `SETTLED = "settled"`. It has no `sealed` end.

## What is wrong

1. **The walk waits for an end the sweep never gives.** The document sweep it launches ends
   `settled` when it succeeds, and `_settle_sweep` re-enters at `specs` only on `sealed`. So a
   sweep that folds every raised item still halts the walk.
2. **It happened on tracker18.** The `design` step of `2026-11-23_webkit-start-press-and-date-field`
   wrote a `records-owed` halt report. The walk carried the raised item onto `main` (`0173bf6f`)
   and launched `product-docs`. The sweep folded it: the CONTENT companion was answered and closed
   (`7012e0be`, `5ae6af6c`), and the architecture companion was answered and removed with NFDR
   version 28 (`9e2b2bc8`, `b15d24d7`). The not-folded check passed, since the halt did not name
   one. The walk state then reads `ended: halted`, with `ended_reason`
   `stopped at design: records-owed — product-docs ended settled`.
3. **The re-entry the route promises never runs.** The engine did not clear the old change's
   worktree and branch and did not relaunch `specs` (`_REENTRY_STEP`). A plain restart of the walk
   instead enters at `design` on the old worktree. The launcher's dry run prints
   `walk: entry step=design`, which is not the re-entry the contract names.
4. **No test catches it.** As far as a `grep` of `test_chain_development.py` shows, no test drives
   `_settle_sweep` with the end the real product-docs chain reports. The fixtures that reach it
   seem to pass `sealed`. This was not checked further.

## Why it matters

Every records-owed route on a `**Definition:** full` card ends in a halt, even when it works. The
owner has to notice the stop and work out by hand whether to restart and where. The automatic
recovery this route exists for never happens.

## Not repaired here

The machinery owner's call. There are two ways to resolve it: accept `settled` as the sweep's
success end in `_settle_sweep` and in the contract row, or have the product-docs chain report
`sealed` to the walk. In either case, a test should feed `_settle_sweep` the end word that
`chain.py` really emits.
