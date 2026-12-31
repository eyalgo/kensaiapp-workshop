/** What the server tells the page. Both sides import these shapes and nothing else of each other. */

export type SessionState = "waiting" | "working" | "background" | "idle" | "unknown";

export type Session = {
  readonly pid: number;
  readonly name: string;
  readonly instance: string;
  readonly projects: readonly string[];
  readonly keepsQueue: boolean;
  readonly state: SessionState;
  /** Milliseconds since the epoch, or null where the session has not said. */
  readonly stateSince: number | null;
  /** The session's latest words, for the list. */
  readonly latest: string | null;
};

export type Option = { readonly label: string; readonly description: string };

export type Question = {
  readonly text: string;
  readonly options: readonly Option[];
  readonly takesSeveral: boolean;
};

/** A question the page can answer: the id to answer it by, and whether an answer has gone. */
export type Reply = { readonly id: string; readonly isSent: boolean };

export type Entry =
  | { readonly kind: "said"; readonly id: string; readonly at: string; readonly text: string }
  | { readonly kind: "owner"; readonly id: string; readonly at: string; readonly text: string }
  | {
      readonly kind: "step";
      readonly id: string;
      readonly at: string;
      readonly label: string;
      readonly detail: string;
    }
  | {
      readonly kind: "question";
      readonly id: string;
      readonly at: string;
      readonly questions: readonly Question[];
      readonly isAnswered: boolean;
      /** Null where only the session's terminal can answer. */
      readonly reply: Reply | null;
    };

export type Output = {
  readonly pid: number;
  readonly entries: readonly Entry[];
  /** True when the conversation holds more than is shown. */
  readonly hasEarlier: boolean;
};

export type FleetReading = {
  readonly sessions: readonly Session[];
  readonly output: Output | null;
};
