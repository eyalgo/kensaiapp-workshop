import type { Reply } from "./port";

/** Reads a core reply from parsed JSON, refusing anything that is neither a view nor an outcome. */
export function readReply(json: unknown): Reply {
  if (typeof json === "object" && json !== null && ("view" in json || "outcome" in json)) {
    return json as Reply;
  }
  throw new Error("the core's reply is neither a view nor an outcome");
}

/** Turns anything thrown into an `Error`, so a caller never has to read a bare string. */
export function asError(thrown: unknown): Error {
  return thrown instanceof Error ? thrown : new Error(String(thrown));
}
