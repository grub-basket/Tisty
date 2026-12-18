import { act, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed, Folded, Papers } from "../core";
import { folderChoices, type Hands, hereChoices } from "../docMenus";
import { showAll } from "../hiding";
import { adopt, t } from "../locales";
import Folder from "../ui/Folder";
import type { Choice } from "../ui/Menu";

vi.mock("../officialPlugins", () => ({ BRAINSTY_PLUGIN: true, AGENTS_PLUGIN: false }));

const ipc = vi.hoisted(() => ({ calls: [] as string[], state: null as unknown }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "agents_state") return Promise.resolve(ipc.state);
    if (cmd === "agents_memory_waiting") return Promise.resolve(["G"]);
    if (cmd === "places_rules") return Promise.resolve(null);
    if (cmd === "agents_rows") return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));

const settle = () => act(() => new Promise((ready) => setTimeout(ready, 0)));

const folded = (id: string, name: string, more: Partial<Folded> = {}): Folded => ({
  id,
  name,
  parent: null,
  icon: null,
  holds: 1,
  archived: false,
  away: false,
  ...more,
});

const root = folded("A", "AGENTS", { icon: "robot" });
const inside = folded("C", "Claude", { parent: "A" });
const waiting = folded("G", "Gemini", { parent: "A", agents: { mine: true, room: true } });
const plain = folded("W", "Casa");
const filed = (id: string, at: string): Filed => ({
  id,
  file: `f-${id}`,
  title: `Doc ${id}`,
  folder: at,
  archived: false,
  away: false,
});

const hands = () =>
  ({
    papers: { folders: [plain, root, inside], docs: [] } as unknown as Papers,
    showing: null,
    newDoc: vi.fn(),
    newDiagram: vi.fn(),
    bringIn: vi.fn(),
    makeFolderIn: vi.fn(),
    rename: vi.fn(),
    parcels: { takeParcel: vi.fn(), packUp: vi.fn() },
    changed: vi.fn(),
    fail: vi.fn(),
    failWith: vi.fn(),
    noted: vi.fn(),
    open: vi.fn(),
    dropFolder: vi.fn(),
    dropDoc: vi.fn(),
    bringBack: vi.fn(),
    hangIt: vi.fn(),
  }) as unknown as Hands;

const keys = (choices: Choice[]) => choices.map((one) => one.key);
const KEEPER = ["agentsMore", "agentsSync", "agentsRescan"];

beforeEach(() => {
  adopt("en");
  showAll();
  ipc.calls = [];
  ipc.state = { folder: "A", held: 0, consented: true, allOn: false, assistants: [] };
});

describe("the AGENTS menus without the Agents plugin", () => {
  it("offers no way to the keeper on a brought AGENTS, and keeps Hide", () => {
    const choices = keys(folderChoices(root, hands(), "brought"));
    for (const key of KEEPER) expect(choices).not.toContain(key);
    expect(choices).toContain("hide");
  });

  it("offers Stop syncing and Hide, and nothing for the keeper, on an AGENTS that syncs", () => {
    const h = hands();
    for (const choices of [keys(folderChoices(root, h, "syncs")), keys(folderChoices(root, h))]) {
      for (const key of KEEPER) expect(choices).not.toContain(key);
      expect(choices).toContain("agentsUnsync");
      expect(choices).toContain("hide");
    }
  });

  it("offers no other file inside AGENTS, from the folder or from where the person stands", () => {
    const h = hands();
    for (const stage of ["brought", "syncs", null] as const) {
      const choices = keys(folderChoices(inside, h, stage));
      for (const key of KEEPER) expect(choices).not.toContain(key);
      expect(choices).toContain("hide");
    }
    const here = keys(hereChoices(h, "A"));
    for (const key of KEEPER) expect(here).not.toContain(key);
    expect(here).toEqual(["newDoc"]);
  });
});

describe("the AGENTS page without the Agents plugin", () => {
  const opened = (one: Folded, folders: Folded[], docs: Filed[] = []) =>
    render(<Folder folder={one} folders={folders} docs={docs} onOpen={vi.fn()} onHere={vi.fn()} />);

  it("draws neither the Sync link nor the rescan button on a brought AGENTS", async () => {
    opened(root, [root, inside], [filed("D1", "A")]);
    await settle();
    expect(screen.queryByText(new RegExp(t("agentsNotSynced")))).toBeNull();
    expect(screen.queryByRole("button", { name: t("agentsSync") })).toBeNull();
    expect(screen.queryByRole("button", { name: new RegExp(`^${t("agentsRescan")}`) })).toBeNull();
  });

  it("draws no rescan button on an AGENTS that syncs", async () => {
    ipc.state = { folder: "A", held: 0, consented: true, allOn: true, assistants: [] };
    opened(root, [root, inside], [filed("D1", "A")]);
    await settle();
    expect(screen.queryByRole("button", { name: new RegExp(`^${t("agentsRescan")}`) })).toBeNull();
  });

  it("does not say a memory waits, draws no button for it and never asks", async () => {
    opened(waiting, [root, waiting]);
    await settle();
    expect(screen.queryByText(t("folderMemoryWaiting"))).toBeNull();
    expect(screen.queryByRole("button", { name: t("agentsMoreTitle") })).toBeNull();
    expect(ipc.calls).not.toContain("agents_memory_waiting");
  });
});
