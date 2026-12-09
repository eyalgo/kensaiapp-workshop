# Change Text — ka-desk opens a project the owner names and keeps reading it live

**Date:** 2026-12-09
**Category:** feature
**Behaviour:** changing

This file holds the exact words this change puts in front of the owner, one string per state. The
developer places each string as written and chooses no word. The words follow the product's
`products/ka-desk/docs/CONTENT.md`. Every string the first change wrote stays as it is, and this file
repeats none of them.

Four conventions hold for every string below:

- Text in braces is a value filled in when the string is shown. The line under the string says what
  it is. A value the journey server gives is shown exactly as it gives it, with nothing added, cut or
  changed.
- `{time read}` is the time of day a reading was made, as this Mac shows a time of day, such as
  `14:05`. It is never `just now`, and it is never left empty.
- `…`, `·` and `—` are the single characters U+2026, U+00B7 and U+2014. `'` and `"` are the plain
  typewriter apostrophe and quotation mark.
- A string with no final full stop has none on screen, and a string that ends in one keeps it.

---

## Text

### The project list's "Project name" field

**The field's visible label, under every instance that shows the field**

> Project name

When the person sees it: under an instance that is not marked "Missing" and has a KensaiApp. The field is empty, and focus is in it when no project is open.

**The field's name for a screen reader, while two or more instances are listed**

> Project name for {instance name}

`{instance name}`: the instance on that row, the last part of its folder's path.

When the person hears it: several rows have a "Project name" field, so the name says which instance this one belongs to. The visible label stays "Project name". While one instance is listed, the field's name is "Project name" alone.

### The project list's "Open the project" control

**The control's visible label**

> Open the project

When the person sees it: beside the field. It is offered once the field holds a character other than a space, and while the journey server can read a project.

**The control's name for a screen reader, while two or more instances are listed**

> Open the project for {instance name}

`{instance name}`: the instance on that row, the last part of its folder's path.

When the person hears it: several rows have this control, so the name says which instance it opens a project in. The visible label stays "Open the project". While one instance is listed, the control's name is "Open the project" alone.

### The lines under each instance

**While a named project is being read, after "Open the project" or Enter, or when ka-desk reopens the last project**

> Reading the journey of "{project name}"

`{project name}`: the name being read, exactly as typed, or exactly as the setting holds it when ka-desk reopens the last project.

When the person sees it: ka-desk has asked KensaiApp for that project and has no answer yet. The list stays open.

**While ka-desk can't reach the instance's journey server, so "Open the project" is withdrawn**

> ka-desk can't reach KensaiApp's journey server, the program it reads this instance's journeys from. You can open a project once it answers.

When the person sees it: whatever is typed in the field stays. "Remove from the list" stays offered. ka-desk keeps trying, and the control returns on its own when the server answers.

**While the instance's journey server doesn't offer to read a project, so "Open the project" is withdrawn**

> This instance's KensaiApp can't read a project yet.

When the person sees it: the server answers, but not with the reading ka-desk opens a project from. Whatever is typed in the field stays, and "Remove from the list" stays offered.

**When the journey server refuses the named project**

> KensaiApp's journey server refused to read "{project name}". It answered: {reason}

`{project name}`: the name that was refused, exactly as typed, or exactly as the setting holds it when ka-desk reopened the last project.

`{reason}`: the server's refusal, every character exactly as the server gave it, drawn as text only. Nothing follows it.

When the person sees it: no project opened, and the instance is not marked "Missing". The typed name stays in the field with focus in it. On reopening, the field is empty, so this line is the only place the name shows. The whole line is announced to a screen reader. It shows until the next opening under this instance, or until the list closes.

**When ka-desk can't use KensaiApp's answer to an opening**

> ka-desk couldn't use KensaiApp's answer for "{project name}".

`{project name}`: the name that was asked for, exactly as typed, or exactly as the setting holds it when ka-desk reopened the last project.

When the person sees it: the answer came back in a form ka-desk could not check, so no project opened. The typed name stays in the field with focus in it.

**Above the empty field, while a project is open, when the list opens over the project view**

> "{project name}" is open now.

`{project name}`: the project open now, exactly as typed when it was opened.

When the person sees it: the list was opened from the header. Focus is on this line. This is the whole line, and nothing else is drawn beside it.

### The project view's five parts and every line in them

**The five parts' headings, in this order**

