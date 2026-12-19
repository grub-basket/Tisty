import { afterEach, describe, expect, it, vi } from "vitest";
import {
  type Bridge,
  BridgeRefusal,
  type Grant,
  granted,
  type Methods,
  openBridge,
  type Wiring,
} from "../plugins/bridge";

const nap = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const open: { close(): void }[] = [];

function connect(methods: Methods, extra: Partial<Wiring> = {}, grants?: Grant[]) {
  const channel = new MessageChannel();
  const seen: Record<string, unknown>[] = [];
  channel.port2.onmessage = (event) => seen.push(event.data);
  const approved =
    grants ??
    [...new Set(Object.values(methods).map((m) => m.permission))].map((permission) => ({
      permission,
    }));
  const onStopped = vi.fn();
  const bridge: Bridge = openBridge(channel.port1, {
    methods,
    grants: granted(approved, approved),
    onStopped,
    ...extra,
  });
  open.push(channel.port1, channel.port2);
  const settled = async (count = 1) => {
    for (let i = 0; i < 200 && seen.length < count; i++) await nap(5);
    return seen;
  };
  const call = async (id: unknown, method: unknown, args?: unknown) => {
    channel.port2.postMessage({ kind: "call", id, method, args });
    const before = seen.length;
    await settled(before + 1);
    return seen[before];
  };
  return { bridge, plugin: channel.port2, seen, settled, call, onStopped };
}

const echo: Methods = { echo: { permission: "read", run: async (args) => args } };

afterEach(() => {
  for (const one of open.splice(0)) one.close();
});

