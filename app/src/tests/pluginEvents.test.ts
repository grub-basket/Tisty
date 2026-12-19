import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type Bridge, BridgeRefusal, openBridge } from "../plugins/bridge";
import {
  EVENT_KINDS,
  type EventKind,
  isEventKind,
  kindsHeard,
  kindsOf,
  type Listener,
  openHall,
} from "../plugins/events";

const nap = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const open: { close(): void }[] = [];
const rejections: unknown[] = [];
const onRejection = (reason: unknown) => rejections.push(reason);

beforeEach(() => {
  rejections.length = 0;
  process.on("unhandledRejection", onRejection);
});

afterEach(() => {
  process.off("unhandledRejection", onRejection);
  for (const one of open.splice(0)) one.close();
});

function wardOf() {
  return { failed: vi.fn(), worked: vi.fn() };
}

function plugin(hears: EventKind[], answers = false, timeoutMs = 5_000, id = "a-plugin") {
  const channel = new MessageChannel();
  const seen: Record<string, unknown>[] = [];
  channel.port2.onmessage = (event) => {
    seen.push(event.data);
    if (answers) {
      channel.port2.postMessage({ kind: "reply", id: event.data.id, ok: true, value: "null" });
    }
  };
  const bridge: Bridge = openBridge(channel.port1, {
    methods: {},
    grants: new Map(),
    timeoutMs,
  });
  open.push(channel.port1, channel.port2);
  const listener: Listener = { plugin: id, bridge, hears: new Set(hears) };
  return { bridge, listener, seen, port: channel.port2 };
}

describe("telling the hall", () => {
  it("returns synchronously even when a plugin never answers", async () => {
    const hall = openHall(5_000);
    const hung = plugin(["tasks"]);
    hall.join("hung", hung.listener);
    const order: string[] = [];
    const result = hall.tell("tasks");
    order.push("after tell");
    expect(result).toBeUndefined();
    expect(order).toEqual(["after tell"]);
    await nap(30);
    expect(hung.seen).toHaveLength(1);
  });

  it("never reaches a plugin that was not granted the kind", async () => {
    const hall = openHall(5_000);
    const deaf = plugin(["docs"]);
    hall.join("deaf", deaf.listener);
    hall.tell("tasks");
    await nap(40);
    expect(deaf.seen).toEqual([]);
  });

  it("posts a granted kind with nothing but the kind", async () => {
    const hall = openHall(5_000);
    const hearing = plugin(["tasks"]);
    hall.join("hearing", hearing.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && hearing.seen.length < 1; i++) await nap(5);
    expect(hearing.seen).toEqual([
      { kind: "call", id: 1, method: "event", args: '{"kind":"tasks"}' },
    ]);
  });
});

describe("kindsHeard", () => {
  it("hears nothing from a grant without within", () => {
    expect(kindsHeard([{ permission: "events.hear" }]).size).toBe(0);
  });

  it("ignores unknown kinds", () => {
    const heard = kindsHeard([{ permission: "events.hear", within: ["tasks", "nope", "TASKS"] }]);
    expect([...heard]).toEqual(["tasks"]);
  });

  it("ignores other permissions", () => {
    expect(kindsHeard([{ permission: "tasks.read", within: ["tasks", "docs"] }]).size).toBe(0);
  });

  it("unions several grants", () => {
    const heard = kindsHeard([
      { permission: "events.hear", within: ["tasks"] },
      { permission: "tasks.read", within: ["links"] },
      { permission: "events.hear", within: ["docs", "tasks"] },
    ]);
    expect([...heard].sort()).toEqual(["docs", "tasks"]);
  });

  it("recognises only the known kinds", () => {
    for (const kind of EVENT_KINDS) expect(isEventKind(kind)).toBe(true);
    for (const other of ["x", "", 1, null, undefined, {}]) expect(isEventKind(other)).toBe(false);
  });
});

