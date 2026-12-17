import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Snapshot, Task } from "../core";
import { afoot, LANDS_WITHIN, landed, paint, taskShown, unpaint, useTicked } from "../ticking";

const task = (id: string, status: Task["status"] = "open") => ({ id, title: id, status }) as Task;
const snapshot = (...tasks: Task[]) => ({ tasks }) as unknown as Snapshot;

const ids = ["k1", "k2", "k3"];

beforeEach(() => vi.useFakeTimers());

afterEach(() => {
  for (const id of ids) unpaint(id);
  vi.useRealTimers();
});

describe("a tick shown before the answer", () => {
  it("shows a painted open task as done and leaves the others alone", () => {
    const data = snapshot(task("k1"), task("k2"));
    const { result } = renderHook(() => useTicked(data));
    expect(result.current?.tasks.map((one) => one.status)).toEqual(["open", "open"]);

    act(() => paint("k1"));

    expect(result.current?.tasks.map((one) => one.status)).toEqual(["done", "open"]);
    expect(afoot("k1")).toBe(true);
    expect(afoot("k2")).toBe(false);
  });

  it("gives back the very same snapshot while nothing is painted", () => {
    const data = snapshot(task("k1"));
    const { result } = renderHook(() => useTicked(data));
    expect(result.current).toBe(data);
  });

  it("passes a missing snapshot through", () => {
    const { result } = renderHook(() => useTicked(null));
    expect(result.current).toBeNull();
  });

  it("does not touch a task that is not open", () => {
    const data = snapshot(task("k1", "dropped"));
    const { result } = renderHook(() => useTicked(data));
    act(() => paint("k1"));
    expect(result.current).toBe(data);
  });

  it("takes the paint back with unpaint", () => {
    const data = snapshot(task("k1"));
    const { result } = renderHook(() => useTicked(data));
    act(() => paint("k1"));
    act(() => unpaint("k1"));
    expect(result.current?.tasks[0].status).toBe("open");
    expect(afoot("k1")).toBe(false);
  });

  it("ignores painting twice and unpainting what was never painted", () => {
    paint("k1");
    paint("k1");
    unpaint("k2");
    expect(afoot("k1")).toBe(true);
    expect(afoot("k2")).toBe(false);
  });
});

describe("a tick that landed", () => {
  it("is no longer afoot but still shows as done until the next snapshot", () => {
    const { result, rerender } = renderHook(({ data }) => useTicked(data), {
      initialProps: { data: snapshot(task("k1")) },
    });
    act(() => paint("k1"));
    act(() => landed("k1"));

    expect(afoot("k1")).toBe(false);
    expect(result.current?.tasks[0].status).toBe("done");

    rerender({ data: snapshot(task("k1", "done")) });
    expect(result.current?.tasks[0].status).toBe("done");

    rerender({ data: snapshot(task("k1")) });
    expect(result.current?.tasks[0].status).toBe("open");
  });

  it("drops by itself after the time it is given", () => {
    const data = snapshot(task("k1"));
    const { result } = renderHook(() => useTicked(data));
    act(() => paint("k1"));
    act(() => landed("k1"));

    act(() => vi.advanceTimersByTime(LANDS_WITHIN - 1));
    expect(result.current?.tasks[0].status).toBe("done");

    act(() => vi.advanceTimersByTime(1));
    expect(result.current?.tasks[0].status).toBe("open");
  });

  it("does not drop a mark that was painted again after landing", () => {
    const data = snapshot(task("k1"));
    renderHook(() => useTicked(data));
    act(() => paint("k1"));
    act(() => landed("k1"));
    act(() => unpaint("k1"));
    act(() => paint("k1"));

    act(() => vi.advanceTimersByTime(LANDS_WITHIN + 1));

    expect(afoot("k1")).toBe(true);
  });

  it("is ignored for a task that was never afoot", () => {
    const data = snapshot(task("k1"));
    const { result } = renderHook(() => useTicked(data));
    act(() => landed("k1"));
    expect(result.current?.tasks[0].status).toBe("open");
  });

  it("keeps a task afoot across a new snapshot", () => {
    const { result, rerender } = renderHook(({ data }) => useTicked(data), {
      initialProps: { data: snapshot(task("k1")) },
    });
    act(() => paint("k1"));
    rerender({ data: snapshot(task("k1")) });
    expect(result.current?.tasks[0].status).toBe("done");
    expect(afoot("k1")).toBe(true);
  });
});

describe("the task as last shown", () => {
  it("is found in the latest snapshot the page showed", () => {
    const data = snapshot(task("k3"));
    renderHook(() => useTicked(data));
    expect(taskShown("k3")?.id).toBe("k3");
    expect(taskShown("nobody")).toBeUndefined();
  });
});
