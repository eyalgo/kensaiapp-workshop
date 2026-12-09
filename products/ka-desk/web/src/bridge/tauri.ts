import { invoke as tauriInvoke } from "@tauri-apps/api/core";

import type { CopyTarget, DeskBridge, Reply, Revision, ViewAsk } from "./port";
import { asError, readReply } from "./reply";

/** The part of Tauri's `invoke` this adapter uses, handed in so a test needs no webview. */
type Invoke = (name: string, args?: Record<string, unknown>) => Promise<unknown>;

/** The `DeskBridge` mapped onto Tauri's `invoke`: the one module that imports `@tauri-apps/api`. */
export class TauriBridge implements DeskBridge {
  readonly #invoke: Invoke;

  constructor(invoke: Invoke = tauriInvoke) {
    this.#invoke = invoke;
  }

  readView = (after: Revision | null, ask: ViewAsk | null): Promise<Reply> =>
    this.#call("read_view", { after, ask });

  addInstance = (): Promise<Reply> => this.#call("add_instance");

  chooseInstanceCore = (instance: string): Promise<Reply> =>
    this.#call("choose_instance_core", { instance });

  removeInstance = (instance: string): Promise<Reply> =>
    this.#call("remove_instance", { instance });

  copyPath = (target: CopyTarget): Promise<Reply> => this.#call("copy_path", { target });

  openKensaiAppHelp = (): Promise<Reply> => this.#call("open_kensaiapp_help");

  openProject = (instance: string, project: string): Promise<Reply> =>
    this.#call("open_project", { instance, project });

  async #call(name: string, args?: Record<string, unknown>): Promise<Reply> {
    try {
      return readReply(await this.#invoke(name, args));
    } catch (thrown) {
      throw asError(thrown);
    }
  }
}
