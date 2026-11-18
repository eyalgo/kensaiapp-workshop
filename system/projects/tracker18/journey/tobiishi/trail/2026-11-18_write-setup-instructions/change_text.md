# Change Text — tracker18's written setup instructions, proved by a fresh-clone test

**Date:** 2026-11-18
**Category:** feature
**Behaviour:** changing

---

## Text

Every place below is a part of tracker18's setup instructions, in the order the design's
`Publishes text:` line names them. The setup instructions have one state, the one a person reads them
in, so each part carries one block.

**How to read a block.** Each block is the part's text exactly as it goes into the README. It starts
with the line after the block's opening four-backtick fence and ends with the line before its closing
fence. A part with a heading carries its heading as its first line. Three-backtick fences inside a block
are the README's own command blocks, and they are part of the text. Blank lines are part of the text.

**The one value in a block that is not a word.** The part that makes the copy holds the line
`git clone https://github.com/<owner>/<repository>`. In the README, `<owner>/<repository>` is replaced
by the repository's public address that `kensaiapp.md` § *What this is about* names, with no `.git`
suffix. The design fixes that address, and this record may not name it, so it is written here in the
form `records_name_no_machine.md` sets. Nothing else in any block is a placeholder.

**What is not here.** The title line, `# tracker18`, stays as it is. The sections `Starting the tracker
again` and `Setting saved data aside` stay byte for byte as they are at the base, and sit between
*Where the saved data is kept* and *Running the tests*. The sections `What it is made of` and `Where
the documents are` move above *What you need* with their text unchanged. The design's line names none
of these four, so this file gives no words for them.

### The opening, under the title

**The setup instructions, as read**

````markdown
This is tracker18, a small task tracker you run on your own machine and use in your browser. It exists to show what Claude design can do with a real product. For now it is tracker17's tracker, copied into its own directory. It keeps the same features, the same rules and the same look. It has its own address, http://127.0.0.1:8018, and its own saved data, and it imports nothing from tracker17.

The setup instructions start at What you need and run to the end of this file. Read them in order, and type each command in a terminal exactly as shown. The last part, Running tracker17 beside it, is optional.

Its finish line, `system/projects/tracker18/finish_line.md`, says what tracker18 is for and what must be true before it counts as done.
````

When the person sees it: they have just opened the README. They learn what tracker18 is, why it exists, and where the steps start.

### The prerequisites

**The setup instructions, as read**

````markdown
## What you need

The tracker needs Python 3.11 or later. To see which version you have, type this command.

```
python3 --version
```

If it shows a version lower than 3.11, or the terminal can't find `python3`, install Python 3.11 or later. Then type the command again.

The tracker runs on macOS and Linux. It has been checked on macOS only. Windows isn't supported.

Making your copy needs `git` and a network connection. Once your copy is made, the tracker needs only Python. It needs no network connection, no `git` and no uv.

Only the tests need uv. Setting up the tests also needs a network connection, once, to fetch their dependencies. Running the tests says how to install uv.
````

When the person sees it: they haven't made a copy yet. They find out whether their machine can run the tracker, and what to install first.

### The fresh-copy commands and what they do

**The setup instructions, as read**

````markdown
## Making your copy and starting the tracker

Open a terminal in the directory where you want your copy made. Then type these commands.

```
git clone https://github.com/<owner>/<repository>
cd kensaiapp-workshop/products/tracker18
python3 main.py
```

The first command makes your copy, in a new directory named `kensaiapp-workshop`. That directory is the top of your copy, the one that holds `products`. The second command moves into the tracker's directory, `products/tracker18`, inside your copy. The third command starts the tracker. The second and third commands install nothing and need no network connection.
````

When the person sees it: they have what the prerequisites name. They type three commands and their tracker starts.

### What the start prints

**The setup instructions, as read**

````markdown
## What the start prints

When the tracker is ready, the terminal shows one line like this one.

```
The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at /Users/sam/copy/products/tracker18/data.
```

The line names the address to open and where your saved data is kept. Your own copy's location appears in place of `/Users/sam/copy/products/tracker18/data`.

Once the line shows, open http://127.0.0.1:8018 in your browser to see the Projects page. The tracker keeps running until you stop it. To stop it, press Ctrl-C in its terminal.

If the line starts with `The tracker didn't start` instead, this start has stopped. The line says why and what to do next.
````

When the person sees it: they have just typed `python3 main.py`. They learn which line means the tracker is ready, which address to open, and how to stop it.

### Where the saved data is kept

**The setup instructions, as read**

````markdown
## Where the saved data is kept

The tracker keeps its saved data in `data/`, inside `products/tracker18` in your copy. It's the same directory whichever directory you start the tracker from, and the start prints its full location.

Git ignores `data/`, so the saved data isn't committed with your changes. For the same reason, a clean that removes ignored files deletes the saved data. Both `git clean -fdX` and `git clean -fdx` delete it.
````

When the person sees it: their tracker is running. They learn where their work is kept and which command would delete it.

### Running the test suite

**The setup instructions, as read**

````markdown
## Running the tests

