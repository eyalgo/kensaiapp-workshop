# Change Text — Mark every change of state on the project view live, and time it

**Date:** 2026-12-10
**Category:** feature
**Behaviour:** changing

---

## Text

These are the exact words this change puts on ka-desk's project view. Each string is placed as written,
character for character. Every string has one variable part, `{age}`. It is filled with the age words the
project view already shows beside its other change lines, chosen by the time since ka-desk first showed
the change: `just now` below one minute, then `{n} min ago`, `{n} hr ago`, `1 day ago` and
`{n} days ago`, where `{n}` is a whole number in digits, never rounded up. Each string is a status label,
so it has no final period, and a middle dot with a space on each side sits between its words and the age.

### The mark beside a line that is new on the project view

**A line appeared in *Running now*, *Where the project stands* or *Walked so far*, at any age**

> New · {age}

When the person sees it: a line that the last view did not draw is there now, and the mark says how long
ago ka-desk first showed it. They can read the line as it stands; nothing asks them to act.

### The mark beside a line whose words changed

**A line's words differ from the ones the last view drew there, at any age**

> Updated · {age}

When the person sees it: the line they may have read before now says something else, and the mark says
how long ago ka-desk first showed the new words. They can read the line again; nothing asks them to act.

### The mark beside the header's state words

**The header's state words changed between "Walk running" and "State cannot be shown yet", at any age**

> Updated · {age}

When the person sees it: the project's state at the top of the page now reads differently, and the mark
says how long ago ka-desk first showed it. The window's title keeps its own words and carries no mark.

### The line a part of the project view draws when something in it is no longer there

**A line the last view drew in this part is not in the newer reading, at any age (the same words in
*Running now*, *Where the project stands* and *Walked so far*)**

> Something shown here before is no longer given · {age}

When the person sees it: something they may have read in this part has left it, and ka-desk cannot say
what, because the reading no longer gives it. They can read what the part shows now; nothing asks them to
act.

### The line *Where the project stands* draws when the journey reading is given again

**The journey reading was no longer given and is given again, at any age**

> Station and seed details shown again · {age}

When the person sees it: this part shows what the journey reading says about stations and the seed once
more, whatever that is, including "No station is open." and "No seed is picked." They can read the part
as it stands now.

---

## Wording decisions

- **"New" for a line that appeared.** It is the word the experience document's own example uses for this
  mark ("New · just now", UX-I8). It claims only that the line was not on the last view.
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
- **No string for the states that draw nothing.** While ka-desk can't reach KensaiApp's journey server,
  while a reading is not offered, and on the first view after opening or switching project, no mark and no
  "no longer given" line is drawn (CP-502, CP-506, CP-508, CP-509). Those states need no words from this
  change; the lines the product already draws for them stay.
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
