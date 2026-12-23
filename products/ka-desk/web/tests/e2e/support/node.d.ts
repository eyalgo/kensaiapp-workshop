/**
 * The few Node.js calls the test code makes, declared here because the package carries no
 * `@types/node` (its dependency list is the design's, QC-24). Layer 5's helper and the layer-6
 * cycle test are the code that runs on Node, and each declaration is only as wide as its use there.
 */

declare module "node:child_process" {
  interface Readable {
    on(event: "data", listener: (chunk: { toString(): string }) => void): void;
  }
  export interface ChildProcess {
    readonly pid?: number;
    readonly stdout: Readable | null;
    readonly stderr: Readable | null;
    readonly exitCode: number | null;
    on(event: "exit", listener: () => void): void;
  }
  export function spawn(
    command: string,
    args: string[],
    options: {
      cwd: string;
      env: Record<string, string>;
      stdio: ["ignore", "pipe", "pipe"];
      detached: true;
    },
  ): ChildProcess;
  export function execFileSync(
    file: string,
    args: string[],
    options: { cwd: string; encoding: "utf8"; maxBuffer: number },
  ): string;
  export function spawnSync(
    file: string,
    args: string[],
    options: { cwd: string; encoding: "utf8" },
  ): { error?: Error; status: number | null; stdout: string; stderr: string };
}

declare module "node:url" {
  export function fileURLToPath(url: URL): string;
}

declare module "node:fs" {
  export function mkdtempSync(prefix: string): string;
  export function realpathSync(path: string): string;
  export function mkdirSync(path: string, options: { recursive: true }): void;
  export function writeFileSync(path: string, data: string, options?: { mode: number }): void;
  export function readFileSync(path: string, encoding: "utf8"): string;
  export function copyFileSync(from: string, to: string): void;
  export function existsSync(path: string): boolean;
  export function readdirSync(path: string, options: { recursive: true }): string[];
  export function statSync(path: string): { isFile(): boolean };
  export function chmodSync(path: string, mode: number): void;
  export function renameSync(from: string, to: string): void;
  export function rmSync(path: string, options: { recursive: true; force: true }): void;
}

declare module "node:os" {
  export function tmpdir(): string;
}

declare module "node:path" {
  export function join(...parts: string[]): string;
  export function basename(path: string): string;
  export function dirname(path: string): string;
  export function resolve(...parts: string[]): string;
}

declare const process: {
  readonly env: Record<string, string | undefined>;
  readonly execPath: string;
  kill(pid: number, signal: string): true;
};