> What waits on you

> Running now

> Where the project stands

> Seeds not yet picked

> Walked so far

When the person sees them: always, on the project view. No part is ever hidden in this change.

**The mark on a line that keeps an earlier reading, after a lost server or an answer ka-desk couldn't use**

> Old · read at {time read}

`{time read}`: the time of day the reading on that line was made.

When the person sees it: the line still shows the last reading ka-desk could use, and this mark says how far back it is. It goes when a new reading for that line arrives.

#### What waits on you

**The line that leads the part, always in this change**

> Nothing waits on you that ka-desk can show.

When the person sees it: the journey server gives no kind of waiting item yet, so ka-desk can't say that nothing waits. The four lines below it name what it can't show.

**The four lines under it, in this order**

> Stopped questions can't be shown yet.

> Walks KensaiApp reports as gone can't be shown yet.

> Choices only you can make can't be shown yet.

> Open questions in the product documents can't be shown yet.

When the person sees them: always, under the leading line. None of them is a waiting item, and none is counted.

#### Running now

**Before both of this part's readings have answered**

> Reading the journey

When the person sees it: the project has just opened, and ka-desk has not yet heard what is running.

**A change in flight, named by its key**

> Change in flight: {change key}

`{change key}`: the change's key, exactly as the server gives it.

When the person sees it: the change's state file holds a change with no end that waits on at least one step.

**A change in flight whose key the server doesn't give**

> A change is in flight, but its name can't be shown.

When the person sees it: the state file holds a running change but records no key for it.

**Each step the change waits on, under the change, in the server's order**

> Step: {step name}

`{step name}`: the step's name, exactly as the server gives it.

When the person sees it: under the change in flight, one line per step.

**Under a step, when another step has the same name**

> Run: {run name}

`{run name}`: the run the server gives for that step, exactly as given.

When the person sees it: two or more steps share a name, so each one's run tells them apart.

**Under every step**

> Its place in the chain can't be shown yet.

When the person sees it: the server names the step but not where it sits in the change's chain of steps.

**Each walk that reads as running, one line per walk, in the server's order**

> The walk is running.

> The change is running.

> The owed moves are running.

> Writing the product documents is running.

When the person sees them: that walk's state file holds a walk of its kind with no end. Each line is the one for that walk's kind.

**Under the owed moves, one line for each row they wait on**

> Owed move {row number}: {move}

`{row number}`: the row's number, exactly as the server gives it.

`{move}`: the move the row records, exactly as the server gives it.

When the person sees it: the owed moves are running and wait on that row.

**Under the owed moves, for a row that records no move**

> Owed move {row number}

`{row number}`: the row's number, exactly as the server gives it.

When the person sees it: the row records no move, so only its number is shown.

**Under writing the product documents, when the server names a document**

> Document: {document}

`{document}`: the document the server names for this walk, exactly as given.

When the person sees it: writing the product documents is running.

**Under a running walk that has no step under way**

> No step is under way.

When the person sees it: the walk has no end, and it waits on no step.

**When the change's state can't be shown, before its state file's path**

> The change's state can't be shown from this file:

When the person sees it: the change's state file can't be read, or holds something other than a change. Its path follows with "Copy path". The same line serves whether the change step reading or the walks reading found it.

**When a walk's state can't be shown, before its state file's path, one line for that walk's kind**

> The walk's state can't be shown from this file:

> The owed moves' state can't be shown from this file:

> The state of writing the product documents can't be shown from this file:

When the person sees it: that walk's state file can't be read, or holds something other than a walk of its kind. Its path follows with "Copy path". The change walk uses the change's line above.

**When nothing is running**

> Nothing is running.

When the person sees it: both readings answered, ka-desk could use both, and neither shows a change in flight, a running walk or a state that can't be shown.

**When the server doesn't offer the change step reading, or ka-desk couldn't use its answer and has no earlier one**

> Whether a change is in flight can't be shown yet.

When the person sees it: in place of the change's lines. ka-desk does not know whether a change is in flight.

**When the server doesn't offer the walks reading, or ka-desk couldn't use its answer and has no earlier one**

> Which walks are running can't be shown yet.

When the person sees it: in place of the walks' lines. ka-desk does not know which walks run.

**When ka-desk can't reach the journey server and never had the change step reading**

> Whether a change is in flight can't be shown, because ka-desk can't reach KensaiApp's journey server.

