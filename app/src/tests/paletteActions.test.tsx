import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot, Task } from "../core";
import type { PageReach } from "../ui/editorReach";
import * as reach from "../ui/editorReach";
import { formatChoices } from "../ui/formatChoices";
import { insertChoices } from "../ui/InsertMenu";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

const ipc = vi.hoisted(() => ({
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: Record<string, unknown>) =>
    ipc.answer(cmd, args ?? {}),
  ),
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

const bank: Task = {
  id: "01B",
  title: "call the bank",
  status: "open",
  priority: "unset",
  order: "a1",
  steps: [],
  log: [],
  volume: {},
};

const shot = (): Snapshot => ({
  tasks: [bank],
  total: 1,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts: {},
  locale: "en",
  agents: {},
});

const format = vi.fn();
const inserted = vi.fn();
const page: PageReach = {
  formattable: true,
  limited: false,
  format,
  undo: vi.fn(),
  redo: vi.fn(),
  formats: () => formatChoices(format),
  inserts: () => insertChoices({ kinds: [], steps: [], sections: false, pick: inserted }).choices,
};

beforeEach(() => {
  localStorage.clear();
  format.mockClear();
  inserted.mockClear();
  vi.restoreAllMocks();
  vi.spyOn(reach, "pageReach").mockReturnValue(page);
  ipc.answer = (cmd) => {
    switch (cmd) {
      case "settle_in":
        return Promise.resolve({ ran: false, brought: false, agrees: true });
      case "docs":
        return Promise.resolve({ folders: [], docs: [] });
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve(shot());
      case "search":
        return Promise.resolve({ tasks: [], papers: [], total: 0 });
      default:
        return Promise.resolve(null);
    }
  };
});

const opened = async () => {
  render(<App />);
  await screen.findByText("call the bank");
  await act(() => Promise.resolve());
};

const press = (shift = false) =>
  fireEvent.keyDown(window, { key: shift ? "P" : "p", ctrlKey: true, shiftKey: shift });

describe("the palette reaching the page being written", () => {
  it("runs Bold on the page once it is closed, from Ctrl+Shift+P and «negrita»", async () => {
    const user = userEvent.setup();
    await opened();
    press(true);

    await user.keyboard("negrita");
    expect(await screen.findByRole("option", { name: /Bold/ })).toBeTruthy();
    await user.keyboard("{Enter}");

    expect(screen.queryByRole("combobox")).toBeNull();
    await waitFor(() => expect(format).toHaveBeenCalledWith("**", "**"));
    expect(format).toHaveBeenCalledTimes(1);
  });

  it("does not touch the page while the palette is still open", async () => {
    const user = userEvent.setup();
    await opened();
    press(true);

    await user.keyboard("bold");

    expect(format).not.toHaveBeenCalled();
  });

  it("offers the matching actions under Actions in the plain mode", async () => {
    const user = userEvent.setup();
    await opened();
    press();

    await user.keyboard("highlight");

    expect(await screen.findByText("Actions")).toBeTruthy();
    expect(
      screen.getAllByRole("option").some((one) => /Highlight/i.test(one.textContent ?? "")),
    ).toBe(true);
  });

  it("offers at most five actions when words are typed", async () => {
    const user = userEvent.setup();
    await opened();
    press();

    await user.keyboard("e");

    await screen.findByText("Actions");
    expect(screen.getAllByRole("option").length).toBeLessThanOrEqual(5);
  });

  it("shows no page actions when no page is being written", async () => {
    vi.spyOn(reach, "pageReach").mockReturnValue(null);
    const user = userEvent.setup();
    await opened();
    press(true);

    await user.keyboard("negrita");

    expect(screen.queryByRole("option", { name: /Bold/ })).toBeNull();
  });
});
