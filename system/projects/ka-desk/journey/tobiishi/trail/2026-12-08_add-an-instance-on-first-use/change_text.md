# Change Text — ka-desk opens its window and keeps one KensaiApp instance on its list from first use

**Date:** 2026-12-09
**Category:** feature
**Behaviour:** changing

This file holds the exact words this change puts in front of the owner, one string per state. The
developer places each string as written and chooses no word. The words follow the product's
`products/ka-desk/docs/CONTENT.md`.

Three conventions hold for every string below:

- Text in braces is a value filled in when the string is shown, and the line under the string says
  what it is. `{instance name}` is always the last part of the instance folder's path, exactly as the
  folder is named, with nothing added or changed. `{tool name}` is one of `Claude Code`, `git` or `uv`.
- `…` is the single ellipsis character (U+2026), never three full stops. `'` and `"` are the plain
  typewriter apostrophe and quotation mark.
- A string with no final full stop has none on screen, and a string that ends in one keeps it.

---

## Text

### The window's title on each screen

**While ka-desk checks for the tools at opening**

> Checking for tools

When the person sees it: ka-desk has just opened and has not yet found out whether the tools KensaiApp needs are on this Mac.

**The missing-tools screen, also while it checks again**

> Missing tools

When the person sees it: a tool KensaiApp needs is not on this Mac, and the window says which one.

**The first-use screen**

> Add a KensaiApp instance

When the person sees it: no instance is listed, and the window asks for an instance folder.

**While ka-desk looks for a chosen instance's KensaiApp**

> Looking for KensaiApp

When the person sees it: the owner has just chosen a folder, and ka-desk is finding the KensaiApp it uses.

**The core-choosing screen, also while it checks a chosen folder**

> Choose KensaiApp's folder

When the person sees it: ka-desk could not find KensaiApp for the one listed instance and asks for its folder.

**The project list**

> Project list

When the person sees it: at least one instance is listed, and no setup screen applies.

### The header

**On every screen of this change**

> KensaiApp

When the person sees it: always. No project is open, so the header names nothing else.

### The checking body

**From the moment the window opens until the first look for the tools ends**

> Checking for the tools KensaiApp needs

When the person sees it: ka-desk has just opened and offers nothing to press until it knows what is on this Mac.

### The missing-tools screen

**The screen's message**

> KensaiApp needs tools ka-desk can't find on this Mac. Get each one, then press Check again.

When the person sees it: one or more tools are missing, and the list of them follows.

**Each missing tool's name, one line per missing tool**

> Claude Code

> git

> uv

When the person sees it: that tool was not found. Only the missing tools are shown, each by exactly the name above.

**Under each missing tool, before KensaiApp's address**

> To get {tool name}, start at KensaiApp's repository.

`{tool name}`: the name of the missing tool on that line, exactly as above.

When the person sees it: the tool is missing, and the address that follows is where to start getting it.

**The control that looks again**

> Check again

When the person sees it: the owner has added a tool and wants ka-desk to look for it.

**While ka-desk looks again, after "Check again" or when the window comes to the front**

> Checking for the tools again

When the person sees it: ka-desk is looking again. The missing tools stay listed until the look ends.

### The first-use screen

**The heading**

> Add a KensaiApp instance

When the person sees it: no instance is listed yet.

**The line on what an instance is**

> An instance is a KensaiApp folder that holds projects.

When the person sees it: just before the control that asks for that folder.

**The control that opens the folder chooser**

> Choose an instance folder…

When the person sees it: the owner can choose the folder now.

**The line before KensaiApp's address**

> If you don't have KensaiApp yet, get it from its repository.

When the person sees it: the owner may not have KensaiApp, and the address that follows is where to get it.

### The looking-for-its-KensaiApp body

**The instance being looked into**

> {instance name}

`{instance name}`: the folder the owner has just chosen.

When the person sees it: the folder is already on the list, and ka-desk is finding its KensaiApp.

