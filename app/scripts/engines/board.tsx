// The real window over a snapshot the Rust gauge sowed, so a tick pays for what the window does with it.
import "tisty-editor/tokens.css";
import "tisty-editor/side.css";
import "/src/index.css";
import { createElement, Profiler } from "react";
import { createRoot } from "react-dom/client";

type Task = { id: string; status: string; [key: string]: unknown };
type Shot = { tasks: Task[]; total: number; [key: string]: unknown };

const errors: string[] = [];
const noted = (event: ErrorEvent | PromiseRejectionEvent) => {
  const why = "reason" in event ? event.reason : (event.error ?? event.message);
  errors.push(`window: ${why?.stack ?? why}`);
};
window.addEventListener("error", noted);
window.addEventListener("unhandledrejection", noted);

const shot: Shot = await (await fetch("/gauge/snapshot.json")).json();
const tasks = new Map(shot.tasks.map((one) => [one.id, one]));

const asked = new Map<string, number>();
const handlers = new Map<number, (said: unknown) => void>();
const hearing = new Map<string, number[]>();
let callbacks = 0;
let pending = 0;

const heard = (event: string, payload: unknown) => {
  for (const id of hearing.get(event) ?? []) handlers.get(id)?.({ event, id, payload });
};

const papers = (count: number) => ({
  folders: Array.from({ length: 20 }, (_, at) => ({
    id: `F${at}`,
    name: `Carpeta ${at}`,
    parent: null,
    icon: null,
    holds: count / 20,
    archived: false,
    away: false,
  })),
  docs: Array.from({ length: count }, (_, at) => ({
    id: `D${at}`,
    file: `d${at}.md`,
    title: `Documento ${at}`,
    folder: `F${at % 20}`,
    archived: false,
    away: false,
  })),
});

const settled = {
  running: null,
  carried: "none",
  undecided: [],
  unreadable: [],
  disowned: [],
  unconfirmed: [],
  waiting: [],
  astray: [],
  unprojected: false,
  joined: [],
  deferred: null,
  refused: null,
  adopted: false,
  owed: false,
};

const shown = () => {
  const open = shot.tasks.filter((one) => one.status === "open");
  return structuredClone({ ...shot, tasks: open, total: open.length });
};

const answered = (cmd: string, args: Record<string, unknown>) => {
  switch (cmd) {
    case "plugin:event|listen": {
      const event = String(args.event);
      hearing.set(event, [...(hearing.get(event) ?? []), Number(args.handler)]);
      return Number(args.handler);
    }
    case "snapshot":
      return shown();
    case "docs":
      return papers(300);
    case "settle_in":
      return { ran: false, brought: false, agrees: true };
    case "sync_state":
      return { asked: true, chosen: "/gauge/shared", mode: "folder" };
    case "sync_now":
      setTimeout(() => heard("brought", null), 0);
      return settled;
    case "folder_astir":
      return "still";
    case "settings":
      return { quiet: [] };
    case "task_story":
      return { id: String(args.id ?? ""), pages: [] };
    case "owed":
    case "docs_with_task":
    case "let_go":
      return [];
    case "complete": {
      const held = tasks.get(String(args.id));
      if (held) held.status = "done";
      return structuredClone(held ?? null);
    }
    default: {
      const held = tasks.get(String(args.id ?? ""));
      return held ? structuredClone(held) : null;
    }
  }
};

Object.assign(window, {
  __TAURI_INTERNALS__: {
    invoke: async (cmd: string, args: Record<string, unknown> = {}) => {
      asked.set(cmd, (asked.get(cmd) ?? 0) + 1);
      pending += 1;
      try {
        await new Promise((done) => setTimeout(done, 0));
        return answered(cmd, args);
      } finally {
        pending -= 1;
      }
    },
    transformCallback: (handler: (said: unknown) => void) => {
      callbacks += 1;
      handlers.set(callbacks, handler);
      return callbacks;
    },
    convertFileSrc: (path: string) => path,
    metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main" } },
  },
  __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: () => {} },
});

const sounded: number[] = [];
const Audio = window.AudioContext;
if (Audio) {
  const made = Audio.prototype.createOscillator;
  Audio.prototype.createOscillator = function (this: AudioContext) {
    sounded.push(performance.now());
    return made.call(this);
  };
}

let commits = 0;
let drawing = 0;
const rendered = (_id: string, _phase: string, ms: number) => {
  commits += 1;
  drawing += ms;
};

type Tick = { clicked: number; row: number | null; sound: number | null };
let tick: Tick | null = null;
let armed = false;

const doneIn = (row: HTMLElement) =>
  !row.isConnected || Boolean(row.querySelector("h2.line-through")) || !row.querySelector('button[tabindex="-1"][aria-label]');

window.addEventListener(
  "click",
  (event) => {
    if (!armed) return;
    const row = (event.target as HTMLElement).closest<HTMLElement>("[data-row][data-task]");
    if (!row) return;
    armed = false;
    const mine: Tick = { clicked: event.timeStamp, row: null, sound: null };
    tick = mine;
    const looked = () => {
      if (doneIn(row)) mine.row = performance.now() - mine.clicked;
      else requestAnimationFrame(looked);
    };
    requestAnimationFrame(looked);
  },
  true,
);

const { default: App } = await import("/src/App.tsx");
createRoot(document.getElementById("root") as HTMLElement).render(
  createElement(Profiler, { id: "window", onRender: rendered }, createElement(App)),
);

Object.assign(window, {
  gauge: {
    rows: () => document.querySelectorAll("[data-row][data-task]").length,
    arm: () => {
      armed = true;
      tick = null;
      commits = 0;
      drawing = 0;
      asked.clear();
      sounded.length = 0;
    },
    quiet: () => pending === 0,
    read: () => ({
      tick: tick && {
        ...tick,
        sound: sounded.length ? sounded[0] - tick.clicked : null,
      },
      commits,
      drawing,
      asked: Object.fromEntries(asked),
      errors: [...errors],
    }),
  },
  enginesReady: true,
});
