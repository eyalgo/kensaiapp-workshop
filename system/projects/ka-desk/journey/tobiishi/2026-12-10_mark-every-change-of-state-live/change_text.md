# Change Text — Mark every change of state on the project view live, and time it

**Date:** 2026-12-10
**Category:** feature
**Behaviour:** changing

---

## Text

These are the exact words this change puts on ka-desk's project view. Each string is placed as written,
character for character, for the person reading the project.

Every string has one variable part, `{age}`. For the new marks and the line for something no longer
there, it counts from when ka-desk first showed that difference (CP-507).
The return line keeps its existing age, counted from the reading's return (CP-511).
The age words follow the product's standard, Grammar and mechanics:
`just now` below one minute, then `{n} min ago`, `{n} hr ago`, `1 day ago` and `{n} days ago`.
Here `{n}` is a completed whole number in digits, never rounded up.
Each string is a status label, so it has no final period.
A middle dot with a space on each side separates the words and the age (CP-510).

For the new marks, the comparison is with the last view that drew the same reading's answer,
including an answer kept while the server was lost (CP-502).
The first answer after starting ka-desk or switching project gets no mark (CP-502, CP-508).
Reopening the same project, or returning to it from another screen, keeps standing marks and their
original ages (CP-508).
A change in another reading keeps those ages too; each mark dates its own difference
(design, Independent lifetimes).

### The mark beside a line that is new on the project view

**A line appeared in *Running now*, *Where the project stands* or *Walked so far*, at any age**

> New · {age}

When the person sees it: a line is new compared with the last view of that reading's answer
(CP-502, CP-503). They can read it; the mark asks for no action.

### The mark beside a line whose words changed

**A line's words differ from the last view of the same reading's answer, at any age**

> Updated · {age}

When the person sees it: a line they may have read before has different words (CP-503).
They can read it again; the mark asks for no action.

### The mark beside the header's state words

**The header's state words changed between "Walk running" and "State cannot be shown yet", at any age**

> Updated · {age}

When the person sees it: the project's state at the top of the page now reads differently, and the mark
says how long ago ka-desk first showed it. The window's title keeps its own words and carries no mark.

### The line a part of the project view draws when something in it is no longer there

**A line drawn from the same reading's earlier answer is no longer there, at any age (the same words in
*Running now*, *Where the project stands* and *Walked so far*)**

> Something shown here before is no longer given · {age}

When the person sees it: something shown in this part is no longer in the reading's answer (CP-504).
The line names nothing that left (CP-506). They can read what the part shows now; the line asks for no action.

### The line *Where the project stands* draws when the journey reading is given again

**The journey reading was no longer given and is given again, at any age**

> Station and seed details shown again · {age}

When the person sees it: this part shows what the journey reading says about stations and the seed once
more, whatever that is, including "No station is open." and "No seed is picked." They can read the part
as it stands now.

---

## Wording decisions

- **"New" for a line that appeared.** It is the word the experience document's own example uses for this
  mark ("New · just now", UX-I8). It claims only that the last view of the same reading's answer
  did not draw the line (CP-502).
- **"Updated", not "Changed", for a line whose words changed and for the header's state words.** In this
  product, "change" is the term for a unit of work carried from specification to merged code, and the
  project view already draws "Change in flight: {change key}". A mark reading "Changed · just now" beside
  that line would use one word for two things. "Updated" says only that the words are different now. It
  claims nothing global, unlike the banned "Everything is up to date".
- **The header's mark uses the same word as a line's changed mark.** The design gives the two separate
  templates. Both say the same thing, that words already shown now read differently, so one concept keeps
  one word.
- **Each mark is one word before the middle dot.** The spec pins the shape as a word, " · ", then the age
  (CP-503, CP-505), and the product's state-and-age lines already read that way ("Old · read at …").
- **The line for something no longer there names nothing and claims no cause.** The readings no longer
  give what left, so the line cannot name it (CP-504, CP-506). It does not say "removed", "deleted" or
  "dropped": each claims an actor or a cause ka-desk did not establish, and "drop" is the product's term
  for taking a change out of work. It does not say "gone", which is the product's term for a walk with no
  live run. "No longer given" is the phrase the product already uses when a whole reading stops being
  given, so the smaller case reads as part of the same family. The subject "Something shown here before"
  keeps it distinct from that whole-reading line.
- **The return line now claims no station and no seed.** The old words, "Open stations and picked seed
  shown again", sat beside "No station is open." and "No seed is picked." and so seemed to say a station
  was open and a seed picked. "Station and seed details" names what the part reports, which includes
  saying there is none. It keeps the words "station" and "seed", has no word beginning "open" or "pick",
  and says nothing could not be shown (CP-511). It keeps "shown again", matching its kept sibling in
  *Walked so far*, "Stations walked so far shown again · {age}".
- **No string for the states that draw nothing.** While the server is lost, the new marks and
  "no longer given" line are not drawn (CP-509).
  While a reading's answer is not drawn, its marks and removal line are not drawn (CP-506).
  The first answer after starting ka-desk or switching project gets none (CP-502, CP-508).
  Those states need no new words from this change.
- **Reopening is distinct from switching project.** Reopening the same project keeps standing marks
  and their original ages; another screen hiding the project view does too (CP-508).
  The state descriptions use the last view of the same reading's answer, so a temporary absence
  cannot make a standing mark read as new (CP-502).
- **Each standing mark keeps its own age.** An update in another reading does not renew or clear it
  (design, Independent lifetimes). The strings stay the same; `just now` describes only the difference
  first shown now (CP-507).
- **The same words whether motion runs or is stopped.** With "Pause motion" on, or with motion reduced by
  macOS, each mark and line shows the same words at rest (CP-513). The words carry the whole meaning, so
  nothing depends on the movement (CP-515).
- **Nothing here is announced.** The marks are read as part of their line and are not added to what is
  announced to assistive technology (CP-514; UX-A9), so no announcement text is written.

---

## Findings for the Content Manager

- "New · {age}", "Updated · {age}" — the standard's message patterns (Error, Empty, Loading, Partial,
  Recovered) have none for a mark that says one item on a screen is new or updated. Its terminology also
  has no word for "an item's words changed", and it reserves "change" for a unit of work. Meanwhile the
  strings use the experience document's own example, "New", and "Updated", to keep "change" for its term.
- "New · {age}", "Updated · {age}", "Something shown here before is no longer given · {age}" — the
  standard does not say what a change mark's age counts from. It keeps a reading's last-read time distinct
  from a run's start time, but says nothing about a mark. A change can happen while ka-desk can't reach
  the journey server and be shown later. Meanwhile the age counts from when ka-desk first showed the
  change (CP-507), and each word claims only what ka-desk saw, never when the thing happened on disk.