describe("the bridge answering the plugin", () => {
  it("answers a granted call with its value", async () => {
    const { call } = connect(echo);
    expect(await call(1, "echo", JSON.stringify({ a: [1, 2] }))).toEqual({
      kind: "reply",
      id: 1,
      ok: true,
      value: JSON.stringify({ a: [1, 2] }),
    });
  });

  it("treats omitted args as null", async () => {
    const { call } = connect(echo);
    expect(await call(1, "echo")).toEqual({ kind: "reply", id: 1, ok: true, value: "null" });
  });

  it("refuses a method that is declared but not approved and never runs it", async () => {
    const run = vi.fn(async () => 1);
    const { call } = connect(
      { x: { permission: "write", run } },
      { grants: granted([{ permission: "write" }], []) },
    );
    expect(await call(1, "x")).toMatchObject({ ok: false, error: "denied" });
    expect(run).not.toHaveBeenCalled();
  });

  it("refuses a method that is approved but not declared and never runs it", async () => {
    const run = vi.fn(async () => 1);
    const { call } = connect(
      { x: { permission: "write", run } },
      { grants: granted([], [{ permission: "write" }]) },
    );
    expect(await call(1, "x")).toMatchObject({ ok: false, error: "denied" });
    expect(run).not.toHaveBeenCalled();
  });

  it("answers timeout to a hung call and never sends the late result as a second reply", async () => {
    let finish: (value: unknown) => void = () => {};
    const run = () => new Promise((resolve) => (finish = resolve));
    const { call, seen } = connect({ hang: { permission: "read", run } }, { timeoutMs: 30 });
    expect(await call(1, "hang")).toMatchObject({ id: 1, ok: false, error: "timeout" });
    finish("late");
    await nap(50);
    expect(seen).toHaveLength(1);
  });

  it("aborts the signal of a call that runs out of time, so the work behind it can stop", async () => {
    let given: AbortSignal | undefined;
    const run = (_: unknown, signal?: AbortSignal) => {
      given = signal;
      return new Promise(() => {});
    };
    const { call } = connect({ hang: { permission: "read", run } }, { timeoutMs: 30 });
    expect(given).toBeUndefined();
    expect(await call(1, "hang")).toMatchObject({ error: "timeout" });
    expect(given?.aborted).toBe(true);
  });

  it("leaves the signal of a call that answers in time alone", async () => {
    let given: AbortSignal | undefined;
    const run = async (args: unknown, signal?: AbortSignal) => {
      given = signal;
      return args;
    };
    const { call } = connect({ quick: { permission: "read", run } }, { timeoutMs: 1_000 });
    expect(await call(1, "quick", '"x"')).toMatchObject({ ok: true });
    expect(given?.aborted).toBe(false);
  });

  it("aborts every running call when the bridge stops", async () => {
    const signals: AbortSignal[] = [];
    const run = (_: unknown, signal?: AbortSignal) => {
      if (signal) signals.push(signal);
      return new Promise(() => {});
    };
    const { bridge, plugin } = connect({ hang: { permission: "read", run } }, { timeoutMs: 5_000 });
    plugin.postMessage({ kind: "call", id: 1, method: "hang" });
    plugin.postMessage({ kind: "call", id: 2, method: "hang" });
    for (let i = 0; i < 100 && signals.length < 2; i++) await nap(5);
    bridge.stop();
    expect(signals).toHaveLength(2);
    expect(signals.every((one) => one.aborted)).toBe(true);
  });

  it("answers unknown to a method nobody wired", async () => {
    const { call } = connect(echo);
    expect(await call(1, "nope")).toMatchObject({ ok: false, error: "unknown" });
  });

  it("answers unknown to a name inherited from Object.prototype", async () => {
    const { call } = connect(echo);
    let id = 0;
    for (const name of ["toString", "__proto__", "constructor", "hasOwnProperty", "valueOf"]) {
      id += 1;
      expect(await call(id, name)).toMatchObject({ ok: false, error: "unknown" });
    }
  });

  it("answers invalid to a method that is not a string or is too long", async () => {
    const { call } = connect(echo);
    expect(await call(1, 5)).toMatchObject({ ok: false, error: "invalid" });
    expect(await call(2, undefined)).toMatchObject({ ok: false, error: "invalid" });
    expect(await call(3, "a".repeat(65))).toMatchObject({ ok: false, error: "invalid" });
  });

  it("answers invalid to args that are not a string and never runs the method", async () => {
    const run = vi.fn(async () => 1);
    const { call } = connect({ m: { permission: "read", run } });
    expect(await call(1, "m", { a: 1 })).toMatchObject({ id: 1, ok: false, error: "invalid" });
    expect(await call(2, "m", 1n)).toMatchObject({ id: 2, ok: false, error: "invalid" });
    expect(await call(3, "m", 5)).toMatchObject({ id: 3, ok: false, error: "invalid" });
    expect(run).not.toHaveBeenCalled();
  });

  it("answers invalid to args that are not valid JSON", async () => {
    const run = vi.fn(async () => 1);
    const { call } = connect({ m: { permission: "read", run } });
    expect(await call(1, "m", "{nope")).toMatchObject({ id: 1, ok: false, error: "invalid" });
    expect(run).not.toHaveBeenCalled();
  });

  it("stops the bridge without a reply when args are over the cap", async () => {
    const run = vi.fn(async () => 1);
    const { bridge, plugin, seen, onStopped } = connect({ m: { permission: "read", run } });
    plugin.postMessage({ kind: "call", id: 1, method: "m", args: "x".repeat(1_000_001) });
    for (let i = 0; i < 200 && !bridge.stopped; i++) await nap(5);
    expect(bridge.stopped).toBe(true);
    plugin.postMessage({ kind: "call", id: 2, method: "m", args: "1" });
    await nap(40);
    expect(seen).toEqual([]);
    expect(onStopped).toHaveBeenCalledTimes(1);
    expect(onStopped).toHaveBeenCalledWith("unreadable");
    expect(run).not.toHaveBeenCalled();
  });

  it("accepts args of exactly the cap", async () => {
    const run = vi.fn(async () => 1);
    const { call, bridge } = connect({ m: { permission: "read", run } });
    const text = JSON.stringify("x".repeat(999_998));
    expect(text).toHaveLength(1_000_000);
    expect(await call(1, "m", text)).toMatchObject({ ok: true, value: "1" });
    expect(bridge.stopped).toBe(false);
  });

  it("rejects a host call whose args hold a BigInt", async () => {
    const { bridge } = connect(echo);
    await expect(bridge.call("echo", { n: 1n })).rejects.toThrow();
    await expect(bridge.call("echo", "x".repeat(1_000_001))).rejects.toMatchObject({
      code: "invalid",
    });
  });

  it("answers failed when the value a method returns cannot be serialised", async () => {
    const { call } = connect({ m: { permission: "read", run: async () => 1n } });
    expect(await call(1, "m")).toMatchObject({ ok: false, error: "failed" });
  });

  it("answers invalid when the value a method returns is over the cap", async () => {
    const { call } = connect({
      m: { permission: "read", run: async () => "x".repeat(1_000_001) },
    });
    expect(await call(1, "m")).toMatchObject({ ok: false, error: "invalid" });
  });

  it("answers failed to a run that throws and leaks none of its text", async () => {
    const { call, seen } = connect({
      boom: {
        permission: "read",
        run: async () => {
          throw new Error("secret path C:\\users");
        },
      },
    });
    expect(await call(1, "boom")).toEqual({ kind: "reply", id: 1, ok: false, error: "failed" });
    expect(JSON.stringify(seen)).not.toContain("secret");
  });

  it("answers failed to a run that throws before returning a promise", async () => {
    const { call } = connect({
      boom: {
        permission: "read",
        run: () => {
          throw new Error("x");
        },
      },
    });
    expect(await call(1, "boom")).toMatchObject({ ok: false, error: "failed" });
  });

  it("answers full to a store call that Rust refused as full", async () => {
    const { call } = connect({
      "store.set": {
        permission: "store.own",
        run: async () => {
          throw new BridgeRefusal("full");
        },
      },
    });
    expect(await call(1, "store.set", JSON.stringify({ key: "k", value: 1 }))).toEqual({
      kind: "reply",
      id: 1,
      ok: false,
      error: "full",
    });
  });

  it("answers busy to calls beyond the most pending", async () => {
    const run = () => new Promise<never>(() => {});
    const { plugin, seen, settled } = connect(
      { hang: { permission: "read", run } },
      { mostPending: 2, timeoutMs: 5_000 },
    );
    for (const id of [1, 2, 3, 4]) plugin.postMessage({ kind: "call", id, method: "hang" });
    await settled(2);
    expect(seen.map((one) => one.error)).toEqual(["busy", "busy"]);
    expect(seen.map((one) => one.id)).toEqual([3, 4]);
  });

  it("keeps a timed-out run's slot until the run itself ends", async () => {
    let finish: () => void = () => {};
    const run = () =>
      new Promise((resolve) => {
        finish = () => resolve("late");
      });
    const { plugin, seen, settled } = connect(
      { hang: { permission: "read", run } },
      { mostPending: 1, timeoutMs: 20 },
    );
    plugin.postMessage({ kind: "call", id: 1, method: "hang" });
    await settled(1);
    expect(seen[0]).toMatchObject({ id: 1, ok: false, error: "timeout" });
    plugin.postMessage({ kind: "call", id: 2, method: "hang" });
    await settled(2);
    expect(seen[1]).toMatchObject({ id: 2, ok: false, error: "busy" });
    finish();
    await nap(10);
    plugin.postMessage({ kind: "call", id: 3, method: "hang" });
    await settled(3);
    expect(seen[2]).toMatchObject({ id: 3, ok: false, error: "timeout" });
    expect(seen).toHaveLength(3);
  });

  it("ignores a repeated call id while the first is unanswered", async () => {
    let finish: (value: unknown) => void = () => {};
    const run = () => new Promise((resolve) => (finish = resolve));
    const { plugin, seen, settled } = connect({ w: { permission: "read", run } });
    plugin.postMessage({ kind: "call", id: 7, method: "w" });
    plugin.postMessage({ kind: "call", id: 7, method: "w" });
    await nap(30);
    finish(1);
    await settled(1);
    await nap(30);
    expect(seen).toEqual([{ kind: "reply", id: 7, ok: true, value: "1" }]);
  });

  it("produces no reply and no throw for malformed messages", async () => {
    const { plugin, seen, bridge } = connect(echo);
    const bad: unknown[] = [
      null,
      [],
      [1, 2],
      "call",
      7,
      {},
      { id: 1 },
      { kind: "other", id: 1 },
      { kind: "call", id: -1, method: "echo" },
      { kind: "call", id: 1.5, method: "echo" },
      { kind: "call", id: "1", method: "echo" },
      { kind: "call", method: "echo" },
      { kind: "reply" },
    ];
    for (const one of bad) expect(() => plugin.postMessage(one)).not.toThrow();
    await nap(60);
    expect(seen).toEqual([]);
    expect(bridge.stopped).toBe(false);
  });
});