When the person sees it: in place of the change's lines, while the line under the header says the server can't be reached.

**When ka-desk can't reach the journey server and never had the walks reading**

> Which walks are running can't be shown, because ka-desk can't reach KensaiApp's journey server.

When the person sees it: in place of the walks' lines, while the line under the header says the server can't be reached.

#### Where the project stands

**Each open station, in the server's order, with its path and "Copy path"**

> Open station: {station name}

`{station name}`: the station's name, exactly as the server gives it.

When the person sees it: the project has this station open. Its path follows on the same line with "Copy path".

**Under an open station, when it says when it is reached**

> Reached when: {reached-when text}

`{reached-when text}`: the station's reached-when text, every character exactly as the server gives it, never cut short.

When the person sees it: under its station.

**Under an open station that doesn't say when it is reached**

> This station doesn't say when it's reached.

When the person sees it: the station's file has no reached-when section.

**When no station is open**

> No station is open.

When the person sees it: the server gives no open station.

**The picked seed, with its path and "Copy path"**

> Picked seed: {seed file name}

`{seed file name}`: the last part of the seed's path, exactly as the server gives it, with nothing removed.

When the person sees it: a seed is picked. Its path follows on the same line with "Copy path", and its stations follow.

**A picked seed whose path the server doesn't give**

> A seed is picked, but its name can't be shown.

When the person sees it: the server says a seed is picked and gives no path for it. Its stations still follow, and no "Copy path" is shown.

**Each of the seed's stations, in the server's order, one of these four lines**

> {station name} · ticked

> {station name} · not ticked

> {station name} · open · ticked

> {station name} · open · not ticked

`{station name}`: the station's name, exactly as the server gives it.

When the person sees it: under the picked seed. A line with "open" is the one whose path is an open station's path in the same reading. No other line says "open".

**The count of the seed's ticked stations, after its stations**

> {ticked count} of {station count} stations ticked

> {ticked count} of 1 station ticked

`{ticked count}`: how many of the seed's stations the server gives as ticked, in digits, zero included.

`{station count}`: how many stations the server gives for the seed, in digits. The second line is used when the seed has one station.

When the person sees it: under the picked seed's stations, whenever the seed has at least one station.

**A picked seed with no stations**

> This seed lists no stations.

When the person sees it: the server gives a picked seed with an empty list of stations. No count is shown.

**When no seed is picked**

> No seed is picked.

When the person sees it: the server says no seed is picked.

**The finish line's place, always in this change**

> The finish line can't be shown yet.

When the person sees it: after the stations and the seed. The server doesn't give the finish line.

#### Seeds not yet picked

**The part's one line, always in this change**

> The seeds not yet picked can't be shown yet.

When the person sees it: the server doesn't give them, so ka-desk never says there are none.

#### Walked so far

**The count of the trail's stations**

> {trail count} stations

> 1 station

`{trail count}`: how many trail entries the server gives, in digits, zero included. The second line is used when there is one.

When the person sees it: always, first in the part. A count of 0 reads "0 stations".

**The two lines beside the count, always in this change**

> Seeds walked so far can't be shown yet.

> Changes walked so far can't be shown yet.

When the person sees them: always, after the count. The server gives only the trail's stations.

### The header's project state and its "old" mark

**The state, when a walk is running**

> Walk running

When the person sees it: the latest walks reading ka-desk could use shows at least one walk running.

**The state, in every other case**

> State cannot be shown yet

When the person sees it: no walk reads as running, or the walks reading has not answered, or the server doesn't offer it. ka-desk can't tell what waits on you, so it never says "Resting".

**The mark after the state while the reading is old**

> Old

When the person sees it: ka-desk can't reach the journey server, and the state keeps its last words. The mark goes when a new reading arrives.

### The line under the header when the journey server can't be reached, and "Reading again"

**While ka-desk can't reach the journey server of the open project's instance**

> ka-desk can't reach KensaiApp's journey server, the program it reads this instance's journeys from. This screen was last read at {time read}.

`{time read}`: the time of day of the latest reading ka-desk could use for this project.

When the person sees it: the parts keep their last reading, each marked old. Copying a path and opening the project list still work. The line is announced to a screen reader when it appears.

**In the same place, when the journey server answers again**

> Reading again

When the person sees it: the first usable answer after the loss has arrived, and the old marks it replaces are gone. It is announced to a screen reader, and it shows for a few seconds.

