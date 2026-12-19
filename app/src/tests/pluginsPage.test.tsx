import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Listed, Looked, Row } from "../api/pluginKeeping";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { asksSure } from "../sure";
import Plugins from "../ui/Plugins";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  listed: null as unknown,
  looked: null as unknown,
  folder: null as string | null,
  places: { lists: [], folders: [] } as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugins_listed") return Promise.resolve(ipc.listed);
    if (cmd === "plugin_places") return Promise.resolve(ipc.places);
    if (cmd === "plugin_look") return Promise.resolve(ipc.looked);
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(ipc.folder),
  ask: () => Promise.resolve(true),
}));

const asking = (id: string, over: Partial<Asked> = {}): Asked => {
  const made: Omit<Asked, "key"> = {
    id,
    required: false,
    class: "minimal",
    changesTisty: false,
    reach: "everything",
    chosen: null,
    within: null,
    ...over,
  };
  return { key: `${made.id} ${JSON.stringify(made.reach)}`, ...made };
};

const row = (over: Partial<Row> = {}): Row => ({
  id: "acme.tidy",
  name: "Tidy Helper",
  version: "1.2.0",
  provenance: "loose",
  official: false,
  standing: "ready",
  why: null,
  failed: false,
  granted: [],
  off: [],
  ...over,
});

const listing = (plugins: Row[], community = true): Listed => ({ community, plugins });

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async (listed: Listed) => {
  ipc.listed = listed;
  const tell = vi.fn();
  const fail = vi.fn();
  render(<Plugins tell={tell} fail={fail} />);
  await screen.findByRole("switch", { name: t("pluginsCommunity") });
  await waitFor(() => expect(called("plugins_listed").length).toBeGreaterThan(0));
  return { tell, fail };
};

const plugin = (id: string) => {
  const found = document.querySelector<HTMLElement>(`[data-plugin="${id}"]`);
  if (!found) throw new Error(`no row for ${id}`);
  return within(found);
};

let sure: string[] = [];
let yes = true;

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.looked = null;
  ipc.folder = null;
  ipc.places = { lists: [], folders: [] };
  sure = [];
  yes = true;
  asksSure((said) => {
    sure.push(said);
    return Promise.resolve(yes);
  });
});

afterEach(() => {
  asksSure(null);
  setOpen(null);
  adopt("en");
});

