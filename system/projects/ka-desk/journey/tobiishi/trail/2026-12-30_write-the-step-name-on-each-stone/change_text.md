# Change Text — Write the step name on each stone

**Date:** 2026-12-30
**Category:** feature
**Behaviour:** changing

---

## Text

These are the exact words this change adds to ka-desk's project screen. There are two places. The
first is the words drawn on each stone of the scene behind the panels. The second is one more case of
a line that *Running now* already shows. Every other word on the screen keeps what it reads today.
That includes the panel's `Step: {step name}`, `done`, `Its place in the chain can't be shown yet.`,
and a gate's name on its plate.

Most of a stone's words are not written out here one by one. They are made from the step's name as
the journey server gives it, by one rule, so that a step ka-desk has never seen gets words too. The
change's spec states that rule (its rules CP-700 to CP-702). This file gives the strings around it
and the values every placement must produce.

### The words on each stone of the project screen's scene

The words stand on their own stone, on one line, and nothing else is drawn with them. They have no
prefix such as `Step:`, no state word, no mark and no final period. The stone's colour says whether
the step is done or running, and the words stay the same through every motion, a pause, macOS
reduced motion and an old reading. The scene is hidden from assistive technology, so the words are
never announced.

**A stone of any step other than `audit`, done or running**

> {step words}

`{step words}` is the step's name as the server gives it, with each hyphen made one space and the
first character of every word made a capital. Nothing else in the name changes. Two running stones
of the same step carry the same words. These values must come out exactly as written:

| The step's name as given | The words on its stone |
|---|---|
| `specs` | `Specs` |
| `spec-review` | `Spec Review` |
| `spec-fold` | `Spec Fold` |
| `red-behaviour` | `Red Behaviour` |
| `design` | `Design` |
| `plan` | `Plan` |
| `content` | `Content` |
| `implementation` | `Implementation` |
| `changelog` | `Changelog` |
| `code-integrity` | `Code Integrity` |
| `code-quality` | `Code Quality` |
| `security` | `Security` |
| `spec-reVIEW` | `Spec ReVIEW` |
| `x_y` | `X_y` |
| `<b>x</b>` | `<b>x</b>`, shown as those characters, with no element added |

When the person sees it: they can read which step each stone stands for without the panel. There is
nothing they must do. The panel's `Step: {step name}` line says the same fact in the name as given.

**A stone whose name would leave nothing to read**

> {step name}

`{step name}` is the name exactly as the server gives it. This holds when the rule above would leave
nothing, or only spaces, such as for an empty name or `---`.

When the person sees it: the stone shows what the server gave, so it is never blank.

**A running audit whose run names the step it audits**

> {audited step words} Audit

This is the case of a running stone of the step `audit` whose run starts `audit-development-`.
`{audited step words}` is the part of the run after `audit-development-`, put through the same rule
as `{step words}`. This case holds only when that part's words hold more than spaces. A space and the word `Audit` follow it, with a capital A.
These values must come out exactly as written:

| The run as given | The words on its stone |
|---|---|
| `audit-development-specs` | `Specs Audit` |
| `audit-development-design` | `Design Audit` |
| `audit-development-plan` | `Plan Audit` |
| `audit-development-content` | `Content Audit` |
| `audit-development-implementation` | `Implementation Audit` |
| `audit-development-code-integrity` | `Code Integrity Audit` |

The words are the same when one audit runs and when several do.

When the person sees it: they can tell the audits apart, and each stone names only the audit its own
run names.

**A running audit whose run has another form**

> {run words}

`{run words}` is the whole run put through the same rule as `{step words}`. So `audit-other-thing`
reads `Audit Other Thing`. A run of `audit-development-` with nothing after it, or only hyphens after
it, names no step. So it falls to this case and reads as `Audit Development`, each hyphen left as a
space.

When the person sees it: the stone shows what the run says and does not guess which audit it is.

**A running audit with no readable run, and a done audit**

> Audit

A run is not readable when the server gives none, or when the rule would leave nothing but spaces. A
done audit is one stone with no run. When an audit becomes done, its stone's words change from, for
example, `Design Audit` to `Audit`. These are the only stone words that change when a step becomes
done.

When the person sees it: they know an audit stands here. ka-desk claims nothing about which one,
because the journey server gave no run that says so.

**A gate or a post**

No new words. A gate keeps its name on its plate, exactly as today. A post carries no words.

### The run line under a running audit in *Running now*

This is the line the panel already shows under a step's line when that step has several runs. This
change shows it under a running audit's line also when the audit runs alone.

**A running audit, alone or with others, whose run is given**

> Identified as {run name}

`{run name}` is the run exactly as the server gives it, in any form, with no capitals added and no
hyphens removed. For example: `Identified as audit-development-design`. The string is the one the
panel uses today, unchanged.

When the person sees it: the panel names the same audit the stone names, in the run's own name. There
is nothing they must do.

**A running audit alone, with no run given**

No line. The panel shows the step's line, `Step: audit`, and the line under it, as today.

When the person sees it: neither the panel nor the stone names an audit the server did not name.

**A done audit**

No line. A done step shows its `done` word and no run, as today.

---

## Wording decisions

- **The audit's words are one whole string with its variable part marked, `{audited step words} Audit`.**
  The request names the word "Audit" placed after the step's words. The standard asks for a whole
  message, never pieces joined at runtime (the product's content standard, § Localization). So the
  space and the word are written as a single string with one placeholder. Each case where the word
  stands alone is its own string, `Audit`.
- **The words on a stone carry nothing but the step's own words.** Nothing in the request asks for a
  prefix, a state word or punctuation, and the standard bars a final period on a standalone label
  (§ Grammar and mechanics). Leaving out `Step:` keeps each stone's words as short as they can be,
  and the spec asks that every stone's words be read whole.
- **No state word on a stone.** The standard requires words for every state that colour shows
  (§ Accessibility of text). The panel already gives them: a done step's `done`, and a running step's
  place under *Running now* with no `done`. So the colour of a stone repeats a fact the panel says in
  words, and nothing more is added to the stone.
- **Two edge values pinned as examples: `Code Integrity Audit`, and `<b>x</b>` shown as characters.**
  Neither is in the request's list. The first shows that the rule applies to a step name with a hyphen
  inside an audit's run. The second shows the request's item 9, markup shown as plain text, as a
  value a test can check.
- **A lone audit with no run given gets no new line.** The request asks the panel to name the run.
  When the server gives none, a line would have to invent one, and the standard bars that (§ Voice:
  "write the smallest true statement"). The stone reads `Audit` in the same case, so the two agree.
- **The run line keeps the run exactly as given.** The request keeps every step word outside the scene
  as given (its section *Two documents change with it*). So `Identified as {run name}` is reused
  unchanged, and the plain form appears only on the stones.
- **The words follow an exception the standard does not yet state.** Capitals on every word, and a
  name not shown as given, break two rules of the content standard as it reads today (§ Grammar and
  mechanics). The owner asked for both on 2026-12-30: "Capitalize, remove hyphens" and "Spec Review ,
  Not Spec review". The spec's CP-714 adds the exception to the standard within this change. The
  strings are written to that exception, and the rule's own wording is left for the Content Manager
  below.
- **Banned-word check run, with no hits.** The authored words, `Audit`, `Identified as` and the
  stone examples, were checked in every inflection against the standard's banned and rejected terms
  (§ Terminology and the banned-word table). The writing bar bans no word a product shows (its § 1.5,
  rule 1). The product has no general check of its vocabulary. Its tests check banned words on the
  header's state and the window title only (searched 2026-12-30). The values on a stone come from the
  server's names, which the standard keeps out of the banned-word table's reach.

---

## Findings for the Content Manager

- **Every stone's words, such as `Spec Review` and `Design Audit`.** The missing rule: the standard
  asks for sentence case on authored labels. It keeps every name a project supplies as given
  (§ Grammar and mechanics, and the line above the banned-word table). It has no rule for a label
  made from a supplied name by changing its letters. The owner asked for capitals on every word on
  2026-12-30. This change's spec (CP-714) has the Developer write a one-line exception into the
  standard in the same change. So the exception's wording reaches the standard from the change, not
  from this seat. The strings here are written to that exception. The Content Manager should read the
  exception as it lands and fold it into the standard's own notes and trail.
- **`{audited step words} Audit`.** The missing rule: the standard allows a placeholder for a name,
  and keeps a name in its own clause when English around it would alter it (§ Localization). It does
  not say whether a word may follow a transformed name inside one label. Meanwhile the string is one
  whole label with one described placeholder, as the spec's examples write it.
