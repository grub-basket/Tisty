import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";

type How = { rung?: boolean; asking?: () => void };

const ipc = vi.hoisted(() => ({
  owed: [] as string[] | undefined,
  asked: [] as string[],
  completed: [] as { id: string; also?: string[]; how: How }[],
  release: (_: Partial<Task>) => {},
  fail: (_: unknown) => {},
  rang: [] as string[],
  shown: undefined as Partial<Task> | undefined,
}));

vi.mock("../core", () => ({
  owed: (id: string) => {
    ipc.asked.push(id);
    return Promise.resolve(ipc.owed);
  },
  letGo: () => Promise.resolve([]),
  complete: (id: string, also: string[] | undefined, _summary: string | undefined, how: How) => {
    ipc.completed.push({ id, also, how });
    return new Promise<Task>((done, failed) => {
      ipc.release = (task) => done({ id, title: "x", ...task } as Task);
      ipc.fail = failed;
    });
  },
  taskOf: (id: string) => Promise.resolve({ id, title: "x" }),
}));

vi.mock("../chime", () => ({
  ring: (tone: string) => ipc.rang.push(tone),
  prepare: () => () => {},
}));

vi.mock("../ticking", async (original) => {
  const real = await original<typeof import("../ticking")>();
  return { ...real, taskShown: () => ipc.shown };
});

import { useMarking } from "../marking";
import { afoot, unpaint } from "../ticking";

const repeating = { repeat: {}, date: "2026-12-01" } as unknown as Partial<Task>;

const chosen = { named: "tasks" } as const;

const mount = (setError: (e: unknown) => void = () => {}) =>
  renderHook(() =>
    useMarking({
      chosen,
      act: () => {},
      say: () => {},
      setError,
      lookForAStar: () => {},
      cheer: () => {},
    }),
  );

type Mounted = ReturnType<typeof mount>;

const press = (mounted: Mounted, id: string) =>
  act(async () => {
    mounted.result.current.marking(id, "Vacuna");
  });

const confirm = (mounted: Mounted, days: string[]) => {
  const strip = mounted.result.current.strip as {
    props: { onConfirm: (days: string[]) => void };
  };
  return act(async () => strip.props.onConfirm(days));
};

beforeEach(() => {
  ipc.owed = [];
  ipc.asked = [];
  ipc.completed = [];
  ipc.rang = [];
  ipc.shown = undefined;
});

afterEach(() => {
  for (const id of ["m1", "m2", "m3"]) unpaint(id);
});

describe("ticking a task", () => {
  it("rings and paints at once, before the answer comes", async () => {
    ipc.shown = {};
    await press(mount(), "m1");
    expect(ipc.rang).toEqual(["done"]);
    expect(afoot("m1")).toBe(true);
    expect(ipc.completed).toHaveLength(1);
  });

  it("sends rung so the page does not ring twice", async () => {
    ipc.shown = {};
    await press(mount(), "m1");
    expect(ipc.completed[0].how.rung).toBe(true);
    expect(typeof ipc.completed[0].how.asking).toBe("function");
  });

  it("does not ask what is owed for a task that neither repeats nor has a date", async () => {
    ipc.shown = {};
    await press(mount(), "m1");
    expect(ipc.asked).toEqual([]);
  });

  it("asks what is owed for a repeating task with a date and completes when nothing is", async () => {
    ipc.shown = repeating;
    await press(mount(), "m1");
    await act(async () => {});
    expect(ipc.asked).toEqual(["m1"]);
    expect(ipc.completed).toHaveLength(1);
    expect(ipc.rang).toEqual(["done"]);
  });

  it("asks what is owed when the task is not on the page", async () => {
    ipc.shown = undefined;
    await press(mount(), "m1");
    await act(async () => {});
    expect(ipc.asked).toEqual(["m1"]);
  });

  it("is no longer afoot once the answer lands", async () => {
    ipc.shown = {};
    await press(mount(), "m1");
    await act(async () => ipc.release({}));
    expect(afoot("m1")).toBe(false);
  });

  it("takes the paint back when completing fails", async () => {
    ipc.shown = {};
    await press(mount(), "m1");
    expect(afoot("m1")).toBe(true);
    await act(async () => ipc.fail(new Error("no")));
    expect(afoot("m1")).toBe(false);
  });

  it("takes the paint back when the closing asks about a document", async () => {
    ipc.shown = {};
    await press(mount(), "m1");
    expect(afoot("m1")).toBe(true);
    act(() => ipc.completed[0].how.asking?.());
    expect(afoot("m1")).toBe(false);
  });

  it("takes the paint back and opens the strip when days are owed", async () => {
    ipc.shown = repeating;
    ipc.owed = ["2026-12-02"];
    const mounted = mount();
    await press(mounted, "m1");
    await act(async () => {});
    expect(afoot("m1")).toBe(false);
    expect(ipc.completed).toHaveLength(0);
    expect(ipc.rang).toEqual([]);
    expect(mounted.result.current.asking?.days).toEqual(["2026-12-02"]);
  });

  it("takes the paint back and says why when asking what is owed fails", async () => {
    ipc.shown = repeating;
    ipc.owed = undefined;
    const problems: unknown[] = [];
    await press(
      mount((e) => problems.push(e)),
      "m1",
    );
    await act(async () => {});
    expect(afoot("m1")).toBe(false);
    expect(problems.filter(Boolean)).toHaveLength(1);
  });

  it("ignores a second press while the first is afoot", async () => {
    ipc.shown = {};
    const mounted = mount();
    await press(mounted, "m1");
    await press(mounted, "m1");
    expect(ipc.completed).toHaveLength(1);
    expect(ipc.rang).toEqual(["done"]);
  });

  it("ignores a press from another card while the task is afoot", async () => {
    ipc.shown = {};
    const mounted = mount();
    await press(mounted, "m1");
    await act(async () => {
      mounted.result.current.markingAway("m1", "Vacuna", () => ({ named: "tasks" }));
    });
    expect(ipc.asked).toEqual([]);
  });

  it("lets a task be ticked again after its first try failed", async () => {
    ipc.shown = {};
    const mounted = mount();
    await press(mounted, "m1");
    await act(async () => ipc.fail(new Error("no")));
    await press(mounted, "m1");
    expect(ipc.completed).toHaveLength(2);
  });
});

describe("confirming the strip of missed days", () => {
  it("rings, paints and completes with the chosen days", async () => {
    ipc.shown = repeating;
    ipc.owed = ["2026-12-02", "2026-12-03"];
    const mounted = mount();
    await press(mounted, "m2");
    await act(async () => {});
    await confirm(mounted, ["2026-12-02"]);
    expect(ipc.rang).toEqual(["done"]);
    expect(afoot("m2")).toBe(true);
    expect(ipc.completed[0].also).toEqual(["2026-12-02"]);
    expect(ipc.completed[0].how.rung).toBe(true);
  });

  it("takes the paint back when completing fails", async () => {
    ipc.shown = repeating;
    ipc.owed = ["2026-12-02"];
    const mounted = mount();
    await press(mounted, "m2");
    await act(async () => {});
    await confirm(mounted, []);
    await act(async () => ipc.fail(new Error("no")));
    expect(afoot("m2")).toBe(false);
  });
});
