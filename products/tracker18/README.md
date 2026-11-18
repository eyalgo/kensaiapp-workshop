# tracker18

This is tracker18, a small task tracker you run on your own machine and use in your browser. For now it is tracker17's tracker, copied into its own directory, with the same features, the same rules and the same look. It has its own address, http://127.0.0.1:8018, and its own saved data, and it imports nothing from tracker17.

Two parts of its setup instructions are in this file so far: Starting the tracker again, and Setting saved data aside.

What tracker18 is for, and what must be true before it counts as done, is written in its finish line, `system/projects/tracker18/finish_line.md`.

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

## What it is made of

- **Python** holds the tracker itself: the rules, the actions, the saved data, the pages it builds for the browser, and the start. It sits at the top of this directory, as tracker17's code does. tracker18 copies tracker17's code and imports nothing from it.

Behave scenarios describe the tracker's behaviour through the browser.

## Where the documents are

The product definition is in `docs/`:

- `docs/PRD.md` — what tracker18 is, who it is for, and what counts as done.
- `docs/SRS.md` — what it must do.
- `docs/UXD.md`, `docs/DESIGN.md` and `docs/CONTENT.md` — how it is used, how it looks and moves, and the words it shows.
- `docs/SDD.md` — how it is built.
- `docs/fdr.md` — its behaviour, which every change is built against.
- `docs/adr/` and `docs/nfdr.md` — the architecture decisions and the quality rules.

The record of how each change is made is in `system/projects/tracker18`.