### The window's title on the project view

**While a walk is running**

> {project name} — Walk running

**In every other case**

> {project name} — State cannot be shown yet

**While a walk is running and the reading is old**

> {project name} — Walk running · Old

**In every other case, while the reading is old**

> {project name} — State cannot be shown yet · Old

`{project name}`: the open project, exactly as typed when it was opened.

When the person sees it: the title takes the header's state words and its mark. It stays the same while the project list is open over the project view. While the project list is the body, the first change's title "Project list" stands.

---

## Wording decisions

- **The parts' headings use the UXD's and CONTENT's names, not the spec's descriptions.** The spec
  calls the fourth and fifth parts "what comes next" and "what was walked". CONTENT fixes "Seeds not
  yet picked" for the candidate list and "Walked so far" as the trail's established heading. The UXD
  names the second part "Running now". The first and third headings were already the same in all
  three.
- **Body sentences say "can't be shown yet", while the header keeps "State cannot be shown yet".**
  CONTENT asks for contractions in authored body text, and the first change wrote its projects line
  the same way. The header's state is a pinned status label, and UXD UX-I17 fixes its words.
- **"Nothing is running.", "No station is open." and "No seed is picked." end in a full stop.**
  They are body sentences in a part, as CONTENT's own Empty examples show. The pinned words are
  unchanged, and only the stop is added. "Nothing waits on you that ka-desk can show." follows
  CONTENT's Partial example, stop included.
- **The refusal line adds one sentence before the server's own words.** The spec's phrase was the
  server's answer alone. When ka-desk reopens the last project, the field is empty, so the server's
  words alone might not say which project was refused. The added sentence names the project and the
  observed event, a refusal, and claims no cause. The server's words follow whole and unchanged, in
  a whole string with a placeholder rather than two pieces joined at run time.
- **The line under the header names KensaiApp's journey server and says what it is.** CONTENT asks
  for the term to be explained at first use as the program ka-desk reads the journey from. The owner
  can meet this line or the withdrawn line under an instance first, so both carry the short
  explanation. The phrase "this instance's journeys" keeps the spec's "for this instance".
- **The lost line does not say moves return.** CONTENT's example for this state ends "Moves return
  when KensaiApp answers again". This change shows no move, so that sentence would promise
  something that is not there.
- **The withdrawn line says "You can open a project once it answers."** CONTENT's error pattern
  asks for the condition that restores the action. ka-desk asks the server again every half second,
  so the control returns without a press. "Once it answers" stays true whether or not the server
  ever answered before.
- **The not-offered line names no fix.** The server answers but doesn't offer the reading. ka-desk
  can't know why, and CONTENT says not to invent a fix.
- **The open-now line is one whole sentence with the name in quotation marks.** The name is any
  text the owner typed, so the marks keep it apart from the words around it, as in the first
  change's strings.
- **The being-read line is "Reading the journey of "{project name}"".** It follows CONTENT's
  Loading example, "Reading the journey", and adds the name, as UXD UX-S9 asks. It has no ellipsis,
  because CONTENT keeps the ellipsis for a control that opens a folder chooser.
- **The running part's "cannot be shown yet" lines ask whether, not what.** The spec said the part
  says it cannot be shown yet. "The change in flight can't be shown yet" would claim there is a
  change in flight. "Whether a change is in flight" and "Which walks are running" make no claim the
  reading did not give.
- **A change with no key reads "A change is in flight, but its name can't be shown."** The spec
  said the line says the change cannot be shown. The server did establish that a change is running,
  so the line keeps that fact and names only what is missing.
- **A step's line is "Step: {step name}", not "Running step".** The server gives the steps the walk
  waits on. "Step" under "Change in flight" says no more than that. "Waiting" is kept out, because
  CONTENT reserves it for what waits on the owner.
- **The walks are named by the work, not by the launcher.** The spec named the kinds "the walk,
  the change walk, the build-idea queue or the product-docs walk". CONTENT and UXD RN-25 name the
  owner's launchers "the walk", "the change", "the owed moves" and "writing the product documents".
  Build-idea's rows are therefore "Owed move {row number}".
- **The product-docs walk's document is "Document: {document}".** The server gives the document
  the pending launch is writing, else the one it records as current, so "being written" would not
  always be true. "Current" is kept out too, because CONTENT rejects it as a word that implies a
  fresh reading. The bare label claims neither.