The tests need uv, which the tracker itself doesn't. Install uv first. Get it from https://docs.astral.sh/uv/getting-started/installation/.

Stop the tracker first if it's running, by pressing Ctrl-C in its terminal. One test starts a tracker of its own at http://127.0.0.1:8018, and it doesn't pass while anything else answers there.

Then open a terminal at the top of your copy and type these commands.

```
cd products/tracker18
uv sync --locked
uv run pytest tests/
```

`uv sync --locked` makes the tests' virtual environment and installs the test dependencies into it. It's the only one of the three commands that needs a network connection. `uv run pytest tests/` runs the tests in that virtual environment.

In a new terminal, run the tests again inside `products/tracker18` with `uv run pytest tests/`. It uses the virtual environment `uv sync --locked` already made.

For every test to pass, your copy needs to be a Git repository, with `git` on the path. A copy made with `git clone` is one. If either is missing, as in a copy unpacked from a download, some tests don't pass. The tracker itself needs neither a Git repository nor `git`.
````

When the person sees it: they have a working tracker and want to run its tests. They install uv, stop the tracker, and type three commands.

### Running tracker17 beside it

**The setup instructions, as read**

````markdown
## Running tracker17 beside it

This part is optional, and nothing earlier in these setup instructions depends on it. Your copy also holds tracker17, the tracker that tracker18 was copied from. You can run the two at once to compare them.

You don't need to stop tracker18 first. Open a second terminal at the top of your copy and type these commands.

```
cd products/tracker17
python3 main.py
```

When tracker17 is ready, its terminal shows its own start line. Open http://127.0.0.1:8017 in your browser to see tracker17's Projects page. If tracker18 is running, it keeps running at http://127.0.0.1:8018.

The two trackers run at once, whichever you start first. Each keeps its own saved data, and neither reads or changes the other's. To stop either one, press Ctrl-C in its terminal.
````

When the person sees it: they have finished the main path, and may want to compare tracker18 with the tracker it was copied from. They start tracker17 in a second terminal.

---

## Wording decisions

