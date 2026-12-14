/**
 * The layer-5 helper: builds ka-desk's test build once, and starts it for one test on a scratch Mac
 * made of a temporary home, a fake login shell, a scripted chooser answer, a help record and a file
 * standing for macOS's reduced-motion setting, absent, so the setting reads as off.
 *
 * The contract with the program is the one `.behave/features/ka_desk.py` states: no argument, a
 * scratch working folder, only the environment variables named here, one address line on standard
 * output, and SIGTERM to its process group to quit.
 */

import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  realpathSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { test as base } from "@playwright/test";

const APP_PACKAGE = "ka-desk-app";
const BRIDGE_LINE_START = "ka-desk test bridge: ";
const ADDRESS_TIMEOUT_MS = 90_000;
const PROGRAM_VARIABLE = "KA_DESK_TEST_PROGRAM";

/** The folder that holds `Cargo.toml`: the product's, two levels above this file's folder under `web/`. */
const PRODUCT_FOLDER = resolve(dirname(new URL(import.meta.url).pathname), "../../../..");

/** The scripted journey server, a Node script that stands in for KensaiApp's own. */
const SCRIPTED_SERVER = join(
  dirname(new URL(import.meta.url).pathname),
  "scripted-journey-server.mjs",
);

/** The program names of the three tools KensaiApp needs. */
const TOOLS = ["claude", "git", "uv"] as const;

/** The bundle identifier the settings folder is named for. */
const SETTINGS_FOLDER = "Library/Application Support/app.kensaiapp.ka-desk";

/** The two entries a KensaiApp core holds (QC-42). */
const CORE_ENTRIES = ["tools/locked_python.sh", "mcp/kensaiapp_server.py"];

/** Builds this run's isolated test executable and returns its cleanup for Playwright's teardown. */
export default function buildTestProgram(): () => void {
  const output = execFileSync(
    "cargo",
    [
      "build",
      "--locked",
      "-p",
      APP_PACKAGE,
      "--features",
      "test-bridge",
      "--message-format=json-render-diagnostics",
    ],
    { cwd: PRODUCT_FOLDER, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
  );
  for (const line of output.split("\n")) {
    if (!line.startsWith("{")) continue;
    const message = JSON.parse(line) as {
      reason?: string;
      executable?: string | null;
      target?: { name?: string; kind?: string[] };
    };
    if (
      message.reason === "compiler-artifact" &&
      message.target?.name === APP_PACKAGE &&
      message.target.kind?.includes("bin") === true &&
      typeof message.executable === "string"
    ) {
      // Keep this build apart from Cargo's shared output: https://doc.rust-lang.org/cargo/reference/workspaces.html
      const folder = mkdtempSync(join(tmpdir(), "ka-desk-test-program-"));
      const program = join(folder, APP_PACKAGE);
      copyFileSync(message.executable, program);
      process.env[PROGRAM_VARIABLE] = program;
      // https://playwright.dev/docs/test-global-setup-teardown#option-2-configure-globalsetup-and-globalteardown
      return () => rmSync(folder, { recursive: true, force: true });
    }
  }
  throw new Error(`cargo build -p ${APP_PACKAGE} --features test-bridge reported no executable`);
}

function write(path: string, text: string, mode = 0o644): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text, { mode });
  // A file that was there keeps the mode it had; the caller's mode is what it asked for.
  chmodSync(path, mode);
}

function lines(path: string): string[] {
  return existsSync(path)
    ? readFileSync(path, "utf8")
        .split("\n")
        .filter((line) => line !== "")
    : [];
}

/** The three reading tools, which the scripted server offers unless a test says otherwise. */
export const READING_TOOLS = ["read_journey", "read_change_step", "read_walk_states"] as const;

/** What the scripted server is told to do; it reads this afresh at each message. */
export type Control = {
  tools: readonly (typeof READING_TOOLS)[number][];
  answers: Record<string, Record<string, unknown>>;
  refusals: Record<string, string>;
  exit: boolean;
  down: boolean;
};

/** One call the scripted server received, and when (milliseconds since the epoch). */
export type Call = {
  tool: string;
  arguments: { instance_root: string; project: string };
  at: number;
};

