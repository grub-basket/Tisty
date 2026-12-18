import { act, fireEvent, render, renderHook, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_CHANGED, AGENTS_MORE } from "../agentsSync";
import type { Folded } from "../core";
import { adopt } from "../locales";
import { AGENTS_PLUGIN } from "../officialPlugins";
import { BringMemory, memoryWaits, useMemoryWaiting } from "../ui/MemoryWaiting";

const ipc = vi.hoisted(() => ({ ids: [] as string[], asked: 0 }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "agents_memory_waiting") {
      ipc.asked += 1;
      return Promise.resolve(ipc.ids);
    }
    return Promise.resolve([]);
  },
}));

const folder = (id: string, more: Partial<Folded> = {}): Folded => ({
  id,
  name: "Gemini",
  parent: "M",
  icon: null,
  color: null,
  holds: 0,
  archived: false,
  away: false,
  ...more,
});

beforeEach(() => {
  adopt("en");
  ipc.ids = [];
  ipc.asked = 0;
});

describe("the agent folders whose memory is not brought in", () => {
  it.skipIf(!AGENTS_PLUGIN)("asks once when active and holds the ids it is given", async () => {
    ipc.ids = ["G1", "G2"];
    const { result } = renderHook(() => useMemoryWaiting(true));
    await waitFor(() => expect(result.current.size).toBe(2));
    expect(result.current.has("G1")).toBe(true);
    expect(ipc.asked).toBe(1);
  });

  it("never asks while inactive and holds nothing", async () => {
    ipc.ids = ["G1"];
    const { result } = renderHook(() => useMemoryWaiting(false));
    await act(async () => undefined);
    expect(ipc.asked).toBe(0);
    expect(result.current.size).toBe(0);
  });

  it.skipIf(!AGENTS_PLUGIN)("asks again when the agents change", async () => {
    const { result } = renderHook(() => useMemoryWaiting(true));
    await waitFor(() => expect(ipc.asked).toBe(1));
    ipc.ids = ["G1"];
    act(() => {
      window.dispatchEvent(new Event(AGENTS_CHANGED));
    });
    await waitFor(() => expect(result.current.has("G1")).toBe(true));
    expect(ipc.asked).toBe(2);
  });

  it.skipIf(!AGENTS_PLUGIN)("forgets what it held when it goes inactive", async () => {
    ipc.ids = ["G1"];
    const { result, rerender } = renderHook(({ on }) => useMemoryWaiting(on), {
      initialProps: { on: true },
    });
    await waitFor(() => expect(result.current.size).toBe(1));
    rerender({ on: false });
    await waitFor(() => expect(result.current.size).toBe(0));
  });

  it("waits only for a folder of this computer that is an assistant's and was named", () => {
    const named = new Set(["G1"]);
    const mine = { mine: true, room: true };
    expect(memoryWaits(folder("G1", { agents: mine }), named)).toBe(true);
    expect(memoryWaits(folder("G2", { agents: mine }), named)).toBe(false);
    expect(memoryWaits(folder("G1", { agents: { mine: false, room: true } }), named)).toBe(false);
    expect(memoryWaits(folder("G1", { agents: { mine: true, room: false } }), named)).toBe(false);
    expect(memoryWaits(folder("G1"), named)).toBe(false);
  });

  it("brings another file when its link is clicked, in both languages", () => {
    const heard = vi.fn();
    window.addEventListener(AGENTS_MORE, heard);
    const view = render(<BringMemory />);
    fireEvent.click(screen.getByRole("button", { name: "Bring another file" }));
    expect(heard).toHaveBeenCalledTimes(1);
    view.unmount();
    adopt("es");
    render(<BringMemory />);
    expect(screen.getByRole("button", { name: "Traer otro archivo" })).toBeTruthy();
    window.removeEventListener(AGENTS_MORE, heard);
  });
});
