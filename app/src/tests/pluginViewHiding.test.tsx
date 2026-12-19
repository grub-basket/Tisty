import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Folded, Papers } from "../core";
import { BRAINSTORM, DIARY, hide, isHidden, pluginViewKey, show, showAll } from "../hiding";
import { setOpen } from "../plugins/host";
import SidePluginViews from "../plugins/SidePluginViews";
import HiddenFolders, { hiddenRows } from "../ui/HiddenFolders";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve([]) }));

const plugin = (id: string, granted = ["ui.views"], views = ["main"]): OpenPlugin => ({
  id,
  name: `Name ${id}`,
  contributes: {
    commands: [],
    views: views.map((view) => ({
      id: view,
      title: `View ${id}${view === "main" ? "" : ` ${view}`}`,
      icon: "puzzle",
      entry: "ui/view.html",
    })),
    bars: [],
    blocks: [],
  },
  granted,
});

const alpha = plugin("alpha");
const beta = plugin("beta");
const folder = (id: string, name: string): Folded => ({
  id,
  name,
  parent: null,
  icon: null,
  holds: 1,
  archived: false,
  away: false,
});
const papers: Papers = { folders: [folder("F1", "trabajo")], docs: [] };
const tasks = { named: "tasks" } as const;

beforeEach(() => showAll());
afterEach(() => {
  cleanup();
  setOpen(null);
  showAll();
});

describe("pluginViewKey", () => {
  it("is plugin:<plugin>:<view>", () => {
    expect(pluginViewKey("alpha", "main")).toBe("plugin:alpha:main");
  });

  it("differs for two plugins with the same view id", () => {
    expect(pluginViewKey("alpha", "main")).not.toBe(pluginViewKey("beta", "main"));
  });
});

describe.each([
  ["wide", false],
  ["rail", true],
])("SidePluginViews (%s)", (_name, rail) => {
  const draw = (onMenu?: (...args: never[]) => void) =>
    render(
      <SidePluginViews chosen={tasks} onChoose={() => {}} onMenu={onMenu as never} rail={rail} />,
    );
  const row = (id: string) => screen.queryByTitle(`View ${id} · Name ${id}`);

  it("shows the views of open plugins that grant ui.views only", () => {
    setOpen([alpha, beta, plugin("silent", [])]);
    draw();
    expect(row("alpha")).toBeTruthy();
    expect(row("beta")).toBeTruthy();
    expect(row("silent")).toBeNull();
  });

  it("drops a hidden view, keeps the others, and brings it back on show", () => {
    setOpen([alpha, plugin("gamma", ["ui.views"], ["main", "second"])]);
    draw();
    act(() => hide(pluginViewKey("alpha", "main")));
    expect(row("alpha")).toBeNull();
    expect(row("gamma")).toBeTruthy();
    expect(screen.queryByTitle("View gamma second · Name gamma")).toBeTruthy();
    act(() => hide(pluginViewKey("gamma", "second")));
    expect(screen.queryByTitle("View gamma second · Name gamma")).toBeNull();
    expect(row("gamma")).toBeTruthy();
    act(() => show(pluginViewKey("alpha", "main")));
    expect(row("alpha")).toBeTruthy();
  });

  it("hides only the same view id of the plugin that was hidden", () => {
    setOpen([alpha, beta]);
    draw();
    act(() => hide(pluginViewKey("beta", "main")));
    expect(row("alpha")).toBeTruthy();
    expect(row("beta")).toBeNull();
  });

  it("renders nothing when its only view is hidden", () => {
    setOpen([alpha]);
    hide(pluginViewKey("alpha", "main"));
    const { container } = draw();
    expect(container.firstChild).toBeNull();
  });

  it("asks for the menu with the view on right click", () => {
    const onMenu = vi.fn();
    setOpen([alpha, beta]);
    draw(onMenu);
    fireEvent.contextMenu(row("beta") as HTMLElement, { clientX: 12, clientY: 34 });
    expect(onMenu).toHaveBeenCalledTimes(1);
    const [shown, at] = onMenu.mock.calls[0];
    expect(shown.plugin.id).toBe("beta");
    expect(shown.item.id).toBe("main");
    expect(at).toEqual({ x: 12, y: 34 });
  });

  it("asks for the menu on the ContextMenu key and Shift+F10, and not on other keys", () => {
    const onMenu = vi.fn();
    setOpen([alpha]);
    draw(onMenu);
    const one = row("alpha") as HTMLElement;
    fireEvent.keyDown(one, { key: "ContextMenu" });
    expect(onMenu).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(one, { key: "F10", shiftKey: true });
    expect(onMenu).toHaveBeenCalledTimes(2);
    fireEvent.keyDown(one, { key: "F10" });
    fireEvent.keyDown(one, { key: "Enter" });
    fireEvent.keyDown(one, { key: "ContextMenu", shiftKey: false });
    expect(onMenu).toHaveBeenCalledTimes(3);
    for (const [shown, at] of onMenu.mock.calls) {
      expect(shown.plugin.id).toBe("alpha");
      expect(typeof at.x).toBe("number");
      expect(typeof at.y).toBe("number");
    }
  });

  it("does nothing harmful without onMenu", () => {
    const onChoose = vi.fn();
    setOpen([alpha]);
    render(<SidePluginViews chosen={tasks} onChoose={onChoose} rail={rail} />);
    const one = row("alpha") as HTMLElement;
    expect(fireEvent.contextMenu(one)).toBe(true);
    fireEvent.keyDown(one, { key: "ContextMenu" });
    expect(onChoose).not.toHaveBeenCalled();
    expect(row("alpha")).toBeTruthy();
  });
});