describe("narrowing a grant to a few things", () => {
  const list = { permission: "tasks", within: ["inbox"] };
  const reaching = (reach?: (args: unknown) => string | undefined): Methods => ({
    reach: {
      permission: "tasks",
      run: async () => "ok",
      ...(reach ? { reach } : {}),
    },
  });

  it("allows what is reached inside the list and denies the rest", async () => {
    const { call } = connect(
      reaching((args) => (args as { list?: string }).list),
      {},
      [list],
    );
    expect(await call(1, "reach", JSON.stringify({ list: "inbox" }))).toMatchObject({
      ok: true,
      value: JSON.stringify("ok"),
    });
    expect(await call(2, "reach", JSON.stringify({ list: "work" }))).toMatchObject({
      ok: false,
      error: "denied",
    });
  });

  it("denies when reach returns undefined", async () => {
    const { call } = connect(
      reaching(() => undefined),
      {},
      [list],
    );
    expect(await call(1, "reach", "{}")).toMatchObject({ ok: false, error: "denied" });
  });

  it("denies when the method has no reach", async () => {
    const { call } = connect(reaching(), {}, [list]);
    expect(await call(1, "reach", JSON.stringify({ list: "inbox" }))).toMatchObject({
      ok: false,
      error: "denied",
    });
  });
});

