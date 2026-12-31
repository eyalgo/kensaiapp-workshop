# ka-watch

A local web page that shows every KensaiApp on-call session on this computer, and what each one is saying. You still
run the sessions in the terminal. ka-watch only reads.

## Start it

You need Node.js 24 or later and pnpm.

```sh
pnpm install
pnpm start
```

The page opens at <http://127.0.0.1:4820>. It reads again every two seconds.

ka-watch finds KensaiApp's core through the `CORE=` line of the nearest `.env` at or above this folder. To name the core
yourself, set `KA_WATCH_CORE` to its folder.

## What it shows

- **On the left**, each on-call session: its name, its instance, what it carries, its state and its latest words.
- **On the right**, the output of the session you picked. Its steps are folded together between the things it said.
- **On the water**, a stone for each of the first six sessions. A ball hops on a stone while its session works.

A session that has asked you a question turns red and says "Waiting for you". You answer it in its terminal.

Press **Turn on notifications** once and allow them, and your computer tells you when a session starts waiting. Click the
notification to open that session. This needs the page open in a tab, which can be in the background. A tab that has been
in the background for more than a few minutes can be up to a minute late.

## Where it reads from

There is no list to keep. A session that goes on call writes a record in its instance, under `system/logs/on-call/`, and
ka-watch reads those records from every instance that shares the core. Claude Code's own files under `~/.claude` give it
the session's state and its conversation. A session that has ended drops off the page.

It shows the last part of a long conversation, up to 300 entries. These Claude Code files are not a published format, so
a new version of Claude Code may change them.

## Who can see it

The page holds private conversations, so it is served to this computer only, and it refuses requests made under another
host name. It saves nothing and sends the conversations nowhere. Its one outside request is for its two typefaces, from
Google Fonts.

## Check it

```sh
pnpm format && pnpm lint && pnpm typecheck && pnpm test
```