describe("Settings > Plugins", () => {
  it("says there are none when nothing is installed", async () => {
    await mount(listing([]));

    expect(screen.getByText(t("pluginsNone"))).toBeTruthy();
  });

  it("lists each plugin with its version and where it comes from", async () => {
    await mount(
      listing([
        row(),
        row({ id: "tisty.mood", name: "Mood", official: true, provenance: "reviewed" }),
      ]),
    );

    const loose = plugin("acme.tidy");
    expect(loose.getByText("Tidy Helper")).toBeTruthy();
    expect(loose.getByText(t("pluginFromLoose"))).toBeTruthy();
    expect(loose.getByText(/Version 1\.2\.0/)).toBeTruthy();
    const official = plugin("tisty.mood");
    expect(official.getByText(/From Tisty/)).toBeTruthy();
    expect(official.queryByText(t("pluginFromReviewed"))).toBeNull();
  });

  it("marks a plugin that failed", async () => {
    await mount(listing([row({ failed: true })]));

    expect(plugin("acme.tidy").getByRole("status").textContent).toContain("Failed");
    expect(plugin("acme.tidy").getByRole("status").textContent).toContain(t("pluginFailedWhy"));
  });

  it("says a stopped plugin is stopped because community plugins are off", async () => {
    await mount(listing([row({ standing: "off" })], false));

    expect(plugin("acme.tidy").getByText(t("pluginStandingOff"))).toBeTruthy();
  });

  it("says a plugin that does not fit this version is disabled", async () => {
    await mount(listing([row({ standing: "disabled" })]));

    expect(plugin("acme.tidy").getByText(t("pluginStandingDisabled"))).toBeTruthy();
  });

  it("turns community plugins on from the switch", async () => {
    const { tell } = await mount(listing([], false));
    const knob = screen.getByRole("switch", { name: t("pluginsCommunity") });
    expect(knob.getAttribute("aria-checked")).toBe("false");

    await userEvent.click(knob);

    await waitFor(() => expect(called("plugins_community")).toHaveLength(1));
    expect(called("plugins_community")[0].args).toEqual({ on: true });
    await waitFor(() => expect(tell).toHaveBeenCalled());
  });

  it("turns them off when they are on", async () => {
    await mount(listing([], true));

    await userEvent.click(screen.getByRole("switch", { name: t("pluginsCommunity") }));

    await waitFor(() => expect(called("plugins_community")).toHaveLength(1));
    expect(called("plugins_community")[0].args).toEqual({ on: false });
  });

  it("asks before removing and removes on yes", async () => {
    const { tell } = await mount(listing([row()]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(called("plugin_remove")).toHaveLength(1));
    expect(sure).toEqual([fill("pluginRemoveSure", "Tidy Helper")]);
    expect(called("plugin_remove")[0].args).toEqual({ id: "acme.tidy" });
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginRemoved", "Tidy Helper"),
      }),
    );
  });

  it("removes nothing on no", async () => {
    yes = false;
    await mount(listing([row()]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(sure).toHaveLength(1));
    expect(called("plugin_remove")).toEqual([]);
  });

  it("asks for the warning to be read before it allows a risky optional permission of a community plugin", async () => {
    await mount(listing([row({ off: [asking("processes.run", { class: "critical" })] })]));

    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    const dialog = await screen.findByRole("dialog");
    expect(called("plugin_grant")).toEqual([]);
    expect(within(dialog).getByText(t("pluginWarnTitleCritical"))).toBeTruthy();
    const allow = within(dialog).getByRole("button", { name: t("pluginAllow") });
    expect(allow.hasAttribute("disabled")).toBe(true);

    await userEvent.click(within(dialog).getByRole("checkbox", { name: t("pluginWarnRead") }));
    await userEvent.click(allow);

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'processes.run "everything"',
      on: true,
      warningRead: true,
      within: null,
    });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("leaves the permission off when the dialog is cancelled", async () => {
    await mount(listing([row({ off: [asking("processes.run", { class: "critical" })] })]));
    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    await userEvent.click(await screen.findByRole("button", { name: t("cancel") }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(called("plugin_grant")).toEqual([]);
  });

  it("allows a mild optional permission without a dialog", async () => {
    await mount(listing([row({ off: [asking("docs.read", { class: "medium" })] })]));

    await userEvent.click(plugin("acme.tidy").getByRole("switch", { name: "Read your documents" }));

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'docs.read "everything"',
      on: true,
      warningRead: false,
      within: null,
    });
  });

  it("asks for a place before it allows a permission that works inside a folder", async () => {
    ipc.places = { lists: [], folders: [{ id: "F1", name: "Notes" }] };
    await mount(
      listing([
        row({
          off: [
            asking("docs.write", {
              class: "medium",
              chosen: "folder",
              reach: { folder: "Notes" },
            }),
          ],
        }),
      ]),
    );
    await waitFor(() => expect(called("plugin_places")).toHaveLength(1));

    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Create and change your documents" }),
    );

    const dialog = await screen.findByRole("dialog");
    const allow = within(dialog).getByRole("button", { name: t("pluginAllow") });
    expect(allow.hasAttribute("disabled")).toBe(true);
    await userEvent.selectOptions(within(dialog).getByRole("combobox"), "F1");
    await userEvent.click(allow);

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'docs.write {"folder":"Notes"}',
      on: true,
      warningRead: false,
      within: "F1",
    });
  });

  it("takes back a granted optional permission", async () => {
    await mount(listing([row({ granted: [asking("docs.read", { class: "medium" })] })]));
    const knob = plugin("acme.tidy").getByRole("switch", { name: "Read your documents" });
    expect(knob.getAttribute("aria-checked")).toBe("true");

    await userEvent.click(knob);

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'docs.read "everything"',
      on: false,
      warningRead: false,
      within: null,
    });
  });

  it("gives no switch to a permission the plugin needs", async () => {
    await mount(listing([row({ granted: [asking("tasks.read", { required: true })] })]));

    const mine = plugin("acme.tidy");
    expect(mine.getByText(t("pluginRequired"))).toBeTruthy();
    expect(mine.queryByRole("switch", { name: "Read your tasks" })).toBeNull();
  });

  it("looks at the folder chosen and opens the install dialog for a plugin it can read", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = {
      kind: "card",
      print: "p1",
      id: "acme.tidy",
      name: "Tidy Helper",
      version: "1.0.0",
      description: null,
      provenance: "loose",
      official: false,
      required: [],
      optional: [],
      withheld: [],
      warnedAll: null,
      warnedRequired: null,
    } satisfies Looked;
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    await waitFor(() => expect(called("plugin_look")).toHaveLength(1));
    expect(called("plugin_look")[0].args).toEqual({ folder: "C:/plugins/tidy" });
    expect(await screen.findByRole("dialog", { name: "Install Tidy Helper" })).toBeTruthy();
  });

  // A plugin's theme never dresses what asks for a plugin's permissions: the page and its dialogs keep Tisty's colours.
  it("keeps the page, the install dialog and the permission rows inside Tisty's own colours", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = {
      kind: "card",
      print: "p1",
      id: "acme.tidy",
      name: "Tidy Helper",
      version: "1.0.0",
      description: null,
      provenance: "loose",
      official: false,
      required: [asking("tasks.read")],
      optional: [],
      withheld: [],
      warnedAll: null,
      warnedRequired: null,
    } satisfies Looked;
    await mount(listing([row()]));
    const own = screen.getByTestId("plugins-own");
    expect(own.classList.contains("tisty-own")).toBe(true);
    expect(own.contains(document.querySelector('[data-plugin="acme.tidy"]'))).toBe(true);

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    const dialog = await screen.findByRole("dialog", { name: "Install Tidy Helper" });
    expect(dialog.closest(".tisty-own")).toBe(own);
    expect(dialog.querySelector("[data-permission]")?.closest(".tisty-own")).toBe(own);
  });

  it("says why a folder was refused", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = { kind: "refused", code: "communityOff", about: null };
    await mount(listing([], false));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    const dialog = await screen.findByRole("dialog", { name: t("pluginRefusedTitle") });
    expect(within(dialog).getByText(t("pluginNoCommunityOff"))).toBeTruthy();
    expect(t("pluginNoCommunityOff")).toBe(
      "It is a community plugin. Turn on community plugins to install it.",
    );
    await userEvent.click(within(dialog).getByRole("button", { name: t("close") }));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("fills the refusal with the name it was about", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = { kind: "refused", code: "alreadyInstalled", about: "acme.tidy" };
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    expect(await screen.findByText("acme.tidy is already installed.")).toBeTruthy();
  });

  it("looks at nothing when the folder dialog is dismissed", async () => {
    ipc.folder = null;
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(called("plugin_look")).toEqual([]);
  });
});

