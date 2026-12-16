import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot } from "../core";
import { ESCAPED } from "../ui/noticeFoot";

const ipc = vi.hoisted(() => ({
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => ipc.answer(cmd, args ?? {}),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: () => Promise.resolve(),
    toggleMaximize: () => Promise.resolve(),
    close: () => Promise.resolve(),
    onFocusChanged: () => Promise.resolve(() => {}),
  }),
}));

const shot = (): Snapshot => ({
  tasks: [
    {
      id: "01B",
      title: "call the bank",
      status: "open",
      priority: "unset",
      order: "a1",
      steps: [],
      log: [],
      volume: {},
    },
  ],
  total: 0,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts: {},
  locale: "en",
  agents: {},
});

const notice = () => document.querySelector("[data-notice]");

const noticed = async () => {
  render(<App />);
  await waitFor(() => expect(notice()).not.toBeNull());
  await act(async () => {
    await new Promise((done) => setTimeout(done, 500));
  });
};

beforeEach(() => {
  localStorage.clear();
  ipc.answer = (cmd) => {
    switch (cmd) {
      case "settle_in":
        return Promise.reject({ code: "storeNewer" });
      case "docs":
        return Promise.resolve({ folders: [], docs: [] });
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve(shot());
      default:
        return Promise.resolve(null);
    }
  };
});

describe("the quiet notice and Escape", () => {
  it("is announced once in the window's status voice and is no alert", async () => {
    await noticed();
    const line = notice()?.textContent ?? "";
    expect(line).toMatch(/newer Tisty/i);
    expect(screen.queryByRole("alert")).toBeNull();
    await waitFor(() =>
      expect(
        screen.getAllByRole("status").some((one) => /newer Tisty/i.test(one.textContent ?? "")),
      ).toBe(true),
    );
  });

  it("goes with Escape", async () => {
    await noticed();
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(notice()).toBeNull());
  });

  it("spends the Escape that closes it, so the page does not choose a block with it", async () => {
    await noticed();
    const closing = new KeyboardEvent("keydown", { key: "Escape", cancelable: true });
    window.dispatchEvent(closing);
    expect(closing.defaultPrevented).toBe(true);
    await waitFor(() => expect(notice()).toBeNull());
    const after = new KeyboardEvent("keydown", { key: "Escape", cancelable: true });
    window.dispatchEvent(after);
    expect(after.defaultPrevented).toBe(false);
  });

  it("goes when the page passes up an Escape it left unused", async () => {
    await noticed();
    act(() => {
      window.dispatchEvent(new Event(ESCAPED));
    });
    await waitFor(() => expect(notice()).toBeNull());
  });

  it("stays for an Escape that something else already took", async () => {
    await noticed();
    const taken = new KeyboardEvent("keydown", { key: "Escape", cancelable: true });
    taken.preventDefault();
    act(() => {
      window.dispatchEvent(taken);
    });
    expect(notice()).not.toBeNull();
  });

  it("stays for an Escape meant for an open dialog or menu", async () => {
    await noticed();
    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    document.body.append(dialog);
    fireEvent.keyDown(window, { key: "Escape" });
    act(() => {
      window.dispatchEvent(new Event(ESCAPED));
    });
    expect(notice()).not.toBeNull();

    dialog.remove();
    const menu = document.createElement("div");
    menu.setAttribute("role", "menu");
    document.body.append(menu);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(notice()).not.toBeNull();
    menu.remove();

    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(notice()).toBeNull());
  });

  it("stays for an Escape a field takes to clear or leave itself", async () => {
    await noticed();
    const field = document.createElement("input");
    document.body.append(field);
    fireEvent.keyDown(field, { key: "Escape" });
    expect(notice()).not.toBeNull();
    field.remove();
  });

  it("stays for other keys", async () => {
    await noticed();
    fireEvent.keyDown(window, { key: "Enter" });
    expect(notice()).not.toBeNull();
  });
});
