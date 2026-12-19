import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { Contributes, OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const mounted: {
  id: string;
  entry?: string;
  call: ReturnType<typeof vi.fn>;
  stop: ReturnType<typeof vi.fn>;
}[] = [];

vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement, plugin: { id: string; entry?: string }) => {
      const frame = document.createElement("iframe");
      frame.src = real.pluginAddress(plugin.id, plugin.entry);
      into.append(frame);
      const call = vi.fn().mockResolvedValue(`answer of ${plugin.id}`);
      const stop = vi.fn(() => frame.remove());
      mounted.push({ ...plugin, call, stop });
      return { frame, bridge: { call, stop, stopped: false }, stop };
    }),
  };
});

vi.mock("../featureFlags", () => ({ PICK_UP_AND_RELAY: true }));
vi.mock("../plugins/health", async (original) => ({
  ...(await original<typeof import("../plugins/health")>()),
  failed: vi.fn(async () => undefined),
  worked: vi.fn(),
}));

import { actions } from "../commanding";
import { BridgeRefusal } from "../plugins/bridge";
import { failed, worked } from "../plugins/health";
import { runCommand, setOpen } from "../plugins/host";
import PluginHost from "../plugins/PluginHost";
import PluginStage from "../plugins/PluginStage";
import SidePluginViews from "../plugins/SidePluginViews";

const contributes = (id: string): Contributes => ({
  commands: [{ id: `${id}-cmd`, title: `Command ${id}` }],
  views: [{ id: "main", title: `View ${id}`, icon: "puzzle", entry: "ui/view.html" }],
  bars: [],
  blocks: [],
});

const plugin = (id: string, granted: string[]): OpenPlugin => ({
  id,
  name: `Name ${id}`,
  contributes: contributes(id),
  granted,
});

const withCommands = plugin("with-commands", ["ui.commands"]);
const viewsOnly = plugin("views-only", ["ui.views"]);
const both = plugin("both-kinds", ["ui.commands", "ui.views"]);

beforeEach(() => {
  mounted.length = 0;
});

afterEach(() => {
  cleanup();
  setOpen(null);
});

const srcs = (root: ParentNode = document) =>
  [...root.querySelectorAll("iframe")].map((one) => one.src);

