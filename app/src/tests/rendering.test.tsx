import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import React, { Profiler, type ProfilerOnRenderCallback } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot, Task } from "../core";
import { rowOf } from "../rows";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

const ipc = vi.hoisted(() => ({
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
  asked: [] as string[],
}));

// Each answer comes on a later turn, as from the core, so what a change sets off is not drawn in one batch.
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.asked.push(cmd);
    return new Promise((done) => setTimeout(done, 0)).then(() => ipc.answer(cmd, args ?? {}));
  },
}));

const bus = vi.hoisted(() => ({
  heard: new Map<string, ((said: { payload: unknown }) => void)[]>(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (named: string, fn: (said: { payload: unknown }) => void) => {
    bus.heard.set(named, [...(bus.heard.get(named) ?? []), fn]);
    return Promise.resolve(() => {});
  },
  emit: () => Promise.resolve(),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  save: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: () => Promise.resolve(),
    toggleMaximize: () => Promise.resolve(),
    close: () => Promise.resolve(),
  }),
}));

// The list is counted from outside, so the same count reads the same before and after its insides change.
const lists = vi.hoisted(() => ({ drawn: 0, rows: 0 }));
vi.mock("../ui/Spoke", async (actual) => {
  const real = await actual<typeof import("../ui/Spoke")>();
  return {
    ...real,
    spokenLabel: (task: Task) => {
      lists.rows += 1;
      return real.spokenLabel(task);
    },
  };
});
vi.mock("../ui/TaskList", async (actual) => {
  const real = (await actual<typeof import("../ui/TaskList")>()).default;
  return {
    default: (props: Parameters<typeof real>[0]) => {
      lists.drawn += 1;
      return real(props);
    },
  };
});

// Each part of the window is timed apart, to see which one a change costs.
const areas = vi.hoisted(() => {
  const ms: Record<string, number> = {};
  const apart = async (id: string, actual: () => Promise<unknown>) => {
    const { Profiler: Timed, createElement } = await import("react");
    const Real = ((await actual()) as { default: React.ComponentType<object> }).default;
    return {
      default: (props: object) =>
        createElement(
          Timed,
          {
            id,
            onRender: (_: string, __: string, took: number) => {
              ms[id] = (ms[id] ?? 0) + took;
            },
          },
          createElement(Real, props),
        ),
    };
  };
  return { ms, apart };
});
vi.mock("../ui/Sidebar", (actual) => areas.apart("sidebar", actual));
vi.mock("../ui/Stage", (actual) => areas.apart("stage", actual));
vi.mock("../ui/Layers", (actual) => areas.apart("layers", actual));
vi.mock("../ui/Margins", (actual) => areas.apart("margins", actual));

const papers = (count: number) => ({
  folders: Array.from({ length: 20 }, (_, at) => ({
    id: `F${at}`,
    name: `folder ${at}`,
    parent: null,
    icon: null,
    holds: count / 20,
    archived: false,
    away: false,
  })),
  docs: Array.from({ length: count }, (_, at) => ({
    id: `D${at}`,
    file: `d${at}.md`,
    title: `document ${at}`,
    folder: `F${at % 20}`,
    archived: false,
    away: false,
  })),
});

const many = (count: number): Task[] =>
  Array.from({ length: count }, (_, at) => ({
    id: `T${String(at).padStart(5, "0")}`,
    title: `task number ${at}`,
    status: "open",
    priority: at % 7 === 0 ? "do" : "unset",
    order: `a${String(at).padStart(5, "0")}`,
    list: at % 5 === 0 ? "L1" : undefined,
    tags: at % 11 === 0 ? ["home"] : [],
    date:
      at % 13 === 0
        ? { at: `2026-06-${10 + (at % 9)}T09:00:00Z`, tz: "UTC", floating: true, has_time: false }
        : undefined,
    steps: [],
    // What an agent's task carries after a while: a long description and forty notes.
    description: "a line of what to do. ".repeat(380),
    log: Array.from({ length: 40 }, (_, note) => ({
      id: `N${at}-${note}`,
      at: "2026-06-01T09:00:00Z",
      body: `note ${note}: ${"what was found and what was decided. ".repeat(5)}`,
    })),
    volume: at % 3 === 0 ? { steps: 3, steps_done: 1, journal: 40 } : { journal: 40 },
  }));

let tasks: Task[];

// The core sends each task as a row with a print that moves with anything on it.
const printOf = (one: Task) => {
  let print = 0;
  for (const char of JSON.stringify(one)) print = (print * 31 + char.charCodeAt(0)) | 0;
  return String(print);
};

const shot = (): Snapshot => ({
  tasks: tasks.filter((one) => one.status === "open").map((one) => rowOf(one, printOf(one))),
  total: tasks.filter((one) => one.status === "open").length,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [{ id: "L1", name: "errands", order: "a0" } as Snapshot["lists"][number]],
  tags: [{ tag: "home", tasks: 1, docs: 0 }],
  counts: {},
  locale: "en",
  agents: {},
});

