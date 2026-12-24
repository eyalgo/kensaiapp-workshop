# Change Text — Mark the running step's change in the scene, and the two other readings coming and going

**Date:** 2026-12-23
**Category:** feature
**Behaviour:** changing

---

## Text

These are the exact words this change puts on ka-desk's project view, in the part headed *Running now*.
There are four lines. Each one says that one of the two readings *Running now* draws from is no longer
given, or is given again, by KensaiApp's journey server. Each is placed as written, character for
character.

Every line has one variable part, `{age}`. It counts from the view that first showed that withdrawal or
return, and moves on with later views (CP-576). It is never when the server stopped or started giving the
reading. The age words follow the product's standard, Grammar and mechanics: `just now` below one minute,
then `{n} min ago`, `{n} hr ago`, `1 day ago` and `{n} days ago`. Here `{n}` is a completed whole number
in digits, never rounded up.

Each line is its words, then a middle dot with a space on each side, then the age, with no final period
(CP-578). The words before the middle dot are two parts: a sentence ending in a period, then "ka-desk
first said so". That second part says the age is when ka-desk first said it, so the line never dates the
server's own act.

The scene's moving stone carries no words, so the stone's movement adds no string. Nothing here is
announced to assistive technology (CP-580), so no announcement text is written.

### *Running now*, right after what the change-step reading draws

**The reading of whether a change is in flight is no longer given, at any age**

> Whether a change is in flight is no longer given by KensaiApp's journey server. ka-desk first said so · {age}

When the person sees it: the server has stopped offering the reading that says whether a change is in
flight, so the line above it reads "Whether a change is in flight can't be shown yet." They know why that
part is missing, and that nothing about any change is claimed. The line asks for no action.

**The reading of whether a change is in flight is given again, at any age**

> Whether a change is in flight is given again by KensaiApp's journey server. ka-desk first said so · {age}

When the person sees it: the server offers that reading again, so whatever the reading draws above this
line comes from it again. That may still be "Reading the journey", or "Nothing is running." below. The line
claims nothing is in flight or not. It asks for no action.

### *Running now*, right after what the walk-states reading draws

**The reading of which walks are running is no longer given, at any age**

> Which walks are running is no longer given by KensaiApp's journey server. ka-desk first said so · {age}

When the person sees it: the server has stopped offering the reading that says which walks are running,
so the line above it reads "Which walks are running can't be shown yet." They know why that part is
missing, and that nothing about any walk is claimed. The line asks for no action.

**The reading of which walks are running is given again, at any age**

> Which walks are running is given again by KensaiApp's journey server. ka-desk first said so · {age}

When the person sees it: the server offers that reading again, so whatever the reading draws above this
line comes from it again. The line claims no walk is running or not. It asks for no action.

---

## Wording decisions

- **The subject of each line is the information, in the words *Running now* already uses for it.** The
  part's own lines say "Whether a change is in flight can't be shown yet." and "Which walks are running
  can't be shown yet." Each new line starts with the same clause, so the person matches it to the line
  just above it. Each line names which reading it is about, so the two withdrawals differ, and so do the
  two returns (CP-578). It names no change, step, run, walk, station, seed or file. The plain kinds,
  "change" and "walks", stand inside a clause the product already shows.
- **"No longer given by KensaiApp's journey server", the product's existing phrase.** The standard's term
  for information shown before that is no longer supplied is "no longer given" (CONTENT.md, Terminology).
  The journey reading's own withdrawal line already reads "No longer given by KensaiApp's journey server ·
  {age}". The new withdrawals keep that phrase, so one idea keeps one wording. The phrase claims no cause
  and no outcome, only that the server does not give the reading.
- **"Given again", not "shown again", for a return.** The return line can appear while the reading has
  not answered yet, so *Running now* may still say "Reading the journey" (spec, Locked Answers, Gap 5).
  A line saying the information is shown again would be untrue at that moment, and CP-578 rules it out.
  "Given again" says only that the server offers the reading, which is what ka-desk saw. So the journey
  reading's own return lines, "Station and seed details shown again" and "Stations walked so far shown
  again", are not copied here. They wait for that reading's first answer, and these lines do not.
- **"ka-desk first said so" before the middle dot, on all four lines.** The standard says a mark's age is
  the time since ka-desk first showed the difference, and must be qualified where a bare age would read
  as the event's time (CONTENT.md, Grammar and mechanics; Item updates). A line first drawn after a lost
  server may be older than its age (CP-578). A bare "· 3 min ago" after "is no longer given" would read as
  when the server stopped. "ka-desk first said so · 3 min ago" dates ka-desk's own statement instead. The
  standard's illustrative form, "first shown", could not be used: a return line must hold none of
  "show", "shows" or "shown" (CP-578; design, A1 word tests). "Said" carries the same meaning on all four
  lines, so one qualification is used throughout.
- **The qualification is its own clause, after a full stop.** Joining it to the first sentence ("…, as
  ka-desk first said") made the sentence harder to read and translate. The first part is a whole
  sentence with its period, as body sentences need. The second part is a status label that runs into
  the age, with no final period, as CP-578 and the product's other marks have it.
- **The mark's shape is kept.** The last word before the middle dot is "so". Then come a space, the
  middle dot, a space and the age. That is the word-dot-age shape the product's other marks have, so
  the existing mark checks read these lines the same way.
- **No word of change or completion.** The lines hold none of "new", "updated", "changed", "started",
  "ended", "finished" or "done" (CP-578). "Change" appears only as the product's term for a unit of work,
  inside "Whether a change is in flight", as in the line above it.
- **"KensaiApp's journey server" is not explained again here.** The standard asks for the term to be
  explained at its first use, and the project list's message does that: "the program it reads this
  instance's journeys from". *Running now* already uses the bare term in "can't reach KensaiApp's journey
  server", and these lines follow it.
- **No string for the states that draw nothing.** A reading that was not offered when the project opened,
  and then is, draws no line (CP-574). No new line is drawn while the server is lost (CP-577). Those
  states need no words. A line kept through the same project opened again, or while the server is lost,
  keeps its words and its age (CP-577). So "ka-desk first said so" stays true on those views.
- **The same words whether motion runs or is stopped.** With "Pause motion" on, or with motion reduced by
  macOS, each line appears at rest with the same words (CP-579). The words carry the whole meaning, and the
  rise adds nothing to them.

---

## Findings for the Content Manager

- "ka-desk first said so · {age}" — the standard's only illustrative way to qualify a mark's age is "first
  shown". It states no wording for that qualification on a line that must not say "shown". Meanwhile
  every line uses "ka-desk first said so". It dates ka-desk's own statement, as Grammar and mechanics
  requires, without the word.
