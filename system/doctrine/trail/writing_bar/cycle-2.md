# Writing bar open issues — kensaiapp-workshop

> Companion to `system/doctrine/writing_bar.md` — the bar every document authored in this instance is
> held to. The Content Manager settled that bar without stopping to interview you; this file holds
> the calls it made and wants your sign-off on, each with the reason behind it and what moves
> underneath it if you override, plus the few things it genuinely could not settle.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**,
> then re-run `kensaiapp-writing-bar`. It folds your answers in and drops the resolved items. When
> nothing is left open it **deletes this file**: no file = the writing bar is settled.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git refuses to
> remove a file with uncommitted edits in it — so an uncommitted answer stops that run before it can
> commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the Content Manager folds them in, it first copies
> this file whole to `system/doctrine/trail/writing_bar/` — so what you decided, and why, stays
> readable and citable for good.

---

## 1. Open issues

### 1.1 Do the rules after the prose rules also bind the body of a commit message?
- **Why it matters:** Your answer in the first round put commit bodies under "the bar's prose
  rules". In this bar that name is § 1.2, so § 1.2 now binds every commit body made in this
  repository. Three later sections are left unsettled for commits: § 1.3 (what must, may and should
  mean), § 1.4 (how a fact, reasoning and an unconfirmed choice mark themselves) and § 1.5 (what this
  instance's subject adds). § 1.5 holds the two rules closest to a commit's job. Rule 2 says a record
  states a failure plainly. Rule 3 says every pointer leads somewhere a stranger can open. If these
  sections reach commits, a commit body that softens a failure, or names a private source, breaks
  the bar.
- **What was searched:** Your answer in `system/doctrine/trail/writing_bar/cycle-1.md` § 1.1, and
  the commit that recorded it, which also says "the bar's prose rules". Neither names § 1.3, § 1.4 or
  § 1.5, though the question listed § 1.4 and § 1.5 rule 2 by name. Your reason, that a stranger
  reads `git log` as much as any file, would fit all of them. The words you chose name only § 1.2,
  so this run did not extend the reach on its own. Answer "all of §§ 1.2 to 1.5", name the sections
  that reach, or say "§ 1.2 only".
- **Answer:** All of §§ 1.2 to 1.5 bind the body of a commit message. The reason is the same as cycle 1's: a stranger reads `git log` as much as any file. — owner, 2026-11-17
