import { act, renderHook, waitFor } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Row, Snapshot, Task } from "../core";
import { useOpened } from "../opened";
import { rowOf } from "../rows";
import { useSnapshot } from "../snapshotting";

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

vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
  emit: () => Promise.resolve(),
}));

const whole = (id: string, more: Partial<Task> = {}): Task => ({
  id,
  title: `task ${id}`,
  status: "open",
  priority: "unset",
  order: `a${id}`,
  description: "what to do",
  log: [{ id: `n${id}`, at: "2026-06-01T09:00:00Z", body: `a note on ${id}` }],
  ...more,
});

const row = (one: Task, print: string): Row => ({ ...rowOf(one), print });

const shot = (tasks: Row[], more: Partial<Snapshot> = {}): Snapshot => ({
  tasks,
  total: tasks.length,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts: {},
  agents: {},
  ...more,
});

const quiet = () => {};
const keep = () => {};

const asked = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd).length;

beforeEach(() => {
  ipc.calls = [];
  ipc.answer = () => Promise.resolve(null);
});

describe("the task its own view reads", () => {
  it("is asked for whole, and asked again only when its row's print moves", async () => {
    const tasks = { "1": whole("1") };
    ipc.answer = (cmd, args) => Promise.resolve(cmd === "task_of" ? tasks[args.id as "1"] : null);
    const first = shot([row(whole("1"), "p1")]);
    const { result, rerender } = renderHook(({ data }) => useOpened("1", data, quiet, keep), {
      initialProps: { data: first },
    });

    await waitFor(() => expect(result.current.held?.log?.[0].body).toBe("a note on 1"));
    rerender({ data: shot([row(whole("1"), "p1")]) });
    await act(async () => {});
    expect(asked("task_of")).toBe(1);

    tasks["1"] = whole("1", { log: [{ id: "n1", at: "2026-06-01T09:00:00Z", body: "reworded" }] });
    rerender({ data: shot([row(whole("1"), "p2")]) });
    await waitFor(() => expect(result.current.held?.log?.[0].body).toBe("reworded"));
    expect(asked("task_of")).toBe(2);
  });

  it("never takes a row for the whole task", async () => {
    ipc.answer = () => new Promise(() => {});
    const { result } = renderHook(() => useOpened("1", shot([row(whole("1"), "p1")]), quiet, keep));

    act(() => result.current.setHeld(row(whole("1"), "p1") as Task));

    expect(result.current.held).toBeUndefined();
  });

  it("keeps what a command answered over an older ask that comes back after it", async () => {
    let answerOld: (task: Task) => void = () => {};
    ipc.answer = () =>
      new Promise((done) => {
        answerOld = done as (task: Task) => void;
      });
    const { result } = renderHook(() =>
      useOpened("1", shot([row(whole("1"), "here:1")]), quiet, keep),
    );
    await waitFor(() => expect(asked("task_of")).toBe(1));

    act(() => result.current.setHeld(whole("1", { title: "answered" }), "here:1"));
    await act(async () => answerOld(whole("1", { title: "older" })));

    expect(result.current.held?.title).toBe("answered");
    expect(asked("task_of")).toBe(1);
  });
});