describe("PluginHost", () => {
  it("mounts a hidden frame only for plugins that offer commands", async () => {
    const load = vi.fn().mockResolvedValue([withCommands, viewsOnly, both]);
    const { container } = render(<PluginHost load={load} />);
    await waitFor(() => expect(srcs()).toHaveLength(2));
    expect(srcs()).toEqual([
      "http://tisty-plugin.localhost/with-commands/index.html",
      "http://tisty-plugin.localhost/both-kinds/index.html",
    ]);
    expect(container.firstElementChild?.hasAttribute("hidden")).toBe(true);
  });

  it("mounts a hidden frame for a plugin that only hears events, and not for one that hears through its views", async () => {
    const hearing = (id: string, views: boolean): OpenPlugin => ({
      id,
      name: `Name ${id}`,
      contributes: { ...contributes(id), commands: [] },
      granted: views ? ["ui.views", "events.hear"] : ["events.hear"],
      hears: ["tasks"],
    });
    const deaf = plugin("deaf-plugin", ["events.hear"]);
    render(
      <PluginHost
        load={() =>
          Promise.resolve([hearing("ears-only", false), hearing("with-view", true), deaf])
        }
      />,
    );
    await waitFor(() => expect(mounted).toHaveLength(1));
    expect(srcs()).toEqual(["http://tisty-plugin.localhost/ears-only/index.html"]);
  });

  it("does not mount a frame for a plugin whose commands are not granted", async () => {
    const load = vi.fn().mockResolvedValue([plugin("no-grant", [])]);
    render(<PluginHost load={load} />);
    await waitFor(() => expect(load).toHaveBeenCalled());
    await act(async () => {});
    expect(srcs()).toEqual([]);
  });

  it("stores what it loaded", async () => {
    const { openPlugins, useHosted } = await import("../plugins/host");
    render(<PluginHost load={() => Promise.resolve([withCommands])} />);
    await waitFor(() => expect(openPlugins()).toEqual([withCommands]));
    expect(useHosted).toBeTypeOf("function");
  });

  it("stores an empty, loaded list when loading fails", async () => {
    const { renderHook } = await import("@testing-library/react");
    const { useHosted } = await import("../plugins/host");
    const seen = renderHook(() => useHosted());
    render(<PluginHost load={() => Promise.reject(new Error("no"))} />);
    await waitFor(() => expect(seen.result.current.loaded).toBe(true));
    expect(seen.result.current.plugins).toEqual([]);
  });

  it("routes a command to the frame of its plugin", async () => {
    render(<PluginHost load={() => Promise.resolve([withCommands, both])} />);
    await waitFor(() => expect(mounted).toHaveLength(2));
    const asked = { command: "both-kinds-cmd", doc: "D" };
    await expect(runCommand("both-kinds", asked)).resolves.toBe("answer of both-kinds");
    expect(mounted[1]?.call).toHaveBeenCalledWith("command", asked);
    expect(mounted[0]?.call).not.toHaveBeenCalled();
  });

  it("tells a command answered in time as work done, and a silent one as a failure", async () => {
    vi.mocked(failed).mockClear();
    vi.mocked(worked).mockClear();
    render(<PluginHost load={() => Promise.resolve([withCommands])} />);
    await waitFor(() => expect(mounted).toHaveLength(1));
    await runCommand("with-commands", { command: "x" });
    expect(worked).toHaveBeenCalledWith("with-commands");
    mounted[0]?.call.mockRejectedValueOnce(new BridgeRefusal("timeout"));
    await expect(runCommand("with-commands", { command: "x" })).rejects.toMatchObject({
      code: "timeout",
    });
    expect(failed).toHaveBeenCalledWith("with-commands", "silent");
    mounted[0]?.call.mockRejectedValueOnce(new BridgeRefusal("failed"));
    await expect(runCommand("with-commands", { command: "x" })).rejects.toBeDefined();
    expect(failed).toHaveBeenCalledTimes(1);
  });

  it("counts nothing for a command the plugin never got, or one that found the frame let go", async () => {
    vi.mocked(failed).mockClear();
    render(<PluginHost load={() => Promise.resolve([withCommands])} />);
    await waitFor(() => expect(mounted).toHaveLength(1));
    for (const code of ["denied", "unknown", "stopped"] as const) {
      mounted[0]?.call.mockRejectedValueOnce(new BridgeRefusal(code));
      await expect(runCommand("with-commands", { command: "x" })).rejects.toBeDefined();
    }
    expect(failed).not.toHaveBeenCalled();
  });

  // A busy refusal never reached the frame, so it cannot be the answer that resets a count of failures.
  it("does not take a busy refusal of a command as work done", async () => {
    vi.mocked(worked).mockClear();
    render(<PluginHost load={() => Promise.resolve([withCommands])} />);
    await waitFor(() => expect(mounted).toHaveLength(1));
    mounted[0]?.call.mockRejectedValueOnce(new BridgeRefusal("busy"));
    await expect(runCommand("with-commands", { command: "x" })).rejects.toBeDefined();
    expect(worked).not.toHaveBeenCalled();
  });

  it("refuses a command for a plugin with no frame", async () => {
    render(<PluginHost load={() => Promise.resolve([withCommands, viewsOnly])} />);
    await waitFor(() => expect(mounted).toHaveLength(1));
    await expect(runCommand("views-only", { command: "x" })).rejects.toBeDefined();
    await expect(runCommand("ghost-one", { command: "x" })).rejects.toBeDefined();
  });

  it("stops its frames, resets the store and drops the runner on unmount", async () => {
    const { openPlugins } = await import("../plugins/host");
    const view = render(<PluginHost load={() => Promise.resolve([withCommands, both])} />);
    await waitFor(() => expect(mounted).toHaveLength(2));
    view.unmount();
    for (const one of mounted) expect(one.stop).toHaveBeenCalledTimes(1);
    expect(openPlugins()).toEqual([]);
    await expect(runCommand("with-commands", { command: "x" })).rejects.toThrow("no plugin host");
  });

  it("mounts nothing if it was unmounted before loading ended", async () => {
    let finish: (all: OpenPlugin[]) => void = () => {};
    const view = render(
      <PluginHost load={() => new Promise<OpenPlugin[]>((done) => (finish = done))} />,
    );
    view.unmount();
    await act(async () => finish([withCommands]));
    expect(mounted).toEqual([]);
  });
});

describe("PluginStage", () => {
  it("mounts the entry page of the chosen view with its title", () => {
    setOpen([viewsOnly]);
    const { container } = render(<PluginStage plugin="views-only" view="main" onGone={() => {}} />);
    expect(srcs(container)).toEqual(["http://tisty-plugin.localhost/views-only/ui/view.html"]);
    expect(screen.getByRole("heading", { name: "View views-only" })).toBeTruthy();
    expect(screen.getByText("Name views-only")).toBeTruthy();
  });

  it("does not call onGone before the plugins have loaded", () => {
    const onGone = vi.fn();
    const { container } = render(<PluginStage plugin="views-only" view="main" onGone={onGone} />);
    expect(onGone).not.toHaveBeenCalled();
    expect(container.firstChild).toBeNull();
  });

  it("shows the view once the plugins load, without calling onGone", () => {
    const onGone = vi.fn();
    const { container } = render(<PluginStage plugin="views-only" view="main" onGone={onGone} />);
    act(() => setOpen([viewsOnly]));
    expect(srcs(container)).toHaveLength(1);
    expect(onGone).not.toHaveBeenCalled();
  });

  it("calls onGone when loaded and the view is missing", () => {
    const onGone = vi.fn();
    setOpen([viewsOnly]);
    render(<PluginStage plugin="views-only" view="other" onGone={onGone} />);
    expect(onGone).toHaveBeenCalledTimes(1);
  });

  it("calls onGone when the view's permission is not granted", () => {
    const onGone = vi.fn();
    setOpen([withCommands]);
    render(<PluginStage plugin="with-commands" view="main" onGone={onGone} />);
    expect(onGone).toHaveBeenCalled();
  });

  it("calls onGone when the plugin disappears after showing", () => {
    const onGone = vi.fn();
    setOpen([viewsOnly]);
    render(<PluginStage plugin="views-only" view="main" onGone={onGone} />);
    expect(onGone).not.toHaveBeenCalled();
    act(() => setOpen([]));
    expect(onGone).toHaveBeenCalledTimes(1);
  });

  it("stops the frame when it unmounts", () => {
    setOpen([viewsOnly]);
    const view = render(<PluginStage plugin="views-only" view="main" onGone={() => {}} />);
    view.unmount();
    expect(mounted[0]?.stop).toHaveBeenCalled();
  });
});

