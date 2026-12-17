import { renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { type Bridge, type Task, use } from "../bridge";
import { useReminded } from "../reminded";
import { simulate } from "../simulated";

const bridgeOf = (opened: string | null, task: Partial<Task> | null | "throws") => {
  const sim = simulate({ pace: 0 });
  let takes = 0;
  const bridge = ((name, args) => {
    if (name === "reminders_opened") {
      takes += 1;
      return Promise.resolve(takes === 1 ? opened : null);
    }
    if (name === "phone_task" && task !== null) {
      if (task === "throws") return Promise.reject({ code: "noSuchTask" });
      return Promise.resolve({ ...(sim.tasks.get("t4") as Task), ...task });
    }
    if (name === "phone_task") return Promise.reject({ code: "noSuchTask" });
    return sim.bridge(name, args);
  }) as Bridge;
  use(bridge);
  return { takes: () => takes };
};

const settle = () => new Promise((done) => setTimeout(done, 30));

describe("useReminded", () => {
  it("opens a task that is still open", async () => {
    bridgeOf("t4", { status: "open" });
    const open = vi.fn();
    renderHook(() => useReminded(open, true));

    await waitFor(() => expect(open).toHaveBeenCalledWith("t4"));
  });

  it("ignores a task that is closed", async () => {
    const { takes } = bridgeOf("t4", { status: "done" });
    const open = vi.fn();
    renderHook(() => useReminded(open, true));

    await waitFor(() => expect(takes()).toBe(1));
    await settle();
    expect(open).not.toHaveBeenCalled();
  });

  it("ignores a task that no longer exists", async () => {
    const { takes } = bridgeOf("gone", null);
    const open = vi.fn();
    renderHook(() => useReminded(open, true));

    await waitFor(() => expect(takes()).toBe(1));
    await settle();
    expect(open).not.toHaveBeenCalled();
  });

  it("does nothing when no reminder was tapped", async () => {
    const { takes } = bridgeOf(null, { status: "open" });
    const open = vi.fn();
    renderHook(() => useReminded(open, true));

    await waitFor(() => expect(takes()).toBe(1));
    await settle();
    expect(open).not.toHaveBeenCalled();
  });

  it("does not ask before the phone has joined", async () => {
    const { takes } = bridgeOf("t4", { status: "open" });
    const open = vi.fn();
    renderHook(() => useReminded(open, false));

    await settle();
    expect(takes()).toBe(0);
    expect(open).not.toHaveBeenCalled();
  });

  it("takes again when the window becomes visible", async () => {
    const { takes } = bridgeOf(null, { status: "open" });
    const open = vi.fn();
    renderHook(() => useReminded(open, true));
    await waitFor(() => expect(takes()).toBe(1));

    document.dispatchEvent(new Event("visibilitychange"));

    await waitFor(() => expect(takes()).toBe(2));
  });

  it("stops listening once unmounted", async () => {
    const { takes } = bridgeOf(null, { status: "open" });
    const view = renderHook(() => useReminded(vi.fn(), true));
    await waitFor(() => expect(takes()).toBe(1));
    view.unmount();

    document.dispatchEvent(new Event("visibilitychange"));
    await settle();

    expect(takes()).toBe(1);
  });
});
