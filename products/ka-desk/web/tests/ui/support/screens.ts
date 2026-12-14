import type { View } from "../../../src/bridge";
import { press } from "./dom";
import {
  CHECKING,
  CORE_CHOOSING,
  FIRST_USE,
  fieldOf,
  LOOKING,
  MISSING_TOOLS,
  projectViewOf,
  rowOf,
  sceneOf,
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
        rowOf("with-a-field", {
          field: fieldOf({
            label_name: "Project name for with-a-field",
            refusal: "That project could not be opened here, which is a long sentence that wraps",
            reading: "Reading a project with a rather long name",
            withdrawn: "The server cannot be reached right now",
          }),
          open_now: { project: "tracker18", text: "Open now: tracker18" },
        }),
        rowOf("a-folder-with-a-very-long-name-that-will-not-fit-on-one-line-at-any-width"),
      ],
      { notice: NOTICE, list_status: "The change could not be saved." },
    ),
    projectViewOf({
      old: "Old: read 12 s ago",
      state_mark: { key: "mark-1", text: "Updated · 59 min ago" },
      lost: "The server cannot be reached; last read 3 s ago",
      reading_again: "Reading again",
      scene: sceneOf({ stones: ["plan", "review"], gates: ["Walk it"], posts: ["Harbour gate"] }),
      parts: [
        {
          key: "stands",
          heading: "Where it stands",
          lines: [
            {
              key: "s",
              text: "A station with a long name that will wrap at any width it is drawn at",
              old: "Old: read 12 s ago",
              path: "/work/alpha/a/very/long/path/that/must/wrap/somewhere/state.json",
              mark: { key: "mark-2", text: "Updated · just now" },
              lines: [{ key: "s:n", text: "A nested line" }],
            },
            {
              key: "changed-gone-1",
              text: "Something shown here before is no longer given · just now",
              marks_change: true,
            },
          ],
        },
      ],
    }),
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
