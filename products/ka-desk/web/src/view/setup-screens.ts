import type { Body, ToolEntry, View } from "../bridge";
import { drawStatusLines, makeElement } from "./element";
import type { BodyPanel } from "./panel";
import { createRemoval } from "./removal";
import { endedWith } from "./reply-outcome";
import { createAddress, reportFailure, type Surface } from "./shared-controls";

/** A setup body is a body panel; the project list is the other kind. */
export type SetupPanel = BodyPanel;

/** One setup screen as it draws itself: its whole section is its one reading panel. */
type SetupScreen = Omit<BodyPanel, "panels">;

type BodyOf<Screen extends Body["screen"]> = Extract<Body, { screen: Screen }>;

function documentOf(surface: Surface): Document {
  return surface.announcer.element.ownerDocument;
}

function createSection(surface: Surface, screen: string): HTMLElement {
  return makeElement(documentOf(surface), "section", `setup-panel ${screen}`);
}

function createButton(
  surface: Surface,
  className: string,
  label: string,
  onPress: () => void,
): HTMLButtonElement {
  const button = makeElement(documentOf(surface), "button", className, label);
  button.type = "button";
  button.addEventListener("click", onPress);
  return button;
}

function createChecking(surface: Surface, body: BodyOf<"checking_tools">): SetupScreen {
  const element = createSection(surface, "checking-tools");
  const message = makeElement(documentOf(surface), "p", "message", body.message);
  element.append(message);
  return {
    element,
    firstControl: () => null,
    update(next) {
      if (next.body.screen === "checking_tools") message.textContent = next.body.message;
    },
  };
}

function createToolItem(surface: Surface, view: View, tool: ToolEntry): HTMLElement {
  const doc = documentOf(surface);
  const item = makeElement(doc, "li", "tool");
  item.append(
    makeElement(doc, "span", "tool-name", tool.name),
    makeElement(doc, "p", "tool-how", tool.how_to_get),
    createAddress(surface, view),
  );
  return item;
}

function createMissingTools(
  surface: Surface,
  view: View,
  body: BodyOf<"missing_tools">,
): SetupScreen {
  const doc = documentOf(surface);
  const element = createSection(surface, "missing-tools");
  const message = makeElement(doc, "p", "message");
  const list = makeElement(doc, "ul", "tools");
  let revision = view.revision;
  let drawnTools = "";
  const checkAgain = createButton(surface, "check-again", body.check_again, () => {
    surface.bridge.readView(revision, "check_tools_again").catch((error: unknown) => {
      reportFailure("checking the tools again failed", error);
    });
  });
  element.append(message, list, checkAgain);

  const draw = (next: View, nextBody: BodyOf<"missing_tools">): void => {
    revision = next.revision;
    message.textContent = nextBody.message;
    checkAgain.textContent = nextBody.check_again;
    // Rebuilt only when the tools differ, so focus on a tool's address control survives a new view.
    const tools = JSON.stringify(nextBody.tools);
    if (tools !== drawnTools) {
      drawnTools = tools;
      list.replaceChildren(...nextBody.tools.map((tool) => createToolItem(surface, next, tool)));
    }
    drawStatusLines(element, checkAgain, [["looking", nextBody.looking]]);
  };
  draw(view, body);
  return {
    element,
    firstControl: () => checkAgain,
    update(next) {
      if (next.body.screen === "missing_tools") draw(next, next.body);
    },
  };
}

