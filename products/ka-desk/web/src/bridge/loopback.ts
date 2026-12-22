import type { CopyTarget, DeskBridge, Reply, Revision, ViewAsk } from "./port";
import { asError, readReply } from "./reply";

/** The one path the test build answers commands on. */
const COMMAND_PATH = "/command";

/** The part of `fetch` this adapter uses, handed in so a test needs no network. */
type Fetcher = (url: string, init: RequestInit) => Promise<Response>;

/** The `DeskBridge` mapped onto the test build's same-origin `POST /command`. */
export class LoopbackBridge implements DeskBridge {
  readonly #fetcher: Fetcher;

  constructor(fetcher: Fetcher = (url, init) => fetch(url, init)) {
    this.#fetcher = fetcher;
  }

  readView = (after: Revision | null, ask: ViewAsk | null): Promise<Reply> =>
    this.#send({ command: "read_view", after, ask });

  addInstance = (): Promise<Reply> => this.#send({ command: "add_instance" });

  chooseInstanceCore = (instance: string): Promise<Reply> =>
    this.#send({ command: "choose_instance_core", instance });

  removeInstance = (instance: string): Promise<Reply> =>
    this.#send({ command: "remove_instance", instance });

  copyPath = (target: CopyTarget): Promise<Reply> => this.#send({ command: "copy_path", target });

  openKensaiAppHelp = (): Promise<Reply> => this.#send({ command: "open_kensaiapp_help" });

  openProject = (instance: string, project: string): Promise<Reply> =>
    this.#send({ command: "open_project", instance, project });

  async #send(command: Record<string, unknown>): Promise<Reply> {
    try {
      const response = await this.#fetcher(COMMAND_PATH, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(command),
      });
      if (!response.ok) throw new Error(`the command endpoint answered ${response.status}`);
      return readReply(await response.json());
    } catch (thrown) {
      throw asError(thrown);
    }
  }
}