describe("a plugin that never answers", () => {
  it("gets one call at a time out of a thousand tells and never blocks a healthy one", async () => {
    const hall = openHall(80);
    const hung = plugin(["tasks"]);
    const healthy = plugin(["tasks"], true);
    hall.join("hung", hung.listener);
    hall.join("healthy", healthy.listener);
    for (let i = 0; i < 1000; i++) hall.tell("tasks");
    await nap(30);
    expect(hung.seen).toHaveLength(1);
    expect(healthy.seen).toHaveLength(2);
    expect(healthy.seen[0]).toMatchObject({ method: "event", args: '{"kind":"tasks"}' });
    await nap(150);
    expect(hung.seen).toHaveLength(2);
    expect(hung.seen[1]).toMatchObject({ method: "event", args: '{"kind":"tasks"}' });
    await nap(200);
    expect(hung.seen).toHaveLength(2);
    expect(rejections).toEqual([]);
  });

  it("drops the stuck delivery after the timeout and sends one coalesced follow-up", async () => {
    const hall = openHall(40);
    const hung = plugin(["tasks", "docs"]);
    hall.join("hung", hung.listener);
    hall.tell("tasks");
    hall.tell("docs");
    await nap(15);
    hall.tell("tasks");
    hall.tell("tasks");
    hall.tell("tasks");
    expect(hung.seen).toHaveLength(2);
    await nap(120);
    const kinds = hung.seen.map((one) => one.args);
    expect(kinds.filter((one) => one === '{"kind":"tasks"}')).toHaveLength(2);
    expect(kinds.filter((one) => one === '{"kind":"docs"}')).toHaveLength(1);
    await nap(120);
    expect(hung.seen).toHaveLength(3);
    expect(rejections).toEqual([]);
  });

  it("delivers again once the plugin has answered", async () => {
    const hall = openHall(5_000);
    const healthy = plugin(["tasks"], true);
    hall.join("healthy", healthy.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && healthy.seen.length < 1; i++) await nap(5);
    await nap(10);
    hall.tell("tasks");
    for (let i = 0; i < 100 && healthy.seen.length < 2; i++) await nap(5);
    expect(healthy.seen).toHaveLength(2);
  });
});

describe("leaving the hall", () => {
  it("drops a stopped bridge on the next tell without throwing", async () => {
    const hall = openHall(5_000);
    const one = plugin(["tasks"]);
    const two = plugin(["tasks"], true);
    hall.join("one", one.listener);
    hall.join("two", two.listener);
    expect(hall.listening).toBe(2);
    one.bridge.stop();
    expect(() => hall.tell("tasks")).not.toThrow();
    expect(hall.listening).toBe(1);
    for (let i = 0; i < 100 && two.seen.length < 1; i++) await nap(5);
    expect(two.seen).toHaveLength(1);
    expect(one.seen).toEqual([]);
    expect(rejections).toEqual([]);
  });

  it("drops a bridge stopped mid-delivery without a follow-up", async () => {
    const hall = openHall(5_000);
    const one = plugin(["tasks"]);
    hall.join("one", one.listener);
    hall.tell("tasks");
    hall.tell("tasks");
    await nap(20);
    one.bridge.stop();
    await nap(20);
    expect(hall.listening).toBe(0);
    expect(one.seen).toHaveLength(1);
    expect(rejections).toEqual([]);
  });

  it("returns a leave function that removes the listener", async () => {
    const hall = openHall(5_000);
    const one = plugin(["tasks"]);
    const leave = hall.join("one", one.listener);
    expect(hall.listening).toBe(1);
    leave();
    expect(hall.listening).toBe(0);
    hall.tell("tasks");
    await nap(30);
    expect(one.seen).toEqual([]);
  });

  it("does not let an old leave remove a listener that joined again under the same id", () => {
    const hall = openHall(5_000);
    const first = plugin(["tasks"]);
    const second = plugin(["tasks"]);
    const leaveFirst = hall.join("p", first.listener);
    hall.join("p", second.listener);
    leaveFirst();
    expect(hall.listening).toBe(1);
  });
});