function createFirstUse(surface: Surface, view: View, body: BodyOf<"first_use">): SetupScreen {
  const doc = documentOf(surface);
  const element = createSection(surface, "first-use");
  const heading = makeElement(doc, "h2", "heading");
  const explanation = makeElement(doc, "p", "explanation");
  const noKensaiApp = makeElement(doc, "p", "no-kensaiapp");
  const choose = createButton(surface, "choose-instance", body.choose, () => {
    surface.bridge.addInstance().then(
      (reply) => {
        if (endedWith(reply, "cancelled")) choose.focus();
      },
      (error: unknown) => reportFailure("adding an instance failed", error),
    );
  });
  element.append(heading, explanation, choose, noKensaiApp, createAddress(surface, view));

  const draw = (nextBody: BodyOf<"first_use">): void => {
    heading.textContent = nextBody.heading;
    explanation.textContent = nextBody.explanation;
    choose.textContent = nextBody.choose;
    noKensaiApp.textContent = nextBody.no_kensaiapp;
  };
  draw(body);
  return {
    element,
    firstControl: () => choose,
    update(next) {
      if (next.body.screen === "first_use") draw(next.body);
    },
  };
}

function createLooking(surface: Surface, body: BodyOf<"looking_for_core">): SetupScreen {
  const doc = documentOf(surface);
  const element = createSection(surface, "looking-for-core");
  const instance = makeElement(doc, "p", "instance-name");
  const message = makeElement(doc, "p", "message");
  element.append(instance, message);

  const draw = (nextBody: BodyOf<"looking_for_core">): void => {
    instance.textContent = nextBody.instance_name;
    message.textContent = nextBody.message;
  };
  draw(body);
  return {
    element,
    firstControl: () => null,
    update(next) {
      if (next.body.screen === "looking_for_core") draw(next.body);
    },
  };
}

function createCoreChoosing(
  surface: Surface,
  view: View,
  body: BodyOf<"core_choosing">,
): SetupScreen {
  const element = createSection(surface, "core-choosing");
  const message = makeElement(documentOf(surface), "p", "message");
  let instanceId = body.instance.id;
  const choose = createButton(surface, "choose-core", body.choose, () => {
    surface.bridge.chooseInstanceCore(instanceId).then(
      (reply) => {
        if (endedWith(reply, "cancelled")) choose.focus();
      },
      (error: unknown) => reportFailure("choosing KensaiApp's folder failed", error),
    );
  });
  let removal = createRemoval(surface, instanceId, body.removal);
  element.append(message, choose, createAddress(surface, view), removal.element);

  const draw = (nextBody: BodyOf<"core_choosing">): void => {
    message.textContent = nextBody.message;
    choose.textContent = nextBody.choose;
    // A removal is keyed by its instance: a view of another instance gets a control of its own.
    if (nextBody.instance.id !== instanceId) {
      instanceId = nextBody.instance.id;
      const other = createRemoval(surface, instanceId, nextBody.removal);
      removal.element.replaceWith(other.element);
      removal = other;
    }
    removal.update(nextBody.removal);
    drawStatusLines(element, choose, [
      ["kept-unusable", nextBody.kept_unusable],
      ["refusal", nextBody.refusal],
      ["checking", nextBody.checking],
    ]);
  };
  draw(body);
  return {
    element,
    firstControl: () => choose,
    update(next) {
      if (next.body.screen === "core_choosing") draw(next.body);
    },
  };
}

function createScreen(surface: Surface, view: View): SetupScreen | null {
  const body = view.body;
  switch (body.screen) {
    case "checking_tools":
      return createChecking(surface, body);
    case "missing_tools":
      return createMissingTools(surface, view, body);
    case "first_use":
      return createFirstUse(surface, view, body);
    case "looking_for_core":
      return createLooking(surface, body);
    case "core_choosing":
      return createCoreChoosing(surface, view, body);
    case "project_list":
    case "project_view":
      return null;
  }
}

/**
 * Draws a setup body: checking, missing tools, first use, looking, or core choosing. The words all
 * come from the view; this module holds none of its own. The project list and the project view are not setup bodies, so
 * it gets no panel here.
 */
export function createSetupPanel(surface: Surface, view: View): SetupPanel | null {
  const screen = createScreen(surface, view);
  return screen === null ? null : { ...screen, panels: () => [screen.element] };
}
