import { dirname, join } from "node:path";
import type { Machine } from "./machine.ts";

const CORE_LINE = /^CORE=(.+)$/m;

/**
 * The folder of the shared KensaiApp core: `KA_WATCH_CORE` where it is set, else the `CORE=` line of
 * the nearest `.env` at or above `from`, which is where an instance names the core it reads.
 */
export async function findCore(
  machine: Pick<Machine, "readText">,
  environment: { readonly [name: string]: string | undefined },
  from: string,
): Promise<string | undefined> {
  if (environment["KA_WATCH_CORE"]) return environment["KA_WATCH_CORE"];
  for (let folder = from; ; folder = dirname(folder)) {
    const text = await machine.readText(join(folder, ".env"));
    const core = text === undefined ? undefined : CORE_LINE.exec(text)?.[1]?.trim();
    if (core) return core;
    if (dirname(folder) === folder) return undefined;
  }
}
