import { afterEach, describe, expect, it, vi } from "vitest";

const core = vi.hoisted(() => ({
  heard: new Map<string, (said: { payload?: unknown }) => void>(),
}));

vi.mock("../api/events", () => ({
  onTold: vi.fn(async (word: string, then: (said: { payload?: unknown }) => void) => {
    core.heard.set(word, then);
    return () => core.heard.delete(word);
  }),
}));
vi.mock("../api/plugins", () => ({
  pluginsHear: vi.fn(async () => undefined),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginsOpen: vi.fn(async () => []),
  pluginCall: vi.fn(async () => ({})),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
}));
vi.mock("../featureFlags", () => ({ PLUGINS: true }));

import { pluginFailed, pluginsHear, pluginWorked } from "../api/plugins";
import { mountPlugin, type PluginFrame } from "../plugins/frame";

const nap = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const mounted: PluginFrame[] = [];

afterEach(() => {
  for (const one of mounted.splice(0)) one.stop();
  document.body.replaceChildren();
});

// The frame's own side of the bridge: the port Tisty hands it in its hello, as a real frame would get it.
function framed(id: string, hears: string[], answers: boolean) {
  const into = document.createElement("div");
  document.body.append(into);
  const frame = mountPlugin(into, { id, hears }, { methods: {}, grants: new Map() });
  mounted.push(frame);
  const handed = vi.spyOn(frame.frame.contentWindow as Window, "postMessage");
  frame.frame.dispatchEvent(new Event("load"));
  const asked = handed.mock.calls[0] as unknown as [unknown, string, MessagePort[]];
  const port = asked[2][0] as MessagePort;
  const events: string[] = [];
  port.onmessage = (event) => {
    const said = event.data as { kind: string; id: number; method: string; args: string };
    if (said.kind !== "call" || said.method !== "event") return;
    events.push(JSON.parse(said.args).kind);
    if (answers) port.postMessage({ kind: "reply", id: said.id, ok: true, value: "null" });
  };
  port.postMessage("hello from the plugin");
  return { frame, events };
}

const saved = (kinds: string[]) => core.heard.get("saved")?.({ payload: kinds });

describe("a save heard by a plugin", () => {
  it("reaches the frame of a plugin let hear it, and the core is told which kinds to send", async () => {
    const board = framed("kanban-board", ["tasks"], true);
    await vi.waitFor(() => expect(core.heard.has("saved")).toBe(true));
    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith(["tasks"]));

    saved(["tasks", "docs"]);

    await vi.waitFor(() => expect(board.events).toEqual(["tasks"]));
    await vi.waitFor(() => expect(pluginWorked).toHaveBeenCalledWith("kanban-board"));
  });

  it("is told without waiting on a plugin that never answers, and the others still hear it", async () => {
    const hung = framed("stuck-plugin", ["docs"], false);
    const healthy = framed("docs-plugin", ["docs"], true);
    await vi.waitFor(() => expect(core.heard.has("saved")).toBe(true));
    await nap(20);

    const back = saved(["docs"]);

    expect(back).toBeUndefined();
    await vi.waitFor(() => expect(healthy.events).toEqual(["docs"]));
    expect(hung.events).toEqual(["docs"]);
    expect(pluginFailed).not.toHaveBeenCalled();
  });

  it("is not told to a frame of a plugin not let hear that kind", async () => {
    const other = framed("tasks-only", ["tasks"], true);
    await vi.waitFor(() => expect(core.heard.has("saved")).toBe(true));
    await nap(20);

    saved(["links"]);
    await nap(40);

    expect(other.events).toEqual([]);
  });

  it("stops reaching a frame once it is let go, and the core hears nothing more when none is left", async () => {
    const view = framed("kanban-board", ["tasks"], true);
    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith(["tasks"]));
    for (const one of mounted.splice(0)) one.stop();
    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith([]));

    saved(["tasks"]);
    await nap(40);

    expect(view.events).toEqual([]);
  });
});
