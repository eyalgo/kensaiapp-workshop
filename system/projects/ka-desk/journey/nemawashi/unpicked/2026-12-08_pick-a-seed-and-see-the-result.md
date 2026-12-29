# 根回し Nemawashi seed — ask for a seed pick and see the result

## What it is

After this seed, the owner can ask the PM to pick a seed from the project view that `look-and-read` already opens, and see the picked seed appear only after a later reading from the server establishes it. This is the first request the window makes, so it builds the request-state part (the latch, the acknowledgment and the reconciling read) that the later action seeds extend.

Serves the Way `show-it-real`: the window tells asking for work apart from seeing its result, and claims no result the disk has not shown. Moves toward the PRD bars Moves go through their owner and Never ahead of the disk (`system/projects/ka-desk/finish_line.md`; `products/ka-desk/docs/PRD.md` § Success Metrics).

**Not startable yet.** The owner re-cut the order on 2026-12-08 and `pick-and-see` is now third, behind `look-and-read`, which is delivered, and `install-and-use`. Its entry gate is real server contracts for a role-attributed pick offer, eligibility, admission and request/run reconciliation, and today's server offers none of them (SDD § 6 S-3 *Rests on*, RC-2). Fixtures prove only ka-desk's side. Require the withheld-reply and restart conformance check before the seed's last station. Server work is the development instance's, outside this seed.

## Source

Cut from `products/ka-desk/docs/SDD.md` § 6 S-3, slug `pick-and-see`, with its § 7 edge `depends_on` `look-and-read`, and § 11's row on request observation. Its traces: PRD § Core Features (Every journey move from the screen, Which role ran it), SRS FR-42–FR-49 (seed-pick subset), UXD UX-F4 and UX-S4. This replaces the seed first cut the same day from SDD version 5, when it was the first slice. That version included first use, core finding and settings, which `look-and-read` now carries, so this one drops them.

## Stations — dynamic checklist

Proposed route; the PM re-cuts it when picked.

- [ ] `ask-and-see-the-pick` — on a resting project opened by `look-and-read`, "Next move" offers "Ask the PM to pick" when the server offers it, with its role. One press shows the started mark naming the PM and "just now", and the picked seed shows only after a later reading establishes it. A refusal shows the server's reason without changing the journey.
- [ ] `no-duplicate-no-unobserved-claim` — a withheld reply, a double press, quit and reopen, and a disconnect admit no duplicate and claim no unobserved result, and the unknown-result experience of SDD RN-7 is kept.
- [ ] `proven-against-the-real-server` — the machine bar in SDD S-3 passes, `web/tests/e2e/pick-and-see.spec.ts` exists and collects, a real Mac window completes the pick and its observed result against a prepared project, and server conformance proves duplicate exclusion across restart.

## Relation to existing work

Depends on `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, for the app, the named project and the live reading. The owner signed its station off on 2026-12-26, so that dependency is met.

Refine, 2026-12-29: what still holds this seed is its server gate alone. The journey server's reading tools are still the same three, and none says whether a move can be taken now (`docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md`, item 7 and its check of 2026-12-25).

`ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` does not depend on this seed. Whichever action slice lands first builds the request-state part, and that is the owner's order and not a dependency (SDD § 7).

## Out (later / elsewhere)

First use, core finding, settings and the live reading (`look-and-read`). Launcher control (`run-and-stop`), question answering (`answer-and-follow`), the remaining role moves and owner choices (`advance-journey`), complete list reach (`find-and-copy`), several instances (`switch-and-continue`), installation (`install-and-use`). No direct journey reads or writes, no local eligibility rule, no durable request ledger, and no server implementation.