/** The test's hold on one scripted journey server: what it answers, and what it was asked. */
export class ScriptedServer {
  readonly #folder: string;
  #control: Control = {
    tools: READING_TOOLS,
    answers: {},
    refusals: {},
    exit: false,
    down: false,
  };

  constructor(folder: string) {
    this.#folder = folder;
    mkdirSync(folder, { recursive: true });
    this.#write();
  }

  /** Changes what the server says, from the next message on; returns the moment it took effect. */
  set(change: Partial<Control>): number {
    this.#control = { ...this.#control, ...change };
    this.#write();
    return Date.now();
  }

  /** Sets which of the reading tools the server says it has. */
  offer(tools: Control["tools"]): number {
    return this.set({ tools });
  }

  /** Sets what one reading answers. */
  answer(tool: string, answer: Record<string, unknown>): number {
    return this.set({ answers: { ...this.#control.answers, [tool]: answer } });
  }

  /** How many times a server process was started. */
  starts(): number {
    return lines(join(this.#folder, "starts.log")).length;
  }

  /** Each call the server received. */
  calls(): Call[] {
    return lines(join(this.#folder, "calls.log")).map((line) => JSON.parse(line) as Call);
  }

  #write(): void {
    // Written whole and moved into place, so the server never reads half a file.
    const file = join(this.#folder, "control.json");
    writeFileSync(`${file}.tmp`, JSON.stringify(this.#control));
    renameSync(`${file}.tmp`, file);
  }
}

/** One test's Mac, and the ka-desk running on it. */
export class Desk {
  readonly scratch = realpathSync(mkdtempSync(join(tmpdir(), "ka-desk-e2e-")));
  readonly home = join(this.scratch, "home");
  readonly folders = join(this.scratch, "folders");
  readonly #loginFolder = join(this.scratch, "mac", "login-path");
  readonly #shellRuns = join(this.scratch, "records", "login-shell-runs");
  readonly #toolRuns = join(this.scratch, "records", "tool-runs");
  readonly #chooserAnswer = join(this.scratch, "records", "folder-choice");
  readonly #helpRecord = join(this.scratch, "records", "help");
  readonly #reducedMotion = join(this.scratch, "reduced-motion");
  #process: ChildProcess | null = null;

  /** Puts the three tools on the login shell's `PATH`; each says so in the record if anything runs it. */
  putTools(): void {
    for (const name of TOOLS) {
      write(
        join(this.#loginFolder, name),
        `#!/bin/sh\nprintf '%s\\n' "$0" >> '${this.#toolRuns}'\nexit 0\n`,
        0o755,
      );
    }
  }

  /** An instance folder, with a `core/` holding both entries when asked. Its path is the identity. */
  instance(name: string, options: { core: boolean } = { core: false }): string {
    const folder = join(this.folders, name);
    mkdirSync(folder, { recursive: true });
    write(join(folder, ".env"), "# an instance's own settings\n");
    if (options.core) this.core(join(folder, "core"));
    return folder;
  }

  /**
   * Makes the core of this instance start the scripted journey server, and returns the hold on it.
   * The core's locked Python is a script that runs the server with this Node, named by its full
   * path because the server is started with nothing but the login shell's `PATH`.
   */
  scriptedServer(instance: string): ScriptedServer {
    const control = join(this.scratch, "records", `journey-server-${basename(instance)}`);
    const server = new ScriptedServer(control);
    write(
      join(instance, "core", "tools/locked_python.sh"),
      `#!/bin/sh\nexec '${process.execPath}' '${SCRIPTED_SERVER}' '${control}'\n`,
      0o755,
    );
    return server;
  }

  /** A folder that holds both entries of a KensaiApp core. */
  core(folder: string): string {
    for (const entry of CORE_ENTRIES) write(join(folder, entry), "# a KensaiApp core entry\n");
    return folder;
  }

  /** What the fake folder chooser answers with the next time it opens; `null` is a cancel. */
  answerChooserWith(folder: string | null): void {
    write(this.#chooserAnswer, folder === null ? "" : `${folder}\n`);
  }

  /** Supplies the test build's native-motion setting through its isolated file seam. */
  setReducedMotion(on: boolean): void {
    write(`${this.#reducedMotion}.tmp`, on ? "on\n" : "off\n");
    renameSync(`${this.#reducedMotion}.tmp`, this.#reducedMotion);
  }

  /** Writes the settings file's bytes before ka-desk starts. */
  writeSettings(text: string): void {
    write(join(this.home, SETTINGS_FOLDER, "settings.json"), text);
  }

  settingsFile(name = "settings.json"): string {
    return join(this.home, SETTINGS_FOLDER, name);
  }

  /** The text of a file in the settings folder. */
  readSettings(name = "settings.json"): string {
    return readFileSync(this.settingsFile(name), "utf8");
  }

  /** Every file under the temporary home, relative to it. */
  homeFiles(): string[] {
    if (!existsSync(this.home)) return [];
    return readdirSync(this.home, { recursive: true })
      .filter((entry) => statSync(join(this.home, entry)).isFile())
      .sort();
  }

  /** Every file under a folder with its bytes, so a later look can tell whether anything changed. */
  snapshot(folder: string): Record<string, string> {
    return Object.fromEntries(
      readdirSync(folder, { recursive: true })
        .filter((entry) => statSync(join(folder, entry)).isFile())
        .sort()
        .map((entry) => [entry, readFileSync(join(folder, entry), "utf8")]),
    );
  }

  shellRuns(): number {
    return lines(this.#shellRuns).length;
  }

  toolsRun(): string[] {
    return lines(this.#toolRuns);
  }

  helpAddresses(): string[] {
    return lines(this.#helpRecord);
  }

  /** Starts the test build and returns the address its page is served on. */
  async start(): Promise<string> {
    const program = process.env[PROGRAM_VARIABLE];
    if (program === undefined)
      throw new Error(`${PROGRAM_VARIABLE} is unset: the global setup did not run`);
    const shell = join(this.scratch, "mac", "login-shell");
    this.#writeLoginShell(shell);
    const startFolder = join(this.scratch, "mac", "start-path");
    for (const folder of [this.home, startFolder, this.#loginFolder, join(this.scratch, "tmp")]) {
      mkdirSync(folder, { recursive: true });
    }
    const child = spawn(program, [], {
      cwd: this.scratch,
      env: {
        HOME: this.home,
        PATH: startFolder,
        TMPDIR: join(this.scratch, "tmp"),
        LANG: "en_US.UTF-8",
        KA_DESK_TEST_LOGIN_SHELL: shell,
        KA_DESK_TEST_FOLDER_CHOICE: this.#chooserAnswer,
        KA_DESK_TEST_HELP_RECORD: this.#helpRecord,
        KA_DESK_TEST_REDUCED_MOTION: this.#reducedMotion,
      },
      stdio: ["ignore", "pipe", "pipe"],
      detached: true,
    });
    this.#process = child;
    return await this.#addressOf(child);
  }

  #addressOf(child: ChildProcess): Promise<string> {
    return new Promise((done, fail) => {
      let seen = "";
      const stderr: string[] = [];
      const timer = setTimeout(
        () =>
          fail(
            new Error(`no "${BRIDGE_LINE_START}" line in time; standard error: ${stderr.join("")}`),
          ),
        ADDRESS_TIMEOUT_MS,
      );
      child.stdout?.on("data", (chunk) => {
        seen += chunk.toString();
        for (const line of seen.split("\n")) {
          if (!line.startsWith(BRIDGE_LINE_START)) continue;
          clearTimeout(timer);
          done(line.slice(BRIDGE_LINE_START.length).trim());
          return;
        }
      });
      child.stderr?.on("data", (chunk) => stderr.push(chunk.toString()));
      child.on("exit", () => {
        clearTimeout(timer);
        fail(new Error(`the test build exited before it printed its address: ${stderr.join("")}`));
      });
    });
  }

  /** Ends the program's whole process group, a login shell that never exits included. */
  stop(): void {
    const pid = this.#process?.pid;
    this.#process = null;
    if (pid === undefined) return;
    for (const signal of ["SIGTERM", "SIGKILL"]) {
      try {
        process.kill(-pid, signal);
      } catch {
        // The group is gone already.
      }
    }
  }

  /** Stops the program and removes the scratch folder. */
  cleanUp(): void {
    this.stop();
    rmSync(this.scratch, { recursive: true, force: true });
  }

  #writeLoginShell(path: string): void {
    // Stands for the owner's login shell: prints noise and a token around the command it is given,
    // notes each run, and prints the `PATH` the owner's shell files make.
    write(
      path,
      [
        "#!/bin/sh",
        `printf '%s\\n' "$*" >> '${this.#shellRuns}'`,
        "echo 'Noise the shell files print before the command'",
        "echo 'KA_DESK_E2E_TOKEN=not-for-the-screen'",
        `PATH='${this.#loginFolder}'; export PATH`,
        'command=""; take=0',
        'for argument in "$@"; do',
        '  if [ "$take" = 1 ]; then command="$argument"; take=0; continue; fi',
        '  case "$argument" in --*) ;; -*c*) take=1 ;; esac',
        "done",
        'if [ -n "$command" ]; then /bin/sh -c "$command"; else /bin/sh; fi',
        "status=$?",
        "echo 'Noise the shell files print after the command'",
        "exit $status",
        "",
      ].join("\n"),
      0o755,
    );
  }
}

/** Playwright's `test`, with a `desk` fixture: a fresh scratch Mac for each test, removed after it. */
export const test = base.extend<{ desk: Desk }>({
  // oxlint-disable-next-line no-empty-pattern -- Playwright reads the fixtures a function uses from its first parameter.
  desk: async ({}, use) => {
    const desk = new Desk();
    try {
      await use(desk);
    } finally {
      desk.cleanUp();
    }
  },
});

export { expect } from "@playwright/test";
