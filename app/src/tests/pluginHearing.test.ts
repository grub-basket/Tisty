import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  handlers: new Map<string, (said: { payload?: unknown }) => void>(),
  unlistened: [] as string[],
  subscribed: [] as string[],
  flags: { plugins: true },
}));

vi.mock("../api/events", () => ({
  onTold: vi.fn(async (word: string, then: (said: { payload?: unknown }) => void) => {
    mocks.subscribed.push(word);
    mocks.handlers.set(word, then);
    return () => {
      mocks.unlistened.push(word);
      mocks.handlers.delete(word);
    };
  }),
}));

vi.mock("../api/plugins", () => ({
  pluginsHear: vi.fn(async () => undefined),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginsOpen: vi.fn(async () => []),
}));

vi.mock("../featureFlags", () => ({
  get PLUGINS() {
    return mocks.flags.plugins;
  },
}));

import { onTold } from "../api/events";
import { pluginsHear } from "../api/plugins";
import { type Bridge, openBridge } from "../plugins/bridge";
import type { EventKind } from "../plugins/events";
import { hearTheCore } from "../plugins/hearing";

const nap = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const open: { close(): void }[] = [];

beforeEach(() => {
  mocks.handlers.clear();
  mocks.unlistened.length = 0;
  mocks.subscribed.length = 0;
  mocks.flags.plugins = true;
  vi.mocked(onTold).mockClear();
  vi.mocked(pluginsHear).mockClear();
});

afterEach(() => {
  for (const one of open.splice(0)) one.close();
});

function plugin(hears: EventKind[]) {
  const channel = new MessageChannel();
  const seen: Record<string, unknown>[] = [];
  channel.port2.onmessage = (event) => {
    seen.push(event.data);
    channel.port2.postMessage({ kind: "reply", id: event.data.id, ok: true, value: "null" });
  };
  const bridge: Bridge = openBridge(channel.port1, {
    methods: {},
    grants: new Map(),
    timeoutMs: 5_000,
  });
  open.push(channel.port1, channel.port2);
  return { bridge, listener: { plugin: "hearing-plugin", bridge, hears: new Set(hears) }, seen };
}

const told = (word: string, payload?: unknown) => mocks.handlers.get(word)?.({ payload });
const kindsSeen = (one: { seen: Record<string, unknown>[] }) =>
  one.seen.map((message) => JSON.parse(String(message.args)).kind);

describe("hearing the core", () => {
  it("subscribes to nothing until a plugin joins", async () => {
    hearTheCore();
    await nap(20);
    expect(onTold).not.toHaveBeenCalled();
    expect(pluginsHear).not.toHaveBeenCalled();
  });

  it("tells the core what is heard and subscribes to saved, brain and brought once", async () => {
    const hall = hearTheCore();
    hall.join("one", plugin(["tasks"]).listener);
    hall.join("two", plugin(["tasks", "docs"]).listener);
    await nap(20);
    expect(pluginsHear).toHaveBeenLastCalledWith(["tasks", "docs"]);
    for (const [sent] of vi.mocked(pluginsHear).mock.calls) expect(sent).toEqual(["tasks", "docs"]);
    expect(mocks.subscribed.sort()).toEqual(["brain", "brought", "saved"]);
  });

  it("delivers a saved payload only to the plugins that hear those kinds", async () => {
    const hall = hearTheCore();
    const tasks = plugin(["tasks"]);
    const docs = plugin(["docs"]);
    const links = plugin(["links"]);
    hall.join("tasks", tasks.listener);
    hall.join("docs", docs.listener);
    hall.join("links", links.listener);
    await nap(20);
    told("saved", ["tasks", "docs"]);
    await nap(30);
    expect(kindsSeen(tasks)).toEqual(["tasks"]);
    expect(kindsSeen(docs)).toEqual(["docs"]);
    expect(links.seen).toEqual([]);
  });

  it("delivers only the saved kind a plugin hears", async () => {
    const hall = hearTheCore();
    const tasks = plugin(["tasks"]);
    hall.join("tasks", tasks.listener);
    await nap(20);
    told("saved", ["docs"]);
    await nap(30);
    expect(tasks.seen).toEqual([]);
  });

  it("turns brain into links and brought into sync", async () => {
    const hall = hearTheCore();
    const linking = plugin(["links"]);
    const syncing = plugin(["sync"]);
    hall.join("linking", linking.listener);
    hall.join("syncing", syncing.listener);
    await nap(20);
    told("brain");
    told("brought");
    await nap(30);
    expect(kindsSeen(linking)).toEqual(["links"]);
    expect(kindsSeen(syncing)).toEqual(["sync"]);
  });

  it("ignores unknown kinds in a saved payload and keeps the known ones", async () => {
    const hall = hearTheCore();
    const tasks = plugin(["tasks"]);
    hall.join("tasks", tasks.listener);
    await nap(20);
    told("saved", ["nope", 7, null, "tasks"]);
    await nap(30);
    expect(kindsSeen(tasks)).toEqual(["tasks"]);
  });

  it("survives a saved event without a payload", async () => {
    const hall = hearTheCore();
    const tasks = plugin(["tasks"]);
    hall.join("tasks", tasks.listener);
    await nap(20);
    expect(() => told("saved")).not.toThrow();
    await nap(20);
    expect(tasks.seen).toEqual([]);
  });

  it("unsubscribes and tells the core nothing is heard when the last plugin leaves", async () => {
    const hall = hearTheCore();
    const leaveOne = hall.join("one", plugin(["tasks"]).listener);
    const leaveTwo = hall.join("two", plugin(["docs"]).listener);
    await nap(20);
    leaveOne();
    await nap(20);
    expect(mocks.unlistened).toEqual([]);
    leaveTwo();
    await nap(20);
    expect(mocks.unlistened.sort()).toEqual(["brain", "brought", "saved"]);
    expect(pluginsHear).toHaveBeenLastCalledWith([]);
  });

  it("subscribes again when a plugin joins after the last one left", async () => {
    const hall = hearTheCore();
    hall.join("one", plugin(["tasks"]).listener)();
    await nap(20);
    hall.join("two", plugin(["tasks"]).listener);
    await nap(20);
    expect(mocks.subscribed).toHaveLength(6);
    expect(mocks.handlers.size).toBe(3);
  });

  it("unsubscribes when the last plugin is found stopped", async () => {
    const hall = hearTheCore();
    const one = plugin(["tasks"]);
    hall.join("one", one.listener);
    await nap(20);
    one.bridge.stop();
    hall.tell("tasks");
    await nap(20);
    expect(mocks.unlistened.sort()).toEqual(["brain", "brought", "saved"]);
    expect(pluginsHear).toHaveBeenLastCalledWith([]);
  });

  it("does nothing at all while the plugins flag is off", async () => {
    mocks.flags.plugins = false;
    const hall = hearTheCore();
    const leave = hall.join("one", plugin(["tasks"]).listener);
    await nap(20);
    leave();
    await nap(20);
    expect(onTold).not.toHaveBeenCalled();
    expect(pluginsHear).not.toHaveBeenCalled();
  });
});
