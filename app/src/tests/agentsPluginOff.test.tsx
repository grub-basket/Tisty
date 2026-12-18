import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot } from "../core";
import { adopt, t } from "../locales";
import Tree from "../ui/Tree";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

vi.mock("../officialPlugins", () => ({ BRAINSTY_PLUGIN: true, AGENTS_PLUGIN: false }));

const shot: Snapshot = {
  tasks: [
    {
      id: "01A",
      title: "buy bread",
      status: "open",
      priority: "unset",
      order: "a0",
      steps: [],
      log: [],
      volume: {},
    },
  ],
  total: 1,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts: {},
  locale: "en",
  agents: {},
};

function answer(cmd: string): Promise<unknown> {
  switch (cmd) {
    case "settle_in":
      return Promise.resolve({ ran: false, brought: false, agrees: true });
    case "docs":
      return Promise.resolve({ folders: [], docs: [] });
    case "sync_state":
      return Promise.resolve({ asked: true });
    case "snapshot":
      return Promise.resolve(shot);
    case "settings":
      return Promise.resolve({ quiet: [], holds: {}, shares: false, onlySharedAbove: 0 });
    case "owed":
      return Promise.resolve([]);
    case "help_pages":
      return Promise.resolve([]);
    case "help_reference_here":
    case "help_reference":
      return Promise.resolve("");
    default:
      return Promise.resolve(null);
  }
}

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => answer(cmd),
  convertFileSrc: (path: string) => `asset://localhost/${path}`,
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
  emit: () => Promise.resolve(),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  save: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: () => Promise.resolve() }));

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

beforeEach(() => {
  localStorage.clear();
  adopt("en");
});

const unborn = `${t("agentsName")} — ${t("agentsUnbroughtSaid")}`;

describe("with the agents plugin off", () => {
  it("draws no grey Agents row in the tree", () => {
    render(<Tree papers={{ folders: [], docs: [] }} onOpen={vi.fn()} onFile={vi.fn()} />);

    expect(screen.getByRole("button", { name: t("unfiled") })).toBeTruthy();
    expect(screen.queryByRole("button", { name: unborn })).toBeNull();
  });

  it("draws no grey Agents row in the sidebar", async () => {
    render(<App />);
    await screen.findByText("buy bread");

    expect(screen.queryByRole("button", { name: unborn })).toBeNull();
  });
});
