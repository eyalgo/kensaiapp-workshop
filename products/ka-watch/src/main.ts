import type { FleetReading } from "./fleet";
import { make } from "./page/element";
import { createMotionControl } from "./page/motion-control";
import { createOutputPanel } from "./page/output-panel";
import { createScene } from "./page/scene";
import { createSessionList } from "./page/session-list";
import { createWaitingNotice } from "./page/waiting-notice";

const READ_EVERY_MS = 2_000;
const NOBODY = "No one is on call.";
const LOST = "ka-watch has stopped answering. This is what it last read.";
/** The design's two typefaces. The styles name fallbacks, so the page works without them. */
const TYPEFACES =
  "https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@500;700&family=Inter:wght@400;500;600&display=swap";

const scene = createScene();
const panel = createOutputPanel();
const notice = make("p", "notice");
notice.setAttribute("role", "status");
let openPid: number | undefined;
let turn = 0;
let timer: ReturnType<typeof setTimeout> | undefined;

function say(words: string): void {
  if (notice.textContent !== words) notice.textContent = words;
  notice.hidden = words === "";
}

function show(reading: FleetReading): void {
  const { sessions, output } = reading;
  list.update(sessions, output?.pid);
  scene.update(sessions);
  waitingNotice.update(sessions);
  panel.update(
    sessions.find(({ pid }) => pid === output?.pid),
    output,
  );
  const waiting = sessions.filter(({ state }) => state === "waiting").length;
  document.title = waiting === 0 ? "ka-watch" : `(${waiting}) ka-watch`;
  say(sessions.length === 0 ? NOBODY : "");
}

async function fetchReading(): Promise<FleetReading | string> {
  try {
    const query = openPid === undefined ? "" : `?open=${openPid}`;
    const response = await fetch(`/api/fleet${query}`);
    const body: unknown = await response.json();
    // The server is this product's own, and `fleet.ts` is the shape both sides compile against.
    if (response.ok) return body as FleetReading;
    return (body as { readonly error: string }).error;
  } catch {
    // Not an error to report: the next read is two seconds away, and the page says so meanwhile.
    return LOST;
  }
}

async function read(): Promise<void> {
  clearTimeout(timer);
  turn += 1;
  const mine = turn;
  const reading = await fetchReading();
  // A click starts a newer read while this one is on its way; the older answer is dropped.
  if (mine !== turn) return;
  if (typeof reading === "string") {
    say(reading);
  } else if (reading.output === null && reading.sessions[0]) {
    // Nothing is open yet, or the open session has ended: open the one that needs the owner most.
    const next = reading.sessions.find(({ state }) => state === "waiting") ?? reading.sessions[0];
    openPid = next.pid;
    return read();
  } else {
    show(reading);
  }
  timer = setTimeout(() => void read(), READ_EVERY_MS);
}

function open(pid: number): void {
  openPid = pid;
  void read();
}

const list = createSessionList(open);
const waitingNotice = createWaitingNotice(open);

const banner = make(
  "header",
  "banner",
  make("h1", "product", "ka-watch"),
  notice,
  make("div", "actions", waitingNotice.element, createMotionControl(scene)),
);
document.body.append(scene.element, make("main", "page", banner, list.element, panel.element));
const typefaces = make("link");
typefaces.rel = "stylesheet";
typefaces.href = TYPEFACES;
document.head.append(typefaces);
say("");
void read();
