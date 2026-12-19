import type { CommandAsked, Contributes, OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, type Mock, vi } from "vitest";
import {
  BRAIN_PLUGIN,
  barOf,
  brainViewOf,
  commandsOf,
  drawsTheBrain,
  grantsOf,
  offered,
  openPlugins,
  runCommand,
  setOpen,
  setRunner,
  viewOf,
  viewsOf,
} from "../plugins/host";
import { barChoices, commandChoices } from "../plugins/pluginChoices";

const contributes: Contributes = {
  commands: [{ id: "run", title: "Run it" }],
  views: [{ id: "main", title: "Main view", icon: "puzzle", entry: "view.html" }],
  bars: [
    { id: "b1", title: "Bar doc", where: "doc", command: "run" },
    { id: "b2", title: "Bar tasks", where: "tasks", command: "run" },
  ],
  blocks: [{ language: "x", title: "Block", entry: "b.html" }],
};

const plugin = (
  granted: string[],
  id = "one-plugin",
  more: Partial<OpenPlugin> = {},
): OpenPlugin => ({
  id,
  name: `Name of ${id}`,
  contributes,
  granted,
  ...more,
});

const ALL = ["ui.commands", "ui.views", "ui.bars", "ui.blocks"];

afterEach(() => {
  setOpen(null);
  setRunner(null);
});

describe("offered", () => {
  it("offers everything when every ui permission is granted", () => {
    expect(offered(plugin(ALL))).toEqual(contributes);
  });

  it("offers nothing without grants", () => {
    expect(offered(plugin([]))).toEqual({ commands: [], views: [], bars: [], blocks: [] });
  });

  it("filters each kind by its own permission", () => {
    expect(offered(plugin(["ui.commands"]))).toMatchObject({
      commands: contributes.commands,
      views: [],
      bars: [],
      blocks: [],
    });
    expect(offered(plugin(["ui.views"]))).toMatchObject({
      commands: [],
      views: contributes.views,
      bars: [],
    });
    expect(offered(plugin(["ui.blocks"]))).toMatchObject({
      blocks: contributes.blocks,
      commands: [],
    });
  });

  it("needs ui.commands as well as ui.bars for the bars", () => {
    expect(offered(plugin(["ui.bars"])).bars).toEqual([]);
    expect(offered(plugin(["ui.bars", "ui.commands"])).bars).toEqual(contributes.bars);
    expect(offered(plugin(["ui.commands"])).bars).toEqual([]);
  });

  it("copes with a plugin that has no contributes", () => {
    const bare = { id: "bare-one", name: "Bare", granted: ALL } as unknown as OpenPlugin;
    expect(offered(bare)).toEqual({ commands: [], views: [], bars: [], blocks: [] });
  });
});

describe("grantsOf", () => {
  it("maps each granted permission to itself", () => {
    const grants = grantsOf(plugin(["a.b", "c.d"]));
    expect([...grants.keys()]).toEqual(["a.b", "c.d"]);
    expect(grants.get("a.b")).toEqual({ permission: "a.b" });
  });
});

describe("the lists the window shows", () => {
  const plugins = [plugin(ALL, "first-one"), plugin(["ui.views"], "second-one")];

  it("commandsOf lists only the commands of plugins granted ui.commands", () => {
    expect(commandsOf(plugins)).toEqual([{ plugin: plugins[0], command: "run", title: "Run it" }]);
  });

  it("barOf lists the items of one place", () => {
    expect(barOf(plugins, "doc").map((one) => one.item.id)).toEqual(["b1"]);
    expect(barOf(plugins, "tasks").map((one) => one.item.id)).toEqual(["b2"]);
    expect(barOf(plugins, "doc")[0]?.plugin).toBe(plugins[0]);
  });

  it("barOf lists nothing without ui.commands", () => {
    expect(barOf([plugin(["ui.bars"])], "doc")).toEqual([]);
  });

  it("viewsOf lists the views of every plugin granted ui.views", () => {
    expect(viewsOf(plugins).map((one) => `${one.plugin.id}:${one.item.id}`)).toEqual([
      "first-one:main",
      "second-one:main",
    ]);
    expect(viewsOf([plugin(["ui.commands"])])).toEqual([]);
  });

  it("brainViewOf names the brain plugin's own view, or nothing", () => {
    const brain = plugin(["ui.views"], BRAIN_PLUGIN);
    expect(brainViewOf([plugins[0], brain])?.plugin).toBe(brain);
    expect(brainViewOf([plugins[0], brain])?.item.id).toBe("main");
    expect(brainViewOf(plugins)).toBeUndefined();
    expect(brainViewOf([plugin(["ui.commands"], BRAIN_PLUGIN)])).toBeUndefined();
  });

  it("drawsTheBrain is true only while the brain plugin shows a view", () => {
    expect(drawsTheBrain([plugin(["ui.views"], BRAIN_PLUGIN)])).toBe(true);
    expect(drawsTheBrain([plugin(["ui.commands"], BRAIN_PLUGIN)])).toBe(false);
    expect(drawsTheBrain([plugin(["ui.views"], BRAIN_PLUGIN, { contributes: undefined })])).toBe(
      false,
    );
    expect(drawsTheBrain(plugins)).toBe(false);
    expect(drawsTheBrain([])).toBe(false);
  });

  it("drawsTheBrain finds the brain plugin among others", () => {
    expect(drawsTheBrain([...plugins, plugin(["ui.views"], BRAIN_PLUGIN)])).toBe(true);
  });

  it("viewOf finds one view by plugin and id, or nothing", () => {
    expect(viewOf(plugins, "second-one", "main")?.plugin).toBe(plugins[1]);
    expect(viewOf(plugins, "second-one", "nope")).toBeUndefined();
    expect(viewOf(plugins, "ghost-one", "main")).toBeUndefined();
    expect(viewOf(plugins, undefined, undefined)).toBeUndefined();
    expect(viewOf([plugin(["ui.commands"])], "one-plugin", "main")).toBeUndefined();
  });
});

