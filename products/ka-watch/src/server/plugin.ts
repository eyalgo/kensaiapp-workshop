import type { IncomingMessage, ServerResponse } from "node:http";
import { homedir } from "node:os";
import type { Plugin } from "vite";
import { findCore } from "./core-path.ts";
import { diskMachine } from "./disk-machine.ts";
import { FleetReader } from "./fleet-reader.ts";
import { HeldQuestions } from "./held-questions.ts";
import { type JsonObject, parseObject } from "./json.ts";
import { isFromHook, isFromPage } from "./senders.ts";

const NO_CORE =
  "ka-watch cannot find KensaiApp's core. Start it with KA_WATCH_CORE set to the core folder.";
const NOT_OPEN = "This question is no longer open here. Look in its terminal.";
const MOST_BYTES = 1_000_000;

function send(response: ServerResponse, status: number, body: unknown): void {
  response.writeHead(status, {
    "Content-Type": "application/json; charset=utf-8",
    "Cache-Control": "no-store",
  });
  response.end(JSON.stringify(body));
}

async function bodyOf(request: IncomingMessage): Promise<JsonObject | undefined> {
  const chunks: Buffer[] = [];
  let bytes = 0;
  for await (const chunk of request) {
    const part = Buffer.from(chunk);
    bytes += part.length;
    if (bytes > MOST_BYTES) return undefined;
    chunks.push(part);
  }
  return parseObject(Buffer.concat(chunks).toString("utf8"));
}

/** Takes a session's question from Claude Code's hook, and leaves the call open until it is answered. */
async function hold(held: HeldQuestions, request: IncomingMessage, response: ServerResponse) {
  if (!isFromHook(request)) return send(response, 403, { error: "Only a session may ask." });
  const call = await bodyOf(request);
  const hungUp =
    call &&
    held.hold(call, (decision) => {
      if (decision === undefined) return response.writeHead(204).end();
      const hookSpecificOutput = { hookEventName: "PermissionRequest", decision };
      return send(response, 200, { hookSpecificOutput });
    });
  if (hungUp === undefined) return send(response, 400, { error: "That is not a question." });
  response.on("close", hungUp);
}

/**
 * Serves `GET /api/fleet?open=<pid>`, which reads files; `POST /api/ask`, where a session's question
 * waits; and `POST /api/answer`, where the page answers it. It writes, starts and stops nothing.
 */
export function fleetApi(): Plugin {
  return {
    name: "ka-watch-fleet-api",
    async configureServer(server) {
      const core = await findCore(diskMachine, process.env, server.config.root);
      const held = new HeldQuestions();
      const reader =
        core === undefined
          ? undefined
          : new FleetReader({ machine: diskMachine, core, home: homedir(), held });

      const readFleet = async (request: IncomingMessage, response: ServerResponse) => {
        if (reader === undefined) return send(response, 503, { error: NO_CORE });
        const open = new URL(request.url ?? "/", "http://localhost").searchParams.get("open");
        send(response, 200, await reader.read(open === null ? undefined : Number(open)));
      };
      const answer = async (request: IncomingMessage, response: ServerResponse) => {
        if (!isFromPage(request))
          return send(response, 403, { error: "Only ka-watch's own page may answer." });
        const body = await bodyOf(request);
        // A fresh read lets go of a question that was answered in the terminal a moment ago.
        await reader?.read(undefined);
        if (body && held.answer(body["id"], body["picks"])) return send(response, 200, {});
        send(response, 409, { error: NOT_OPEN });
      };
      const serve = (
        path: string,
        handle: (request: IncomingMessage, response: ServerResponse) => Promise<void>,
      ) =>
        server.middlewares.use(path, (request, response) => {
          handle(request, response).catch((error: unknown) => {
            server.config.logger.error(`Cannot serve ${path}: ${String(error)}`);
            if (!response.headersSent)
              send(response, 500, { error: "ka-watch could not do that. Its terminal says why." });
          });
        });
      serve("/api/fleet", readFleet);
      serve("/api/ask", (request, response) => hold(held, request, response));
      serve("/api/answer", answer);
    },
  };
}