describe("reporting what is wanted", () => {
  const sorted = (kinds: ReadonlySet<EventKind>) => [...kinds].sort();

  it("reports the union of kinds when a plugin joins", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    hall.join("one", plugin(["tasks"]).listener);
    hall.join("two", plugin(["docs", "tasks"]).listener);
    expect(seen).toEqual([["tasks"], ["docs", "tasks"]]);
  });

  it("reports again only when the union changes", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    hall.join("one", plugin(["tasks"]).listener);
    hall.join("two", plugin(["tasks"]).listener);
    hall.join("three", plugin(["tasks"]).listener);
    expect(seen).toEqual([["tasks"]]);
    hall.join("four", plugin(["sync"]).listener);
    expect(seen).toEqual([["tasks"], ["sync", "tasks"]]);
  });

  it("reports a smaller union when a plugin leaves and an empty one when the last leaves", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const leaveOne = hall.join("one", plugin(["tasks"]).listener);
    const leaveTwo = hall.join("two", plugin(["docs"]).listener);
    leaveOne();
    leaveTwo();
    expect(seen).toEqual([["tasks"], ["docs", "tasks"], ["docs"], []]);
  });

  it("reports an empty set when the last listener is found stopped", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const one = plugin(["tasks"]);
    hall.join("one", one.listener);
    one.bridge.stop();
    hall.tell("tasks");
    expect(seen).toEqual([["tasks"], []]);
  });

  it("reports an empty set when the last listener is found stopped after a delivery", async () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const one = plugin(["tasks"]);
    hall.join("one", one.listener);
    hall.tell("tasks");
    await nap(20);
    one.bridge.stop();
    await nap(20);
    expect(seen).toEqual([["tasks"], []]);
  });

  it("does not report when a stale leave finds the id taken by another listener", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const leaveFirst = hall.join("p", plugin(["tasks"]).listener);
    hall.join("p", plugin(["tasks"]).listener);
    leaveFirst();
    expect(seen).toEqual([["tasks"]]);
  });

  it("does not report a plugin that hears nothing", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    hall.join("quiet", plugin([]).listener);
    expect(seen).toEqual([]);
  });
});

describe("the event kinds", () => {
  it("match the EVENTS table in the Rust permission module", () => {
    const source = readFileSync(
      resolve(process.cwd(), "../crates/tisty-plugin/src/permission.rs"),
      "utf8",
    );
    const found = /pub const EVENTS: &\[&str\] = &\[([^\]]*)\]/.exec(source);
    expect(found).not.toBeNull();
    const rust = [...(found?.[1] ?? "").matchAll(/"([^"]+)"/g)].map((one) => one[1]);
    expect([...EVENT_KINDS]).toEqual(rust);
  });
});

describe("a per-call timeout on the bridge", () => {
  it("cuts a call at its own limit even when the bridge limit is larger", async () => {
    const hung = plugin([], false, 5_000);
    const started = Date.now();
    await expect(hung.bridge.call("event", { kind: "tasks" }, 30)).rejects.toMatchObject({
      code: "timeout",
    });
    expect(Date.now() - started).toBeLessThan(1_000);
  });
});

// A frame that said something to Tisty, so it is expected to answer.
async function talking(one: { bridge: Bridge }, port: MessagePort) {
  port.postMessage("hello");
  for (let i = 0; i < 100 && !one.bridge.heard; i++) await nap(5);
}

