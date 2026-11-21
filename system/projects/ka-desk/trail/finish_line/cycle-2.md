# Finish line open issues — ka-desk

> Companion to `finish_line.md`. The CPO declared the finish line non-interactively; this file holds what it
> could not settle from the inputs (the settled PRD and the project card).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**,
> then re-run `project-finish-line`. It folds your answers into the finish line and drops the resolved items.
> When nothing is left open, `project-finish-line` **deletes this file**: no file = the finish line is declared.
>
> **Commit before re-running.** The run that finishes clean removes this file, and git refuses to
> remove a file carrying uncommitted edits — so an uncommitted answer stops that run before it can
> commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies this file
> whole to `trail/finish_line/` — so what you decided, and why, stays readable and citable for good.

---

## 1. Open issues — questions about the terminus with no answer yet

None. Your answer in the project-setup interview settled the terminus: ka-desk is done when you rarely
need a terminal to run KensaiApp (`trail/finish_line/cycle-1.md` § 1.1). What is left is how that is
checked, and each piece is drafted below for you to confirm.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 Done reaches past the PRD as it stands today
- **Drafted into the finish line:** meeting the PRD at version 2 is a step toward done, not done. The
  finish line is checked against the PRD as it stands on the day of the check, and the PRD widens as
  each new part of the bigger app is added.
- **Rationale:** the PRD covers one project's journey and leaves out creating instances and projects, a
  whole-instance view and a way in for an existing app (`products/ka-desk/docs/PRD.md` § Out of Scope).
  While those are left out, you still need a terminal for them, so "rarely" cannot hold on the PRD as it
  stands. Your answer also says the journey is only the first part, and that the product is not defined
  up front (`trail/finish_line/cycle-1.md` § 1.1).
- **If overridden:** if done is meeting today's PRD, the terminus narrows to the journey screen. "Rarely
  need a terminal" would then be read for journey work only, and item 2.4 changes to match.
- **Confirm or override:** confirm, with two additions. The real reason the PRD at version 2 falls short is the terminal work it leaves even inside its own scope, not mainly what it leaves out. Making new projects and instances is something you do rarely anyway (PRD § Target Users), so leaving it out does not on its own stop "rarely" from holding. What does is that answering a document's open questions is still done in a file and committed in a terminal (the PRD shows that file's path and takes no answers for it), and that the moves the journey server cannot give yet are made in a terminal until it gives them (PRD § Gates & External Dependencies). The second addition: "the PRD as it stands on the day of the check" means the PRD on the day the four weeks start, the same day item 2.3 names. A PRD revised during the four weeks counts from the next four weeks on. (Reasoning: `trail/finish_line/self_answer-1.md` § 2.1.)

### 2.2 "Rarely" means at most four times in four weeks
- **Drafted into the finish line:** for four weeks in a row of ordinary work on your active projects, you
  note each time you need a terminal to run KensaiApp, and what for. The bar passes at no more than four
  such times in the four weeks, which is about once a week.
- **Rationale:** "rarely" needs a number, or two readers will judge the same four weeks differently. The
  four-week window and the noting come from the PRD's own bar, *Used instead of the panel and terminal*
  (`products/ka-desk/docs/PRD.md` § Success Metrics). That bar notes every time you leave ka-desk, so a
  missed bar says what was missing. Once a week is the CPO's call, not yours yet.
- **If overridden:** only the number or the window changes, or the bar becomes your own judgement of the
  notes. The terminus stays the same.
- **Confirm or override:** confirm, with two additions. One time is one sitting: a single terminal or coding-agent session counts once, however many things you do in it, and the note says each thing it was for. And the four weeks are four weeks of ordinary work: a week in which you do no work on your active projects does not count toward them, so the window runs on until it holds four that do. One list of notes serves this bar and the PRD's *Used instead of the panel and terminal* bar together, since every time you leave ka-desk for a journey is also a time you need a terminal. (Reasoning: `trail/finish_line/self_answer-1.md` § 2.2.)

### 2.3 The PRD's bars must also hold over the same four weeks
- **Drafted into the finish line:** done also needs every bar in the PRD's § Success Metrics to pass, as
  the PRD stands on the day the four weeks start.
