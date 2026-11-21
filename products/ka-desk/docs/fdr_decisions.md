# FDR decisions — ka-desk

This document records each decision a rule in `products/ka-desk/docs/fdr.md` traces to that no
document the Principal PM read states. ka-desk's FDR, its Functional Design Requirements, is the
product's behavioural contract. A rule whose source is one of these entries cites it as
`*(traces to: fdr_decisions.md D-<n>)*`. An entry is never renumbered or removed, because a settled
rule cites it by number.

Every entry below is a call none of the inputs makes, so each is also a choice for the owner to
confirm. The companion `products/ka-desk/docs/fdr_open_issues.md` § 2 holds those choices until the
owner answers them.

---

## D-1 — The header's state words, and which one wins

**Decision.** The header reads "<n> waiting on you" whenever n things wait, with n of 1 or more,
even while a walk runs. When nothing waits, it reads "Walk running" while a walk runs. In every other
case it reads "Resting". The number n equals the number of entries in the project view's first part.

**Basis.** The PRD's UX Notes give the three phrases and no rule for choosing between them. The
waiting reference screen (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html`)
shows a change in flight with the header reading "1 waiting on you". So waiting wins over running,
which this suggests is the look's intent. "Resting" for a project with a seed picked and nothing
running is not shown on any screen. That part is a choice, confirmed through
`products/ka-desk/docs/fdr_open_issues.md` § 2.1.

## D-2 — The order of several things that wait

**Decision.** When several things wait, stopped steps come first, then choices only the owner makes,
then definition documents.

**Basis.** No input orders them. The order follows the order in which the PRD's Core Features lists
the three kinds. It also puts first what blocks a running walk, since a stopped step holds a change
in flight. Confirmed through `products/ka-desk/docs/fdr_open_issues.md` § 2.2.

## D-3 — The role a move names comes from the journey server

**Decision.** The role a move's label names, and the role named after the move, are the roles the
journey server reports for that move.

**Basis.** The PRD says ka-desk holds no second copy of the journey's rules (§ Core Features, Every
journey move from the screen). Which role owns which move is one of those rules. So ka-desk takes the
role from the server, as it takes whether a move can be taken now. The PRD's gate does not list this,
so the server may not give it today. Confirmed through
`products/ka-desk/docs/fdr_open_issues.md` § 2.3.

## D-4 — One press asks for a move, with no confirmation step

**Decision.** One press on an offered move asks for it once, with no confirmation step between.

**Basis.** No input asks for a confirmation step. The PRD says making the next move must feel
effortless (§ UX Notes). It guards a move in two other ways: a move is offered only when the journey
can take it, and it is not offered twice while it is asked for. This is a judgement about what the
owner should risk on a press, so it is a choice. Confirmed through
`products/ka-desk/docs/fdr_open_issues.md` § 2.4.

## D-5 — A move that needs more than a press

**Decision.** Where the journey server says a move needs something from the owner beyond the press,
ka-desk asks the owner for it on the screen before it asks for the move.

**Basis.** The PRD asks for every move a project has, and a move such as dropping a seed takes a
reason. No input says how ka-desk gets it. Taking what the move needs from the server keeps ka-desk
free of a second copy of the journey's rules (PRD § Core Features). Confirmed through
`products/ka-desk/docs/fdr_open_issues.md` § 2.5.

## D-6 — A choice only the owner makes is answered like a question

**Decision.** The owner answers a choice only the owner makes by writing the answer on the screen and
sending it, through the journey server, to the role whose move ended in the choice.

**Basis.** The PRD counts such a choice as waiting on the owner, and its first use case is to answer
what waits. Its feature *Answering in the app* describes only a waiting question. No input says how a
choice is answered. Confirmed through `products/ka-desk/docs/fdr_open_issues.md` § 2.6.

## D-7 — How the long lists are reached by name

**Decision.** The full list of seeds not yet picked, and the full trail, each open in one step from
their part. Each list narrows to the entries whose names hold the text the owner types.

**Basis.** The PRD's bar says every seed and every trail entry "can be found by name" on a project
with 28 seeds and 79 stations in its trail (§ Success Metrics). It does not say how. Scrolling a list
of 79 names meets "reachable" but is a weak reading of "found by name". Confirmed through
`products/ka-desk/docs/fdr_open_issues.md` § 2.7.

## D-8 — The finish line is shown as its statement of done

**Decision.** The project view shows the finish line as its statement of when the product is done.

**Basis.** The PRD says the project view shows the finish line and does not say which part of it. The
reference screens show a short statement and, under it, four named checks. A finish line file is
free prose, and not every one names its checks in a form that can be listed. Confirmed through
`products/ka-desk/docs/fdr_open_issues.md` § 2.8.

## D-9 — The seeds not yet picked are never called "waiting"

**Decision.** The surface never calls the seeds not yet picked "waiting". "Waiting" is used only for
what waits on the owner.

**Basis.** The PRD defines what waits on the owner, and the screen leads with it. The running and
waiting reference screens label the seeds "5 seeds waiting", which gives one word two meanings on one
screen. The PRD wins over a `Source material:` document. Confirmed through
`products/ka-desk/docs/fdr_open_issues.md` § 2.9.

## D-10 — A part the journey server does not give yet

**Decision.** A part or a move the journey server does not give yet keeps its place on the screen and
says it is not available yet. Every other part and move works without it.

**Basis.** The PRD's gate says those parts and moves "are not offered, and the rest of the screen
works without them" (§ Gates & External Dependencies). It does not say whether such a part is hidden
or shown as empty. The PRD's rule that a part with nothing in it keeps its place (§ Core Features)
suggests keeping the place. Confirmed through `products/ka-desk/docs/fdr_open_issues.md` § 2.10.
