import { cleanup, render, waitFor } from "@testing-library/react";
import type { OpenAsked, OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const wirings = new Map<
  string,
  { methods: Record<string, { run: (a: unknown, b?: never) => Promise<unknown> }> }
>();
const calls = new Map<string, ReturnType<typeof vi.fn>>();

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement, plugin: { id: string }, wiring: never) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const call = vi.fn();
      wirings.set(plugin.id, wiring);
      calls.set(plugin.id, call);
      const stop = vi.fn();
      return { frame, bridge: { call, stop, stopped: false }, stop };
    }),
  };
});

import { runCommand, setOpen } from "../plugins/host";
import PluginHost from "../plugins/PluginHost";

const one: OpenPlugin = {
  id: "with-commands",
  name: "Name",
  contributes: {
    commands: [{ id: "run", title: "Run" }],
    views: [],
    bars: [],
    blocks: [],
  },
  granted: ["ui.commands", "ui.open"],
};

beforeEach(() => {
  wirings.clear();
  calls.clear();
});
afterEach(() => {
  cleanup();
  setOpen(null);
});

const open = () => wirings.get("with-commands")?.methods["ui.open"];

describe("PluginHost ui.open", () => {
  it("honours it only while a command of that plugin runs", async () => {
    const opened = vi.fn();
    const onOpen = (asked: OpenAsked) => ({
      read: [
        asked.task === undefined ? "docs.read" : "tasks.get",
        asked.task ?? asked.doc,
      ] as const,
      open: () => opened(asked),
    });
    render(<PluginHost load={() => Promise.resolve([one])} onOpen={onOpen} />);
    await waitFor(() => expect(open()).toBeDefined());

    await expect(open()?.run({ task: "t1" })).resolves.toBeNull();
    expect(opened).not.toHaveBeenCalled();

    let finish: (v: unknown) => void = () => {};
    calls.get("with-commands")?.mockReturnValue(new Promise((done) => (finish = done)));
    const running = runCommand("with-commands", { command: "run" });
    await expect(open()?.run({ task: "t1" })).resolves.toBeNull();
    expect(opened).toHaveBeenCalledTimes(1);
    expect(opened).toHaveBeenCalledWith({ task: "t1" });

    await expect(open()?.run({ doc: "d1" })).resolves.toBeNull();
    expect(opened).toHaveBeenLastCalledWith({ doc: "d1" });

    finish("done");
    await running;
    await expect(open()?.run({ task: "t2" })).resolves.toBeNull();
    expect(opened).toHaveBeenCalledTimes(2);
  });

  it("does not open when the command ends while reading", async () => {
    const opened = vi.fn();
    const onOpen = (asked: OpenAsked) => ({
      read: [
        asked.task === undefined ? "docs.read" : "tasks.get",
        asked.task ?? asked.doc,
      ] as const,
      open: () => opened(asked),
    });
    render(<PluginHost load={() => Promise.resolve([one])} onOpen={onOpen} />);
    await waitFor(() => expect(open()).toBeDefined());
    const { pluginCall } = await import("../api/plugins");
    let finish: (v: unknown) => void = () => {};
    calls.get("with-commands")?.mockReturnValue(new Promise((done) => (finish = done)));
    const running = runCommand("with-commands", { command: "run" });
    vi.mocked(pluginCall).mockImplementationOnce(async () => {
      finish("done");
      await running;
      return {};
    });
    await open()?.run({ task: "t1" });
    expect(opened).not.toHaveBeenCalled();
  });
});