- **Rationale:** a ka-desk you use instead of the terminal could still bury what waits on you, show a move
  as done before the disk does, or not match the approved look. Your answer in the PRD's interview named
  those bars as how you know it works (`products/ka-desk/docs/trail/prd/cycle-1.md` § 1.6), so the draft
  keeps them in done.
- **If overridden:** done is the terminal bar alone, and the PRD's bars stay a measure of each release
  rather than a part of done.
- **Confirm or override:** override: every bar in the PRD's § Success Metrics holds over the same four weeks, as the PRD stands on the day they start, except *Used instead of the panel and terminal*. That one asks for no terminal at all for a journey, and done is your own word, "rarely" (`trail/finish_line/cycle-1.md` § 1.1). Kept inside done, it would make done stricter than you said, and stricter again as each new part adds its own bar of that kind. Bar 1 of the finish line takes its place: a journey move or view made in a terminal is one of the times bar 1 counts. The PRD keeps that bar as its own measure of each release. The design bar is your sign-off on the app as it stands on the day the four weeks start. (Reasoning: `trail/finish_line/self_answer-1.md` § 2.3.)

### 2.4 What counts as needing a terminal
- **Drafted into the finish line:** it counts when you type a command or open a coding-agent session to do
  KensaiApp's own work on a project: starting a launcher or a skill, making a journey move, reading where a
  journey stands, or committing an answered open-issues file. Three things do not count: the one command
  that starts ka-desk, work on KensaiApp's own shared rules and tools, and work on a product's own code you
  do by hand.
- **Rationale:** the PRD starts ka-desk with one command from a terminal
  (`products/ka-desk/docs/PRD.md` § UX Notes, *The path end to end*), so counting it would fail the bar
  every day. Building KensaiApp itself is not running it. Committing an answered open-issues file counts
  because today it is done in a terminal, and the PRD shows that file's path rather than taking the
  answers (§ Core Features, *What waits on the owner*). So the bar can pass only once a later part of
  ka-desk covers it.
- **If overridden:** the list of what counts changes, and with it how much ka-desk must grow before the
  bar can pass. If committing answers does not count, the bar is closer than this draft makes it.
- **Confirm or override:** confirm, with three cases named. A terminal you open because ka-desk or the journey server failed counts too: it is a time you needed one. A session you open to work a definition document with a role, such as the FDR with the CPO and the CTO, which is how you said this project will be built, counts as well, so those sessions must also be rare for done to hold. Opening, in an editor, a file whose path ka-desk gave you does not count: the PRD sends you to the file by design, because ka-desk is not a document reader. (Reasoning: `trail/finish_line/self_answer-1.md` § 2.4.)

### 2.5 "It is never finished" read as a terminus that can be reached
- **Drafted into the finish line:** the bigger app has no fixed list of parts, and parts are added one at a
  time. The terminus is a condition, not a list, so it can be reached. After that, a re-check of the bars is
  upkeep, and a new part you want is a PRD revision that reopens the finish line only if it changes the
  terminus.
- **Rationale:** your answer says both "it is never finished" and when you will know it is finished
  (`trail/finish_line/cycle-1.md` § 1.1). Reading the first as "never fully specified" lets both stand. A
  finish line that could never be reached would leave the project with no terminus at all.
- **If overridden:** if you mean the project never closes, the finish line becomes a standing bar that is
  checked and kept rather than reached. The terminus sentence would then say so, and the upkeep sentence
  goes.
- **Confirm or override:** confirm, with two additions. The projects you pointed at in KensaiApp's development instance read the same way: each states a bar that can be met, and says that once it is met the product settles and what comes after "lands as its own journey". So reaching done does not close ka-desk. A part you want afterwards is walked here as a journey of its own, after its PRD revision, and the finish line stays reached unless that part changes the terminus. And a re-check that later fails, because something new sends you back to the terminal, is a correction owed under upkeep, not a reopened finish line. (Reasoning: `trail/finish_line/self_answer-1.md` § 2.5.)
