import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { carrying } from "../carrying";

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
}));

let carried: ReturnType<typeof carrying> | undefined;

beforeEach(() => {
  vi.useFakeTimers();
  vi.spyOn(document, "hasFocus").mockReturnValue(false);
  ipc.calls = [];
  ipc.answer = (cmd) =>
    cmd === "sync_state"
      ? Promise.resolve({ chosen: "G:/My Drive/tisty", asked: true, mode: "folder", cloud: null })
      : Promise.resolve({ carried: "none", undecided: [] });
});

afterEach(() => {
  vi.restoreAllMocks();
  carried?.stop();
  carried = undefined;
  vi.useRealTimers();
});

const pushes = () =>
  ipc.calls.filter((one) => one.cmd === "sync_now" && one.args.way === "push").length;

const start = async () => {
  carried = carrying(() => {});
  await vi.advanceTimersByTimeAsync(0);
  const before = pushes();
  return before;
};

describe("a bell from an agent", () => {
  it("pushes four seconds after the first ring and not before", async () => {
    const before = await start();

    carried?.rung();
    await vi.advanceTimersByTimeAsync(3_900);
    expect(pushes()).toBe(before);

    await vi.advanceTimersByTimeAsync(200);
    expect(pushes()).toBe(before + 1);
  });

  it("answers a burst of rings with a single push", async () => {
    const before = await start();

    for (let ring = 0; ring < 5; ring++) {
      carried?.rung();
      await vi.advanceTimersByTimeAsync(500);
    }
    await vi.advanceTimersByTimeAsync(2_000);

    expect(pushes()).toBe(before + 1);
  });

  it("holds the next push until eight seconds after the last, however many rings came between", async () => {
    const before = await start();
    carried?.rung();
    await vi.advanceTimersByTimeAsync(4_000);
    expect(pushes()).toBe(before + 1);

    await vi.advanceTimersByTimeAsync(1_000);
    carried?.rung();
    carried?.rung();
    await vi.advanceTimersByTimeAsync(1_000);
    carried?.rung();
    await vi.advanceTimersByTimeAsync(5_900);
    expect(pushes()).toBe(before + 1);

    await vi.advanceTimersByTimeAsync(200);
    expect(pushes()).toBe(before + 2);

    await vi.advanceTimersByTimeAsync(60_000);
    expect(pushes()).toBe(before + 2);
  });

  it("pushes again after four seconds once eight have passed since the last push", async () => {
    const before = await start();
    carried?.rung();
    await vi.advanceTimersByTimeAsync(4_100);
    expect(pushes()).toBe(before + 1);

    await vi.advanceTimersByTimeAsync(40_000);
    carried?.rung();
    await vi.advanceTimersByTimeAsync(3_900);
    expect(pushes()).toBe(before + 1);
    await vi.advanceTimersByTimeAsync(200);
    expect(pushes()).toBe(before + 2);
  });

  it("pushes a ring that comes right after a push eight seconds after that push, not four after the ring", async () => {
    const before = await start();
    carried?.rung();
    await vi.advanceTimersByTimeAsync(4_100);
    expect(pushes()).toBe(before + 1);

    carried?.rung();
    await vi.advanceTimersByTimeAsync(7_700);
    expect(pushes()).toBe(before + 1);

    await vi.advanceTimersByTimeAsync(300);
    expect(pushes()).toBe(before + 2);
  });

  it("does nothing once it was stopped, neither a pending push nor a new ring", async () => {
    const before = await start();
    carried?.rung();

    carried?.stop();
    await vi.advanceTimersByTimeAsync(10_000);
    carried?.rung();
    await vi.advanceTimersByTimeAsync(40_000);

    expect(pushes()).toBe(before);
  });

  it("does not push when no place is chosen to sync with", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ asked: true, mode: "folder", cloud: null })
        : Promise.resolve({ carried: "none", undecided: [] });
    carried = carrying(() => {});
    await vi.advanceTimersByTimeAsync(0);

    carried.rung();
    await vi.advanceTimersByTimeAsync(40_000);

    expect(pushes()).toBe(0);
  });

  it("leaves the push after a change on its own four-second timer", async () => {
    const before = await start();

    carried?.changed();
    await vi.advanceTimersByTimeAsync(4_100);

    expect(pushes()).toBe(before + 1);
  });
});
