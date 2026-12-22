import type { Outcome, Reply } from "../bridge";

/** Whether a command ended the given way; a reply that is a view ended no way at all. */
export function endedWith(reply: Reply, outcome: Outcome): boolean {
  return "outcome" in reply && reply.outcome === outcome;
}