const seed = (count: number) => {
  tasks = many(count);
  ipc.asked = [];
  ipc.answer = (cmd, args) => {
    const held = tasks.find((one) => one.id === args.id);
    switch (cmd) {
      case "settle_in":
        return Promise.resolve({ ran: false, brought: false, agrees: true });
      case "docs":
        return Promise.resolve(papers(400));
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve(structuredClone(shot()));
      case "task_story":
        return Promise.resolve({ id: String(args.id ?? ""), pages: [] });
      case "owed":
      case "docs_with_task":
      case "let_go":
        return Promise.resolve([]);
      case "complete":
        if (held) held.status = "done";
        return Promise.resolve(structuredClone(held));
      default:
        return Promise.resolve(held ? structuredClone(held) : null);
    }
  };
};

interface Tally {
  commits: number;
  ms: number;
  lists: number;
  rows: number;
  areas: Record<string, number>;
}

const measured = () => {
  const tally: Tally = { commits: 0, ms: 0, lists: 0, rows: 0, areas: {} };
  const onRender: ProfilerOnRenderCallback = (_id, _phase, actual) => {
    tally.commits += 1;
    tally.ms += actual;
  };
  const reset = () => {
    tally.commits = 0;
    tally.ms = 0;
    lists.drawn = 0;
    lists.rows = 0;
    for (const id of Object.keys(areas.ms)) delete areas.ms[id];
  };
  const read = (): Tally => ({
    ...tally,
    ms: Math.round(tally.ms),
    lists: lists.drawn,
    rows: lists.rows,
    areas: Object.fromEntries(Object.entries(areas.ms).map(([id, ms]) => [id, Math.round(ms)])),
  });
  return { onRender, reset, read };
};

// The middle of the rounds, so one slow garbage collection does not speak for the rest.
const middle = (all: Tally[]) => {
  const sorted = [...all].sort((one, other) => one.ms - other.ms);
  return { ...sorted[Math.floor(sorted.length / 2)], each: all.map((one) => one.ms) };
};

const quiet = async () => {
  for (let round = 0; round < 5; round += 1) {
    await act(async () => {
      vi.advanceTimersByTime(50);
      await Promise.resolve();
    });
  }
};

// Development React keeps a stack for each element until ten thousand a second, so a side that draws
// more passes the cap and draws the rest cheaply. Both sides keep none, and the time is the drawing's.
const stacksOff = () => {
  const inside = (React as unknown as Record<string, Record<string, unknown>>)
    .__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE;
  Object.defineProperty(inside, "recentlyCreatedOwnerStacks", {
    configurable: true,
    get: () => 1e9,
    set: () => {},
  });
};

const opened = async (count: number) => {
  stacksOff();
  seed(count);
  const meter = measured();
  render(
    <Profiler id="window" onRender={meter.onRender}>
      <App />
    </Profiler>,
  );
  await screen.findByText("task number 1", undefined, { timeout: 20000 });
  await quiet();
  return meter;
};

const ticked = async (meter: ReturnType<typeof measured>, at: number) => {
  meter.reset();
  const before = ipc.asked.filter((one) => one === "snapshot").length;
  fireEvent.click(screen.getByRole("button", { name: `Complete task number ${at}` }));
  await waitFor(() =>
    expect(ipc.asked.filter((one) => one === "snapshot").length).toBeGreaterThan(before),
  );
  await waitFor(() => expect(screen.queryByText(`task number ${at}`)).toBeNull());
  await quiet();
  return meter.read();
};

const refreshed = async (meter: ReturnType<typeof measured>, at: number) => {
  meter.reset();
  tasks[at].title = `renamed ${at}`;
  act(() => {
    for (const fn of bus.heard.get("captured") ?? []) fn({ payload: null });
  });
  await screen.findByText(`renamed ${at}`);
  await quiet();
  return meter.read();
};

const selected = async (meter: ReturnType<typeof measured>, at: number) => {
  meter.reset();
  fireEvent.click(screen.getByText(`task number ${at}`));
  await quiet();
  return meter.read();
};

const walked = async (meter: ReturnType<typeof measured>, at: number) => {
  const first = screen.getByText(`task number ${at}`).closest<HTMLElement>("[data-row]");
  if (!first) throw new Error("no row");
  act(() => first.focus());
  await quiet();
  meter.reset();
  fireEvent.keyDown(first, { key: "ArrowDown" });
  await quiet();
  return meter.read();
};

describe("what one change costs the window", () => {
  beforeEach(() => {
    bus.heard.clear();
    localStorage.clear();
  });

  // Run with TISTY_MEASURE=1 for the numbers on a thousand tasks; the suite keeps to a small list.
  it.runIf(process.env.TISTY_MEASURE)(
    "prints the cost of a tick, a refresh and a step of the focus with a thousand tasks",
    async () => {
      const meter = await opened(Number(process.env.TISTY_MEASURE_TASKS ?? 1000));
      const mounted = document.querySelectorAll("[data-row][data-task]").length;
      const rounds = [1, 2, 3, 4, 5];
      const tick: Tally[] = [];
      const refresh: Tally[] = [];
      const step: Tally[] = [];
      const select: Tally[] = [];
      for (const at of rounds) step.push(await walked(meter, at));
      for (const at of rounds) tick.push(await ticked(meter, at + 5));
      for (const at of rounds) refresh.push(await refreshed(meter, at + 10));
      for (const at of rounds) select.push(await selected(meter, at + 15));
      const said = {
        mounted,
        tick: middle(tick),
        refresh: middle(refresh),
        step: middle(step),
        select: middle(select),
      };
      // biome-ignore lint/suspicious/noConsole: the numbers are what this run is for.
      console.log(JSON.stringify(said));
    },
    120000,
  );
});