describe("the open task beside the others the window answers for", () => {
  it("keeps the open task, and its ask, when a command answers for another one", async () => {
    let answerOpen: (task: Task) => void = () => {};
    ipc.answer = () =>
      new Promise((done) => {
        answerOpen = done as (task: Task) => void;
      });
    const { result } = renderHook(() =>
      useOpened("1", shot([row(whole("1"), "p1"), row(whole("2"), "p2")]), quiet, keep),
    );
    await waitFor(() => expect(asked("task_of")).toBe(1));
    expect(result.current.waiting).toBe(true);

    act(() => result.current.setHeld(whole("2", { title: "other" }), "here:3"));
    await act(async () => answerOpen(whole("1")));

    expect(result.current.held?.id).toBe("1");
    expect(result.current.waiting).toBe(false);
  });

  it("stops waiting and says so when the task cannot be read", async () => {
    ipc.answer = () => Promise.reject(new Error("gone"));
    const fail = vi.fn();
    const { result } = renderHook(() => useOpened("1", shot([row(whole("1"), "p1")]), fail, keep));

    await waitFor(() => expect(result.current.waiting).toBe(false));
    expect(result.current.held).toBeUndefined();
    expect(fail).toHaveBeenCalledTimes(1);
  });

  it("lets go of a task that cannot be read, so pressing its row again asks anew", async () => {
    let fails = true;
    ipc.answer = (cmd) =>
      cmd !== "task_of"
        ? Promise.resolve(null)
        : fails
          ? Promise.reject(new Error("busy"))
          : Promise.resolve(whole("1"));
    const data = shot([row(whole("1"), "p1")]);
    const { result } = renderHook(() => {
      const [selected, choose] = useState<string | undefined>("1");
      return { choose, ...useOpened(selected, data, quiet, choose) };
    });
    await waitFor(() => expect(asked("task_of")).toBe(1));
    await act(async () => {});

    fails = false;
    act(() => result.current.choose("1"));

    await waitFor(() => expect(result.current.held?.id).toBe("1"));
    expect(asked("task_of")).toBe(2);
  });

  it("keeps the very same open task however many others are answered for", async () => {
    ipc.answer = (cmd) => Promise.resolve(cmd === "task_of" ? whole("1") : null);
    const { result } = renderHook(() => useOpened("1", shot([row(whole("1"), "p1")]), quiet, keep));
    await waitFor(() => expect(result.current.held?.id).toBe("1"));
    const open = result.current.held;

    for (let at = 2; at < 12; at += 1)
      act(() => result.current.setHeld(whole(String(at)), "here:9"));

    expect(result.current.held).toBe(open);
    expect(asked("task_of")).toBe(1);
  });

  it("asks again for a task the list does not hold each time it is opened", async () => {
    ipc.answer = (cmd) => Promise.resolve(cmd === "task_of" ? whole("7") : null);
    const { result, rerender } = renderHook(({ id }) => useOpened(id, shot([]), quiet, keep), {
      initialProps: { id: "7" as string | undefined },
    });
    await waitFor(() => expect(result.current.held?.id).toBe("7"));

    rerender({ id: undefined });
    rerender({ id: "7" });

    await waitFor(() => expect(asked("task_of")).toBe(2));
  });
});

describe("putting a command's answer in its row", () => {
  const started = async (list: Snapshot) => {
    let next: Snapshot = list;
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "settle_in"
          ? { ran: false, brought: false, agrees: true }
          : cmd === "snapshot"
            ? next
            : null,
      );
    const seen = { named: "tasks" } as const;
    const setError = () => {};
    const hook = renderHook(() => useSnapshot({ seen, reach: 1, setError }));
    await waitFor(() => expect(hook.result.current.data).not.toBeNull());
    await act(() => new Promise((quiet) => setTimeout(quiet, 20)));
    return { hook, ask: (list: Snapshot) => (next = list) };
  };

  it("paints a new title without asking for the list again", async () => {
    const { hook } = await started(shot([row(whole("1"), "p1"), row(whole("2"), "p2")]));
    const before = hook.result.current.data;
    const lists = asked("snapshot");

    let placed: { print: string; asks: boolean } | undefined;
    act(() => {
      placed = hook.result.current.place(whole("1", { title: "renamed" }));
    });

    expect(placed?.asks).toBe(false);
    expect(hook.result.current.data?.tasks[0]).toMatchObject({
      title: "renamed",
      print: placed?.print,
    });
    expect(hook.result.current.data?.tasks[1]).toBe(before?.tasks[1]);
    expect(asked("snapshot")).toBe(lists);
  });

  it("still asks for the list when the answer moves a count", async () => {
    const { hook } = await started(shot([row(whole("1"), "p1")]));

    let placed: { asks: boolean } | undefined;
    act(() => {
      placed = hook.result.current.place(whole("1", { status: "done" }));
    });

    expect(placed?.asks).toBe(true);
    expect(hook.result.current.data?.tasks[0].status).toBe("done");
  });

  it("asks again for a list that was asked before the answer and comes back after it", async () => {
    const { hook } = await started(shot([row(whole("1"), "p1")]));
    let answerOld: (list: Snapshot) => void = () => {};
    ipc.answer = (cmd) =>
      cmd === "snapshot"
        ? new Promise((done) => {
            answerOld = done as (list: Snapshot) => void;
            ipc.answer = (later) =>
              Promise.resolve(
                later === "snapshot" ? shot([row(whole("1", { title: "renamed" }), "p9")]) : null,
              );
          })
        : Promise.resolve(null);
    const lists = asked("snapshot");

    act(() => hook.result.current.load());
    act(() => {
      hook.result.current.place(whole("1", { title: "renamed" }));
    });
    await act(async () => answerOld(shot([row(whole("1"), "p1")])));

    await waitFor(() => expect(hook.result.current.data?.tasks[0].print).toBe("p9"));
    expect(asked("snapshot")).toBe(lists + 2);
  });
});
