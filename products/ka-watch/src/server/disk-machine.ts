import { open, readdir, readFile, stat } from "node:fs/promises";
import type { Machine } from "./machine.ts";

const LINE_FEED = 10;

function hasCode(error: unknown, code: string): boolean {
  return error instanceof Error && "code" in error && error.code === code;
}

/** What `read` gives, or undefined when the file or folder is not there. */
async function unlessAbsent<Value>(read: () => Promise<Value>): Promise<Value | undefined> {
  try {
    return await read();
  } catch (error) {
    if (hasCode(error, "ENOENT")) return undefined;
    throw error;
  }
}

async function readEnd(path: string, maxBytes: number) {
  const file = await open(path, "r");
  try {
    const { size } = await file.stat();
    const start = Math.max(0, size - maxBytes);
    const buffer = Buffer.alloc(size - start);
    const { bytesRead } = await file.read(buffer, 0, buffer.length, start);
    const bytes = buffer.subarray(0, bytesRead);
    // Cut on the byte, not the text: the read may start inside a character.
    const from = start === 0 ? 0 : bytes.indexOf(LINE_FEED) + 1;
    return { text: bytes.toString("utf8", from), isWhole: start === 0 };
  } finally {
    await file.close();
  }
}

export const diskMachine: Machine = {
  readText: (path) => unlessAbsent(() => readFile(path, "utf8")),
  listFolder: async (path) => (await unlessAbsent(() => readdir(path))) ?? [],
  readTail: (path, maxBytes) => unlessAbsent(() => readEnd(path, maxBytes)),
  fingerprint: async (path) => {
    const found = await unlessAbsent(() => stat(path));
    return found && `${found.ino}:${found.size}:${found.mtimeMs}`;
  },
  isRunning: (pid) => {
    try {
      // Signal 0 is delivered to nobody. It only asks whether the process exists.
      return process.kill(pid, 0);
    } catch (error) {
      return hasCode(error, "EPERM");
    }
  },
};