describe("the store", () => {
  it("starts not loaded and with nothing", () => {
    expect(openPlugins()).toEqual([]);
  });

  it("holds the plugins it is given", () => {
    const list = [plugin(ALL)];
    setOpen(list);
    expect(openPlugins()).toStrictEqual(list);
  });

  it("an empty load is still loaded, null is not", async () => {
    const { renderHook, act } = await import("@testing-library/react");
    const { useHosted } = await import("../plugins/host");
    const seen = renderHook(() => useHosted());
    expect(seen.result.current).toEqual({ plugins: [], loaded: false });
    act(() => setOpen([]));
    expect(seen.result.current).toEqual({ plugins: [], loaded: true });
    act(() => setOpen([plugin(ALL)]));
    expect(seen.result.current.plugins).toHaveLength(1);
    act(() => setOpen(null));
    expect(seen.result.current).toEqual({ plugins: [], loaded: false });
  });
});

describe("runCommand", () => {
  it("refuses while no host runs", async () => {
    await expect(runCommand("a-b-c", { command: "x" })).rejects.toThrow("no plugin host");
  });

  it("hands the command to the runner", async () => {
    const runner = vi.fn().mockResolvedValue("done");
    setRunner(runner);
    await expect(runCommand("a-b-c", { command: "x", doc: "d" })).resolves.toBe("done");
    expect(runner).toHaveBeenCalledWith("a-b-c", { command: "x", doc: "d" });
  });
});

describe("menu choices", () => {
  const failWith = vi.fn();
  let runner: Mock<(plugin: string, asked: CommandAsked) => Promise<unknown>>;

  beforeEach(() => {
    failWith.mockReset();
    runner = vi.fn().mockResolvedValue(undefined);
    setRunner(runner);
    setOpen([plugin(ALL, "first-one"), plugin(["ui.commands"], "second-one")]);
  });

  it("barChoices builds a keyed, hinted choice per bar item, the first set apart", () => {
    const all = barChoices("doc", { doc: "D1" }, failWith);
    expect(all).toHaveLength(1);
    expect(all[0]).toMatchObject({
      key: "plugin:first-one:b1",
      label: "Bar doc",
      hint: "Name of first-one",
      words: "Name of first-one",
      apart: true,
    });
  });

  it("barChoices runs the item's command with the context", () => {
    barChoices("tasks", { task: "T1" }, failWith)[0]?.onPick?.();
    expect(runner).toHaveBeenCalledWith("first-one", { task: "T1", command: "run" });
  });

  it("barChoices is empty when nothing is open", () => {
    setOpen([]);
    expect(barChoices("doc", {}, failWith)).toEqual([]);
  });

  it("commandChoices lists each offered command with the doc context", () => {
    const all = commandChoices({ doc: "D2" }, failWith);
    expect(all.map((one) => one.key)).toEqual(["plugin:first-one:run", "plugin:second-one:run"]);
    expect(all[1]).toMatchObject({ label: "Run it", hint: "Name of second-one" });
    all[1]?.onPick?.();
    expect(runner).toHaveBeenCalledWith("second-one", { doc: "D2", command: "run" });
  });

  it("tells the person which plugin did not answer when the command fails", async () => {
    runner.mockRejectedValue(new Error("boom"));
    commandChoices({}, failWith)[1]?.onPick?.();
    await vi.waitFor(() => expect(failWith).toHaveBeenCalledTimes(1));
    expect(failWith.mock.calls[0]?.[0]).toContain("Name of second-one");
  });

  it("stays quiet when the command succeeds", async () => {
    commandChoices({}, failWith)[0]?.onPick?.();
    await Promise.resolve();
    await Promise.resolve();
    expect(failWith).not.toHaveBeenCalled();
  });
});
