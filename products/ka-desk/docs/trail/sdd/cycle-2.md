# SDD open issues — ka-desk

Companion to `SDD.md` version 2. Answer inline in the **Keep or re-cut** slot, commit this file, then re-run `product-sdd`. The run preserves the answered file in `docs/trail/sdd/` before folding it. Its removal is the done signal.

The CTO raised these items; the **Seat** field names whose call each is. The current upstream requirements remain binding while these draft decisions await an answer.

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

None.

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

### 3.1 Deliver the useful read-only project view before sending moves

- **Raised by:** CTO
- **Seat:** cpo
- **The cut as drafted:** § 6 has `follow-project`, `make-journey-moves`, `answer-stopped-question`, `find-every-entry` and `install-on-mac`. The first includes normal onboarding, instance/core handling, permitted settings, live observation and usable motion. Full large-list navigation, actions and installation have their own observable bars. Each increment is a development result; the complete PRD release still requires all its bars and external gates.
- **The alternative cut:** Combine observation and journey moves into one `follow-and-act` slice, then deliver `answer-stopped-question`, `find-every-entry` and `install-on-mac`. A person first receives a window that both observes and acts. The combined slice requires the move contract as well as the reading contract before it starts.
- **What changes if it moves:** The first useful increment becomes larger and proves action reconciliation immediately. The three later slices depend on `follow-and-act`; observation no longer has a separate delivery bar. Both cuts keep adapters, settings and motion inside observable work rather than delivering them alone.
- **Why it is yours to call:** The PRD requires the final product to observe and act but does not settle whether a read-only increment is worth delivering first. The draft favors earlier evidence about live reading; the alternative favors a first increment that already removes action-taking from the terminal (PRD § Core Features and § Success Metrics).
- **Keep or re-cut:** re-cut: slice vertically around complete owner workflows; start with one small viewing-and-action loop, then expand. Have the CTO propose the exact cuts. (owner's answer)

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
