import type { IncomingMessage, ServerResponse } from "node:http";
import { homedir } from "node:os";
import type { Plugin } from "vite";
import { findCore } from "./core-path.ts";
import { diskMachine } from "./disk-machine.ts";
import { FleetReader } from "./fleet-reader.ts";

const NO_CORE =
  "ka-watch cannot find KensaiApp's core. Start it with KA_WATCH_CORE set to the core folder.";

function send(response: ServerResponse, status: number, body: unknown): void {
  response.writeHead(status, {
    "Content-Type": "application/json; charset=utf-8",
    "Cache-Control": "no-store",
  });
  response.end(JSON.stringify(body));
}

/** Serves `GET /api/fleet?open=<pid>`. It reads files and writes, starts and stops nothing. */
export function fleetApi(): Plugin {
  return {
    name: "ka-watch-fleet-api",
    async configureServer(server) {
      const core = await findCore(diskMachine, process.env, server.config.root);
      const reader =
        core === undefined
          ? undefined
          : new FleetReader({ machine: diskMachine, core, home: homedir() });
      const answer = async (request: IncomingMessage, response: ServerResponse) => {
        if (reader === undefined) return send(response, 503, { error: NO_CORE });
        const open = new URL(request.url ?? "/", "http://localhost").searchParams.get("open");
        send(response, 200, await reader.read(open === null ? undefined : Number(open)));
      };
      server.middlewares.use("/api/fleet", (request, response) => {
        answer(request, response).catch((error: unknown) => {
          server.config.logger.error(`Cannot read the fleet: ${String(error)}`);
          send(response, 500, { error: "ka-watch could not read the on-call sessions." });
        });
      });
    },
  };
}