**The status line under it**

> Looking for this instance's KensaiApp

When the person sees it: ka-desk has not finished looking. The owner has nothing to do yet.

### The core-choosing screen

**The screen's message**

> ka-desk can't find KensaiApp for "{instance name}". Choose KensaiApp's folder for this instance, or get KensaiApp from its repository.

`{instance name}`: the one listed instance whose KensaiApp ka-desk cannot find.

When the person sees it: ka-desk found no KensaiApp for the instance. KensaiApp's address follows on the same screen.

**When ka-desk keeps a KensaiApp folder for this instance and can't use it now**

> ka-desk can't use the KensaiApp folder you chose for this instance before.

When the person sees it: a folder chosen on an earlier run has gone or changed, so the owner has to choose again.

**While ka-desk checks the folder the owner has just chosen**

> Checking KensaiApp's folder

When the person sees it: the owner chose a folder, and ka-desk has not finished checking it.

**When the folder the owner has just chosen can't serve**

> ka-desk can't use the folder you chose as KensaiApp's folder. Choose another folder.

When the person sees it: the chosen folder is gone, is not a folder, or lacks what KensaiApp's folder holds. Nothing was kept.

**The control that opens the folder chooser**

> Choose KensaiApp's folder…

When the person sees it: the owner can choose KensaiApp's folder now.

**Removal**

The instance also offers "Remove from the list", with the same confirmation as the project list. Its
words are under § *The removal confirmation and what is announced after a removal*.

### The project list

**Each instance's name**

> {instance name}

`{instance name}`: one listed instance.

When the person sees it: on every row, above the instance's path.

**Each instance's path**

> {instance path}

`{instance path}`: the full path of the instance's folder, exactly as kept, shown with "Copy path" beside it.

When the person sees it: on every row, under the name, so two folders with the same name can be told apart.

**Beside the name of an instance whose folder is gone**

> Missing

When the person sees it: the folder was not there when ka-desk opened. The instance stays listed until the owner removes it.

**Under every instance**

> This instance's projects can't be shown yet.

When the person sees it: always, in this change. ka-desk cannot read an instance's projects yet, and says so rather than show an empty list.

**Under an instance that is not marked "Missing" and has no KensaiApp found or kept**

> ka-desk can't find KensaiApp for this instance.

When the person sees it: two or more instances are listed, and this one's KensaiApp was not found.

**The name a screen reader gives the row's controls, while two or more instances are listed**

> Copy path for {instance name}

> Remove from the list for {instance name}

`{instance name}`: the instance on that row.

When the person hears it: the list shows several "Copy path" and "Remove from the list" controls, so each one's name says which instance it belongs to. Their visible words stay "Copy path" and "Remove from the list". While one instance is listed, each control's name is its visible words alone.

### The removal confirmation and what is announced after a removal

**The control that opens the confirmation, on the project list and on the core-choosing screen**

> Remove from the list

When the person sees it: on every listed instance.

**The confirmation's text**

> Remove "{instance name}" from the list? ka-desk doesn't touch the folder. It forgets any KensaiApp folder you chose for this instance. A walk or run going in the instance keeps going, but ka-desk stops showing it.

`{instance name}`: the instance whose "Remove from the list" was pressed.

When the person sees it: the owner pressed "Remove from the list", and nothing has changed yet.

**The choice that keeps the instance, where focus starts, and which Escape also chooses**

> Keep it on the list

When the person sees it: the confirmation is open.

**The choice that removes the instance**

> Remove it from the list

When the person sees it: the confirmation is open.

**Announced to a screen reader after the removal**

> You removed "{instance name}" from the list.

`{instance name}`: the instance just removed.

When the person hears it: the row has gone, and nothing left on the screen says what happened.

### The unreadable-setting notice

**When ka-desk moved the unreadable file aside**

> ka-desk couldn't read its saved list of instances, so it started fresh. It moved the old file aside, unchanged, to this path:

