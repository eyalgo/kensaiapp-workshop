/**
 * The layer-5 helper: builds ka-desk's test build once, and starts it for one test on a scratch Mac
 * made of a temporary home, a fake login shell, a scripted chooser answer and a help record.
 *
 * The contract with the program is the one `.behave/features/ka_desk.py` states: no argument, a
 * scratch working folder, only the environment variables named here, one address line on standard
 * output, and SIGTERM to its process group to quit.
 */

import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  realpathSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test as base } from "@playwright/test";

const APP_PACKAGE = "ka-desk-app";
const BRIDGE_LINE_START = "ka-desk test bridge: ";
const ADDRESS_TIMEOUT_MS = 90_000;
const PROGRAM_VARIABLE = "KA_DESK_TEST_PROGRAM";

/** The folder that holds `Cargo.toml`: the product's, two levels above this file's folder under `web/`. */
const PRODUCT_FOLDER = resolve(dirname(new URL(import.meta.url).pathname), "../../../..");

/** The program names of the three tools KensaiApp needs. */
const TOOLS = ["claude", "git", "uv"] as const;

/** The bundle identifier the settings folder is named for. */
const SETTINGS_FOLDER = "Library/Application Support/app.kensaiapp.ka-desk";

/** The two entries a KensaiApp core holds (QC-42). */
const CORE_ENTRIES = ["tools/locked_python.sh", "mcp/kensaiapp_server.py"];

/** Playwright's global setup: builds the test program once, so no test waits on cargo. */
export default function buildTestProgram(): void {
  const output = execFileSync(
    "cargo",
    [
      "build",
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
      process.env[PROGRAM_VARIABLE] = message.executable;
      return;
    }
  }
  throw new Error(`cargo build -p ${APP_PACKAGE} --features test-bridge reported no executable`);
}

function write(path: string, text: string, mode = 0o644): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text, { mode });
}

function lines(path: string): string[] {
  return existsSync(path)
    ? readFileSync(path, "utf8")
        .split("\n")
        .filter((line) => line !== "")
    : [];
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

  /** A folder that holds both entries of a KensaiApp core. */
  core(folder: string): string {
    for (const entry of CORE_ENTRIES) write(join(folder, entry), "# a KensaiApp core entry\n");
    return folder;
  }

  /** What the fake folder chooser answers with the next time it opens; `null` is a cancel. */
  answerChooserWith(folder: string | null): void {
    write(this.#chooserAnswer, folder === null ? "" : `${folder}\n`);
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