describe("Settings > Plugins, in the spoken language", () => {
  const open: OpenPlugin = {
    id: "acme.tidy",
    name: "Tidy Helper",
    granted: [],
    contributes: { commands: [], views: [], bars: [], blocks: [] },
    locales: { es: { name: "Ordenador" }, en: { name: "Tidy" } },
  };

  it("shows an open plugin under its name in the spoken language, then en", async () => {
    adopt("es");
    setOpen([open]);
    await mount(listing([row()]));
    expect(plugin("acme.tidy").getByText("Ordenador")).toBeTruthy();

    await act(async () => adopt("en"));
    expect(plugin("acme.tidy").getByText("Tidy")).toBeTruthy();
    expect(plugin("acme.tidy").queryByText("Ordenador")).toBeNull();

    await act(async () => adopt("fr"));
    expect(plugin("acme.tidy").getByText("Tidy")).toBeTruthy();
  });

  it("keeps the record's name for a plugin that is not open", async () => {
    adopt("es");
    setOpen([{ ...open, id: "other.one" }]);
    await mount(listing([row()]));

    expect(plugin("acme.tidy").getByText("Tidy Helper")).toBeTruthy();
    expect(plugin("acme.tidy").queryByText("Ordenador")).toBeNull();
  });

  it("asks before removing with the translated name", async () => {
    adopt("es");
    setOpen([open]);
    const { tell } = await mount(listing([row()]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(called("plugin_remove")).toHaveLength(1));
    expect(sure).toEqual([fill("pluginRemoveSure", "Ordenador")]);
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginRemoved", "Ordenador"),
      }),
    );
  });
});
