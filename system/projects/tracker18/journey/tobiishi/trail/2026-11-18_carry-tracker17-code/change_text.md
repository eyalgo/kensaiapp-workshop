# Change Text — tracker17's tracker carried into tracker18, running on 8018

**Date:** 2026-11-18
**Category:** feature
**Behaviour:** changing

---

## Text

The design names three places: the README's opening, its two sections "Starting the tracker again"
and "Setting saved data aside", and the product name in every page's title and header. Each README
block below is Markdown. It is placed as written, from its first line to its last. The outer fence
of four backticks is not part of the text. The fences of three backticks inside it are.

### The README's opening

**What a reader meets first, under the title `# tracker18`, in place of the three paragraphs there
today**

````
This is tracker18, a small task tracker you run on your own machine and use in your browser. For now it is tracker17's tracker, copied into its own directory, with the same features, the same rules and the same look. It has its own address, http://127.0.0.1:8018, and its own saved data, and it imports nothing from tracker17.

Two parts of its setup instructions are in this file so far: Starting the tracker again, and Setting saved data aside.

What tracker18 is for, and what must be true before it counts as done, is written in its finish line, `system/projects/tracker18/finish_line.md`.
````

When the person sees it: they have just opened the README, and they learn what the folder holds
today, which address is its own, and where the two start sections and the purpose are.

### The README's section "Starting the tracker again"

**The whole section, from its heading to its last paragraph, the first of the two sections**

````
## Starting the tracker again

If your browser says it can't reach http://127.0.0.1:8018, the tracker isn't running. To start it, open a terminal at the top of your copy, the directory that holds `products`, and type these commands. The same commands start it the first time.

```
cd products/tracker18
python3 main.py
```

The first command moves into `products/tracker18`, the tracker's directory, and the second starts the tracker. Neither command installs anything or needs a network connection.

When the tracker is ready, the terminal shows one line like this one.

```
The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at /Users/sam/copy/products/tracker18/data.
```

Your own copy's location appears in place of `/Users/sam/copy/products/tracker18/data`. Open http://127.0.0.1:8018 in your browser to see the Projects page. The tracker keeps running until you stop it. To stop it, press Ctrl-C in its terminal.

The tracker reads its saved data as it starts. If it can read the data, every project you created before it stopped is still listed.

If it can't read the data, the tracker starts anyway. It shows this one line in its terminal.

```
The tracker couldn't read its saved data at /Users/sam/copy/products/tracker18/data, and nothing in it was changed. Open http://127.0.0.1:8018 in your browser to read this on a page. To start fresh on purpose, follow Setting saved data aside in the setup instructions.
```

Your own copy's location appears in place of `/Users/sam/copy/products/tracker18/data`. In your browser, every address shows one page that says the same thing. The page has no links and no controls. The start and the page change nothing in the saved data. The tracker keeps showing the page until you stop it, even if you repair the saved data.

If another tracker is already running on the same saved data, a second start is refused. It shows this one line in its terminal and exits.

```
The tracker didn't start, because another tracker is already running on the same saved data. Stop that one first, then start this one.
```

The first tracker carries on, and the refused start changes nothing in the saved data. To stop the first tracker, press Ctrl-C in its terminal.

If another program is already using the tracker's address, the start is refused too. It shows this one line in its terminal and exits.

```
The tracker didn't start, because something else is already using the address 127.0.0.1:8018. Stop that program, then start the tracker again.
```

A tracker that was killed doesn't prevent the next start. There's nothing to do first. In a terminal at the top of your copy, type the same commands, `cd products/tracker18` and `python3 main.py`. The tracker reads its saved data as the killed tracker left it.
````

When the person sees it: the tracker is not running, for the first time or after it stopped, and they
need the commands, the line that says it is ready, and what each refusal means.

### The README's section "Setting saved data aside"

**The whole section, from its heading to its last paragraph, the second of the two sections**

````
## Setting saved data aside

Setting saved data aside moves it out of the tracker's reach and deletes nothing, so the next start is empty. Do it to start fresh, or when the tracker couldn't read its saved data.

The tracker keeps its saved data in `data/`, inside `products/tracker18`. Stop the tracker first if it's running, by pressing Ctrl-C in its terminal. Then open a terminal at the top of your copy and type these commands.

```
cd products/tracker18
mkdir -p ~/tracker18-set-aside
mv data ~/tracker18-set-aside/$(date +%Y-%m-%d-%H%M%S)
```

Your saved data is in a new directory inside `tracker18-set-aside`, in your home directory. The new directory is named for the date and time you set the data aside, such as `2026-11-18-143205`. To list everything you've set aside, type `ls ~/tracker18-set-aside`.

If `mv` says there's no such file or directory, or the new directory is empty, there was no saved data.

Start the tracker again with `python3 main.py`. It starts empty, with no projects.
````

When the person sees it: they want to start fresh, or the tracker told them it couldn't read its saved
data and sent them here by this section's name.

### The product name in every page's title and header

