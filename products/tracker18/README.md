# tracker18

This is tracker18, a small task tracker you run on your own machine and use in your browser. It exists to show what Claude design can do with a real product. For now it is tracker17's tracker, copied into its own directory. It keeps the same features, the same rules and the same look. It has its own address, http://127.0.0.1:8018, and its own saved data, and it imports nothing from tracker17.

The setup instructions start at What you need and run to the end of this file. Read them in order, and type each command in a terminal exactly as shown. The last part, Running tracker17 beside it, is optional.

Its finish line, `system/projects/tracker18/finish_line.md`, says what tracker18 is for and what must be true before it counts as done.

## What it is made of

- **Python** holds the tracker itself: the rules, the actions, the saved data, the pages it builds for the browser, and the start. It sits at the top of this directory, as tracker17's code does. tracker18 copies tracker17's code and imports nothing from it.
- **JavaScript** will hold one small script that every page runs, for the motion the new design adds. It isn't written yet.
- **Shell** holds one bash command, `images/build.sh`, that builds the two browser images the end-to-end tests run Chrome and Firefox in. It is setup for the tests and no part of the tracker.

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

## What you need

The tracker needs Python 3.11 or later. To see which version you have, type this command.

```
python3 --version
```

If it shows a version lower than 3.11, or the terminal can't find `python3`, install Python 3.11 or later. Then type the command again.

The tracker runs on macOS and Linux. It has been checked on macOS only. Windows isn't supported.

Making your copy needs `git` and a network connection. Once your copy is made, the tracker needs only Python. It needs no network connection, no `git` and no uv.

Only the tests need uv. Setting up the tests also needs a network connection, once, to fetch their dependencies. Running the tests says how to install uv.

## Making your copy and starting the tracker

Open a terminal in the directory where you want your copy made. Then type these commands.

```
git clone https://github.com/eyalgo/kensaiapp-workshop
cd kensaiapp-workshop/products/tracker18
python3 main.py
```

The first command makes your copy, in a new directory named `kensaiapp-workshop`. That directory is the top of your copy, the one that holds `products`. The second command moves into the tracker's directory, `products/tracker18`, inside your copy. The third command starts the tracker. The second and third commands install nothing and need no network connection.

## What the start prints

When the tracker is ready, the terminal shows one line like this one.

```
The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at /Users/sam/copy/products/tracker18/data.
```

The line names the address to open and where your saved data is kept. Your own copy's location appears in place of `/Users/sam/copy/products/tracker18/data`.

Once the line shows, open http://127.0.0.1:8018 in your browser to see the Projects page. The tracker keeps running until you stop it. To stop it, press Ctrl-C in its terminal.

If the line starts with `The tracker didn't start` instead, this start has stopped. The line says why and what to do next.

## Where the saved data is kept

The tracker keeps its saved data in `data/`, inside `products/tracker18` in your copy. It's the same directory whichever directory you start the tracker from, and the start prints its full location.

Git ignores `data/`, so the saved data isn't committed with your changes. For the same reason, a clean that removes ignored files deletes the saved data. Both `git clean -fdX` and `git clean -fdx` delete it.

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

## Running tracker17 beside it

This part is optional, and nothing earlier in these setup instructions depends on it. Your copy also holds tracker17, the tracker that tracker18 was copied from. You can run the two at once to compare them.

You don't need to stop tracker18 first. Open a second terminal at the top of your copy and type these commands.

```
cd products/tracker17
python3 main.py
```

When tracker17 is ready, its terminal shows its own start line. Open http://127.0.0.1:8017 in your browser to see tracker17's Projects page. If tracker18 is running, it keeps running at http://127.0.0.1:8018.

The two trackers run at once, whichever you start first. Each keeps its own saved data, and neither reads or changes the other's. To stop either one, press Ctrl-C in its terminal.
