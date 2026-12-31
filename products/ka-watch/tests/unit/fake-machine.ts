import type { Machine } from "../../src/server/machine";

/** A computer that holds `files` by path and runs the processes in `running`. */
export function fakeMachine(
  files: { readonly [path: string]: string },
  running: readonly number[] = [],
): Machine {
  return {
    readText: async (path) => files[path],
    listFolder: async (path) =>
      Object.keys(files)
        .filter((file) => file.startsWith(`${path}/`))
        .map((file) => file.slice(path.length + 1)),
    readTail: async (path) => {
      const text = files[path];
      return text === undefined ? undefined : { text, isWhole: true };
    },
    fingerprint: async (path) => files[path],
    isRunning: (pid) => running.includes(pid),
  };
}
