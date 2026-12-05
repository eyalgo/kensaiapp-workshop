# SDD open issues — ka-desk

Companion to `SDD.md` version 1. Answer inline in each **Confirm or override** or **Keep or re-cut** slot, commit this file, then re-run `product-sdd`. The run preserves the answered file in `docs/trail/sdd/` before folding it. Its removal is the done signal.

The CTO raised these items; the **Seat** field names whose call each is. The current upstream requirements remain binding while these draft decisions await an answer.

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

### 2.1 Explain an action whose acceptance is still unknown

- **Raised by:** CTO
- **Seat:** cdo
- **Drafted into the SDD:** § 3 and RN-7 keep a submitted action unavailable when its reply is lost and the server cannot yet reconcile it. The screen explains that its result is not yet known, without calling it started, done or refused. It offers no retry that could start duplicate work.
- **Rationale:** SRS FR-44–FR-48 separate acknowledgment, observation and refusal; UXD UX-I2–UX-I3 leave the request-observation gap open. A connection can recover before that specific action has a trustworthy outcome. The draft makes the remaining uncertainty visible without weakening the duplicate guard.
- **If overridden:** The unresolved-request experience in § 3, the observable bar for `make-journey-moves`, and RN-7 change. The server reconciliation requirement and no-duplicate rule stay binding; this is a call about what the owner sees, not permission to retry blindly.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

### 3.1 Deliver the useful read-only project view before sending moves

- **Raised by:** CTO
- **Seat:** cpo
- **The cut as drafted:** § 6 has `follow-project`, `make-journey-moves`, `answer-stopped-question`, `find-every-entry` and `install-on-mac`. The first includes normal onboarding, instance/core handling, permitted settings, live observation and usable motion. Full large-list navigation, actions and installation have their own observable bars. Each increment is a development result; the complete PRD release still requires all its bars and external gates.
- **The alternative cut:** Combine observation and journey moves into one `follow-and-act` slice, then deliver `answer-stopped-question`, `find-every-entry` and `install-on-mac`. A person first receives a window that both observes and acts. The combined slice requires the move contract as well as the reading contract before it starts.
- **What changes if it moves:** The first useful increment becomes larger and proves action reconciliation immediately. The three later slices depend on `follow-and-act`; observation no longer has a separate delivery bar. Both cuts keep adapters, settings and motion inside observable work rather than delivering them alone.
- **Why it is yours to call:** The PRD requires the final product to observe and act but does not settle whether a read-only increment is worth delivering first. The draft favors earlier evidence about live reading; the alternative favors a first increment that already removes action-taking from the terminal (PRD § Core Features and § Success Metrics).
- **Keep or re-cut:** <"keep", or "re-cut: <the shape to take instead>">

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
