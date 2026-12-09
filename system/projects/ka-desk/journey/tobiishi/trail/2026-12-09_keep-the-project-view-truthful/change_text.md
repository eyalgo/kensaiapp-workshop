# Change Text — The open project view says only what the journey server gives

**Date:** 2026-12-09
**Category:** bug
**Behaviour:** changing

---

## Text

This file holds the exact words this change puts on the project view. It covers the two parts that
stop showing an earlier journey reading when KensaiApp's journey server no longer gives it, the words
that mark each change, how long ago a change happened, and the line under a step that shares its name.
Every string below is placed exactly as written. A value in braces is filled in when the string is
shown, and the line under the string says what fills it.

### Where the project stands

**While the server is connected but no longer gives the journey reading, in place of the open stations and the seed**

> Which stations are open and which seed is picked can't be shown yet.

When the person sees it: the open stations, their reached-when text, the picked seed, its stations,
their paths and their "Copy path" controls have left the part. This one line takes their place. The
finish line's own line stays below it, as it is.

**Beside the part, after the journey reading stopped being given**

> No longer given by KensaiApp's journey server · {age}

`{age}`: how long ago the reading stopped being given, in the words of § *How long ago a change
happened*, such as `just now` or `4 min ago`.

When the person sees it: the part changed because the server stopped giving this reading, and the
words say when. They stay until the part changes again or the person opens another project.

**Beside the part, after the journey reading is given again and the part shows it**

> Open stations and picked seed shown again · {age}

`{age}`: how long ago the part showed the reading again, in the words of § *How long ago a change
happened*.

When the person sees it: the open stations and the seed are back in the part, and the words say when
they came back. They stay until the part changes again or the person opens another project.

### Walked so far

**While the server is connected but no longer gives the journey reading, in place of the count of stations**

> Stations walked so far can't be shown yet.

When the person sees it: the count of stations has left the part. This line takes its place, above
the two lines on seeds and changes walked so far, which stay as they are.

**Beside the part, after the journey reading stopped being given**

> No longer given by KensaiApp's journey server · {age}

`{age}`: how long ago the reading stopped being given, in the words of § *How long ago a change
happened*.

When the person sees it: the part changed because the server stopped giving this reading, and the
words say when. They stay until the part changes again or the person opens another project.

**Beside the part, after the journey reading is given again and the part shows it**

> Stations walked so far shown again · {age}

`{age}`: how long ago the part showed the reading again, in the words of § *How long ago a change
happened*.

When the person sees it: the count of stations is back in the part, and the words say when it came
back. They stay until the part changes again or the person opens another project.

### How long ago a change happened

These are the words that fill `{age}` in the four strings above. Exactly one of them fills it, chosen
by how much time has passed since the change. A count is a whole number of completed units, never
rounded up.

**Less than 1 minute**

> just now

**From 1 minute up to, but not including, 1 hour**

> {age count} min ago

`{age count}`: the number of completed minutes, from 1 to 59, in digits.

**From 1 hour up to, but not including, 1 day**

> {age count} hr ago

`{age count}`: the number of completed hours, from 1 to 23, in digits.

**From 1 day up to, but not including, 2 days**

> 1 day ago

**2 days or more**

> {age count} days ago

`{age count}`: the number of completed days, 2 or more, in digits.

When the person sees it: beside one of the two parts, after the middle dot. The words update as the
time passes, and that update is not itself a change.

### Running now

**Under a step, when another step the change waits on has the same name**

> Identified as {run name}

`{run name}`: the run name the server gives for that step, exactly as given, even where it holds the
word "run" itself.

When the person sees it: two or more steps share a name, and this line tells them apart by the name
the server gives each one. A step whose name no other step shares has no such line.

**Under every step, where its place among the change's steps can't be shown — unchanged**

> Its place in the chain can't be shown yet.

When the person sees it: the server names the step but not where it sits among the change's steps.
This line keeps the words it has today. This change gives it no new words.

---

## Wording decisions

- **The open-stations line asks "which", not "what".** CP-110 says the line names the open stations
  and the seed. "The open stations and the seed can't be shown yet" would claim that a station is open
  and a seed is picked, and the server has not said so. "Which stations are open and which seed is
  picked" names both and claims neither. The running part made the same choice for "Whether a change
  is in flight" and "Which walks are running" in the earlier change's text.