When the person sees it: on the start that set the file aside. The path the file now has follows, with "Copy path".

**When ka-desk could not move the unreadable file aside**

> ka-desk couldn't read its saved list of instances, so it started fresh. It couldn't move that file aside, so the file is unchanged at this path:

When the person sees it: on the start that failed to set the file aside. The file's own path follows, with "Copy path".

**The control that closes the notice**

> Close notice

When the person sees it: while either notice shows. Adding an instance also closes it.

### The lines saying a change could not be saved or will not be kept

**After a save of the list fails**

> ka-desk couldn't save the last change to the list. That change won't be there when ka-desk opens next.

When the person sees it: the list on screen still shows the change, but the saved list does not hold it.

**While ka-desk saves nothing because it could not move the unreadable file aside**

> ka-desk isn't saving changes to the list during this session. Changes you make won't be there when ka-desk opens next.

When the person sees it: from the start that failed to set the file aside, for as long as ka-desk stays open.

### "Copy path", "Copied", the address's copy control and what is announced after a copy

**The control beside a path**

> Copy path

When the person sees it: beside every path a screen of this change shows.

**The same control after a copy, until focus or the pointer leaves it**

> Copied

When the person sees it: the path is on the clipboard.

**The control beside KensaiApp's address**

> Copy address

When the person sees it: beside KensaiApp's address, wherever a screen of this change shows it.

**Announced to a screen reader after a path is copied**

> Path copied

When the person hears it: the path is on the clipboard, and focus has not moved.

**Announced to a screen reader after KensaiApp's address is copied**

> KensaiApp's address copied

When the person hears it: the address is on the clipboard, and focus has not moved.

### The title of macOS's folder chooser on each of its two uses

**Opened by "Choose an instance folder…"**

> Choose a KensaiApp instance folder

When the person sees it: the chooser is open for the folder that will join the list.

**Opened by "Choose KensaiApp's folder…"**

> Choose KensaiApp's folder for "{instance name}"

`{instance name}`: the instance the core-choosing screen asks about.

When the person sees it: the chooser is open for the KensaiApp folder of that one instance.

### The page's title before the first view arrives

**Before ka-desk has said which screen to show**

> ka-desk

When the person sees it: for the moment between the window opening and the first screen being drawn.

---

## Wording decisions

- **The missing-tools message says the tools are ones ka-desk "can't find on this Mac".** The spec's
  phrase was "this Mac does not have". ka-desk looks only in the folders the login shell names, so a
  tool installed elsewhere would still be reported. The smaller claim is the one ka-desk can keep.
- **Each missing tool's pointer says "start at KensaiApp's repository" and promises no
  instructions.** The FDR's note RN-23 records that the repository's README, checked 2026-11-25,
  links a way to get uv only. A line saying the repository explains how to get Claude Code or git
  would claim more than it holds.
- **The missing-tools message ends with what to do next: "Get each one, then press Check again."**
  CONTENT's failure tone asks for the known next action. The sentence names the control by its label,
  as CONTENT's accessibility rules ask.
- **The line on what an instance is follows CONTENT's definition word for word in meaning:** "a
  KensaiApp folder that holds projects". It promises nothing about showing those projects, because
  this change cannot list them.
- **The pointers to KensaiApp's address end in a full stop, not a colon.** Each line then reads whole
  without the address beside it, and the developer does not have to join a sentence to the link.
- **The core-choosing screen's pointer to the repository sits in its message as the second
  sentence.** The design's view has no separate field for it, and the address itself follows on the
  same screen.
- **The core-choosing screen's refusal says ka-desk "can't use" the folder, not that it "isn't
  KensaiApp".** ka-desk checks only for two files, so it cannot say what the folder is. The line names
  the observed result and the next action, as CONTENT's error pattern asks.
- **"The KensaiApp folder chosen before" became "ka-desk can't use the KensaiApp folder you chose for
  this instance before".** ka-desk is the subject of the observation, and the line does not guess
  whether the folder was moved, deleted or changed.
