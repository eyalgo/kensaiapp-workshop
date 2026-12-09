import type { View } from "../../../src/bridge";
import { press } from "./dom";
import {
  CHECKING,
  CORE_CHOOSING,
  FIRST_USE,
  LOOKING,
  MISSING_TOOLS,
  rowOf,
  viewOf,
} from "./fixtures";
import { listView, mountRenderer } from "./renderer";

const NOTICE = {
  message: "The saved list could not be read, so it was set aside.",
  path: "/Users/someone/Library/Application Support/ka-desk/settings.unreadable-1.json",
};

/** One view for every body of this change, each carrying every optional line it can. */
export function everyBody(): View[] {
  return [
    viewOf(CHECKING),
    viewOf({ ...MISSING_TOOLS, looking: "Checking for the tools again" }),
    viewOf(FIRST_USE, { notice: NOTICE }),
    viewOf(LOOKING),
    viewOf(
      {
        ...CORE_CHOOSING,
        kept_unusable: "The folder chosen before can no longer be used.",
        refusal: "That folder cannot serve as KensaiApp's folder.",
        checking: "Checking KensaiApp's folder",
      },
      { notice: NOTICE },
    ),
    listView(
      [
        rowOf("alpha", { missing: "Missing", no_core: "ka-desk cannot find KensaiApp for alpha" }),
        rowOf("a-folder-with-a-very-long-name-that-will-not-fit-on-one-line-at-any-width"),
      ],
      { notice: NOTICE, list_status: "The change could not be saved." },
    ),
  ];
}

/** Draws each body in turn on one renderer and calls `check` with the root once it is on screen. */
export function eachBody(check: (root: HTMLElement, view: View) => void): void {
  const { root, renderer } = mountRenderer();
  everyBody().forEach((view, index) => {
    renderer.draw({ ...view, revision: index + 1 });
    for (const opener of root.querySelectorAll(".removal-open")) press(opener);
    check(root, view);
  });
}
