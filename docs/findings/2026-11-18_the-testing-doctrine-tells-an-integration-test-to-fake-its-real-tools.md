# Finding — the testing doctrine tells an integration test to fake the real tools it exists to use, 2026-11-18

*Found when tracker18's architecture companion handed the same item to the owner five times. A
finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/engineering/testing_doctrine.md`, KensaiApp 0.5.0 as carried at `da7d9b4`:
  - § *A unit test hands its unit fakes and touches nothing real*, line 72;
  - § *A test reads nothing of the machine it runs on*, lines 110 to 112 and the bullet *The system's
    own tools*, lines 128 to 130.

## What is wrong

1. **The two sections contradict each other.** Line 72 says: "Real resources belong to layer 2,
   Integration, and layer 5, End-to-End. A test that needs a real database, a real server, a real
   process or the real clock is written at one of those two layers." The later section says its rule
   "holds on every layer". Its bullet on the system's own tools says: "the test fakes every process
   the code starts, the host's tools included."
2. **Read literally, an integration test may not use a real process.** On every layer, the second
   section forbids the thing the first section sends to layers 2 and 5. A test that needs a real
   `git` or a real shell has no layer where doctrine allows it.
3. **The owner's ruling, 2026-11-18:** "a test that needs an external resource cannot be a unit test.
   it can be *integration* or higher level in the pyramid, but a test that must use an external
   resource is not a unit test. mocking git isn't the solution." Layer 1 alone gets the
   no-real-tools rule. Layers 2 and 5 use the real tools.

## What it cost

tracker18's fresh-clone test acts out the README. It runs `git clone` on the repository on disk and
then the README's commands in `/bin/sh`, and checks that the tracker starts. It is filed under
`tests/integration/`. Following the every-layer rule, the Principal Architect could record it only as
an *exception* to doctrine. Only the owner grants one, so the item went into the architecture
companion (`products/tracker18/docs/architecture_open_issues.md` item 2.1, raised in
`products/tracker18/docs/trail/architecture/self_answer-6.md`). Five owner's-seat rounds handed it
back unanswered (`self_answer-6.md` to `self_answer-11.md`). The companion stood, so the definition
walk could not settle. The build-idea queue's sweep row ended "machinery" on the empty producer run
behind it, and the seed pick and route cut stayed blocked. The owner answered at `587d5c0`.

The same contradiction is behind the layer-5 exception the owner already granted
(`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1), and behind tracker17's QC-47. Every
later product with an integration or end-to-end test that starts a real tool will raise it again.

## Not repaired here

This is the shared core's doctrine, and a change made only in this instance's copy would be
overwritten at the next core update. The fix follows the owner's ruling. Scope the bullet *The system's
own tools*, and the "fakes every process" instruction, to layer 1. State that layers 2 and 5 use
real tools, and fail rather than skip where one is missing. Keep the section's other items, the home
folder, a private project's folder, the repository's history, who runs it, the terminal and the network,
on every layer unless the owner says otherwise. Once doctrine stops calling such a test an exception,
the per-product exceptions it produced (tracker18's layer-5 exception and the item 2.1 answer, tracker17's
QC-47) can be re-read as ordinary layer placement.

Related: `docs/findings/2026-11-17_an-item-left-for-the-owner-still-owes-the-producer-and-the-walk-loops.md`.
That finding's empty-producer "machinery" end happened again tonight on this item (the chain state's
`ended_reason`: "the launched run produced nothing — not evidence this document is settled").