describe("the health of a plugin that hears", () => {
  it("tells a delivery answered in time as work done, under the plugin's id", async () => {
    const ward = wardOf();
    const hall = openHall(5_000, undefined, ward);
    const healthy = plugin(["tasks"], true, 5_000, "healthy");
    hall.join("healthy#1", healthy.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && ward.worked.mock.calls.length === 0; i++) await nap(5);
    expect(ward.worked).toHaveBeenCalledWith("healthy");
    expect(ward.failed).not.toHaveBeenCalled();
  });

  it("tells a frame that talks and does not answer in time as silent, never swallowing it", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    const hung = plugin(["tasks"], false, 5_000, "hung");
    await talking(hung, hung.port);
    hall.join("hung#1", hung.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && ward.failed.mock.calls.length === 0; i++) await nap(5);
    expect(ward.failed).toHaveBeenCalledWith("hung", "silent");
    expect(ward.worked).not.toHaveBeenCalled();
    expect(rejections).toEqual([]);
  });

  it("counts nothing against a frame that never talked, as one still loading", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    const loading = plugin(["tasks"], false, 5_000, "loading");
    hall.join("loading#1", loading.listener);
    hall.tell("tasks");
    await nap(120);
    expect(ward.failed).not.toHaveBeenCalled();
    expect(ward.worked).not.toHaveBeenCalled();
  });

  it("delivers to each frame of a plugin, and one leaving does not deafen the other", async () => {
    const hall = openHall(5_000, undefined, wardOf());
    const hidden = plugin(["links"], true, 5_000, "cerebro");
    const view = plugin(["links"], true, 5_000, "cerebro");
    const leave = hall.join("cerebro#1", hidden.listener);
    hall.join("cerebro#2", view.listener);
    hall.tell("links");
    await nap(30);
    expect(hidden.seen).toHaveLength(1);
    expect(view.seen).toHaveLength(1);
    leave();
    hall.tell("links");
    await nap(30);
    expect(hidden.seen).toHaveLength(1);
    expect(view.seen).toHaveLength(2);
  });

  it("takes a refusal answered in time as the plugin being there, not as a failure", async () => {
    const ward = wardOf();
    const hall = openHall(5_000, undefined, ward);
    const channel = new MessageChannel();
    channel.port2.onmessage = (event) =>
      channel.port2.postMessage({ kind: "reply", id: event.data.id, ok: false, error: "x" });
    const bridge: Bridge = openBridge(channel.port1, { methods: {}, grants: new Map() });
    open.push(channel.port1, channel.port2);
    channel.port2.postMessage("hello");
    for (let i = 0; i < 100 && !bridge.heard; i++) await nap(5);
    hall.join("refuses#1", { plugin: "refuses", bridge, hears: new Set(["tasks"]) });
    hall.tell("tasks");
    for (let i = 0; i < 100 && ward.worked.mock.calls.length === 0; i++) await nap(5);
    expect(ward.worked).toHaveBeenCalledWith("refuses");
    expect(ward.failed).not.toHaveBeenCalled();
  });
});

describe("the health of a delivery that never reached the frame", () => {
  const refusing = (code: ConstructorParameters<typeof BridgeRefusal>[0]): Bridge => ({
    call: vi.fn(() => Promise.reject(new BridgeRefusal(code))),
    stop: vi.fn(),
    stopped: false,
    heard: true,
  });

  it("counts garbage a frame answers an event with, as unreadable", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    hall.join("odd#1", { plugin: "odd", bridge: refusing("invalid"), hears: new Set(["docs"]) });
    hall.tell("docs");
    await vi.waitFor(() => expect(ward.failed).toHaveBeenCalledWith("odd", "unreadable"));
  });

  it("counts nothing against a frame the window let go while it was asked", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    const bridge = { ...refusing("stopped"), stopped: true };
    hall.join("gone#1", { plugin: "gone", bridge, hears: new Set(["docs"]) });
    hall.tell("docs");
    await nap(30);
    expect(ward.failed).not.toHaveBeenCalled();
    expect(ward.worked).not.toHaveBeenCalled();
  });

  it("counts nothing from a wait far past its limit, as when the computer slept", async () => {
    vi.useFakeTimers();
    try {
      const ward = wardOf();
      const hall = openHall(500, undefined, ward);
      const asleep: Bridge = {
        call: vi.fn(() => {
          vi.setSystemTime(Date.now() + 60_000);
          return Promise.reject(new BridgeRefusal("timeout"));
        }),
        stop: vi.fn(),
        stopped: false,
        heard: true,
      };
      hall.join("asleep#1", { plugin: "asleep", bridge: asleep, hears: new Set(["docs"]) });
      hall.tell("docs");
      await vi.advanceTimersByTimeAsync(10);
      expect(ward.failed).not.toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });

  // A delivery Tisty refused as busy was never sent, so it must not reset the count a silent one raised.
  it("does not take a busy refusal as an answer that shows the plugin works", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    hall.join("full#1", { plugin: "full", bridge: refusing("busy"), hears: new Set(["docs"]) });
    hall.tell("docs");
    await nap(30);
    expect(ward.worked).not.toHaveBeenCalled();
  });
});

describe("kindsOf", () => {
  it("keeps the kinds Rust lists and drops any other word", () => {
    expect([...kindsOf(["tasks", "calendar", "links", ""])]).toEqual(["tasks", "links"]);
  });

  it("hears nothing when Rust lists nothing", () => {
    expect(kindsOf(undefined).size).toBe(0);
    expect(kindsOf([]).size).toBe(0);
  });
});
