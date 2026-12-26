# Change Text — Keep finished steps as blue stones

**Date:** 2026-12-26
**Category:** feature
**Behaviour:** changing

---

## Text

These are the exact words this change adds to ka-desk's screen. Only one string is new: the state
word beside the line of a step the walk has gone past. Every other line this change shows keeps the
words it has today. That covers the step line `Step: {step name}`, the line under it
`Its place in the chain can't be shown yet.`, the marks `New · {age}` and `Updated · {age}`, and the
line `Something shown here before is no longer given · {age}`.

### The state word beside a finished step's line in *Running now*

The word stands on its own chip inside the step's line, after the line's own words
`Step: {step name}` and before any mark the line carries. It belongs to that one line, and it is not
part of the step's name. It reads the same while motion runs and while it is stopped. It is not
announced.

**A step the walk has gone past (done)**

> done

The word has no variable part, no capital letter and no final period. It is the same on every done
step's line.

When the person sees it: ka-desk saw this step running since the project was opened. A later answer
for the same change then gave another step and none for this one, so the walk went on past it. The
word claims nothing more: not that the step passed or was approved, and not when it ended. The owner
has nothing to do. The scene shows the same step as a blue stone.

**A step that is running, including a step given again after it was done**

No state word. The line shows no chip and no word beside `Step: {step name}`.

When the person sees it: the step is running. Its place under *Running now*, with no `done` beside
it, is what says so. A step that was done and is given again loses its `done` and keeps its place.

---

## Wording decisions

- **The word is `done`, in lower case, and nothing else.** The spec fixes it (its rule CP-684), and
  the standard's terminology names the same term for a kept step the walk went on past
  (the product's content standard, § Terminology, row "Work already recorded as finished"). The
  standard's rule for a kept step bars every stronger word (§ Item updates, *A kept step*). So
  "passed", "approved", "succeeded", "merged", "finished" and "completed" were not used, and nor was
  any time.
- **Lower case, not `Done`. The standard leaves this open, and the choice was safe to make.** The
  standard asks for sentence case on standalone status words (§ Grammar and mechanics). By that rule
  alone, a word on a chip of its own could read `Done`, as the header's chip reads `Old`. Three facts
  point the other way. First, the word reads as part of its line, after the step's name, as the seed
  list's in-line state words do: `{station name} · ticked` and `{station name} · open · not ticked`.
  Second, the experience writes the step words in lower case (the product's experience document,
  UX-F2 step 3), and so do the standard's own rule and the spec. Third, the scenarios QA committed for this
  change look for the word `done` in exactly those characters. Because `Done` would fail them, the
  Developer could not place it, which means it would be deferred, not fixed. The question of the rule
  is raised for the Content Manager below.
- **A running step gets no state word.** The request asks only for `done`. The spec leaves the words
  `running`, `waiting on you` and `not reached` out of scope (its § Out of Scope). The standard says a
  step given again is called running. Its place under *Running now*, with no `done` beside it, already
  says that (the spec's Locked Answers, Gap 9). So no `running` word is added here.
- **No new line for a step that leaves with nothing in its place.** That state already has the line
  `Something shown here before is no longer given · {age}`. It is the standard's words for information
  that is no longer given, and the spec keeps it (CP-673). Writing a second string for the same state
  would give one concept two wordings.
- **No word in the scene.** The scene is hidden from assistive technology and carries no words, so
  the blue stone's word is the `done` on its line (the spec's CP-683). Nothing here is written for the
  scene.
- **Banned-word check run, with no hits.** The one string, `done`, was checked in every inflection
  against the standard's banned and rejected terms (§ Terminology), such as successful, completed,
  deleted, pending, Success! and All clear. It was also checked against the words the kept-step rule
  bars, listed above. The writing bar bans no word that a product shows. The product has no separate
  vocabulary check (searched 2026-12-26: the product's own checks hold only a list of dependency advisories). The word
  tests the design adds will check this string.

---

## Findings for the Content Manager

- **`done`, on its chip beside a step's line in *Running now*.** The missing rule: whether a state
  word drawn on a chip of its own, inside a line and after that line's own words, is a standalone
  status word and takes sentence case. The other reading is that it is an in-line state word and
  stays in lower case, like `ticked` and `open` in the seed list. § Grammar and mechanics asks for
  sentence case on status words but does not say which of the two this is. The header's chip
  (`Old`) and the seed list (`· ticked`) point different ways. Meanwhile, the word is written `done`,
  in lower case, as the spec, the experience and the standard's own kept-step rule write it.
