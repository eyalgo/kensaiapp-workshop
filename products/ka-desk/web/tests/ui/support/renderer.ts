import { createMotion } from "../../../src/motion";
import { createRenderer } from "../../../src/view/renderer";
import type { Row, View } from "../../../src/bridge";
import { fakeBridge, viewOf } from "./fixtures";

/** A renderer on a fresh root in the document, with a mock bridge behind it. */
export function mountRenderer() {
  const bridge = fakeBridge();
  const root = document.createElement("div");
  document.body.replaceChildren(root);
  const renderer = createRenderer(root, bridge, createMotion(window));
  return { bridge, root, renderer };
}

/** A view of the project list over the given rows. */
export function listView(rows: Row[], extra: Partial<View> = {}): View {
  return viewOf({ screen: "project_list", instances: rows }, extra);
}