describe("granted", () => {
  it("keeps only what is both declared and approved", () => {
    const kept = granted(
      [{ permission: "a" }, { permission: "b" }],
      [{ permission: "b" }, { permission: "c" }],
    );
    expect([...kept.keys()]).toEqual(["b"]);
    expect(kept.get("b")).toEqual({ permission: "b" });
  });

  it("intersects the within lists", () => {
    const kept = granted(
      [{ permission: "a", within: ["x", "y"] }],
      [{ permission: "a", within: ["y", "z"] }],
    );
    expect(kept.get("a")).toEqual({ permission: "a", within: ["y"] });
  });

  it("keeps the one side that narrows when the other does not", () => {
    expect(granted([{ permission: "a" }], [{ permission: "a", within: ["z"] }]).get("a")).toEqual({
      permission: "a",
      within: ["z"],
    });
    expect(granted([{ permission: "a", within: ["x"] }], [{ permission: "a" }]).get("a")).toEqual({
      permission: "a",
      within: ["x"],
    });
  });

  it("keeps an empty within when the two lists share nothing", () => {
    expect(
      granted([{ permission: "a", within: ["x"] }], [{ permission: "a", within: ["y"] }]).get("a"),
    ).toEqual({ permission: "a", within: [] });
  });
});

describe("the bridge calling the plugin", () => {
  it("resolves with the value the plugin answers", async () => {
    const { bridge, plugin } = connect(echo);
    plugin.onmessage = (event) => {
      plugin.postMessage({ kind: "reply", id: event.data.id, ok: true, value: event.data.args });
    };
    await expect(bridge.call("ping", { a: 1 })).resolves.toEqual({ a: 1 });
  });

  it("posts the args as a JSON string", async () => {
    const { bridge, plugin } = connect(echo, { timeoutMs: 50 });
    const sent: Record<string, unknown>[] = [];
    plugin.onmessage = (event) => sent.push(event.data);
    await expect(bridge.call("ping", { a: [1] })).rejects.toMatchObject({ code: "timeout" });
    expect(sent[0]).toMatchObject({ kind: "call", method: "ping", args: '{"a":[1]}' });
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "timeout" });
    expect(sent[1]).toMatchObject({ args: "null" });
  });

  it("rejects invalid when the plugin answers with a value that is not a string", async () => {
    const { bridge, plugin, onStopped } = connect(echo);
    plugin.onmessage = (event) => {
      plugin.postMessage({ kind: "reply", id: event.data.id, ok: true, value: { a: 1 } });
    };
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "invalid" });
    expect(bridge.stopped).toBe(false);
    expect(onStopped).not.toHaveBeenCalled();
  });

  it("rejects invalid when the plugin answers with text that is not JSON", async () => {
    const { bridge, plugin } = connect(echo);
    plugin.onmessage = (event) => {
      plugin.postMessage({ kind: "reply", id: event.data.id, ok: true, value: "{nope" });
    };
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "invalid" });
  });

  it("stops the bridge when the plugin answers with a value over the cap", async () => {
    const { bridge, plugin, onStopped } = connect(echo, { timeoutMs: 5_000 });
    plugin.onmessage = (event) => {
      plugin.postMessage({
        kind: "reply",
        id: event.data.id,
        ok: true,
        value: "x".repeat(1_000_001),
      });
    };
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "stopped" });
    expect(bridge.stopped).toBe(true);
    expect(onStopped).toHaveBeenCalledTimes(1);
    expect(onStopped).toHaveBeenCalledWith("unreadable");
  }, 2_000);

  it("says flooded when the plugin sends past the messages it may in a second", async () => {
    const { bridge, plugin, onStopped } = connect(echo, { mostPerSecond: 3 });
    for (let i = 0; i < 6; i++) plugin.postMessage({ kind: "reply", id: 999 });
    for (let i = 0; i < 200 && !bridge.stopped; i++) await nap(5);
    expect(bridge.stopped).toBe(true);
    expect(onStopped).toHaveBeenCalledWith("flooded");
  });

  it("names no fault when the window lets a bridge go", () => {
    const { bridge, onStopped } = connect(echo);
    bridge.stop();
    expect(onStopped).toHaveBeenCalledTimes(1);
    expect(onStopped).toHaveBeenCalledWith(undefined);
  });

  it("counts a plugin as heard once it sends anything at all", async () => {
    const { bridge, plugin } = connect(echo);
    expect(bridge.heard).toBe(false);
    plugin.postMessage("not a message of the bridge");
    for (let i = 0; i < 100 && !bridge.heard; i++) await nap(5);
    expect(bridge.heard).toBe(true);
  });

  it("rejects with failed when the plugin answers not ok", async () => {
    const { bridge, plugin } = connect(echo);
    plugin.onmessage = (event) => {
      plugin.postMessage({ kind: "reply", id: event.data.id, ok: false, error: "whatever" });
    };
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "failed" });
  });

  it("rejects with timeout when the plugin never answers and ignores a late reply", async () => {
    const { bridge, plugin } = connect(echo, { timeoutMs: 30 });
    const sent: Record<string, unknown>[] = [];
    plugin.onmessage = (event) => sent.push(event.data);
    const outcome = bridge.call("ping").then(
      () => "resolved",
      (error: BridgeRefusal) => error.code,
    );
    expect(await outcome).toBe("timeout");
    plugin.postMessage({ kind: "reply", id: sent[0].id, ok: true, value: "1" });
    await nap(40);
    expect(bridge.stopped).toBe(false);
    expect(sent).toHaveLength(1);
  });

  it("rejects with busy beyond the most pending host calls", async () => {
    const { bridge } = connect(echo, { mostPending: 2, timeoutMs: 5_000 });
    const first = bridge.call("a").catch((error: BridgeRefusal) => error.code);
    const second = bridge.call("b").catch((error: BridgeRefusal) => error.code);
    await expect(bridge.call("c")).rejects.toMatchObject({ code: "busy" });
    bridge.stop();
    expect(await first).toBe("stopped");
    expect(await second).toBe("stopped");
  });
});