- **The stations line in *Walked so far* follows its two neighbours.** CP-111 asks the line to say
  that the number of stations walked can't be shown yet. The part's other two lines already read
  "Seeds walked so far can't be shown yet." and "Changes walked so far can't be shown yet." So this
  line reads "Stations walked so far can't be shown yet.", and the three lines read as one pattern.
  It says no "0" and no "Nothing has been walked yet", as CP-111 requires.
- **Neither "can't be shown yet" line carries an old mark, and neither says "no" or "none".** Nothing
  of the earlier reading stays on screen, so "old" would name something not shown. "No station is
  open" would claim an absence the server did not report (`docs/CONTENT.md` § Terminology,
  *cannot be shown yet*).
- **The withdrawal words name the event the product saw, and no cause behind it.** CP-439 asks the
  words to say that the part changed and when. The event ka-desk observed is that KensaiApp's journey
  server stopped giving the reading. ka-desk can't know why, so the words don't guess. Both parts use
  the same string, because one event has one wording.
- **The change words are a state and its age, joined by a middle dot.** `docs/CONTENT.md` § Grammar
  and mechanics allows a middle dot between a state and its age. UXD UX-I8's own examples, "New ·
  just now" and "You started the walk · just now", take the same shape. The words are a status label,
  so they end with no full stop.
- **The return words are short labels that name a kind, not a claim that something exists.**
  `docs/CONTENT.md`'s *Recovered* pattern asks the words to name what is available again. "Open
  stations and picked seed" and "Stations walked so far" name the kinds of information, as the
  product's other labels do. A sentence such as "The open stations and the seed are back" would
  claim a station is open even when none is.
- **The return words say "shown again", not "can be shown again".** The design ends a return when an
  answer lands. That includes an answer that fails its check, after which the part shows the earlier
  reading marked old. "Shown again" is true in both cases. "Can be shown again" would claim the
  current reading is available when it may not be.
- **The return words don't repeat the failure.** They don't say the part couldn't be shown, don't
  apologize, and don't say the whole project is well (`docs/CONTENT.md` § Tone, *Recovery*; CP-439).
- **The ages are CONTENT's own forms.** `docs/CONTENT.md` § Grammar and mechanics fixes "just now"
  below one minute, then completed minutes, hours or days, as in "4 min ago", "2 hr ago" and "3 days
  ago". "min" and "hr" read the same for 1 as for more, so only days need a separate singular, "1 day
  ago". Each form is a whole string, with no "s" added at run time.
- **The line under a same-named step reads "Identified as {run name}".** CONTENT rejects "run" for a
  change's work (§ Terminology, *change*), and CP-116 bars every form of it from the line's own
  words. The line's job is to tell two steps apart, so it says that the step is identified by the
  name that follows. It invents no new term for what the server calls a run. "Instance" was set
  aside, because the product uses it for a KensaiApp folder. "Attempt" was set aside, because it
  suggests a retry the server never reported. The server's value is shown exactly as given, even
  where it holds "run".
- **The place line keeps the word "chain".** The request lets this change settle whether "chain" is
  a word the owner is told. The owner's own product requirements document (`docs/PRD.md`) already
  tells the owner the word. Its vocabulary table defines a change as "One unit of work that a chain
  of steps carries from a spec to merged code" (line 44). UXD UX-S4 and UX-I1 also name "its place in
  the chain". Changing the line would move it away from those two documents. It keeps its words, and
  the missing CONTENT rule is a finding below.

---

## Findings for the Content Manager

- "Its place in the chain can't be shown yet." — `docs/CONTENT.md` § Terminology does not list
  "chain", so it says neither that the owner is told the word nor what it means. `docs/PRD.md` line 44
  and `docs/UXD.md` UX-S4 and UX-I1 already use it for the ordered steps a change passes through.
  Meanwhile the line keeps its words. The earlier change's content step raised the same question.
- "Identified as {run name}" — CONTENT rejects "run" for a change's work, but gives no word for what
  the journey server calls a run: the name that tells apart two steps of the same name. Meanwhile the
  line says the step is "identified as" the server's name, and adds no new term.
- "No longer given by KensaiApp's journey server · {age}" and the two "shown again" labels — UXD
  UX-I8 asks for a word beside every change of state, and CONTENT's *Recovered* pattern covers a
  return. CONTENT has no pattern for the words that mark a reading the server stopped giving.
  Meanwhile the words name the observed event and its age, in the shape of UX-I8's examples.
