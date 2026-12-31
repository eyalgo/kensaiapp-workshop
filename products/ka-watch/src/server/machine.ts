/** The end of a file: its text from the first whole line on, and whether anything came before. */
export type Tail = { readonly text: string; readonly isWhole: boolean };

/** What the readers ask of this computer. Every method answers for what is absent without throwing. */
export type Machine = {
  readonly readText: (path: string) => Promise<string | undefined>;
  readonly listFolder: (path: string) => Promise<readonly string[]>;
  readonly readTail: (path: string, maxBytes: number) => Promise<Tail | undefined>;
  /** Changes whenever the file does; undefined when there is no file. */
  readonly fingerprint: (path: string) => Promise<string | undefined>;
  readonly isRunning: (pid: number) => boolean;
};
