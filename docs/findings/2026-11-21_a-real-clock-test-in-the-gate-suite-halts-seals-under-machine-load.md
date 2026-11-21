# Finding — a real-clock test in the gate suite halts seals under machine load, 2026-11-21

*Found while tracker18's `2026-11-20_browser-images` change halted at the seal three times on
2026-11-20. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/engineering/testing_doctrine.md` § *Real resources belong to layer 2, Integration, and
  layer 5, End-to-End*: "A test that needs … the real clock is written at one of those two layers".
  Neither that file nor `testing_python.md` says anything more about how such a test may depend on
  time.
- The seal (`skills/pm/.claude/skills/tobiishi-seal/SKILL.md`), which runs the card's `Test command:`
  on the owner's Mac, reads no machine load, and doesn't retry.

## What is wrong

1. **Nothing stops a speed bar or a fixed deadline from entering the gate suite.** tracker18's suite
   held its own timed run (every action under 1 second at 1,000 tasks of 20 comments), although its
   NFDR gates that measurement once, at implementation. It also held a fresh-clone check that gives
   a stand-in tracker 4 seconds to clone and start. The specs, the code review, the security review
   and five audits all passed them, because no rule names the case.
2. **The gate runs where KensaiApp itself makes the load.** The suite runs on the owner's Mac, and
   KensaiApp's development instance walked two or three changes there at the same time, each
   running its own suite. The load average sat between 40 and 115. tracker18's suite took 41 to
   42 minutes against 8 on a quiet machine.
3. **So a finished change halts with nothing wrong in its code.** The three seal runs failed 6, 1
   and 4 tests, all timing tests. Every earlier step had passed, and so had all 17 Behave scenarios.

## Why it matters

Any product whose suite holds a wall-clock bar halts at the seal whenever the machine is busy, and
on a machine KensaiApp shares with its own walks, the machine is usually busy. Retrying doesn't help,
because the load is back before the suite ends.

## Not repaired here

The machinery owner's call. Some ways to repair it:
- the testing rule could say that a gate-suite test asserts no speed and no deadline tighter than
  load allows, and that a speed measurement runs where its record gates it;
- code review could flag a wall-clock assertion in the suite;
- the seal could read the load before it runs and wait, or say that load is the likely cause.

For tracker18, the owner ruled on 2026-11-21 that the timed run leaves the suite (architecture
companion item 3.1). The fresh-clone check's 4-second deadline is not yet raised.