describe("stopping the bridge", () => {
  it("rejects pending host calls with stopped, ignores later messages and fires onStopped once", async () => {
    const run = vi.fn(async () => 1);
    const { bridge, plugin, seen, onStopped } = connect(
      { m: { permission: "read", run } },
      {
        timeoutMs: 5_000,
      },
    );
    const pending = bridge.call("ping");
    const caught = pending.catch((error: BridgeRefusal) => error);
    bridge.stop();
    bridge.stop();
    const error = await caught;
    expect(error).toBeInstanceOf(BridgeRefusal);
    expect((error as BridgeRefusal).code).toBe("stopped");
    expect(bridge.stopped).toBe(true);
    expect(onStopped).toHaveBeenCalledTimes(1);
    expect(() => plugin.postMessage({ kind: "call", id: 1, method: "m" })).not.toThrow();
    await nap(40);
    expect(run).not.toHaveBeenCalled();
    expect(seen.filter((one) => one.kind === "reply")).toEqual([]);
    await expect(bridge.call("again")).rejects.toMatchObject({ code: "stopped" });
  });
});

describe("the rate of messages", () => {
  const at = (ms: number) => vi.setSystemTime(new Date(2026, 5, 10, 9, 0, 0, 0).getTime() + ms);

  it("stops the bridge on the message past the most per second", async () => {
    at(0);
    const { bridge, plugin, seen, settled, onStopped } = connect(echo, { mostPerSecond: 5 });
    for (let id = 1; id <= 5; id++) plugin.postMessage({ kind: "call", id, method: "echo" });
    await settled(5);
    expect(bridge.stopped).toBe(false);
    plugin.postMessage({ kind: "call", id: 6, method: "echo" });
    for (let i = 0; i < 200 && !bridge.stopped; i++) await nap(5);
    expect(bridge.stopped).toBe(true);
    expect(onStopped).toHaveBeenCalledTimes(1);
    await nap(30);
    expect(seen).toHaveLength(5);
  });

  it("counts malformed messages too", async () => {
    at(0);
    const { bridge, plugin } = connect(echo, { mostPerSecond: 5 });
    for (let i = 0; i < 6; i++) plugin.postMessage("noise");
    for (let i = 0; i < 200 && !bridge.stopped; i++) await nap(5);
    expect(bridge.stopped).toBe(true);
  });

  it("does not stop when each second holds no more than the limit", async () => {
    at(0);
    const { bridge, plugin, settled } = connect(echo, { mostPerSecond: 5 });
    let id = 0;
    for (const second of [0, 1, 2]) {
      at(second * 1000);
      for (let i = 0; i < 5; i++) plugin.postMessage({ kind: "call", id: ++id, method: "echo" });
      await settled(id);
    }
    expect(bridge.stopped).toBe(false);
  });
});
