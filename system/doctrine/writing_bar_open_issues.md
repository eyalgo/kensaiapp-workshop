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

### 1.1 Does the bar hold the body of a commit message to its prose rules?
- **Why it matters:** The identity says every commit here is written to be read, and a stranger
  following the work reads `git log` as much as any file. If commit bodies are in reach, § 1.2 (the
  prose rules), § 1.4 (how a claim declares its kind) and § 1.5 rule 2 (a record says what happened)
  bind every commit. If they are not, the bar says nothing about the one place this instance's
  history is written.
- **What was searched:** `kensaiapp.md` § What this is about says "every commit is written to be
  read". The authoring prompt's § *What a writing bar reaches, and what it does not* gives what a
  commit message carries to `<CORE>/doctrine/governance/commit_format.md`. It says nothing about how
  a commit body reads. `commit_format.md` owns the subject, the trailers and the git operations, and
  sets no bar for the prose of a body. Nothing on disk settles which way this goes.
- **Answer:** Yes. The body of a commit message is held to the bar's prose rules: this repository is public, and a stranger reads `git log` as much as any file. — owner, 2026-11-17

## 2. Choices to confirm

### 2.1 No sentence runs over 35 words
- **Written into the writing bar:** "**One idea per sentence, and no sentence over 35 words.** The
  count leaves out a quoted string, a path, a command and anything in code formatting. A sentence
  that needs more words is split into two." (§ 1.2, rule 6)
- **Grounds:** The Federal Plain Language Guidelines (Plain Language Action and Information Network,
  United States) and ISO 24495-1:2023 both ask for short sentences. Neither sets a hard limit, so the
  number itself has no ground: it is the Content Manager's call, made to keep the bar coherent. Many files under
  `core/` run longer sentences than this, so the ceiling binds this instance's own documents more
  tightly than the shared rules they sit beside. If you override, name a different number, or say
  "no ceiling" and rule 6 keeps only "one idea per sentence".
- **Confirm or override:** Confirm: 35 words. — owner, 2026-11-17

### 2.2 The domain doctrine adds no wording rule
- **Reason recorded in the writing bar:** `system/doctrine/kensaiapp_doctrine.md` binds no wording
  today, so § 1.5 carries no rule taken from it. The rules in § 1.5 come from the identity and from
  the Ways in `system/michi.md` instead. (§ 2)
- **Confirm or override:** Confirm. The domain doctrine is not authored yet; when it is, the bar is re-run against it. — owner, 2026-11-17

### 2.3 The binding words may belong in every instance's bar
- **Written into the writing bar:** § 1.3 in full: **must**, **never**, **do not** and **only** state
  a requirement; **may** a permission; **should** a recommendation, departed from only with a reason
  given in the same place; **can** and **will** state neither. "These words bind in ordinary lower
  case. Capital letters add nothing to them."
- **Grounds:** The requirement vocabulary of IETF RFC 2119 and RFC 8174, written in plain terms. The
  bar departs from RFC 8174 by binding lower-case words, because the documents here and under
  `core/` already write their requirements that way. Nothing in § 1.3 is particular to this instance,
  so you may want every KensaiApp instance to hold it. This instance keeps it either way; the
  question is only whether to raise it for the shared rules. Answer "confirm: this instance only",
  or "raise it for every instance".
- **Confirm or override:** Confirm: this instance only. — owner, 2026-11-17

### 2.4 The three kinds of claim may belong in every instance's bar
- **Written into the writing bar:** § 1.4 in full: a fact names where it was checked, and carries a
  date where it can change; reasoning names the facts it stands on and marks an inference; a choice
  its owner has not confirmed says so where it appears. "A sentence that is none of the three is not
  written."
- **Grounds:** The writing craft this seat holds. A reader who cannot tell a checked fact from an
  inference is misled without anything false being said, and that holds in any instance. This
  instance keeps the rule either way; the question is only whether to raise it for the shared rules.
  Answer "confirm: this instance only", or "raise it for every instance".
- **Confirm or override:** Confirm: this instance only. — owner, 2026-11-17
