---
name: tracker18
omitted:
  message patterns / partial: tracker18 adds no state in which part of an action worked and part did not. A refused or failed action changes nothing (UXD UX-I3, UX-I5, carried). A task's travel is drawn between two saved states and keeps no state of its own (UXD UX-F4). A display choice is shown only once it is saved, so it is whole or it is not there (UXD UX-F12, UX-F13).
  message patterns / recovered: nothing in tracker18 comes back by itself. Pages do not update themselves, except that the theme follows the machine until the reader picks one and the page follows the machine's reduced-motion setting (UXD UX-I9). Those two follow a change the reader's machine made, and the page says nothing about it beyond the control's own words (§ Message patterns, Display controls).
---

# CONTENT — tracker18

**Status:** Settled
**Owner:** Content Manager
**Version:** 6 — five answered downstream items folded in, all about the end-to-end run's lines: the failure line for a press that missed on every launch says the press missed the button and not the page, gives its one step in words with no command, names the release the run drove spelled as the release line spells it, and stays inside the three-sentence limit, and Terminology gains a row for "launch" (§ Message patterns, § Terminology, RN-20), from a stand-in's answers, not the owner's (`products/tracker18/docs/trail/content/cycle-5.md` §§ 3.1 to 3.5). At 5: one answered downstream item folded in: the release line says how many times the run launched that browser, as a count in a plural form, outside WebKit's bracket and saying nothing about why (§ Scope, § Message patterns, Traceability, RN-19), from a stand-in's answer, not the owner's (`products/tracker18/docs/trail/content/cycle-4.md` § 2.1). At 4: one answered downstream item folded in: § Scope gains one clause for the lines the end-to-end run prints, and Message patterns gains one pattern for them (UX-S12, RN-18). At 3: one answered downstream item folded in, changing no rule (RN-17). At 2: the owner's seven answers folded in (`products/tracker18/docs/trail/content/cycle-1.md`): "Done." is shown only after a saved move to `done`; the pause control's words under reduced motion with a saved pause, the theme caption's second job as the group's description, and the limit on "all motion" wording are fixed; the second empty-lane form covers every filter that does not hide the lane; and the pause control's name carries its state, with the pressed state dropped from `DESIGN.md`. At 1: first authoring, from PRD version 3, UXD version 2, SRS version 3 and DESIGN version 2. It carries tracker17's verbal language at version 22 by pinned reference, and states what tracker18's surface changes and adds: the board, the display controls, the one celebration word, the words an empty lane says, and the vocabulary the new surface must keep out of strings.
**Inputs read:** PRD Settled (version 5, status and version only) · UXD Settled (version 4) · SRS Settled (version 5, status and version only) · DESIGN Settled (version 4, status and version only) · NFDR Settled (version 28, the constraint on the release line's launch count only) · tracker17 CONTENT Settled (version 22; pinned by this document) · finish line no Status line (`finish_line_template.md` carries none) · tracker18 doctrine no Status line (stamped, unfilled)

> The verbal language is the source of truth for everything this product says to a person. It is
> the peer of `DESIGN.md`, not a part of it: a rule about how something **looks** belongs there,
> a rule about what it **says** belongs here. It is authored off the UXD — the states the words
> live in are named there — and it holds **no per-change copy**: a line that would need editing
> when a feature ships belongs to that change, not to this file. Updated in place with
> versioning (bump the line above whenever a rule or the prose changes); on a revision it is
> **stable by default** — every shipped string was written under the voice as it stood, so a
> silent re-voicing invalidates the corpus without telling anyone. Every delta traces to an
> owner answer, a change in the evidence, or an upstream UXD/PRD change.

**Scope.** This language governs every word tracker18 says to a person: the pages in the browser, the
text the tracker prints in the terminal it was started from, and the written setup instructions. It
governs no code comment and no test name. It governs no output of a script a developer runs to check or
measure the tracker, with one exception: the three forms of the end-to-end run's lines that the UXD
names as UX-S12 (§ Message patterns, The end-to-end run's lines). Those are the message of a browser that
did not start, the message of the end-to-end run's own tracker not starting, and the line that names the
release each started browser ran and how many times the run launched it. The clause governs those lines only. It never governs the words the
container runtime, the browser, the test framework or a tracker print around them, and it is the one named
exception to the test of who says the words (tracker17's RN-25). It governs no font notice and no font licence: those ship verbatim beside each
font, and no rule here edits them. It governs every string in the product and none in a design-system
preview. The design system's previews carry sample words for layout, such as "Reopen" or "Start", and
no string in a copied preview ships as it came. Each is replaced by a string written to this document.
The examples below illustrate a rule. None of them specifies a screen.

---

## What tracker18 carries from tracker17's verbal language

tracker18's PRD keeps tracker17's features, rules and experience, and changes only its look and
motion (PRD § UX Notes, first item, "The words stay plain"). tracker17's verbal language is
`products/tracker17/docs/CONTENT.md`, which is Settled at version 22. So tracker18 takes each section
listed below as that document states it at version 22, reading "tracker17" as "tracker18". A later
change to tracker17's CONTENT.md reaches tracker18 only when this document says so. *(why, RN-1)*

**Four ways a section is taken.** The table says which applies to each.

- **Carried** — tracker17's text governs as written.
- **Carried with additions** — tracker17's text governs, and this document adds rules under the same
  heading. Where the two meet, this document's rule governs.
- **Restated** — this document's text replaces tracker17's.
- **Not carried** — tracker17's text has no counterpart in tracker18.

| Section of tracker17's CONTENT.md | How tracker18 takes it |
|---|---|
| Scope | Restated, above |
| Voice | Carried with additions |
| Tone | Carried with additions |
| Grammar and mechanics | Carried with additions |
| Terminology | Carried with additions. Three rows are restated (§ Terminology) |
| Message patterns | Carried with additions. Error, Empty and Completed gain forms. Display controls and The end-to-end run's lines are new patterns. Needs confirming and Loading are carried. Partial and Recovered are omitted, as in tracker17 |
| Accessibility of text | Carried with additions. The row-position rule is restated |
| Localization | Carried with additions |
| Traceability | Restated |
| CONTENT Review Notes | Not carried. tracker17's notes stay tracker17's, and carried rules cite them |

**How a carried rule reads.** Inside a carried section:

- "tracker17" reads "tracker18". The product name `tracker18` is lowercase and never starts a sentence.
- An example that shows tracker17's address or saved-data location shows a form. tracker18's own address
  and location stand in its place (PRD § Data & Privacy).
- "The task list", "this list" and "off the list", said of the page's tasks, read "the board", "this
  board" and "off the board". "The assignee list" keeps "list".
- A "row" or a "list row" reads as a task's place on the board.
- A `UXD UX-…` ID names the entry of the same ID in this product's UXD. A document name such as
  `DESIGN.md` names this product's own. A path to code, such as one under `web/`, names tracker17's code
  and no rule here depends on it.
- A rule's Review Note, such as "RN-26", names tracker17's own note, under `products/tracker17/docs/`.

---

## Voice

tracker18 speaks as tracker17 does: as "the tracker", to one person it addresses as "you". That person
is a developer on their own machine, who pressed something and wants to know whether it happened and
what is true now. The surface adds a great deal to look at and nothing new to say, so the words hold
still while the page moves. Every string says what happened or what the reader can do, and none of
them describes how the page looks. When no rule here or in tracker17's voice decides a string, three
fallbacks apply in this order. First, prefer the wording that lets the reader name who acted and what
state the thing is in. Second, prefer a complete plain sentence to a shorter one that leaves the reader
to infer the rest. Third, prefer the sentence that says nothing about how the page looks or moves. Any of
the three may be replaced by a rule below.

**Conversational or casual:** conversational and not casual, as tracker17's. It is also not playful.
The design system's own voice is "a little playful", and tracker18 does not take that part of it. The
reason is the PRD's: the showcase is the design and not the wording, and the words stay plain (PRD § UX
Notes). The reason is also the surface's own: the same voice words a move to `done`, which is final,
and a move to `cancelled`, which asks for confirmation, so a register that could play in one place would
play beside the other. *(why, RN-2)*

These rows add to tracker17's six. All nine hold.

| We do | We are not | On a real string |
|---|---|---|
| End a finished task's celebration at one word. A move to `done` adds the string "Done." and no other celebratory string. A move to any other status adds none. "Done." is shown once the page has saved the move, and on no task that was already `done` when the page opened. | Cheering, which adds praise or a second sentence to a finished task. | Right: "Done." beside the status word `done` and the line "You moved 'Set up CI' to done." Wrong: "Done! Great job, another task finished." |
| State what a display control is set to and what pressing it does, and nothing about how the page looks. | Showing off, which names the effect or the look the control changes. | Right: "The page shows Night, which you picked." Wrong: "Enjoy the immersive Night theme." |
| Name what the reader works with, by the product's own term: a task, a status, a count. | Staging, which names the drawing instead: the slab, the lane, the tower. | Right: "The status filter hides cancelled." Wrong: "The cancelled lane is hidden." |

**Limits the product holds, stated as its own rules.** These are added to the limits tracker17's voice
states, and each is a rule about the strings.

- No string praises the product, its design or its effects.
- Where an effect shows a state, a change or an outcome, words on the page say the same thing, and those
  words stay on the page after the effect has ended. A word shown only while an effect runs may repeat a
  word that stays, and may not be the only one.
- Every string meets the text criteria of WCAG 2.2 Level AA (§ Accessibility of text).
- No word on any screen is one a first-time reader would have to look up.

## Tone

The voice stays the same and its magnitude changes, on tracker17's three levels: Level 0 is the result
and nothing else, Level 1 adds one next action where one exists, and Level 2 adds the consequence and
why it can't be reversed. tracker18 never goes beyond Level 2, and no level adds a feeling. The
surface's loudest moment gets no louder words.

**Across finishing a task** (UXD UX-F4), the one flow where the picture is loud and the words must not
be:

| Moment | Tone, and how far | Why it changes here |
|---|---|---|
| The reader presses `done` on a task | Level 0. The label is the bare status word. | A move to `done` takes effect on the first press and isn't one of the three steps that ask for confirmation, so the label carries no warning word. |
| The move is saved and the task travels to its lane | Level 0. The line says "You moved 'Set up CI' to done." and the status word reads `done`. Both are on the page from the first frame. | The words never depend on the travel. A reader who sees no travel reads the same two strings. |
| The burst plays | Level 0 plus one word: "Done." Nothing else. | The picture is loud here and the words stay as quiet as every other move. A second celebratory word would be praise. |
| The burst ends | Silence. The status word and the line stay. "Done." may leave. | Nothing is left to say. |

**Across the lifecycle**, for what tracker18 adds to tracker17's table:

| Stage | Tone, and how far | Why it changes here |
|---|---|---|
| First visit | Level 0. Each display control says what is in effect, and nothing welcomes the reader to the design. | The product has no onboarding beyond its empty states, and a welcome would be praise of the surface. |
| A machine that asks for reduced motion | Level 0. The pause control stops saying "playing" when it isn't true (§ Message patterns, Display controls). | The tracker can establish what the machine asked for, so it says that and no more. |
| A display choice that didn't save | Level 1, as a failure that isn't a refusal. | The reader needs to know nothing changed and what to do, as for any failed action. |
| Saved data that can't be read | As tracker17's. The page carries no display control, so it carries no display words. | The display choices are kept in the saved data that can't be read (UXD UX-F11). |

## Grammar and mechanics

tracker17's rules govern: person, tense, sentence case, sentence endings, banned punctuation, quotes,
contractions, sentence length, numbers, dates and times, paths, abbreviations, verbs for pressing,
control labels, and setup and set up. These rules are added or restated.

- **Theme names.** The two themes are written "Night" and "Day", capitalised wherever they appear. They
  are names, as the status words are, and they are never written as "night mode" or "day theme". The
  machine's own setting is written "light" or "dark", lowercase, and it names the machine's setting and
  never one of the two themes.
- **The celebration string.** The one string that is a status word followed by a full stop is "Done.",
  with a capital D. It is shown when the page has saved a move to `done`, and on no other task. A task that was already `done` when the page opened shows its status word and nothing else, and a refused or failed move saves nothing and shows none. Under reduced motion it is still shown. It is the one exception to the rule
  that a status word is written as defined, and to the rule that no string starts with one. Every other
  string that is only a status word is the bare status word as defined.
- **A status word is a lowercase string.** Strings hold `todo`, `in-progress`, `done` and `cancelled`
  as defined. A capitalised look is the display's, applied to the lowercase string. No string is
  written in capitals to get that look.
- **Verbs for pressing, added.** No string says "hover", "tap", "swipe" or "drag", and none tells the
  reader to point at something. They name an action a keyboard doesn't have.
- **A count that rolls.** A count's text holds its final value from the first frame. No intermediate
  number is ever in the text, so a reader of the text never sees one.
- **Case for a lane's heading.** The first exception in tracker17's Case rule, a string whose whole text
  is a status word, covers a board's lane heading.

## Terminology

tracker17's rows govern. These rows are added. A row marked as restated replaces tracker17's row or its rejection.

| Concept | The term | Rejected, and why | Notes |
|---|---|---|---|
| The running product | "the tracker" | As tracker17's. | A restated row, for the product's name only. `tracker18` is written as § Grammar and mechanics sets it. |
| The page's tasks, shown together | board | list, task list, kanban, columns, wall, stage. "List" says one column, and the page shows four. "Kanban" is a word a first-time reader may have to look up. | A restated row. tracker17's row for a group of tasks rejects "board" for a project, and that stands: "board" never means a project. The reader sees the board's tasks and counts, and no string says "slab", "lane" or "stage". |
| A task's place on the board | "number {position} on the board" | "on the task list", "row {n}", "item {n}". | A restated row (§ Accessibility of text). |
| Where tasks of one status sit | the status itself, such as `todo` | lane, column, swimlane, stage. | A string names the status and never the lane that holds it. |
| The page's look, Night or Day | theme, with the names Night and Day | mode, skin, style, appearance, "dark mode", "light mode". "Dark" and "light" are the machine's words for its own setting. | The reader picks a theme. The machine has a light or dark setting. The two never share a word. |
| What the machine asks for | "your machine's light or dark setting", and "reduced motion" | system setting, OS setting, device setting, preference. | "Reduced motion" is the name the machine's own setting carries. |
| Everything on the page that moves for long | motion | animation, animations, effects, transitions, movement. | "Effects" names a mechanism. The PRD uses "motion" for what the control pauses. |
| Making the long motion hold still | pause, and "turn motion back on" | stop, freeze, disable, turn off, mute. | "Stop" is the word for ending the tracker in the setup instructions, so the two never share it. Motion is "playing" or "paused". |
| The one word shown on a task that moved to `done` | "Done." | "Complete", "Finished", "Nice", "Woohoo". | A fixed string and not a term. It is not a second name for the status, which stays `done`. It is shown after a saved move to `done` only. |
| Moving a task to its next status | the status word, on the button | Start, Finish, Complete, Close, Reopen. | The button reads the status it moves the task to, as tracker17's rule allows. "Start" is the design system's sample word, and it would be a second name for `in-progress`. Nothing offers "Reopen" (UXD UX-I1). |
| One start of a browser by the end-to-end run, counted | "launch", as in "the run launched Chrome" and "2 launches". The count is a numeral, and its noun takes a plural form the localization system handles. | attempt, try, retry, run, start, session. "Attempt", "try" and "retry" say why a launch was repeated, and the release line says only how many (RN-19). "Run" already names the whole end-to-end run. "Start" names a browser's outcome after all its launches ("didn't start") and the reader's act ("start the end-to-end run"), so one word would name three things. "Session" names a mechanism. | The release line's count says how many and nothing about why. On a failure line the missed press is the cause the run established, and the line says so. tracker17's CONTENT.md, which this document carries, never uses "launch", so the row collides with no carried term. |

**Banned in anything a person sees**, added to tracker17's table:

| Never | Say instead | Why |
|---|---|---|
| slab, lane, stage, tower, plate, floor, glass, sheen, beam, burst, ambient, as the name of a part of the page | The task, the status, the count | They name the drawing and not what the reader works with. |
| hover, tap, swipe, drag, "point at" | press, open, pick, type | They name an action a keyboard doesn't have (UXD UX-A1). |
| stunning, immersive, premium, delightful, beautiful, sleek, smooth, cinematic | Nothing | They praise the design, and the showcase is not the wording. |
| Great job, Nice, Congrats, Woohoo, Hooray | "Done." for a finished task, and nothing for any other | A celebration is one word, and no other string cheers. |
| animation, animations, effects, as a name for motion | motion | They name a mechanism. |
| dark mode, light mode, as a name for Night or Day | Night, Day | The two words belong to the machine. |
| Reopen, Start, Finish, Complete, as a control label | The status word | tracker18 offers no reopen, and the others rename a status. |

## Message patterns

The five standing states are error, empty, loading, partial and recovered, and the three tracker17 adds
are a completed action, a step that needs confirming, and the tracker being ready. All are carried.
Partial and Recovered stay omitted, with the reasons in the frontmatter. These forms are added, and one
new pattern follows Needs confirming.

### Error

**A refusal, a failure that is not a refusal, an address with nothing at it, saved data that can't be
read, and the terminal messages** are carried as tracker17's section states them, with "board" where
a carried example says "list" about the page's tasks.

**A display choice that didn't save** (UXD UX-F12, UX-F13, UX-I5).
**Formula:** the tracker couldn't do the named action, said as "The tracker couldn't…", and nothing was
changed, then one action. Two sentences. It is tracker17's failure formula without the sentence about
typed text, because the reader typed nothing. The action is named in the product's own verb: "pause
motion", "turn motion back on", "show Night" or "show Day". Each of the four is its own complete string.
**Examples:**
- "The tracker couldn't pause motion, and nothing was changed. Try again."
- "The tracker couldn't show Night, and nothing was changed. Try again."

### Empty

tracker17's formula, forms and examples are carried. These forms are added, for a lane with no tasks
in it (UXD UX-F5, UX-S4). They apply on a board that has tasks. A board with no tasks, and a board no
task matches, show their own states instead, as tracker17's examples do.
**Formula:** one sentence that says what is absent, naming the status in its own word, and three
cases that differ in what they claim. With no filter set, the lane has none. With any filter set
where the status filter does not hide the lane, it says the filter is the reason. That includes a status
filter that names the lane's own status. Where the status filter hides the status, it
says so and names the one action, Clear, with its object. It never says "empty" or "nothing here".
**Examples:**
- "No task is in done."
- "No task in done matches this filter." (also said where the status filter names `done` and the lane is `done`)
- "The status filter hides cancelled. Press Clear to show its tasks."

"No task is in done" is said only where no filter is set, because with a filter the tracker can't say
the project has no such task (§ Voice, "State only what the tracker established"). The three forms hold
the same distinction as tracker17's no-tasks and no-match states.

### Loading

Carried. A page appears whole or not at all. No string appears while a page loads, and no string appears
only while an effect runs and nothing else says the same.

### Completed

tracker17's formula, verbs and examples are carried, with "board" where its example says "list". These
are added.

- **A move to `done` adds one string and no sentence.** The line "You moved 'Set up CI' to done." is
  shown once the move is saved, and "Done." is the celebration beside it, shown only after that saved move and never on a task that was `done` when the page opened (§ Voice). The line is on the page
  whether or not the travel is still playing.
- **A display choice adds no line.** Pausing motion and picking a theme change the control's own words,
  and those words say what is in effect (Display controls, below). A line beside them would repeat them.
- **The travel adds no string.** A slab leaving the board for a status filter gets tracker17's line, with
  "board" for "list".

**Examples:**
- "You moved 'Set up CI' to done, so it no longer matches the status filter and has left this board."

### Display controls

This pattern covers the pause control and the theme control (UXD UX-F12, UX-F13, UX-S11), which are on
every page except the one shown for saved data that can't be read. Each control says in words what is in
effect now, and what pressing it does is in its accessible name.

**The pause control.** A button with one visible label.
**Formula:** the visible label is the word "Motion" and what is in effect. The accessible name is the
visible label as one unbroken string, a comma, then what pressing does.
- Motion is playing: the label is "Motion playing" and the name is "Motion playing, press to pause".
- Motion is paused: the label is "Motion paused" and the name is "Motion paused, press to turn motion back on".
- The machine asks for reduced motion and the saved setting is playing: the label is "Motion reduced by
  your machine" and the name is "Motion reduced by your machine, press to pause". The label never says
  "playing" here, because nothing is playing. A saved setting of paused reads "Motion paused", which is
  true either way.
- The machine asks for reduced motion and the saved setting is paused: the label stays "Motion paused" and
  the name is "Motion paused, press to turn motion back on". After that press the saved setting is
  playing, so the label reads "Motion reduced by your machine". The name promises the setting and not
  motion the machine will not allow, and the next label says why nothing plays.

The pause control's name carries its state, so the control is a plain button and no separate pressed
state is announced.

**The theme control.** A group of two buttons and a caption.
**Formula:** the group's name is "Theme". Each button's visible label is its theme name, "Night" or
"Day", and its accessible name is "Show " followed by the label, so "Show Night" and "Show Day". The
caption is one complete sentence, in one of four strings, naming the theme shown and why it is shown.
**Examples:**
- "The page shows Night, following your machine's setting."
- "The page shows Day, following your machine's setting."
- "The page shows Night, which you picked."
- "The page shows Day, which you picked."

The caption is one string per theme and cause, and no string is built from a theme name and a cause. The
same caption is the theme group's accessible description, so a reader who lands on "Show Night" or "Show
Day" hears what is in effect before pressing. How that is built is `DESIGN.md`'s and the SDD's.

**What a display string never claims.** No display string says "all motion", "every effect" or
"everything". A move that ends within five seconds still plays while motion is paused, so a claim of
everything would be false.

### Needs confirming

Carried. It covers deleting a project, deleting a task and moving a task to `cancelled`. On a board
the confirmation takes the move button's place on the task, and its words are the carried examples.

### The end-to-end run's lines

This pattern covers the three forms UXD UX-S12 names, and nothing around them. The reader is the person who
runs the end-to-end tests, most often to check the Works bar. **The speaker is the end-to-end run, and
not the tracker.** A subject is the browser by its name, or "the end-to-end run's own tracker". A bare
"the tracker" is never the subject, because a test starts trackers of its own and the reader cannot tell
which one a bare word means. The pattern never governs the words the container runtime, the browser, the
test framework or a tracker print before or after these lines. It is a clause of § Scope and not a
change to the voice: the sentences follow the grammar rules above and the carried ones.

**A browser that did not start.**
**Formula:** one line for each browser that did not start. It says which browser did not start, the
cause the run established, and the one step that clears it, with any command, setting or path written as
the reader types it. Where the run established no cause, the line says that and says where the message
its start ended with is printed, and it invents no step, because a step for a cause nobody established
would be a guess. A run where several browsers fail prints one line for each and never one line for all.
Where the browser's first pointer press missed the button it was aimed at on every launch the run made,
that miss is the cause the run established, and the line names the number of launches as part of it, as a
count in a plural form. A browser that failed before any launch, with no image or no build, made none, so
its line names no count.

Four rules hold for the line about a press that missed on every launch.
- **It says the press missed the button and nothing about where the press landed.** The run checks whether
  the button on its bare page received the press, so "missed the page" would claim what the run did not
  establish.
- **Its one step is said in words, with no command.** The step is to start the end-to-end run again, and
  the run cannot see how the reader started it, so the line says "Start the end-to-end run again the same
  way you started this one." and invents no command. The clause "written as the reader types it" applies
  where the run knows the text, such as WebKit's install command or the setting that chose a folder. Here
  "again" names the reader's act and says nothing about why a launch was repeated, so the release line's
  ban on that word does not reach it. The step never says the next run will pass. A step that needs another
  command the run cannot know has no rule here until it occurs.
- **It names the release the run drove, spelled as the release line spells it.** The release is one value,
  so wherever a line in this pattern names a browser's release, it is spelled as the release line spells
  it. For WebKit that is the version, then the library and its release in brackets, and the failure line
  copies that spelling whole and never drops the bracket or moves it out. Where the driver reports no
  release, the line names none and leaves no empty phrase. It never says the release is current. The
  carried rule on parentheses does not reach the bracket, because the release line already gives the
  release its bracket.
- **The three-sentence limit reaches it.** The carried limit of at most three sentences of at most 20 words
  each counts the sentences the run writes about a browser. The message a browser, runtime or framework
  prints after the line stays outside it, as § Scope says. The launch count and the miss are one of the
  three sentences or a clause inside one, and never a fourth. If three sentences cannot carry what the
  reader must do, that is a finding back to this seat in the change's `change_text.md`, and no line is
  left over the limit.

**Examples:**
- "WebKit didn't start, because the WebKit build this run needs isn't in {folder}."
- "Chrome didn't start. The message its start ended with is printed after this line."
- "WebKit didn't start, because on every launch its first pointer press missed the button it was aimed at.
  The run made {launches}, and the release it drove is {release}. Start the end-to-end run again the same
  way you started this one."

**The end-to-end run's own tracker did not start.**
**Formula:** one line. It says that the end-to-end run's own tracker did not print the line that says it
is running, and then says what it printed instead or that it printed nothing. It names no step the run
did not establish. This form is about the one tracker the run itself starts before any test can run. A
tracker one test started is another case and this pattern does not govern its lines.
**Example:**
- "The end-to-end run's own tracker didn't print the line that says it's running. It printed nothing."

**The release line.**
**Formula:** one line for each browser that started, in the shape "{Browser} release: {version}, {launches}",
where {launches} is the number of times the run launched that browser, written as a count and its noun in
a plural form the localization system handles. It says what the run drove and how many launches it took,
and never says that the release is current, the latest or up to date, because a run on an image built
before a vendor's newer release names the older one, and the line is how the reader learns to rebuild.
WebKit's line also names its build and the library that drove it, in brackets after the version, because
headless WebKit stands in for the released Safari. The count sits after the version, or after the bracket
where there is one, and never inside it, so the bracket keeps only the build and the library. The line
states the count every time, 1 included, and says only how many. It never says why a launch was repeated,
and no word such as "retried", "again", "flaky" or "unreliable" is used, because the run knows how many
times it launched and not what each launch did. A browser that did not start gets no release line, and its
failure line stands in its place.
**Examples:**
- "Chrome release: {version}, 1 launch"
- "WebKit release: {version} ({library} {library release}), 2 launches"

**What the pattern never says.** No line says a browser was skipped, because the run stops with an error
on a browser that cannot start and skips none. A run that prints nothing, and a started browser whose
driver reports no version, have no string, and the pattern covers neither.

**What stays outside the pattern.** The failures of a test's own tracker or step are not these lines, and
no rule here governs them: a tracker a test started that printed no whole first line, that found no port,
or that did not stop; a step that found none of what it looked for or several; a wait that passed its
bound; and an address that is not a running tracker's. The line that says the end-to-end run killed a
tracker a test started and that did not stop is one of these. "Killed" stands there, and § Terminology's
row for "killed", which is about a tracker the reader ended by force, is not touched by it.

## Accessibility of text

tracker17's section governs, and it binds the text to this product's accessibility requirements (UXD
UX-A1 to UX-A13). tracker18 conforms to WCAG 2.2 Level AA in full (UXD § 8). These rules are added or
restated.

- **A control in a board's task ends its accessible name with the task's position.** This restates
  tracker17's rule for a list row. The ending is ", number {position} on the board", with the position
  being the task's place in the board's sort across all four lanes, counted from 1, as the page was
  built. So the move button reads "Move 'Set up CI' to in-progress, number 2 on the board", and its
  visible label `in-progress` stays one unbroken string inside the name. The title link keeps its name,
  the task's title with the same ending. The reasons tracker17 gives hold, and the board's Tab order is
  its sort, so the number is the order a keyboard reader meets the tasks in (UXD UX-I6).
- **A lane's heading reads its status and its count together.** Its text is the status word, a comma and
  the count with its noun: "todo, 3 tasks", "in-progress, 1 task", "done, 0 tasks". A bare number is
  never the whole of a name.
- **The display controls' names are the ones § Message patterns fixes** (SC 2.5.3 Label in Name,
  SC 4.1.2 Name, Role, Value). A name contains its visible label as one unbroken string, and says what
  pressing the control does. The theme caption is also the theme group's accessible description.
- **A change to a display control is announced as a status message** (SC 4.1.3). A press on the pause
  control and a press on a theme button each change the words that say what is in effect, and a screen
  reader announces the new words without the focus moving. So does the theme caption when it changes
  because the machine's setting changed. The page requires this of how it is built, and `DESIGN.md`
  and the SDD decide how.
- **A graphic that only decorates has an empty text alternative.** That covers a status mark beside
  its word, the dot beside "Overdue", the summary plate and its towers' faces, the stage and the
  burst. What they decorate is text on the page: the status word, "Overdue", the counts and the
  words under them (UXD UX-A13). The status mark never stands alone, so it has no name of its own.
- **A string never depends on an effect to be read.** With every effect stopped, the page's text still
  says each status, each overdue task, each finished task and each display choice. "Done." may leave
  with the burst, because the status word and the line say the same and stay.
- **Link text, error identification, field labels, page titles, the page language and the reading bar**
  are as tracker17's. A page title ends " - tracker18", for example "Alpha: Tasks - tracker18" and "All
  tasks - tracker18".

## Localization

tracker17's rules govern, and tracker18 ships in English only (PRD § UX Notes). These are added.

- **Each display string is one complete string.** The pause control's three labels and names, the theme
  control's two names and four captions, and the four failures of a display choice are written out whole.
  No theme name, state word or cause is joined to a stem by code.
- **Night, Day and the pause control's state words are product values.** They are translated once each,
  as one table, as the status words are, so each is spelled one way everywhere.
- **"Done." is one complete string,** handed over with a note that it is shown on a task that moved to
  `done`, beside the status word and the line that say the same.
- **Never translated, added:** the product name `tracker18`, and each font's notice and licence, which
  ship verbatim.
- **Expansion.** A control's label and a lane's heading wrap and nothing is shortened, as `DESIGN.md`
  states for every row.

## Traceability

| UXD state or requirement | Covered by | Notes |
|---|---|---|
| UX-S1 Setup instructions | Voice, Terminology | The sections' words are per-change copy. The two headings others point to, "Starting the tracker again" and "Setting saved data aside", are carried from tracker17. |
| UX-S2 Start command | Carried (Error, terminal messages; Loading, the ready line) | tracker18's address and data location fill the carried forms. |
| UX-S3 Projects | Carried (Empty, Error, Completed) | |
| UX-S4 Project, Tasks — the board | Empty (the empty-lane forms), Error, Completed, Accessibility (a board task's accessible name, a lane's heading), Terminology (board) | Two board states, no tasks and no match, are tracker17's. |
| UX-S5 Project, Summary | Carried (Terminology, "Due on {date}"), Accessibility (decorative plate) | The words under each tower are the summary's carried labels. |
| UX-S6 Task | Carried (Empty, Error, Completed), Completed (the move to `done`) | The status mark is decorative beside its word. |
| UX-S7 All tasks | As UX-S4 | |
| UX-S8 People | Carried | |
| UX-S9 Saved data can't be read | Carried (Error) | No display words, because the page carries neither control. |
| UX-S10 Not found | Carried (Error, an address with nothing at it) | |
| UX-S11 Display controls | Message patterns, Display controls | All four states of each control. A display choice adds no completion line. |
| UX-S12 The end-to-end run's lines | Scope (the one named exception), Message patterns (The end-to-end run's lines) | Three forms: a browser that did not start, the run's own tracker not starting, and the release line, which also says how many times the run launched that browser. Covers those lines only. A tracker a test started is outside it. The failure line for a press that missed on every launch has its own rules (RN-20). |
| UX-F1 From a fresh copy to the browser | Terminology, Voice | The setup instructions' words are per-change copy. |
| UX-F4 Move a task to its next status | Voice (the celebration row), Tone (finishing a task), Completed | The burst's string is "Done.". The move buttons read the status words. |
| UX-F5 Narrow and sort a board | Empty (the empty-lane forms) | |
| UX-F6 Open a project's summary | Carried | |
| UX-F11 Saved data that can't be read | Carried | |
| UX-F12 Pause motion | Display controls, Error (a display choice that didn't save) | |
| UX-F13 Pick a theme | Display controls, Error (a display choice that didn't save) | |
| UX-I1 The status workflow is shown | Terminology (the move button row) | |
| UX-I6 The keyboard model | Accessibility (a board task's accessible name) | |
| UX-I10 to UX-I15 | Voice (limits), Accessibility (a string never depends on an effect) | The moves have no words of their own. The words they sit over are covered where each state is. |
| UX-A4 States in words | Voice (limits), Accessibility | |
| UX-A5 Status messages and names | Accessibility | |
| UX-A13 Decorative graphics | Accessibility | |
| UXD Open Question: the words on the move buttons | Terminology (the move button row) | Settled here (RN-4). |
| UXD Open Question: a 1,000-task board within one second | none | It is about speed and not words. |

## CONTENT Review Notes

- **RN-1:** tracker18 carries tracker17's verbal language at version 22 by pinned reference and does not
  copy it. *Because* the PRD keeps tracker17's rules and its experience, and the UXD already takes
  tracker17's UXD the same way, at a pinned version, with the owner's confirmation. tracker17's verbal
  language is where those rules are defined at this tier, and a copy would be a second home for about six
  hundred lines of settled rules, free to drift from the first. A later change to tracker17's CONTENT.md
  reaches tracker18 only when this document says so. The cost is that a writer reads two documents. The
  carried rules and the additions are told apart in the table above so each answer is in one place.
  *(re: the carry section; source: PRD § Core Features, opening paragraph; § UX Notes, first item. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.1.)*
- **RN-2:** tracker18's voice is plain and not playful, and the design system's "a little playful" is not
  taken. *Because* the PRD says the words stay plain, and one voice words both a move to `done`, which is
  final, and a move to `cancelled`, which is confirmed. The design system's voice rules name three
  habits: short, active, and buttons that say what happens. The first two are already tracker17's rules.
  The third is kept, as the status word on the button. The playful part, and "Start", are left out.
  *(re: § Voice; source: PRD § UX Notes, "The words stay plain". Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.3.)*
- **RN-3:** The one celebration string is "Done." with a capital D and a full stop, and it is an exception
  to tracker17's rule that a status word is written as defined. *Because* the UXD (UX-F4, UX-S6, UX-A4)
  and `DESIGN.md` both name that string and the design system's voice names it. It is a statement of
  what happened, so it holds the plain-words limit, and it adds no second word of praise. The status
  word `done` and the confirmation line stay on the page after it goes. The alternative, to show the
  bare `done`, would keep one spelling and change the UXD and `DESIGN.md`, which this seat does not do
  silently. *(re: § Voice, § Grammar and mechanics; source: UXD UX-F4, UX-A4. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.3.)*
- **RN-4:** The move buttons are labelled with the status they move to, and "Start" is rejected. *Because*
  the PRD fixes the four status words as values and tracker17's RN-8 lets a button use the status as
  defined. "Start" would be a second name for `in-progress` on the same page as `in-progress`, and the
  PRD says the words stay plain. This settles the UXD's open question on the move buttons.
  *(re: § Terminology; source: UXD Open Questions; PRD § Core Features, opening paragraph. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.5.)*
- **RN-5:** "Board" replaces "task list" and "list" for the page's tasks. *Because* the page shows four
  lanes and not a list, and a string that said "list" would describe a page the reader doesn't see. The
  word "board" is the UXD's own and is plain. tracker17's rejection of "board" for a project stands,
  and the Terminology row says so. The cost is that tracker18's strings differ from tracker17's wherever
  they name the page's tasks, and a reader comparing the two sees that. *(re: § Terminology, § Accessibility
  of text; source: UXD § 0, § 4. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.4.)*
- **RN-6:** The pause control's label states what is in effect, and it never says "playing" while the
  machine asks for reduced motion. *Because* a word the tracker can't keep is the most expensive kind. UXD
  UX-S11 asks the label to say what is in effect now, and under reduced motion every long motion is still
  whatever the saved setting is (UXD UX-F12). The UXD names the state, "under reduced motion the control
  is still shown and still works", and leaves its words open, so this seat wrote them. The control's name
  carries what pressing it does, because the rule on control names asks that a name say what a control
  does and contain its visible label. *(re: § Message patterns, Display controls; source: UXD UX-F12,
  UX-S11, UX-A5. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.6.)*
- **RN-7:** The theme control's captions are four whole strings, and the caption says which theme is shown
  and whether the machine or the reader chose it. *Because* UXD UX-F13 asks the control to say both in
  words, and four whole strings follow the localization rule against building a string from a theme name
  and a cause. The buttons' names are "Show Night" and "Show Day" so each name says what it does and
  contains its label. *(re: § Message patterns, Display controls; source: UXD UX-F13. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.6.)*
- **RN-8:** A display choice produces no completion line. *Because* the control's own words change to say
  what is now in effect, and tracker17's voice says nothing a successful action does not need. A line
  beside them would say the same thing twice. The UXD's success cell for the display controls says the
  control says so in words, which is this reading. *(re: § Message patterns, Completed; source: UXD
  UX-S11. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.6.)*
- **RN-9:** An empty lane has three forms and "No task is in done" is said only where no filter is set.
  *Because* with a filter set the tracker holds only the tasks that match, and "no task is in done" would
  claim the project has none. That is the distinction tracker17 already draws between no tasks and no
  match. The UXD gives "no task is in done" as an example of the words. *(re: § Message patterns, Empty;
  source: UXD UX-F5. Confirmed, `products/tracker18/docs/trail/content/cycle-1.md` § 2.7.)*
- **RN-10:** The vocabulary of the surface is banned as the name of a part of the page, and the effects
  are banned as praise. *Because* the UXD and `DESIGN.md` use "slab", "lane", "stage" and "tower" to
  define the surface, and a first-time reader has to look each one up, which the plain-words limit rules
  out. The design system's praise words are banned for the PRD's reason, that the showcase is the design
  and not the wording. The setup instructions may still say what the product is, "built to show what
  Claude design can do", because that states the purpose and praises nothing. *(re: § Terminology;
  source: PRD § UX Notes, "The words stay plain".)*
- **RN-11:** A status word is a lowercase string and the capital look is the display's. *Because*
  `DESIGN.md` sets status words in uppercase for lane headings and chips. If the stored string were
  capitalised, "in-progress" would have two spellings in the product. No collision with `DESIGN.md`
  remains: it sets the look, this document sets the string. *(re: § Grammar and mechanics; source:
  `DESIGN.md` § Typography.)*
- **RN-12:** A count that rolls holds its final value in its text. *Because* the limit that words stay
  after an effect ends has a check that stops every effect and reads the text, and a text holding an
  intermediate number would fail it. *(re: § Grammar and mechanics; source: UXD UX-I10.)*
- **RN-13:** Settled: the pause control's name carries its state, and the pressed state goes. `DESIGN.md`
  made the pause control a toggle that carried its pressed state, and the UXD asks its name to say what is
  in effect now. A control that did both would announce its state twice. The words here follow the UXD, and
  the owner answered that the change lands in `DESIGN.md`, carried on that document's companion
  (`products/tracker18/docs/trail/content/cycle-1.md` § 1.1). This document needs no change for it. The
  reasoning is in `products/tracker18/docs/trail/content/self_answer-1.md` § 1.1. *(re: § Message
  patterns, Display controls; source: `DESIGN.md` § Components, the display controls; UXD UX-A5.)*
- **RN-14:** No other collision with `DESIGN.md` needs surfacing. Its rule that every row wraps and
  nothing is shortened fits the display strings, and its lane-empty plate holds the one or two sentences
  the empty-lane forms use.
- **RN-15:** No tracker18 string exists yet, so the corpus is tracker17's, and this revision did not
  re-read it. Each new rule was tried on a drafted string before it was written down: "Motion playing",
  "Show Night", "No task in done matches this filter." and the failure for a pause. A rule that fits the
  design system's sample words but none of those strings was cut. *Because* the corpus test asks that a
  rule decide a real string. Whether the product's strings meet these rules is what a change that
  publishes text finds out.
- **RN-16:** Version 2 folds the owner's seven answers and changes nothing else. *Because* each is an
  owner answer, which is the stability rule's one authorization for a change. Four additions are rules
  the draft left open: where "Done." is shown, the pause control under reduced motion with a saved
  pause, the theme caption as the group's description, and the second empty-lane form for a status
  filter that names the lane's own status. A fifth is a limit on wording, no "all motion", "every effect"
  or "everything", because a move that ends within five seconds still plays while motion is paused.
  *(re: § Voice, § Grammar and mechanics, § Message patterns, § Accessibility of text; source:
  `products/tracker18/docs/trail/content/cycle-1.md` §§ 1.1 and 2.1 to 2.7.)*
- **RN-17:** Version 3 folds one answered downstream item and changes no rule. The question was whether
  this language governs the lines the end-to-end run prints to the person who runs it: the message of
  a browser that cannot start, and the line that names each browser's release. The UXD later named a third
  form, the run's own tracker not starting, and RN-18 takes the three. § Scope stayed as it
  stands. *Because* at version 3 its clause that the language governs no output of a script a developer runs to
  check the tracker followed the UXD, and the UXD named no state for these lines. Its flow ends at the
  browser and it puts the tests outside the interface. A proposal that the UXD name one state for those
  lines was open on the UXD's own companion. If the UXD adopted it, the next run of this skill was to widen
  § Scope by one clause that governs only those lines, not the words the runtime, the browser or the
  tracker print after them, and to add one message pattern for them. It did, at UXD version 4 (RN-18). If the UXD says the output is
  deliberately outside the experience, § Scope says so in the same sentence. The question that rode
  with it was answered the same way for either outcome: the banned table's "right" row bars "right" as a
  word that locates a control, so the noun in "administrator rights", which locates nothing, is not
  barred and the table needs no change. The answer given was a stand-in's, not the owner's
  (`products/tracker18/docs/trail/content/cycle-2.md` § 3.1;
  `products/tracker18/docs/trail/content/self_answer-2.md`). *(re: § Scope, § Grammar and mechanics;
  source: tracker17's RN-25.)*
- **RN-18:** Version 4 widens § Scope by one clause and adds one message pattern, for the three forms of the
  end-to-end run's lines that UXD version 4 names as UX-S12, and leaves the line that kills a test's tracker
  outside both. *Because* RN-17 set the condition and the UXD met it: § Scope followed the UXD, and the UXD
  now makes these lines a state the reader is told to read. The clause is the one named exception to
  tracker17's RN-25, whose test is who says the words, and the pattern says the speaker is the end-to-end
  run so that test still decides everything else. Three calls sit inside it. The first is that "the tracker"
  is never the subject of these lines, because a test starts trackers of its own and a bare word would
  point at the wrong one. The second is that a line whose cause the run did not establish says so and
  points to the message printed after it, and names no step, because the answer asks for the step that
  clears the cause and a cause nobody established has none, and a guessed step is a claim the run cannot
  keep. The third is that "killed" stands on the line printed when a tracker a test started does not stop.
  UX-S12's second form is the run's own tracker, which `failures.py` keeps apart from a tracker one test
  starts, and a clause that reached the second would have made tracker17's "killed" row, which is about a
  tracker the reader ended by force, false without anyone deciding it. If the UXD gains that form, the
  clause widens by it then. The answer was a stand-in's, not the owner's
  (`products/tracker18/docs/trail/content/cycle-3.md` § 3.1;
  `products/tracker18/docs/trail/content/self_answer-3.md`), and UX-S12 is itself a stand-in's answer
  (UXD RN-16), so if the owner reverses it, the clause and the pattern reverse with it. This run read each
  form's existing line only to check that the form exists and that the "killed" line is of another kind. It
  did not read every string against the pattern, which is what a change that publishes text finds out, as
  RN-15 says of the rest. *(re: § Scope, § Message patterns; source: UXD UX-S12; tracker17's RN-25, RN-31.)*
- **RN-19:** Version 5 gives the release line one more fact, the number of times the run launched that
  browser, and moves nothing else. *Because* the constraint set (`nfdr.md` version 27, QC-82) lets the run
  launch a browser again before it fails the leg, and has each leg's line print its number of launches. The
  release line is the only line a passing leg prints, so the count has to be on it: a pass that took a second
  launch would otherwise hide a fault from the reader. A second line would break "one line per leg" and sit
  outside UX-S12's three forms, hence outside § Scope. Four calls sit inside it. The first is that the count
  is stated every time, 1 included, as a count with its noun in a plural form the localization system
  handles, so the line stays one complete string in one shape and no count is joined to a stem by code, and
  that it sits outside WebKit's bracket, which names a build and a library and not a count. The second is
  that a browser whose pointer press missed on every launch gets no release line and no new formula: it has
  not started, and the number of launches it made is part of the cause the run established, so its failure
  line names it under the formula as it stands. A browser that failed before any launch prints no count,
  because it made none. The third is that the count says how many launches and nothing about why, and none
  of "retried", "again", "flaky" or "unreliable" is used, because the run knows how many times it launched
  and not what each launch did, and a word for why would be a claim it cannot keep. The fourth is that UXD
  UX-S12 does not move: its release-line cell says what the line names and never says that nothing else may
  appear on it, so the count adds a fact to a form the UXD already has and adds no state. The answer was a
  stand-in's, not the owner's (`products/tracker18/docs/trail/content/cycle-4.md` § 2.1;
  `products/tracker18/docs/trail/content/self_answer-4.md`), and it rests on QC-82, which is itself a
  stand-in's answer (`nfdr.md` RN-36), so if either reverses, this change reverses with it. This run
  read no string against the changed pattern, which is what a change that publishes text finds out, as RN-15
  says of the rest. *(re: § Scope, § Message patterns, The end-to-end run's lines; source: UXD UX-S12;
  `nfdr.md` QC-82, RN-36.)*
- **RN-20:** Version 6 folds five answered downstream items about the failure line for a browser whose
  pointer press missed on every launch, and changes no other rule. *Because* each is an answer to a case the
  pattern left open, and the stand-in's answers are the authorization the stability rule allows for a
  change. Five calls sit inside it. The first is that the line says the press missed the button and not the
  page. The run's check is whether the button on its bare page received the press, and `nfdr.md` § 9
  records that in the measured fault the press reached the page and landed off the button, so "missed the
  page" claimed what the run did not establish and what § 9 says is false. The line's words become the
  formula's, and a third example shows the line whole. The second is that the step is said in words with
  no command: the run cannot see how the reader started it, a command it invented would be a guess about
  the reader's machine, and the clause "written as the reader types it" stays for text the run knows. The
  step promises nothing about the next run, and "again" here names the reader's act, which the release
  line's ban on the word, about the count, does not reach. The third is that WebKit's bracketed release
  stands inside a failure line, spelled as the release line spells it, so a reader never matches two
  spellings of one value by eye. The answer rests on a fact the formula did not state, that the failure
  line names the release the run drove, and the fold adds it because `nfdr.md` QC-82 requires it. Where
  the driver reports none, the line names none. The fourth is a Terminology row for "launch", which the
  product prints on every release line and in two failure lines and which had no row. The fifth is that
  the three-sentence limit reaches these lines, counted on the sentences the run writes and not on the
  message printed after them. A line already over three sentences, such as the WebKit build message, is a
  finding for a change that publishes text, and this run edits no string. All five answers were a
  stand-in's, not the owner's (`products/tracker18/docs/trail/content/cycle-5.md` §§ 3.1 to 3.5;
  `products/tracker18/docs/trail/content/self_answer-5.md`), so if the owner reverses one, the rule folded
  from it reverses with it. This run read no string against the changed pattern, which is what a change that
  publishes text finds out, as RN-15 says of the rest. *(re: § Message patterns, The end-to-end run's
  lines; § Terminology; source: UXD UX-S12; `nfdr.md` § 9, QC-82.)*