describe("hiddenRows with plugins", () => {
  it("names a hidden view of an open plugin by view and plugin", () => {
    const key = pluginViewKey("alpha", "main");
    expect(hiddenRows([key], papers, null, [alpha, beta])).toEqual([
      { keys: [key], name: "View alpha · Name alpha" },
    ]);
  });

  it("has no row for a plugin that is not open, and keeps the key hidden", () => {
    hide(pluginViewKey("gone", "main"));
    expect(hiddenRows([pluginViewKey("gone", "main")], papers, null, [alpha])).toEqual([]);
    expect(hiddenRows([pluginViewKey("alpha", "main")], papers, null)).toEqual([]);
    expect(isHidden(pluginViewKey("gone", "main"))).toBe(true);
  });

  it("has no row for a view the plugin does not offer or may not show", () => {
    expect(hiddenRows([pluginViewKey("alpha", "nope")], papers, null, [alpha])).toEqual([]);
    expect(
      hiddenRows([pluginViewKey("silent", "main")], papers, null, [plugin("silent", [])]),
    ).toEqual([]);
  });

  it("leaves the diary, Ideas and folder rows as they were", () => {
    const keys = [DIARY, BRAINSTORM, "F1"];
    const without = hiddenRows(keys, papers, null);
    expect(without.map((one) => one.name)).toEqual(["Diary", "Ideas", "trabajo"]);
    expect(hiddenRows(keys, papers, null, [alpha])).toEqual(without);
    const key = pluginViewKey("alpha", "main");
    expect(hiddenRows([DIARY, key, "F1"], papers, null, [alpha]).map((one) => one.name)).toEqual([
      "Diary",
      "View alpha · Name alpha",
      "trabajo",
    ]);
  });
});

describe("HiddenFolders with plugins", () => {
  const listed = () => within(screen.getByRole("list", { name: "Hidden folders" }));

  it("lists the hidden view of an open plugin and shows it again", async () => {
    setOpen([alpha, beta]);
    hide(pluginViewKey("alpha", "main"));
    hide(pluginViewKey("beta", "main"));
    hide(DIARY);
    render(<HiddenFolders papers={papers} />);
    expect(listed().getByText("View alpha · Name alpha")).toBeTruthy();
    await userEvent.click(
      listed().getByRole("button", {
        name: "Show View alpha · Name alpha in the sidebar again",
      }),
    );
    expect(isHidden(pluginViewKey("alpha", "main"))).toBe(false);
    expect(isHidden(pluginViewKey("beta", "main"))).toBe(true);
    expect(isHidden(DIARY)).toBe(true);
    expect(listed().queryByText("View alpha · Name alpha")).toBeNull();
    expect(listed().getByText("View beta · Name beta")).toBeTruthy();
  });

  it("draws no row for a closed plugin's hidden view", () => {
    setOpen([alpha]);
    hide(pluginViewKey("gone", "main"));
    render(<HiddenFolders papers={papers} />);
    expect(screen.getByText("No folder is hidden.")).toBeTruthy();
  });
});