- **The opening says why tracker18 exists as "It exists to show what Claude design can do with a real product", not RN-10's "built to show".** "Built to show" can be read as a look that is already built. CP-34 forbids any sentence that says the new look exists. "Exists to show" states only the purpose, and the next sentences say the look is tracker17's for now. The words "with a real product" are PRD § Purpose's own.
- **The base opening's 22-word sentence about the copy is split into two.** tracker17's Grammar and mechanics, which CONTENT carries, sets 20 words as the most a sentence may hold. "For now it is tracker17's tracker, copied into its own directory." and "It keeps the same features, the same rules and the same look." each fit, and they say what the base sentence said.
- **The opening says where the steps start and that the last part is optional.** CP-33 puts the two other sections, *What it is made of* and *Where the documents are*, between the opening and the prerequisites. Without a pointer, a reader who reads from the top may not know that the steps begin after those two sections. The sentence names the heading *What you need*, and it names the optional part so the reader knows they can stop before it. This follows tracker17's "Read them in order, and type each command in a terminal exactly as shown."
- **The base sentence "Two parts of its setup instructions are in this file so far" is gone, and nothing replaces it.** CP-33 removes it because the change makes it false.
- **The finish-line sentence stays in the opening, reworded to fit 20 words.** The base sentence has 21 words, and tracker17's 20-word limit, which CONTENT carries, binds it. The new sentence names the same file and says the same two things. It is true at the base and after the change, because the file `system/projects/tracker18/finish_line.md` exists. CP-33 allows text that describes what tracker18 has today.
- **The prerequisites name no web address for installing Python.** tracker17's setup instructions give one. CP-48 fixes the README's web addresses as exactly four, and an address for Python is not one of them. So the sentence says what to do, which is to install Python 3.11 or later and type the command again, and names no address.
- **The prerequisites say what the tracker needs once the copy exists as "needs only Python", not "needs nothing else".** "Nothing else" sits two paragraphs after the Python requirement, and a reader could take it to mean that the tracker needs nothing at all. "Only Python" is the true and complete thing.
- **No sentence says that nothing asks for a sign-up, a key or a payment.** CP-39 asks that no step asks for one, and the README meets it by asking for none. A sentence saying so would need words that the README's absence test refuses, and tracker17's banned words list includes "account".
- **Part 3's heading is "Making your copy and starting the tracker", not tracker17's "From a fresh copy to the tracker in your browser".** Here the reader has no copy yet, and the first command makes it. A heading that started from a fresh copy would describe a step the reader hasn't taken. The new heading names the two things the three commands do.
- **Part 3 says that `kensaiapp-workshop` is the top of the copy, the one that holds `products`.** Every later part, *Starting the tracker again* and *Setting saved data aside* included, tells the reader to open a terminal "at the top of your copy". Without this sentence, the reader doesn't know which directory that is. The words "the one that holds `products`" repeat the definition that *Starting the tracker again* gives.
- **Part 3 says that only the second and third commands need no network connection, not that none of the three does.** `git clone` fetches the copy, so a claim that none of the three needs a network connection would be false. tracker17's "Neither command installs anything or needs a network connection" covered two commands that didn't include a clone.
- **Part 4 adds what a start that is refused prints.** On a fresh copy the tracker can still refuse to start, for example when something else already uses its address. The line it prints then begins `The tracker didn't start`, and no part between the commands and the Projects page said so. The two sentences are tracker17's own, and "this start has stopped" is the term tracker17's Terminology fixes for this case. The full lines are in *Starting the tracker again*, which is unchanged.
- **Part 4 doesn't mention the line about saved data the tracker can't read.** That line needs saved data, and a fresh copy has none. *Starting the tracker again* still explains it.
- **Part 5's clean commands are `git clean -fdX` and `git clean -fdx`, not tracker17's `git clean -dX` and `git clean -dx`.** Git's default setting refuses a clean that has no `-f`, so the forms without it may delete nothing. The forms with `-f` are the ones that delete the saved data, and the spec's own example uses `git clean -fdX`.
- **Part 5 says "Git ignores `data/`" where the spec says that version control ignores the saved data.** The product's version control is Git, and the command the next sentence names is a Git command. The suite's `test_data_is_ignored_by_version_control` is the fact behind both sentences.
- **Part 8 tells the reader to stop the tracker before running the tests.** A reader who reads from the top still has the tracker from part 3 running at `http://127.0.0.1:8018`. The new fresh-clone test then fails, because something already answers at that address (CP-50). No part said so, and the reader would meet a test that doesn't pass for a reason nothing in the README gives. The sentence claims only what CP-50 establishes, that one test doesn't pass while anything else answers there. It doesn't say how many tests are affected.
- **Part 8 says "some tests don't pass" in a copy that isn't a Git repository, not tracker17's "1 test doesn't pass".** The count isn't fixed by anything this run can check. It is at least two after this change, because the fresh-clone test needs a Git repository as well as `test_data_is_ignored_by_version_control`. "Some" is the true thing that stays true as tests are added.
- **Part 8 adds "A copy made with `git clone` is one."** It tells the reader who followed part 3 that their copy already meets the condition, so they don't have to work it out.
- **Part 8 doesn't carry tracker17's sentences about the end-to-end tests, their browser, Linux packages or where the virtual environment must be kept.** CP-47 keeps the end-to-end tests and their browsers out of the README, and the rule about where the virtual environment sits is tracker17's. Nothing in this change checks it for tracker18.
- **Part 8's network sentence is "It's the only one of the three commands that needs a network connection".** CP-45 asks that `uv sync --locked` be named as the step that needs it, once. The prerequisites say "once", and the sentence about running the tests again in a new terminal says that the virtual environment is already made. This sentence names the command without claiming how uv behaves on a later run, which this run can't check.
- **Part 9 says "optional" in its first sentence, not in its heading.** CP-46 allows either. A heading such as "Optional: running tracker17 beside it" would need a colon, which tracker17's banned punctuation rule doesn't allow in a heading. In the first sentence, "optional" sits beside the reason the reader can skip the part.
- **Part 9 says "You don't need to stop tracker18 first" and "If tracker18 is running, it keeps running".** A reader who followed part 8 may have stopped tracker18 for the tests. A sentence saying that tracker18 "keeps running" would then be false. The conditional says only what is true either way.
- **No sentence starts with `tracker18` or `tracker17`.** tracker17's Case rule, which CONTENT carries, says the product name never starts a sentence. Each sentence that names a tracker first is worded so that another word leads.
- **The banned words were checked in every string.** Every string was searched for CONTENT's banned words and tracker17's, which CONTENT carries, and for the words the README's own tests refuse. The tests refuse "driver", "end-to-end", "theme", "pause", the browser names, Selenium, Playwright and `web/surface`. A test the design adds refuses "sign up", "sign-up", "sign in", "account", "password", "payment" and "api key". The search found no hit, and the assembled README passed every structure check the design sets for its parts. No string has an em dash, a semicolon, an exclamation mark or an ellipsis. No colon appears outside an address.
- **The two sections the design moves, *What it is made of* and *Where the documents are*, break three of tracker17's carried rules and are left as they are.** The rules are banned punctuation, through the em dashes in the documents list and the colons after "itself" and "`docs/`", and sentence endings, through list items that are not sentences. The third is Case, because one sentence starts with "tracker18". The design's `Publishes text:` line doesn't name these sections, and this skill gives no words for a place the line doesn't name. A later change whose design names them can reword them.

---

## Findings for the Content Manager

- **The sentences "The setup instructions start at What you need and run to the end of this file.", "The last part, Running tracker17 beside it, is optional." and "Running the tests says how to install uv."** — The missing rule is how the setup instructions point at one of their own headings, other than the two fixed ones. tracker17's Terminology row for `Starting the tracker again` and `Setting saved data aside` says only that a string pointing at one of those two quotes its heading exactly. It doesn't say whether the heading is set in quotes, in italics or bare, or whether the rule covers any other heading. — Meanwhile each sentence names the heading bare, word for word, the way the existing text does in "follow Setting saved data aside in the setup instructions".