- **"Checking KensaiApp's folder" is CONTENT's own example for this state, used as written.**
- **The project list's projects line says the projects "can't be shown yet".** The spec's words were
  "cannot be listed yet". CONTENT's term for a part that gives no information yet is "cannot be shown
  yet", and its contraction rule makes that "can't". The line keeps "yet" so it never reads as an
  empty result.
- **A screen reader's name for "Copy path" and "Remove from the list" adds the instance name only
  while two or more instances are listed.** CONTENT asks for the object when several controls share
  a label. With one instance the label is unique, so the plain label serves, and the product's checks
  find the control by its exact label.
- **The removal confirmation's two choices name their outcomes: "Keep it on the list" and "Remove it
  from the list".** CONTENT asks that both choices of a confirmation name their consequences, not "Yes"
  and "No". The remove choice differs from the control that opened it, so the owner can tell the
  confirmation's choice from the row's control.
- **The confirmation says it forgets "any KensaiApp folder you chose".** An instance may have no kept
  KensaiApp folder. "Any" keeps the sentence true in both cases, with one string.
- **The confirmation's walk sentence names "a walk or run going in the instance".** That avoids the
  project state words "Walk running", which no screen of this change may show.
- **The removal announcement uses the owner's voice: "You removed … from the list."** CONTENT keeps
  that voice for an acknowledgment of the owner's own press in the session. The announcement names the
  instance, so it makes sense heard alone.
- **The unreadable-setting notice keeps CONTENT's example sentence first, then says what happened to
  the file.** The set-aside form says the file was moved "unchanged". The other form says the file "is
  unchanged" where it was. Each ends with "this path:", because the path follows it on the screen.
- **The failed-save line splits the spec's one statement into two sentences**, one for the failure
  and one for its effect. It stays true only while no later save succeeds. A later save writes the
  whole list, so whether the line leaves then is the design's call, not the text's.
- **The line for a session that saves nothing says "during this session".** CONTENT uses "for this
  session" for what lasts only until ka-desk quits. It does not say why, because the notice above it
  says why.
- **The address's copy control reads "Copy address", and its announcement names KensaiApp's
  address.** CONTENT asks a copy acknowledgment to name the copied object when heard alone. The
  path's announcement is CONTENT's own "Path copied".
- **The window titles name the screen alone, with no "ka-desk" added.** The UXD's example title,
  "tracker18 — 1 waiting on you", carries no app name. The six titles all differ, and none names a
  project or a project state word.
- **The core-choosing screen's title is "Choose KensaiApp's folder", without the ellipsis.** CONTENT
  keeps the ellipsis for a control that opens a folder chooser, and a title is not a control.
- **The page's title before the first view is "ka-desk".** Before the first view no screen is known,
  so the title names only the app. It replaces the scaffold's title, "App".
- **An instance's name is quoted where it sits inside a sentence.** A folder name can be any text,
  so the quotation marks keep it apart from the words around it. CONTENT asks that a name stay
  exactly as given.

---

## Findings for the Content Manager

- "Remove from the list for {instance name}" — CONTENT's rule for controls that share a label gives
  one pattern, "Copy path for <entry name>", and says the visible words keep their order. It does not
  say how to join the object to a label where "for" reads poorly, as here. Meanwhile the string uses
  CONTENT's "for" pattern unchanged, so the visible label stays whole at the start of the name.
- "Close notice" — CONTENT has no rule for the label of a control that dismisses a notice. Meanwhile
  the string names the action and its object in sentence case, with no final full stop, as CONTENT's
  rules for control labels ask.
- The six window titles — CONTENT says every screen title must say which screen is open, and the UXD
  gives a project's title form. Neither says how a setup screen's title is formed, or whether a title
  carries the app's name. Meanwhile each title is the screen's own short name, with no app name, in
  sentence case.