describe("SidePluginViews", () => {
  it("renders nothing without offered views", () => {
    setOpen([withCommands]);
    const { container } = render(
      <SidePluginViews chosen={{ named: "tasks" }} onChoose={() => {}} />,
    );
    expect(container.firstChild).toBeNull();
  });

  it("renders a button per offered view and marks the chosen one", () => {
    setOpen([viewsOnly, both, withCommands]);
    render(
      <SidePluginViews
        chosen={{ named: "plugin", plugin: "both-kinds", view: "main" }}
        onChoose={() => {}}
      />,
    );
    const buttons = screen.getAllByRole("button");
    expect(buttons).toHaveLength(2);
    expect(
      screen.getByTitle("View views-only · Name views-only").getAttribute("aria-current"),
    ).toBeNull();
    expect(
      screen.getByTitle("View both-kinds · Name both-kinds").getAttribute("aria-current"),
    ).toBe("page");
  });

  it("chooses the view that is clicked", () => {
    const onChoose = vi.fn();
    setOpen([viewsOnly]);
    render(<SidePluginViews chosen={{ named: "tasks" }} onChoose={onChoose} />);
    fireEvent.click(screen.getByRole("button"));
    expect(onChoose).toHaveBeenCalledWith({ named: "plugin", plugin: "views-only", view: "main" });
  });

  it("in the rail labels the button with the view and plugin", () => {
    const onChoose = vi.fn();
    setOpen([viewsOnly]);
    render(<SidePluginViews chosen={{ named: "tasks" }} onChoose={onChoose} rail />);
    fireEvent.click(screen.getByLabelText("View views-only · Name views-only"));
    expect(onChoose).toHaveBeenCalledWith({ named: "plugin", plugin: "views-only", view: "main" });
  });

  it("appears when the store loads", () => {
    render(<SidePluginViews chosen={{ named: "tasks" }} onChoose={() => {}} />);
    expect(screen.queryAllByRole("button")).toHaveLength(0);
    act(() => setOpen([viewsOnly]));
    expect(screen.getAllByRole("button")).toHaveLength(1);
  });
});

describe("the palette", () => {
  const acting = () =>
    ({
      chosen: { named: "tasks" },
      here: null,
      hands: { papers: { folders: [], docs: [] }, showing: null, failWith: vi.fn() },
      board: null,
      folded: false,
      choose: vi.fn(),
      library: vi.fn(),
      diary: vi.fn(),
      capture: vi.fn(),
      find: vi.fn(),
      fold: vi.fn(),
    }) as unknown as Parameters<typeof actions>[0];

  it("lists nothing of plugins when none is open", () => {
    expect(actions(acting()).filter((one) => one.key.startsWith("plugin:"))).toEqual([]);
  });

  it("lists plugin views under Go to and commands in the Plugins group", () => {
    setOpen([both]);
    const a = acting();
    const all = actions(a);
    const view = all.find((one) => one.key === "plugin:both-kinds:main");
    const command = all.find((one) => one.key === "plugin:both-kinds:both-kinds-cmd");
    expect(view).toMatchObject({ label: "View both-kinds", words: "Name both-kinds" });
    expect(command).toMatchObject({ label: "Command both-kinds" });
    expect(command?.group).toBe("Plugins");
    expect(view?.group).toBe(all.find((one) => one.key === "today")?.group);
    view?.onPick();
    expect(a.choose).toHaveBeenCalledWith({ named: "plugin", plugin: "both-kinds", view: "main" });
  });

  it("leaves out what was not granted", () => {
    setOpen([viewsOnly]);
    const keys = actions(acting()).map((one) => one.key);
    expect(keys).toContain("plugin:views-only:main");
    expect(keys).not.toContain("plugin:views-only:views-only-cmd");
  });

  it("runs a plugin command from the palette", () => {
    setOpen([withCommands]);
    const runner = vi.fn().mockResolvedValue(undefined);
    return import("../plugins/host").then(({ setRunner }) => {
      setRunner(runner);
      actions(acting())
        .find((one) => one.key === "plugin:with-commands:with-commands-cmd")
        ?.onPick();
      expect(runner).toHaveBeenCalledWith("with-commands", { command: "with-commands-cmd" });
      setRunner(null);
    });
  });
});
