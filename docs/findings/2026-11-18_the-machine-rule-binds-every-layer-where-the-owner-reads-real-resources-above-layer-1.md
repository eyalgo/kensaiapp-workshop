# Finding — the testing doctrine's machine rule binds every layer, and the owner reads real resources as allowed above layer 1, 2026-11-18

*Found while folding the owner's last answer into tracker18's constraint set, by the Principal
Architect's `product-architecture` run. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/engineering/testing_doctrine.md`, version 2.10.0, in the pinned core this run read:
  - § *A test reads nothing of the machine it runs on*, its opening ("That holds on every layer, in
    every language, in every instance and every product") and its item *The system's own tools*
    ("Instead, the test fakes every process the code starts, the host's tools included");
  - § *A fake is verified against its port's contract*, whose real layer-2 run "starts only a program
    the test wrote or the suite's own interpreter";
  - § *A unit test hands its unit fakes and touches nothing real*, whose third paragraph says "Real
    resources belong to layer 2, Integration, and layer 5, End-to-End", a real process among them.
- The product that meets it: tracker18, `products/tracker18/docs/nfdr.md` § 9, the bullet on
  `tests/integration/test_fresh_clone.py`, and RN-18.

## What is wrong

1. **Two sections of the same file answer differently for a layer-2 test that starts a real
   process.** The unit-test section sends a test that needs "a real process" to layer 2 or layer 5.
   The machine section, which binds every layer, has that test fake every process it starts, the
   host's tools included, and the contract-suite section narrows a real layer-2 run to a program the
   test wrote or the suite's own interpreter.
2. **The owner has ruled on the case, and the ruling matches the first reading.** tracker18's
   fresh-clone test runs the README's commands with the real `git` and `/bin/sh`. Asked whether to
   keep that as an exception to the machine rule, the owner answered on 2026-11-18: "this is not a
   unit test. a test that needs an external resource cannot be a unit test. it can be *integration*
   or higher level in the pyramid, but a test that must use an external resource is not a unit test.
   mocking git isn't the solution." The answer is kept at
   `products/tracker18/docs/trail/architecture/cycle-6.md` § 2.1.
3. **So a product now records as allowed what the rule's text forbids.** tracker18's constraint set
   says the test uses what its layer allows. A reader who opens only the testing doctrine finds the
   opposite, and a reviewer holding a later change to the rule's text would refuse the test.
4. **The same reading bears on the one exception the house already carries.** tracker18's end-to-end
   layer drives the machine's installed browsers as an owner-accepted exception to the machine rule
   (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). On the owner's later reading,
   layer 5 is where real resources belong, and that would be no exception either. tracker18's
   records leave it as an exception, because the later answer did not touch it.

## Why it matters

The machine rule is the one statement of what a test may read and depend on, and every skill that
writes, plans or reviews tests points at it. While its text and the owner's reading disagree, a test
like this one is passed or refused depending on which section a reviewer opens first.

## Not repaired here

The rule is shared core's and the owner's: doctrine is user-owned (`core/roles/CROSS_ROLE.md` § 3).
The likely repair is to say, in § *A test reads nothing of the machine it runs on*, which of its
items bind every layer and which bind layer 1 only, and to bring the contract-suite sentence into
line. That choice is the owner's, and it is made in shared core, in this instance's copy or in the
public KensaiApp it is cloned from. tracker18's records hold the owner's ruling as given until then.
