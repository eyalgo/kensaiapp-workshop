# ka-watch

A local web page that shows every KensaiApp on-call session on this computer, and what each one is saying. You still
run the sessions in the terminal. You can answer their questions here.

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

A session that has asked you a question turns red and says "Waiting for you". Answer it in
its terminal, or on the page once you have done the setup below.

## Answer questions on the page

Add this hook to `~/.claude/settings.json`, inside `"hooks"`. It covers every Claude Code session on your computer.

```json
"PermissionRequest": [
  {
    "matcher": "AskUserQuestion",
    "hooks": [{ "type": "http", "url": "http://127.0.0.1:4820/api/ask", "timeout": 86400 }]
  }
]
```

A question then shows its answers as buttons. One question with one answer is sent by your click. For several questions,
or a question that takes several answers, pick them and press **Send answer**. You can also type your own answer.

The terminal shows the same question, and the first answer counts. If ka-watch is not running, or you restart it while a
question is open, answer that question in the terminal. Permission requests, such as "may I run this command?", are
always answered in the terminal.

## Get notified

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
host name. Only the page itself can send an answer: other websites are refused. It saves nothing, and an answer goes
only to the session that asked. Its one outside request is for its two typefaces, from Google Fonts.

## Check it

```sh
pnpm format && pnpm lint && pnpm typecheck && pnpm test
```