- **A running walk with no step reads "No step is under way."** The server says such a walk waits on
  no step, "as between two launches". The line says the observed fact and does not guess why.
- **The state-file lines end "from this file:"**, because the path follows on the same line with
  "Copy path". One sentence covers both server cases, a file that can't be read and one that holds
  something else, without saying which.
- **The change's state-file line is one string for both readings.** The change step reading and the
  walks reading can both report the change's file. Two wordings for one fact would read as two
  facts.
- **An open station with no reached-when reads "This station doesn't say when it's reached."** The
  spec's phrase was "has no reached-when". That is the name of a file section, which the owner may
  not know. The line says the same thing in plain words.
- **A seed's stations carry their state after a middle dot: "ticked", "not ticked" and "open".**
  CONTENT allows a middle dot between short independent facts. Each line is whole, so the developer
  joins nothing. Only the open station's line holds the word "open".
- **The count is "{ticked count} of {station count} stations ticked".** CONTENT asks progress to
  name its unit, as in "0 of 5 stations". A singular form covers a seed with one station.
- **A picked seed with no stations reads "This seed lists no stations."** Nobody wrote a message
  for this state, which the server's shape allows. "0 of 0 stations ticked" would read as an error.
- **A seed with no path reads "A seed is picked, but its name can't be shown."** The design names
  this state and leaves the words to this file. ka-desk names a seed by its path, so with no path
  only the fact that one is picked is shown.
- **The trail's count is "{trail count} stations", and its two lines say "walked so far".** The
  server gives one entry per reached station. The lines take the part's heading words, so they
  never say that nothing was walked.
- **The four waiting kinds are named in CONTENT's terms.** "Stopped questions" is CONTENT's own
  example. "Gone" names the walk kind, with KensaiApp as the one that reports it, as CONTENT asks.
  "Choices only you can make" addresses the owner as "you". "The product documents" is CONTENT's
  name for the definition documents.
- **The old mark reads "Old · read at {time read}".** CONTENT's example is "Old · read 4 min ago".
  The design gives the core a time of day, not an age, so the mark says "read at" with that time.
- **The header's old mark is "Old", with no time.** The line under the header already carries the
  time, and the header is read at a glance. The title takes the same mark after a middle dot.
- **The window title is "{project name} — {state}".** It follows UXD UX-I18's example,
  "tracker18 — 1 waiting on you", with the header's state words. It names no instance and no app,
  as the first change's titles do.
- **The project view's "Copy path" keeps its visible words as its name for a screen reader.** CONTENT
  asks a shared label to add its object, as in "Copy path for <entry name>". This change's committed
  Behave steps find each project-view copy control by the exact name "Copy path" or "Copied". A
  longer name would fail them, and the developer cannot reword a string. Each path sits on the same
  line as the station, seed or state file it belongs to. The finding below records the clash.
- **The field and the control add the instance name for a screen reader only while two or more
  instances are listed.** This repeats the first change's rule for "Copy path" and "Remove from the
  list", so the list follows one pattern.

---

## Findings for the Content Manager

- "Old · read at {time read}" and "This screen was last read at {time read}." — CONTENT gives a
  relative age, such as "4 min ago", or a full date with a 24-hour time. It has no rule for a time
  of day with no date. That is what the design gives the core, formatted the way this Mac shows
  times. Meanwhile the strings say "read at" with that time of day. The placeholder's line gives
  `14:05` as its example.
- "Copy path" on the project view — CONTENT says several controls that share a label add their
  object to the name a screen reader hears. The product's committed Behave steps require the exact
  name "Copy path" or "Copied" for each copy control there. CONTENT does not say which wins.
  Meanwhile the name is the visible label alone, and the line it sits on names the object.
- "KensaiApp's journey server refused to read "{project name}". It answered: {reason}" — CONTENT
  says a returned reason stays as given and any explanation goes outside it. It does not say how a
  returned reason is introduced in a line of ka-desk's own. Meanwhile one sentence names the event
  and the project, and "It answered:" introduces the server's words.
- "Walks KensaiApp reports as gone can't be shown yet." — CONTENT fixes "gone" and asks that the
  check be credited to KensaiApp. It gives no short form for the kind as a whole, as opposed to one
  gone walk. Meanwhile the line credits KensaiApp in a relative clause.