These strings are fixed by the spec's rule CP-2: each is tracker17's string with `tracker17` replaced by
`tracker18`, and nothing else in it changes. `{project name}` is the project's name and `{task title}`
is the task's title, each exactly as the person typed it, a name of `tracker17` included.

**The product name in the header of every page**

> tracker18

**The title of the Projects page**

> Projects - tracker18

**The title of a project's Summary page**

> {project name}: Summary - tracker18

**The title of a project's Tasks page**

> {project name}: Tasks - tracker18

**The title of the All tasks page, with tasks and with none**

> All tasks - tracker18

**The title of a task's page**

> {task title} - tracker18

**The title of the page for an address with nothing at it, in both places it is shown**

> Not found - tracker18

**The title of the page shown when the saved data can't be read**

> The saved data can't be read - tracker18

**The title of the People page**

> People - tracker18

When the person sees them: on every page, in the browser tab and in the header, so a person running
tracker17 and tracker18 side by side can tell which one a page belongs to.

---

## Wording decisions

- **The opening is rewritten whole, not trimmed.** The design names only three sentences to drop
  (CP-24). The first paragraph's sentence about a surface "built on the tracker18 design system, with
  depth, 3D, motion and effects" is also untrue once this change lands, because the pages keep
  tracker17's look (CP-2, CP-3). CP-27 rules it out. "Effects" is also a banned word in `CONTENT.md` §
  Terminology as a name for motion. The new opening says what the folder holds on landing.
- **"For now" is the smaller true thing.** The request says the README holds only what exists now.
  So the opening states what tracker18 is today and gives the purpose by pointing at the finish line,
  instead of describing the new look it is meant to get.
- **The opening calls the two sections parts of the setup instructions.** The terminal line and the
  page for unreadable saved data both say "follow Setting saved data aside in the setup instructions",
  and CP-2 fixes both. Without that sentence, a reader would look for setup instructions the README
  does not name. No "Setup instructions" heading is added: the design names no such place, and the
  full instructions are the next station's work.
- **"Starting the tracker again" also covers the first start.** No other section of this README says
  how to start the tracker. The heading is fixed by the carried tests and by `CONTENT.md` §
  Traceability, so one sentence, "The same commands start it the first time.", carries the first start.
  It is true, because the same two commands start the tracker from a fresh copy.
- **The ready line is quoted in the "Starting the tracker again" section.** tracker17's README quotes it in
  "What the start prints", which tracker18's README does not have. Without it, the reader would not
  know when the tracker is ready or which address to open.
- **The refusal for an address already in use is quoted.** tracker17's README covers it only
  generically, in "What the start prints". It is the one refusal line that names tracker18's own
  address, so it is quoted in full (CP-5).
- **Left out, for the next station.** The Python version the tracker needs, and the warning that a
  `git clean` that removes ignored files deletes the saved data, belong to the written setup
  instructions. The spec puts those out of scope. The tests and the browsers they drive are left out
  by CP-27.
- **The example location keeps tracker17's form, `/Users/sam/copy/products/tracker18/data`.**
  `CONTENT.md` § What tracker18 carries says tracker18's own location stands in tracker17's example.
  It is a made-up home folder, and the paragraph after each block says the reader's own copy's
  location appears instead.
- **Every address shown is `http://127.0.0.1:8018`, and no other.** The design's README check pins
  every address to 8018. So the opening does not show tracker17's address, and it names tracker17
  without one.
- **The set-aside example date is `2026-11-18-143205`.** tracker17's example was a date of its own.
  The format is unchanged, so the date is only an example.
- **The page titles take no word from this run.** CP-2 fixes them. A title says "Tasks" and not
  "board" because CP-2 allows no other change, and the pages still show tracker17's list.
- **Banned-word check.** Each string above was searched for every word in `CONTENT.md`'s two banned
  tables, in every inflection, and for "Reopen", "Start", "Finish" and "Complete" as labels. It was
  also searched for the browser product names, Selenium, Playwright and `web/surface/`, which the
  design's README check refuses. The one hit is "finish line" in the opening. It names the file that
  says when tracker18 counts as done, and it is not a control label, so it stays. "Start" appears
  only as a verb in a sentence, never as a control label. The product carries no check that enforces its vocabulary on strings, so
  none was run.

---

## Findings for the Content Manager

- The carried page words, such as tracker17's lines that say a task left "the list" — the rule
  missing is which wording governs a page before the board is built. `CONTENT.md` § What tracker18
  carries reads "the list" as "the board". That assumes the board, and until the surface lands the
  pages show tracker17's list. CP-2 keeps those page words unchanged in this change. None of the
  strings written here names the list or the board, so none needed the rule.
- "Two parts of its setup instructions are in this file so far" — the rule missing is what the
  README calls itself while it holds only part of the setup instructions. `CONTENT.md` § Traceability
  ties the two headings to the setup instructions (UX-S1), and the tracker's own messages send the
  reader to "the setup instructions". The sentence was written to name only the two parts that exist,
  so the messages' pointer lands without claiming the rest.
