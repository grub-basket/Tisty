import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot, Task } from "../core";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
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

vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: () => Promise.resolve() }));
vi.mock("../featureFlags", () => ({ PICK_UP_AND_RELAY: true, PLUGINS: false }));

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

const bread: Task = {
  id: "01A",
  title: "buy bread",
  status: "open",
  priority: "unset",
  order: "a0",
  steps: [],
  log: [],
  volume: {},
};

let tasks: Task[];
let dropFails = false;
let relayRows: unknown[] = [];

const shot = (view: { archive?: boolean } | undefined): Snapshot => ({
  tasks: tasks.filter((one) => (view?.archive ? one.status !== "open" : one.status === "open")),
  total: tasks.filter((one) => (view?.archive ? one.status !== "open" : one.status === "open"))
    .length,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [{ tag: "home", tasks: 1, docs: 0 }],
  counts: {},
  locale: "en",
  agents: {},
});

beforeEach(() => {
  localStorage.clear();
  ipc.calls = [];
  bus.heard.clear();
  tasks = structuredClone([bread]);
  dropFails = false;
  relayRows = [];
  ipc.answer = (cmd, args) => {
    const held = tasks.find((one) => one.id === args.id);
    switch (cmd) {
      case "settle_in":
        return Promise.resolve({ ran: false, brought: false, agrees: true });
      case "docs":
        return Promise.resolve({ folders: [], docs: [] });
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve(shot(args.view as { archive?: boolean } | undefined));
      case "settings":
        return Promise.resolve({
          quiet: [],
          holds: {},
          shares: false,
          onlySharedAbove: 0,
        });
      case "owed":
        return Promise.resolve([]);
      case "task_of":
        return Promise.resolve(held ?? null);
      case "complete":
        if (held) held.status = "done";
        return Promise.resolve(held);
      case "discard":
        if (dropFails) return Promise.reject(new Error("no"));
        if (held) held.status = "dropped";
        return Promise.resolve(held);
      case "relay_card":
        return Promise.resolve({ rows: relayRows, older: 0 });
      case "let_go":
        return Promise.resolve([]);
      case "undo_close":
        if (held) held.status = "open";
        return Promise.resolve(held);
      default:
        return Promise.resolve(null);
    }
  };
});

describe("the notice after closing a task", () => {
  it("shows up once a task is closed, and its undo opens the task again", async () => {
    render(<App />);
    await screen.findByText("buy bread");

    await userEvent.click(screen.getByRole("button", { name: /complete buy bread/i }));
    await userEvent.click(await screen.findByRole("button", { name: "Reopen «buy bread»" }));

    await waitFor(() =>
      expect(ipc.calls.some((one) => one.cmd === "undo_close" && one.args.id === "01A")).toBe(true),
    );
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: "Reopen «buy bread»" })).toBeNull(),
    );
  });
});

const relayed = {
  task: "01A",
  title: "buy bread",
  list: null,
  at: "2026-06-10T08:00:00Z",
  client: "Claude Code",
  place: { kind: "here" },
  done: 0,
  all: 0,
  next: null,
  stale: false,
  git: null,
};

describe("the notice after setting a task aside", () => {
  const discardFromDetail = async () => {
    render(<App />);
    await userEvent.click(await screen.findByText("buy bread"));
    await userEvent.click(await screen.findByRole("button", { name: "More" }));
    await userEvent.click(await screen.findByRole("menuitem", { name: /Not doing it/ }));
  };

  it("shows up once the task is set aside, and its undo opens the task again", async () => {
    await discardFromDetail();

    expect(await screen.findByText("Set aside")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Reopen «buy bread»" }));

    await waitFor(() =>
      expect(ipc.calls.some((one) => one.cmd === "undo_close" && one.args.id === "01A")).toBe(true),
    );
  });

  it("stays away when setting the task aside fails", async () => {
    dropFails = true;
    await discardFromDetail();

    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "discard")).toBe(true));
    await new Promise((ready) => setTimeout(ready, 20));
    expect(screen.queryByText("Set aside")).toBeNull();
    expect(screen.queryByRole("button", { name: "Reopen «buy bread»" })).toBeNull();
  });
});

describe("the pick up view", () => {
  it("is not drawn on the tasks board any more", async () => {
    relayRows = [relayed];
    render(<App />);
    await screen.findByText("buy bread");
    await new Promise((ready) => setTimeout(ready, 20));

    expect(screen.queryByRole("heading", { name: "Pick up" })).toBeNull();
    expect(screen.queryByRole("heading", { name: "Pick up here" })).toBeNull();
  });

  it("opens from the views nav, with the number waiting on its button", async () => {
    relayRows = [relayed];
    render(<App />);
    await screen.findByText("buy bread");

    await userEvent.click(await screen.findByRole("button", { name: "Pick up · 1" }));

    expect(await screen.findByRole("heading", { level: 1, name: "Pick up" })).toBeTruthy();
    expect(await screen.findByText("1 task · ", { exact: false })).toBeTruthy();
    expect(await screen.findByRole("button", { name: "Pick up" })).toBeTruthy();
  });
});
